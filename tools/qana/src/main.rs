//! Acoustic analysis of cat recordings: segments calls, tracks f0 (YIN), harmonic envelope,
//! aperiodicity, and writes spectrograms with the f0 track overlaid.
use std::f32::consts::{PI, TAU};
use tiny_skia::{Pixmap, PremultipliedColorU8};

const SR: f32 = 24000.0;

/// Any audio file (wav/mp3/ogg/flac) → mono f32 + sample rate.
fn read_wav(path: &str) -> (Vec<f32>, f32) {
    use symphonia::core::codecs::audio::AudioDecoderOptions;
    use symphonia::core::formats::probe::Hint;
    use symphonia::core::formats::{FormatOptions, TrackType};
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;
    let file = Box::new(std::fs::File::open(path).unwrap());
    let mss = MediaSourceStream::new(file, Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = std::path::Path::new(path).extension() {
        hint.with_extension(&ext.to_string_lossy());
    }
    let mut format = symphonia::default::get_probe().probe(&hint, mss, FormatOptions::default(), MetadataOptions::default()).unwrap();
    let track = format.default_track(TrackType::Audio).unwrap();
    let mut dec = symphonia::default::get_codecs().make_audio_decoder(track.codec_params.as_ref().unwrap().audio().unwrap(), &AudioDecoderOptions::default()).unwrap();
    let tid = track.id;
    let (mut out, mut sr, mut buf) = (Vec::new(), 44100u32, Vec::<f32>::new());
    loop {
        let pkt = match format.next_packet() {
            Ok(Some(p)) => p,
            _ => break,
        };
        if pkt.track_id != tid {
            continue;
        }
        if let Ok(ab) = dec.decode(&pkt) {
            sr = ab.spec().rate();
            let ch = ab.spec().channels().count().max(1);
            buf.resize(ab.samples_interleaved(), 0.0);
            ab.copy_to_slice_interleaved(&mut buf);
            for fr in buf.chunks(ch) {
                out.push(fr.iter().sum::<f32>() / ch as f32);
            }
        }
    }
    (out, sr as f32)
}

#[allow(dead_code)]
fn read_wav_plain(path: &str) -> (Vec<f32>, f32) {
    let b = std::fs::read(path).unwrap();
    let mut i = 12;
    let (mut ch, mut sr, mut bits, mut fmt) = (1usize, 48000u32, 16u16, 1u16);
    let mut data = Vec::new();
    while i + 8 <= b.len() {
        let id = &b[i..i + 4];
        let sz = u32::from_le_bytes(b[i + 4..i + 8].try_into().unwrap()) as usize;
        let body = &b[i + 8..(i + 8 + sz).min(b.len())];
        if id == b"fmt " {
            fmt = u16::from_le_bytes(body[0..2].try_into().unwrap());
            ch = u16::from_le_bytes(body[2..4].try_into().unwrap()) as usize;
            sr = u32::from_le_bytes(body[4..8].try_into().unwrap());
            bits = u16::from_le_bytes(body[14..16].try_into().unwrap());
        } else if id == b"data" {
            data = body.to_vec();
        }
        i += 8 + sz + (sz & 1);
    }
    let bps = bits as usize / 8;
    let n = data.len() / (bps * ch);
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let mut acc = 0.0;
        for c in 0..ch {
            let o = (k * ch + c) * bps;
            let v = match (fmt, bits) {
                (1, 16) => i16::from_le_bytes([data[o], data[o + 1]]) as f32 / 32768.0,
                (1, 24) => ((((data[o + 2] as i32) << 24) | ((data[o + 1] as i32) << 16) | ((data[o] as i32) << 8)) >> 8) as f32 / 8388608.0,
                (3, 32) => f32::from_le_bytes(data[o..o + 4].try_into().unwrap()),
                _ => panic!("fmt {fmt} bits {bits}"),
            };
            acc += v;
        }
        out.push(acc / ch as f32);
    }
    (out, sr as f32)
}

/// Windowed-sinc-free resample: 4-tap lowpass then linear interpolation (good enough for analysis).
fn resample(x: &[f32], sr: f32) -> Vec<f32> {
    resample_to(x, sr, SR)
}

fn resample_to(x: &[f32], sr: f32, to: f32) -> Vec<f32> {
    // crude anti-alias: triangle-weighted average when downsampling
    let r = sr / to;
    let taps = (r.ceil() as usize).max(1);
    let mut y = vec![0.0; x.len()];
    for i in 0..x.len() {
        let mut s = 0.0;
        let mut w = 0.0;
        for k in 0..(2 * taps + 1) {
            let j = i as isize + k as isize - taps as isize;
            if j >= 0 && (j as usize) < x.len() {
                let wk = (taps + 1) as f32 - (k as f32 - taps as f32).abs();
                s += x[j as usize] * wk;
                w += wk;
            }
        }
        y[i] = s / w;
    }
    let n = (x.len() as f32 / r) as usize;
    (0..n)
        .map(|i| {
            let t = i as f32 * r;
            let j = t as usize;
            let f = t - j as f32;
            y[j] * (1.0 - f) + y.get(j + 1).copied().unwrap_or(0.0) * f
        })
        .collect()
}

struct Frame {
    t: f32,
    db: f32,
    f0: f32,
    ap: f32, // YIN aperiodicity (0 = perfectly periodic)
    harm: Vec<f32>, // dB of harmonics 1..=16
    cent: f32,
}

const W: usize = 768;
const HOP: usize = 120; // 5 ms

fn analyze(x: &[f32]) -> Vec<Frame> {
    let mut v = Vec::new();
    let hann: Vec<f32> = (0..W).map(|i| 0.5 - 0.5 * (TAU * i as f32 / W as f32).cos()).collect();
    let mut i = 0;
    while i + W + 400 < x.len() {
        let seg = &x[i..i + W];
        let rms = (seg.iter().map(|a| a * a).sum::<f32>() / W as f32).sqrt();
        let db = 20.0 * (rms + 1e-9).log10();
        // YIN
        let (tmin, tmax, wy) = (16usize, 300usize, 400usize);
        let mut d = vec![0.0f32; tmax + 1];
        for tau in 1..=tmax {
            let mut s = 0.0;
            for j in 0..wy {
                let e = x[i + j] - x[i + j + tau];
                s += e * e;
            }
            d[tau] = s;
        }
        let mut cm = vec![1.0f32; tmax + 1];
        let mut run = 0.0;
        for tau in 1..=tmax {
            run += d[tau];
            cm[tau] = d[tau] * tau as f32 / run.max(1e-12);
        }
        let mut best = 0;
        for tau in tmin..tmax {
            if cm[tau] < 0.2 && cm[tau] < cm[tau + 1] {
                best = tau;
                break;
            }
        }
        if best == 0 {
            best = (tmin..tmax).min_by(|a, b| cm[*a].partial_cmp(&cm[*b]).unwrap()).unwrap();
        }
        // parabolic
        let (a, b, c) = (cm[best - 1], cm[best], cm[best + 1]);
        let den = a - 2.0 * b + c;
        let off = if den.abs() > 1e-9 { 0.5 * (a - c) / den } else { 0.0 };
        let f0 = SR / (best as f32 + off);
        let ap = cm[best];
        // harmonics via Goertzel-ish direct DFT
        let mut harm = Vec::new();
        for k in 1..=16 {
            let f = f0 * k as f32;
            if f > SR * 0.48 {
                harm.push(-120.0);
                continue;
            }
            let (mut re, mut im) = (0.0, 0.0);
            for (j, s) in seg.iter().enumerate() {
                let p = TAU * f * j as f32 / SR;
                re += s * hann[j] * p.cos();
                im -= s * hann[j] * p.sin();
            }
            harm.push(10.0 * ((re * re + im * im) / (W as f32 * W as f32 / 16.0) + 1e-12).log10());
        }
        // spectral centroid from a coarse DFT (every 100 Hz up to 8 kHz)
        let (mut num, mut den2) = (0.0, 0.0);
        for bin in 1..80 {
            let f = bin as f32 * 100.0;
            let (mut re, mut im) = (0.0, 0.0);
            for (j, s) in seg.iter().enumerate().step_by(2) {
                let p = TAU * f * j as f32 / SR;
                re += s * hann[j] * p.cos();
                im -= s * hann[j] * p.sin();
            }
            let m = re * re + im * im;
            num += f * m;
            den2 += m;
        }
        v.push(Frame { t: (i + W / 2) as f32 / SR, db, f0, ap, harm, cent: num / den2.max(1e-12) });
        i += HOP;
    }
    v
}

fn segments(fr: &[Frame]) -> Vec<(usize, usize)> {
    let top = fr.iter().map(|f| f.db).fold(-200.0, f32::max);
    let th = top - 28.0;
    let mut segs: Vec<(usize, usize)> = Vec::new();
    let mut s: Option<usize> = None;
    for (i, f) in fr.iter().enumerate() {
        if f.db > th {
            if s.is_none() {
                s = Some(i);
            }
        } else if let Some(a) = s.take() {
            segs.push((a, i));
        }
    }
    if let Some(a) = s {
        segs.push((a, fr.len()));
    }
    // merge gaps < 70 ms
    let mut m: Vec<(usize, usize)> = Vec::new();
    for g in segs {
        if let Some(l) = m.last_mut() {
            if (g.0 - l.1) as f32 * HOP as f32 / SR < 0.07 {
                l.1 = g.1;
                continue;
            }
        }
        m.push(g);
    }
    m.into_iter().filter(|g| (g.1 - g.0) as f32 * HOP as f32 / SR > 0.08).collect()
}

fn spectrogram(x: &[f32], fr: &[Frame], path: &str) {
    const N: usize = 512;
    const BINS: usize = 128; // 0..6 kHz at 46.9 Hz
    let frames = (x.len().saturating_sub(N) / HOP + 1).max(1);
    let win: Vec<f32> = (0..N).map(|i| 0.5 - 0.5 * (TAU * i as f32 / N as f32).cos()).collect();
    let mut db = vec![0f32; frames * BINS];
    for f in 0..frames {
        for b in 0..BINS {
            let (mut re, mut im) = (0.0, 0.0);
            for i in 0..N {
                let s = x.get(f * HOP + i).copied().unwrap_or(0.0) * win[i];
                let p = TAU * (b * i) as f32 / N as f32;
                re += s * p.cos();
                im -= s * p.sin();
            }
            db[f * BINS + b] = 10.0 * (re * re + im * im + 1e-12).log10();
        }
    }
    let top = db.iter().cloned().fold(-200.0f32, f32::max);
    let h = (BINS * 2) as u32;
    let mut pm = Pixmap::new(frames as u32, h).unwrap();
    let px = pm.pixels_mut();
    for f in 0..frames {
        for y in 0..h as usize {
            let b = BINS - 1 - y / 2;
            let t = ((db[f * BINS + b] - top + 65.0) / 65.0).clamp(0.0, 1.0);
            let c = [(14.0 + 238.0 * t.powf(1.2)) as u8, (12.0 + 220.0 * t.powf(2.2)) as u8, (30.0 + 120.0 * (PI * t).sin()) as u8];
            px[y * frames + f] = PremultipliedColorU8::from_rgba(c[0], c[1], c[2], 255).unwrap();
        }
    }
    // f0 overlay (cyan) where periodic and loud
    let loud = fr.iter().map(|f| f.db).fold(-200.0, f32::max) - 30.0;
    for (k, f) in fr.iter().enumerate() {
        if f.ap < 0.35 && f.db > loud && k < frames {
            let y = h as f32 - f.f0 / 6000.0 * h as f32;
            if y > 1.0 && y < h as f32 - 1.0 {
                px[y as usize * frames + k] = PremultipliedColorU8::from_rgba(80, 255, 255, 255).unwrap();
            }
        }
    }
    pm.save_png(path).unwrap();
}

/// `tpl NAME file t0 t1 frames` → Rust const template of the slice [t0, t1] s.
fn template(args: &[String]) {
    let (name, file) = (&args[2], &args[3]);
    let (t0, t1): (f32, f32) = (args[4].parse().unwrap(), args[5].parse().unwrap());
    let nf: usize = args[6].parse().unwrap();
    let (raw, sr) = read_wav(file);
    let x = resample(&raw, sr);
    let fr = analyze(&x);
    let s: Vec<&Frame> = fr.iter().filter(|f| f.t >= t0 && f.t <= t1).collect();
    let pk = s.iter().map(|f| f.db).fold(-200.0, f32::max);
    let mut voiced: Vec<bool> = s.iter().map(|f| f.ap < 0.3 && f.db > pk - 25.0 && f.f0 < 1300.0).collect();
    // reject octave errors / spikes: f0 must be within 18% of the median of nearby voiced frames
    let snap = voiced.clone();
    for i in 0..s.len() {
        if !snap[i] {
            continue;
        }
        let mut nb: Vec<f32> = (i.saturating_sub(5)..(i + 6).min(s.len())).filter(|&j| snap[j]).map(|j| s[j].f0).collect();
        nb.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let med = nb[nb.len() / 2];
        if (s[i].f0 / med - 1.0).abs() > 0.18 {
            voiced[i] = false;
        }
    }
    // fill unvoiced f0/harmonics from neighbours
    let vidx: Vec<usize> = (0..s.len()).filter(|&i| voiced[i]).collect();
    let fill = |i: usize| -> (f32, Vec<f32>) {
        if vidx.is_empty() {
            return (0.0, vec![-60.0; 12]);
        }
        let prev = vidx.iter().rev().find(|&&j| j <= i).copied();
        let next = vidx.iter().find(|&&j| j >= i).copied();
        let rel = |f: &Frame| {
            let m = f.harm.iter().cloned().fold(-200.0, f32::max);
            f.harm.iter().take(12).map(|h| (h - m).max(-60.0)).collect::<Vec<f32>>()
        };
        match (prev, next) {
            (Some(a), Some(b)) if a != b => {
                let w = (i - a) as f32 / (b - a) as f32;
                let (ha, hb) = (rel(s[a]), rel(s[b]));
                (s[a].f0 * (1.0 - w) + s[b].f0 * w, ha.iter().zip(hb.iter()).map(|(p, q)| p * (1.0 - w) + q * w).collect())
            }
            (Some(a), _) => (s[a].f0, rel(s[a])),
            (None, Some(b)) => (s[b].f0, rel(s[b])),
            _ => unreachable!(),
        }
    };
    let per: Vec<(f32, Vec<f32>)> = (0..s.len()).map(fill).collect();
    let dur = s.len() as f32 * HOP as f32 / SR;
    let mut f0s = Vec::new();
    let mut dbs = Vec::new();
    let mut aps = Vec::new();
    let mut cents = Vec::new();
    let mut hs = Vec::new();
    for k in 0..nf {
        let i = ((k as f32 + 0.5) / nf as f32 * s.len() as f32) as usize;
        let i = i.min(s.len() - 1);
        // average a little around i
        let lo = i.saturating_sub(1);
        let hi = (i + 2).min(s.len());
        let n = (hi - lo) as f32;
        f0s.push(format!("{:.0}", per[lo..hi].iter().map(|p| p.0).sum::<f32>() / n));
        dbs.push(format!("{:.0}", (s[lo..hi].iter().map(|f| f.db).sum::<f32>() / n - pk).max(-60.0)));
        aps.push(format!("{:.2}", (s[lo..hi].iter().map(|f| f.ap).sum::<f32>() / n).min(1.0)));
        cents.push(format!("{:.0}", s[lo..hi].iter().map(|f| f.cent).sum::<f32>() / n));
        let h: Vec<String> = (0..12).map(|q| format!("{:.0}", per[lo..hi].iter().map(|p| p.1[q]).sum::<f32>() / n)).collect();
        hs.push(format!("[{}]", h.join(",")));
    }
    println!("// {} {:.2}-{:.2} s of {}", name, t0, t1, std::path::Path::new(file).file_name().unwrap().to_string_lossy());
    println!("const {}: Tpl = Tpl {{ dur: {:.3},", name, dur);
    println!("    f0: &[{}],", f0s.join(","));
    println!("    db: &[{}],", dbs.join(","));
    println!("    ap: &[{}],", aps.join(","));
    println!("    cent: &[{}],", cents.join(","));
    println!("    h: &[{}],", hs.join(","));
    println!("}};");
}

/// `pulse file t0 t1` → purr pulse rate and breathing period from the amplitude envelope.
fn pulse(args: &[String]) {
    let (raw, sr) = read_wav(&args[2]);
    let x = resample(&raw, sr);
    let (t0, t1): (f32, f32) = (args[3].parse().unwrap(), args[4].parse().unwrap());
    let seg = &x[(t0 * SR) as usize..((t1 * SR) as usize).min(x.len())];
    // envelope at 1 kHz
    let mut env = Vec::new();
    let mut lp = 0.0f32;
    let a = 1.0 - (-TAU * 80.0 / SR).exp();
    for (i, v) in seg.iter().enumerate() {
        lp += (v.abs() - lp) * a;
        if i % 24 == 0 {
            env.push(lp);
        }
    }
    let m = env.iter().sum::<f32>() / env.len() as f32;
    let e: Vec<f32> = env.iter().map(|v| v - m).collect();
    let ac = |lag: usize| -> f32 { e.iter().zip(e.iter().skip(lag)).map(|(a, b)| a * b).sum::<f32>() / (e.len() - lag) as f32 };
    let r0 = ac(0);
    let best = (12..90).max_by(|a, b| ac(*a).partial_cmp(&ac(*b)).unwrap()).unwrap();
    println!("pulse period {} ms → {:.1} Hz (r={:.2})", best, 1000.0 / best as f32, ac(best) / r0);
    // breathing: envelope smoothed 60 ms
    let mut sm = Vec::new();
    let mut s2 = 0.0f32;
    for v in &env {
        s2 += (v - s2) * 0.02;
        sm.push(s2);
    }
    let m2 = sm.iter().sum::<f32>() / sm.len() as f32;
    let e2: Vec<f32> = sm.iter().map(|v| v - m2).collect();
    let ac2 = |lag: usize| -> f32 { e2.iter().zip(e2.iter().skip(lag)).map(|(a, b)| a * b).sum::<f32>() / (e2.len() - lag) as f32 };
    let b2 = (400..3000.min(e2.len() / 2)).max_by(|a, b| ac2(*a).partial_cmp(&ac2(*b)).unwrap()).unwrap();
    println!("breath period {:.2} s (r={:.2})", b2 as f32 / 1000.0, ac2(b2) / ac2(0));
    // breath envelope shape: 20 points across one period starting at the minimum
    let start = (0..b2).min_by(|a, b| sm[*a].partial_cmp(&sm[*b]).unwrap()).unwrap();
    let mx = sm.iter().cloned().fold(0.0, f32::max);
    let pts: Vec<String> = (0..20).map(|k| format!("{:.2}", sm[(start + k * b2 / 20).min(sm.len() - 1)] / mx)).collect();
    println!("breath shape: {}", pts.join(" "));
}

/// `ltas file t0 t1` → long-term average spectrum in bands (dB rel. strongest band).
fn ltas(args: &[String]) {
    let (raw, sr) = read_wav(&args[2]);
    let x = resample(&raw, sr);
    let (t0, t1): (f32, f32) = (args[3].parse().unwrap(), args[4].parse().unwrap());
    let seg = &x[(t0 * SR) as usize..((t1 * SR) as usize).min(x.len())];
    const N: usize = 1024;
    let edges = [0.0, 100.0, 200.0, 300.0, 400.0, 600.0, 800.0, 1000.0, 1500.0, 2000.0, 3000.0, 4000.0, 6000.0, 8000.0, 11000.0];
    let mut acc = vec![0.0f64; edges.len() - 1];
    let win: Vec<f32> = (0..N).map(|i| 0.5 - 0.5 * (TAU * i as f32 / N as f32).cos()).collect();
    let mut i = 0;
    while i + N < seg.len() {
        for b in 1..(N / 2) {
            let f = b as f32 * SR / N as f32;
            let (mut re, mut im) = (0.0f32, 0.0f32);
            for j in 0..N {
                let p = TAU * (b * j % N) as f32 / N as f32;
                re += seg[i + j] * win[j] * p.cos();
                im -= seg[i + j] * win[j] * p.sin();
            }
            if let Some(k) = edges.windows(2).position(|w| f >= w[0] && f < w[1]) {
                acc[k] += (re * re + im * im) as f64;
            }
        }
        i += N * 2;
    }
    let mx = acc.iter().cloned().fold(0.0, f64::max);
    let s: Vec<String> = edges.windows(2).zip(acc.iter()).map(|(w, a)| format!("{}-{}:{:.0}", w[0], w[1], 10.0 * (a / mx + 1e-12).log10())).collect();
    println!("{}", s.join("  "));
}

/// Levinson-Durbin on autocorrelation r[0..=p] → reflection coefficients k[1..=p]
/// and predictor a[0..=p] (a[0] = 1), convention A(z) = 1 + Σ a_i z^-i.
fn levinson(r: &[f64], p: usize) -> (Vec<f64>, Vec<f64>) {
    let mut a = vec![0.0; p + 1];
    let mut k = vec![0.0; p + 1];
    a[0] = 1.0;
    let mut e = r[0];
    for i in 1..=p {
        let mut acc = r[i];
        for j in 1..i {
            acc += a[j] * r[i - j];
        }
        let ki = if e > 1e-12 { -acc / e } else { 0.0 };
        let prev = a.clone();
        for j in 1..i {
            a[j] = prev[j] + ki * prev[i - j];
        }
        a[i] = ki;
        k[i] = ki;
        e *= 1.0 - ki * ki;
    }
    (k, a)
}

/// `src NAME file t0 t1` → source-filter template (Rust const) of the slice at 22050 Hz:
/// 16th-order LPC reflection coefficients every 20 ms (pre-emphasis 0.9), the excitation
/// pulses found in the LPC residual (interval in samples + signed amplitude), and the
/// residual noise level per frame. Amplitudes are relative to the slice's largest frame
/// residual RMS (×100).
fn src(args: &[String]) {
    const FS: f32 = 22050.0;
    const P: usize = 20;
    const HOP: usize = 441;
    const WIN: usize = 662;
    let name = &args[2];
    let (raw, sr) = read_wav(&args[3]);
    let all = resample_to(&raw, sr, FS);
    let (t0, t1): (f32, f32) = (args[4].parse().unwrap(), args[5].parse().unwrap());
    // optional 6th arg: aperiodicity below which a frame counts as voiced (default 0.3; rough growls ~0.6)
    let ap_thr: f32 = args.get(6).and_then(|v| v.parse().ok()).unwrap_or(0.3);
    let x0 = &all[(t0 * FS) as usize..((t1 * FS) as usize).min(all.len())];
    // remove handling rumble: two one-pole high-passes at 70 Hz
    let rc = 1.0 / (std::f32::consts::TAU * 70.0);
    let al = rc / (rc + 1.0 / FS);
    let mut x = x0.to_vec();
    for _ in 0..2 {
        let (mut py, mut px) = (0.0f32, x[0]);
        for v in x.iter_mut() {
            let ny = al * (py + *v - px);
            px = *v;
            py = ny;
            *v = ny;
        }
    }
    let x = &x[..];
    let n = x.len();
    let mut y = vec![0.0f32; n];
    for i in 0..n {
        y[i] = x[i] - if i > 0 { 0.9 * x[i - 1] } else { 0.0 };
    }
    let nf = n / HOP;
    let ham: Vec<f64> = (0..WIN).map(|i| 0.54 - 0.46 * (std::f64::consts::TAU * i as f64 / (WIN - 1) as f64).cos()).collect();
    let mut ks = Vec::new();
    let mut res = vec![0.0f32; n];
    for f in 0..nf {
        let c = f * HOP + HOP / 2;
        let w: Vec<f64> = (0..WIN)
            .map(|i| {
                let j = c as isize + i as isize - (WIN / 2) as isize;
                if j >= 0 && (j as usize) < n { y[j as usize] as f64 * ham[i] } else { 0.0 }
            })
            .collect();
        let mut r = vec![0.0f64; P + 1];
        for lag in 0..=P {
            r[lag] = (lag..WIN).map(|i| w[i] * w[i - lag]).sum::<f64>();
        }
        r[0] *= 1.0001;
        // light lag window (bandwidth expansion) for smoother envelopes
        for (lag, v) in r.iter_mut().enumerate().skip(1) {
            let g = 2.0 * std::f64::consts::PI * 40.0 * lag as f64 / FS as f64;
            *v *= (-0.5 * g * g).exp();
        }
        let (k, a) = levinson(&r, P);
        ks.push(k);
        for i in f * HOP..((f + 1) * HOP).min(n) {
            let mut e = y[i] as f64;
            for j in 1..=P {
                if i >= j {
                    e += a[j] * y[i - j] as f64;
                }
            }
            res[i] = e as f32;
        }
    }
    let n = nf * HOP;
    // reference: largest frame residual RMS
    let frms: Vec<f32> = (0..nf).map(|f| (res[f * HOP..(f + 1) * HOP].iter().map(|v| v * v).sum::<f32>() / HOP as f32).sqrt()).collect();
    let rref = frms.iter().cloned().fold(1e-9, f32::max);
    // local RMS over 20 ms
    let lw = 441usize;
    let mut pre = vec![0.0f64; n + 1];
    for i in 0..n {
        pre[i + 1] = pre[i] + (res[i] as f64).powi(2);
    }
    let lrms = |i: usize| -> f32 {
        let a = i.saturating_sub(lw / 2);
        let b = (i + lw / 2).min(n);
        ((pre[b] - pre[a]) / (b - a) as f64).sqrt() as f32
    };
    // per-frame pitch (YIN on the high-passed signal) for pitch-synchronous pulse marking
    let yin = |c: usize| -> (f32, f32) {
        let (tmin, tmax, wy) = (14usize, 400usize, 600usize);
        if c + wy + tmax >= n || c < 1 {
            return (0.0, 1.0);
        }
        let mut d = vec![0.0f32; tmax + 1];
        for tau in 1..=tmax {
            let mut acc = 0.0;
            for j in 0..wy {
                let e = x[c + j] - x[c + j + tau];
                acc += e * e;
            }
            d[tau] = acc;
        }
        let mut cm = vec![1.0f32; tmax + 1];
        let mut run = 0.0;
        for tau in 1..=tmax {
            run += d[tau];
            cm[tau] = d[tau] * tau as f32 / run.max(1e-12);
        }
        let mut best = 0;
        for tau in tmin..tmax {
            if cm[tau] < 0.25 && cm[tau] < cm[tau + 1] {
                best = tau;
                break;
            }
        }
        if best == 0 {
            best = (tmin..tmax).min_by(|a, b| cm[*a].partial_cmp(&cm[*b]).unwrap()).unwrap();
        }
        (best as f32, cm[best])
    };
    let per: Vec<(f32, f32)> = (0..nf).map(|f| yin((f * HOP).saturating_sub(300))).collect();
    let mut evs: Vec<(usize, f32)> = Vec::new();
    let mut mask = vec![false; n];
    let push = |i: usize, half: usize, evs: &mut Vec<(usize, f32)>, mask: &mut Vec<bool>| {
        let lo = i.saturating_sub(half);
        let hi = (i + half + 1).min(n);
        let e: f32 = res[lo..hi].iter().map(|v| v * v).sum();
        evs.push((i, e.sqrt() * res[i].signum()));
        for m in mask.iter_mut().take(hi).skip(lo) {
            *m = true;
        }
    };
    let mut i = 13usize;
    while i < n.saturating_sub(13) {
        let f = (i / HOP).min(nf - 1);
        let (tau, ap) = per[f];
        if ap < ap_thr && tau > 0.0 {
            // voiced: one pulse per period, at the residual peak near the expected place
            let t = tau as usize;
            let lo = i;
            let hi = (i + t + t / 4).min(n - 1);
            let pk = (lo.max(i + 3 * t / 4).min(hi)..=hi).max_by(|a, b| res[*a].abs().partial_cmp(&res[*b].abs()).unwrap()).unwrap_or(hi);
            push(pk, (t / 4).clamp(2, 5), &mut evs, &mut mask);
            i = pk + 1;
            // jump close to the next expected pulse
            i += t.saturating_sub(t / 4 + 1);
        } else {
            // unvoiced: sparse strong pulses only (purr bursts, clicks)
            let v = res[i].abs();
            if v >= 3.0 * lrms(i) && v >= 0.02 * rref && !(i - 13..=i + 13).any(|j| res[j].abs() > v) {
                push(i, 5, &mut evs, &mut mask);
                i += 13;
            } else {
                i += 1;
            }
        }
    }
    // residual colour: long-term spectrum of the residual → 129-tap linear-phase FIR (unit energy)
    const NF: usize = 256;
    let mut psd = vec![0.0f64; NF / 2 + 1];
    let hw: Vec<f64> = (0..NF).map(|i| 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / NF as f64).cos()).collect();
    let mut st = 0;
    while st + NF <= n {
        for kb in 0..=NF / 2 {
            let (mut re, mut im) = (0.0f64, 0.0f64);
            for j in 0..NF {
                let ph = std::f64::consts::TAU * (kb * j % NF) as f64 / NF as f64;
                let v = res[st + j] as f64 * hw[j];
                re += v * ph.cos();
                im -= v * ph.sin();
            }
            psd[kb] += re * re + im * im;
        }
        st += NF / 2;
    }
    let mean = psd.iter().sum::<f64>() / psd.len() as f64;
    let mag: Vec<f64> = psd.iter().map(|v| (v / mean.max(1e-30)).sqrt()).collect();
    let mut h = vec![0.0f64; 129];
    for (j, hv) in h.iter_mut().enumerate() {
        let t = j as f64 - 64.0;
        let mut acc = mag[0] + mag[NF / 2] * (std::f64::consts::PI * t).cos();
        for kb in 1..NF / 2 {
            acc += 2.0 * mag[kb] * (std::f64::consts::TAU * kb as f64 * t / NF as f64).cos();
        }
        let w = 0.5 + 0.5 * (std::f64::consts::PI * t / 65.0).cos();
        *hv = acc / NF as f64 * w;
    }
    let hmax = h.iter().map(|v| v.abs()).fold(0.0, f64::max).max(1e-12);
    let kq: Vec<String> = h.iter().map(|v| format!("{}", (v / hmax * 32767.0).round() as i16)).collect();
    let nz: Vec<String> = (0..nf)
        .map(|f| {
            let (mut s, mut c) = (0.0f32, 0usize);
            for i in f * HOP..(f + 1) * HOP {
                if !mask[i] {
                    s += res[i] * res[i];
                    c += 1;
                }
            }
            format!("{}", (((s / c.max(1) as f32).sqrt() / rref) * 100.0).round().min(255.0) as u8)
        })
        .collect();
    let ksq: Vec<String> = ks.iter().map(|k| format!("[{}]", (1..=P).map(|j| format!("{}", (k[j] * 32767.0).round().clamp(-32767.0, 32767.0) as i16)).collect::<Vec<_>>().join(","))).collect();
    let mut last = 0usize;
    let dt: Vec<String> = evs.iter().map(|(i, _)| { let d = i - last; last = *i; format!("{}", d.min(65535)) }).collect();
    let am: Vec<String> = evs.iter().map(|(_, a)| format!("{}", (a / rref * 100.0).round().clamp(-32767.0, 32767.0) as i16)).collect();
    eprintln!("{name}: {:.2} s, {} frames, {} pulses ({:.0}/s)", n as f32 / FS, nf, evs.len(), evs.len() as f32 / (n as f32 / FS));
    println!("// {} {:.2}-{:.2} s of {}", name, t0, t1, std::path::Path::new(&args[3]).file_name().unwrap().to_string_lossy());
    println!("pub(super) const {}: Src = Src {{ len: {},", name, n);
    println!("    k: &[{}],", ksq.join(","));
    println!("    col: [{}],", kq.join(","));
    println!("    nz: &[{}],", nz.join(","));
    println!("    dt: &[{}],", dt.join(","));
    println!("    amp: &[{}],", am.join(","));
    println!("}};");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args[1] == "src" {
        return src(&args);
    }
    if args[1] == "ltas" {
        return ltas(&args);
    }
    if args[1] == "tpl" {
        return template(&args);
    }
    if args[1] == "pulse" {
        return pulse(&args);
    }
    let out = &args[1];
    std::fs::create_dir_all(out).unwrap();
    for p in &args[2..] {
        let (raw, sr) = read_wav(p);
        let x = resample(&raw, sr);
        let fr = analyze(&x);
        let name = std::path::Path::new(p).file_stem().unwrap().to_string_lossy().to_string();
        spectrogram(&x, &fr, &format!("{}/{}.png", out, name));
        let segs = segments(&fr);
        println!("### {}  ({:.2} s, {} calls)", name, x.len() as f32 / SR, segs.len());
        for (a, b) in segs {
            let s = &fr[a..b];
            let dur = s.len() as f32 * HOP as f32 / SR;
            let pk = s.iter().map(|f| f.db).fold(-200.0, f32::max);
            let voiced: Vec<&Frame> = s.iter().filter(|f| f.ap < 0.3 && f.db > pk - 20.0).collect();
            let vfrac = voiced.len() as f32 / s.len() as f32;
            println!("  call @{:.2}s dur {:.2}s voiced {:.0}% apMean {:.2}", s[0].t, dur, vfrac * 100.0, s.iter().map(|f| f.ap).sum::<f32>() / s.len() as f32);
            // 8 time points
            let mut line = String::from("    f0 :");
            let mut lev = String::from("    dB :");
            let mut ap = String::from("    ap :");
            let mut ce = String::from("    cen:");
            for q in 0..8 {
                let k = ((q as f32 + 0.5) / 8.0 * s.len() as f32) as usize;
                let f = &s[k.min(s.len() - 1)];
                line += &format!(" {:5.0}", if f.ap < 0.35 { f.f0 } else { 0.0 });
                lev += &format!(" {:5.0}", f.db - pk);
                ap += &format!(" {:5.2}", f.ap);
                ce += &format!(" {:5.0}", f.cent);
            }
            println!("{line}\n{lev}\n{ap}\n{ce}");
            // mean harmonic profile (relative to strongest) in thirds over voiced frames
            for (lbl, r0, r1) in [("bas", 0.0, 0.33), ("orta", 0.33, 0.66), ("son", 0.66, 1.0)] {
                let part: Vec<&&Frame> = voiced.iter().filter(|f| {
                    let u = (f.t - s[0].t) / dur;
                    u >= r0 && u < r1
                }).collect();
                if part.is_empty() {
                    continue;
                }
                let mut h = vec![0.0f32; 16];
                for f in &part {
                    let m = f.harm.iter().cloned().fold(-200.0, f32::max);
                    for k in 0..16 {
                        h[k] += (f.harm[k] - m).max(-60.0);
                    }
                }
                let f0m = part.iter().map(|f| f.f0).sum::<f32>() / part.len() as f32;
                let hs: Vec<String> = h.iter().take(12).map(|v| format!("{:4.0}", v / part.len() as f32)).collect();
                println!("    H[{lbl:4}] f0~{f0m:4.0}: {}", hs.join(""));
            }
            // jitter: mean abs relative f0 change between consecutive voiced frames
            if voiced.len() > 3 {
                let j: f32 = voiced.windows(2).map(|w| ((w[1].f0 - w[0].f0) / w[0].f0).abs()).sum::<f32>() / (voiced.len() - 1) as f32;
                println!("    jitter(5ms) {:.3}", j);
            }
        }
    }
}
