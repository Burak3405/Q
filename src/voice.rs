//! Q's voice: cat vocalizations resynthesized from measurements of real cats, no samples stored.
//!
//! `voice/tpl.rs` holds measured templates of CC0 recordings (f0 track, level, aperiodicity,
//! noise centroid, harmonics H1..H12 per frame). `sing` plays a template back as harmonics +
//! shaped noise, and every sound is a template (or a slice of one) with a measured-and-moderate
//! transform: time stretch, pitch scale, a gentle pitch bend in semitones, brightness, roughness.
//! Separate generators cover what isn't a meow: `trill`, `purr` (25 Hz pulses, ~1.45 s breath
//! cycle, energy mostly < 400 Hz as measured), `hiss` (noise shaped like a real snarl's spectrum)
//! and `breath`.
//!
//! What the measurements taught (vs. the first, purely invented version):
//! - real meows arch: up ~3–4 semitones then back down; they don't shoot up to 900+ Hz;
//! - energy sits in H1–H3, H4+ are 30–50 dB down (the invented ones were far too bright);
//! - onsets are soft and a bit rough; purr and growl are dark (< 500 Hz) and never fully stop.
//!
//! Positive = shorter, slightly higher, ends up; negative = longer, lower, ends down.
//! `render(id, seed)` → mono f32 at `SR`; seed 0 = nominal, other seeds vary pitch/timing a little.
#![allow(dead_code)]

mod src_tpl;
mod tpl;
use src_tpl::*;
use std::f32::consts::{PI, TAU};
use tpl::*;

pub const SR: u32 = 22050;
const SRF: f32 = SR as f32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Happy,
    Want,
    Angry,
    Sad,
    Tired,
    Curious,
    Playful,
}

impl Mood {
    pub const ALL: [Mood; 7] = [Mood::Happy, Mood::Want, Mood::Angry, Mood::Sad, Mood::Tired, Mood::Curious, Mood::Playful];
    pub fn key(self) -> &'static str {
        match self {
            Mood::Happy => "mutlu",
            Mood::Want => "istek",
            Mood::Angry => "kizgin",
            Mood::Sad => "uzgun",
            Mood::Tired => "yorgun",
            Mood::Curious => "merakli",
            Mood::Playful => "oyuncu",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Mood::Happy => "Mutlu",
            Mood::Want => "Bir şey istiyor",
            Mood::Angry => "Kızgın",
            Mood::Sad => "Üzgün",
            Mood::Tired => "Yorgun / uykulu",
            Mood::Curious => "Meraklı / şaşkın",
            Mood::Playful => "Oyuncu / heyecanlı",
        }
    }
    /// What this mood sounds like, in one line (from the research and the measurements).
    pub fn rule(self) -> &'static str {
        match self {
            Mood::Happy => "Kısa, biraz tiz, sonu hafif yukarı; ağız kapalı tril ve mırlama.",
            Mood::Want => "Gerçek miyavın kemeri korunur, sonu soru gibi 2–3 yarım ton kalkar; ısrar edince tekrar eder.",
            Mood::Angry => "Koyu ve pürüzlü: 100–300 Hz hırlama, hırıltılı tıslama (enerji 1,5 kHz altında).",
            Mood::Sad => "Daha pes, daha uzun, sonu aşağı iner; yumuşak ve biraz nefesli.",
            Mood::Tired => "Kısık, kapalı ağız, yavaş; esneme ve iç çekme nefesi.",
            Mood::Curious => "Çok kısa, kısa 'mi' kesitleri, hafif yükselen.",
            Mood::Playful => "Hızlı ve kesik: takırdama, art arda kısa triller.",
        }
    }
}

pub struct Sound {
    pub id: &'static str,
    pub mood: Mood,
    /// Short Turkish label, written like the sound.
    pub name: &'static str,
    /// Tone / pitch description and which real recording it is built from.
    pub note: &'static str,
    /// Where Q could use it.
    pub when: &'static str,
}

pub const SOUNDS: &[Sound] = &[
    // Mutlu
    Sound { id: "mutlu_tril", mood: Mood::Happy, name: "Mrrr-ip", note: "Koyu, ağız kapalı tril (≈300→380 Hz, 26 Hz titreşim), sonunda gerçek kısa 'mi' (#1895) hafif yukarı.", when: "Kullanıcı geri gelince, Q'yu görünce." },
    Sound { id: "mutlu_miyav", mood: Mood::Happy, name: "Miyav↗", note: "Gerçek kısa miyav (#98), biraz tiz (≈620 Hz) ve sonu 2 yarım ton yukarı. 0,5 sn.", when: "Sevilince, hedef tamamlanınca." },
    Sound { id: "mutlu_tril_miyav", mood: Mood::Happy, name: "Mrrr-miyav", note: "Tril + gerçek miyavın (#1891) kısaltılmış hali. Beğendiğin ses, yeni motorla.", when: "Uyanınca, mama gelince." },
    Sound { id: "mutlu_mirlama", mood: Mood::Happy, name: "Mırrr…", note: "Ölçülen mırlama: 25 Hz nabız, 1,45 sn nefes döngüsü, enerji 400 Hz altında, kesintisiz.", when: "Okşanırken, yatağında." },
    // İstek
    Sound { id: "istek_soru", mood: Mood::Want, name: "Miyaav?", note: "Gerçek miyav (#1898) kemeri, sonu soru gibi 3 yarım ton kalkar (≈750 Hz'i geçmez).", when: "Acıkınca (ilk uyarı)." },
    Sound { id: "istek_israr", mood: Mood::Want, name: "Mi! Mi! Miyaav", note: "İki kısa gerçek 'mi' (#1895) + sonu hafif kalkan uzun miyav (#1891).", when: "Uzun süre mama verilmeyince." },
    Sound { id: "istek_uzun", mood: Mood::Want, name: "Miyaaaav", note: "Uzun gerçek miyav (#1890): ≈510 Hz'den başlar, ≈730 Hz'e çıkar, yavaşça iner. 1,4 sn.", when: "Dikkat isteyince, oyun isteyince." },
    Sound { id: "istek_mirlama", mood: Mood::Want, name: "Mırrr-ııh", note: "Mırlama + nefes verirken içine gömülü ≈380 Hz hafif ağlama (McComb 2009).", when: "Mama saati yaklaşırken." },
    // Kızgın
    Sound { id: "kizgin_hirlama", mood: Mood::Angry, name: "Hrrrrr", note: "Gerçek hırlamanın (#1887) alçak kısmı: 85–170 Hz, pürüzlü, koyu. 1,8 sn.", when: "Çok uzun tutulunca, rahatsız edilince." },
    Sound { id: "kizgin_tislama", mood: Mood::Angry, name: "Hhhh!", note: "Kısa tıslama (0,5 sn): gerçek hırıltılı tıslamanın (#1881) spektrumu, altında hafif pürüzlü ses.", when: "Fırlatılınca, korkunca." },
    Sound { id: "kizgin_yowl", mood: Mood::Angry, name: "Mrrr-aaauv", note: "Hırlamadan (#1887) gerçek uzun yakınmaya (#1885: 710→810→440 Hz) geçiş, hafif pürüzlü.", when: "Küsme sınırında, uyandırılınca." },
    Sound { id: "kizgin_tukurme", mood: Mood::Angry, name: "Hhhrr-PFFT", note: "Gerçek hırıltılı tıslama (#1881) ve sonunda kısa tükürme patlaması.", when: "Sürüklenip bırakılınca, ani irkilme." },
    // Üzgün
    Sound { id: "uzgun_miyav", mood: Mood::Sad, name: "Miyaav↘", note: "Gerçek düşen miyav (#98: 780→450 Hz), daha pes ve uzatılmış, sonu 2 yarım ton daha iner.", when: "Mutluluk düşükken, küsünce." },
    Sound { id: "uzgun_inleme", mood: Mood::Sad, name: "mew… mew…", note: "Aynı düşen miyavın iki kısık, kısa kopyası; ikincisi daha pes.", when: "Yalnız kalınca, uzun süre ilgilenilmeyince." },
    Sound { id: "uzgun_aglama", mood: Mood::Sad, name: "Maaaouuv", note: "Gerçek uzun yakınma (#1885) daha pes (≈560→330 Hz) ve hafif nefesli. 1,6 sn.", when: "Sınav stresi, çok acıkınca." },
    // Yorgun
    Sound { id: "yorgun_esneme", mood: Mood::Tired, name: "Haaah-iık", note: "Esneme nefesi ve sonunda gerçek 'mi'nin aşağı kayan kısık hali.", when: "Enerji azalınca, uykuya geçerken." },
    Sound { id: "yorgun_mirildanma", mood: Mood::Tired, name: "Mhrn", note: "Çok koyu kısa tril (≈260→210 Hz, 22 Hz titreşim), ağız kapalı.", when: "Uyurken dürtülünce." },
    Sound { id: "yorgun_iccekme", mood: Mood::Tired, name: "Hhhmm…", note: "Uzun nefes verme ve altında çok alçak, kısık bir 'hmm' (#1885 ×0,45).", when: "Uzun ders sonrası, bayılmadan önce." },
    Sound { id: "yorgun_uykulu_mir", mood: Mood::Tired, name: "mrr… mrr…", note: "Yavaş (22 Hz), kısık mırlama, uzun nefes döngüsü.", when: "Uyurken (çok sessiz)." },
    // Meraklı
    Sound { id: "merakli_mrr", mood: Mood::Curious, name: "Mrr-i?", note: "Kısa koyu tril + sonu 3 yarım ton kalkan kısa gerçek 'mi'.", when: "Yeni bir şey görünce, müzik başlayınca." },
    Sound { id: "merakli_cik", mood: Mood::Curious, name: "Mik-mik", note: "Gerçek 'mi'nin (#1895) iki çok kısa (0,1 sn) kesiti, cıvıltı gibi.", when: "Fare imleci yaklaşınca." },
    Sound { id: "sasirmis_mi", mood: Mood::Curious, name: "Mi?!", note: "Gerçek kısa 'mi', ani başlangıç, sonu 3 yarım ton yukarı. 0,2 sn.", when: "Oyun algılanınca, ani olaylar." },
    // Oyuncu
    Sound { id: "oyun_takirdama", mood: Mood::Playful, name: "Ek-ek-ek-ek", note: "Takırdama: gerçek 'mi'nin 9 çok kısa (45 ms) kesiti, saniyede ≈11, diş tıkırtısıyla.", when: "Lazeri izlerken (av heyecanı)." },
    Sound { id: "oyun_mrrp3", mood: Mood::Playful, name: "Mrrp-mrrp-mrrp", note: "Üç kısa tril + 'mi', her biri öncekinden 2 yarım ton tiz.", when: "Zoomies başlarken." },
    Sound { id: "oyun_mya", mood: Mood::Playful, name: "MYA!", note: "En çok benzeyen bulduğun ses, gerçek 'mi' (#1895) ile yeniden: kısa, parlak, kemerli.", when: "Lazeri yakalayınca, yere inince." },
];

pub fn find(id: &str) -> Option<&'static Sound> {
    SOUNDS.iter().find(|s| s.id == id)
}

// ---------------------------------------------------------------- building blocks

struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 23) as f32 - 1.0
    }
    fn unit(&mut self) -> f32 {
        self.next() * 0.5 + 0.5
    }
}

/// Topology-preserving state-variable filter (stable up to Nyquist).
#[derive(Default)]
struct Svf {
    ic1: f32,
    ic2: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    k: f32,
}
impl Svf {
    fn new(fc: f32, q: f32) -> Svf {
        let mut f = Svf::default();
        f.set(fc, q);
        f
    }
    fn set(&mut self, fc: f32, q: f32) {
        let g = (PI * fc.clamp(20.0, SRF * 0.45) / SRF).tan();
        self.k = 1.0 / q;
        self.a1 = 1.0 / (1.0 + g * (g + self.k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
    }
    /// (low, band normalized to unity peak, high)
    fn run(&mut self, v0: f32) -> (f32, f32, f32) {
        let v3 = v0 - self.ic2;
        let v1 = self.a1 * self.ic1 + self.a2 * v3;
        let v2 = self.ic2 + self.a2 * self.ic1 + self.a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        (v2, self.k * v1, v0 - self.k * v1 - v2)
    }
}

/// Piecewise-linear curve over u ∈ [0,1].
fn curve(p: &[(f32, f32)], u: f32) -> f32 {
    if u <= p[0].0 {
        return p[0].1;
    }
    for w in p.windows(2) {
        if u <= w[1].0 {
            let k = (u - w[0].0) / (w[1].0 - w[0].0).max(1e-6);
            return w[0].1 + (w[1].1 - w[0].1) * k;
        }
    }
    p[p.len() - 1].1
}

fn grow(o: &mut Vec<f32>, n: usize) {
    if o.len() < n {
        o.resize(n, 0.0);
    }
}

fn db(x: f32) -> f32 {
    (10f32).powf(x / 20.0)
}

fn smooth01(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// A measured call (see `voice/tpl.rs`).
pub(crate) struct Tpl {
    dur: f32,
    f0: &'static [i16],
    db: &'static [i8],
    ap: &'static [f32],
    cent: &'static [i16],
    h: &'static [[i8; 12]],
}

struct Frame {
    f0: f32,
    db: f32,
    ap: f32,
    cent: f32,
    h: [f32; 12],
}

impl Tpl {
    /// Frame at template position u ∈ [0,1], linearly interpolated.
    fn at(&self, u: f32) -> Frame {
        let n = self.f0.len();
        let p = (u * n as f32 - 0.5).clamp(0.0, (n - 1) as f32);
        let (i, w) = (p as usize, p.fract());
        let j = (i + 1).min(n - 1);
        let l = |a: f32, b: f32| a + (b - a) * w;
        let mut h = [0f32; 12];
        for (k, v) in h.iter_mut().enumerate() {
            *v = l(self.h[i][k] as f32, self.h[j][k] as f32);
        }
        Frame {
            f0: l(self.f0[i] as f32, self.f0[j] as f32),
            db: l(self.db[i] as f32, self.db[j] as f32),
            ap: l(self.ap[i], self.ap[j]),
            cent: l(self.cent[i] as f32, self.cent[j] as f32),
            h,
        }
    }
}

/// How to play a template back.
#[derive(Clone, Copy)]
struct Sing {
    tpl: &'static Tpl,
    /// Slice of the template to use.
    u0: f32,
    u1: f32,
    /// Output length in s (0 = the slice's natural length).
    dur: f32,
    /// Pitch scale.
    mul: f32,
    /// Extra pitch in semitones over the output (u, st).
    bend: &'static [(f32, f32)],
    /// dB per harmonic step (+ brighter, − darker).
    bright: f32,
    /// Extra roughness 0..1 (jitter, shimmer, period doubling, noise).
    rough: f32,
    /// Extra breath noise 0..1.
    breath: f32,
    gain: f32,
}

const SING: Sing = Sing { tpl: &T_MEOW_A, u0: 0.0, u1: 1.0, dur: 0.0, mul: 1.0, bend: &[(0.0, 0.0)], bright: 0.0, rough: 0.0, breath: 0.0, gain: 1.0 };

fn sing(o: &mut Vec<f32>, at: f32, s: &Sing, pitch: f32, r: &mut Rng) {
    let dur = if s.dur > 0.0 { s.dur } else { s.tpl.dur * (s.u1 - s.u0) };
    let n = (dur * SRF) as usize;
    let start = (at * SRF) as usize;
    grow(o, start + n + 1);
    let fade = (0.012 * SRF) as usize;
    let mut tgt = [0f32; 12];
    let mut amps = [0f32; 12];
    let mut nh = 12;
    let (mut lvl, mut wn) = (0.0f32, 0.0f32);
    let mut f_target = 0.0f32;
    let mut ph = 0.0f32;
    let mut per_j = 1.0f32;
    let mut per_a = 1.0f32;
    let mut odd = false;
    let mut drift = 0.0f32;
    let mut nz = Svf::new(1000.0, 0.7);
    let mut nlp = Svf::new(3000.0, 0.7);
    let mut f_s = 0.0f32;
    let mut lvl_s = 0.0f32;
    for i in 0..n {
        let u = i as f32 / n as f32;
        if i % 32 == 0 {
            let fr = s.tpl.at(s.u0 + (s.u1 - s.u0) * u);
            f_target = fr.f0 * s.mul * pitch * (2f32).powf(curve(s.bend, u) / 12.0);
            lvl = db(fr.db);
            wn = smooth01((fr.ap - 0.12) / 0.45);
            nz.set(fr.cent.clamp(250.0, 4500.0), 0.7);
            nlp.set((fr.cent * 2.5).clamp(800.0, 7000.0), 0.7);
            nh = 0;
            let mut sum = 0.0;
            tgt = [0.0; 12];
            for k in 0..12 {
                if f_target * (k + 1) as f32 > SRF * 0.45 {
                    break;
                }
                tgt[k] = db(fr.h[k] + s.bright * k as f32);
                sum += tgt[k] * tgt[k];
                nh = k + 1;
            }
            let norm = 1.0 / (sum * 0.5).sqrt().max(1e-6);
            for a in tgt.iter_mut().take(nh) {
                *a *= norm;
            }
            if i == 0 {
                f_s = f_target;
                lvl_s = lvl;
                amps = tgt;
            }
        }
        f_s += (f_target - f_s) * 0.004;
        lvl_s += (lvl - lvl_s) * 0.01;
        let rough = (wn * 0.8 + s.rough).min(1.0);
        drift = drift * 0.999 + r.next() * 0.00025;
        let f = f_s * (1.0 + drift) * per_j;
        ph += f / SRF;
        if ph >= 1.0 {
            ph -= 1.0;
            per_j = 1.0 + r.next() * (0.004 + 0.07 * rough);
            per_a = 1.0 + r.next() * 0.45 * rough;
            odd = !odd;
        }
        let mut v = 0.0;
        for k in 0..nh {
            amps[k] += (tgt[k] - amps[k]) * 0.006;
            v += amps[k] * (TAU * (k + 1) as f32 * ph).sin();
        }
        v *= per_a * if odd { 1.0 - 0.5 * s.rough } else { 1.0 };
        let noise = nlp.run(nz.run(r.next()).1).0 * 4.0;
        let nmix = (wn * 0.7 + s.breath).min(1.0);
        let e = (i.min(n - 1 - i) as f32 / fade as f32).min(1.0);
        o[start + i] += lvl_s * s.gain * e * (v * 0.5 * (1.0 - 0.6 * nmix) + noise * 0.5 * nmix);
    }
}

/// A measured source-filter template (see `voice/src_tpl.rs`): 20th-order LPC reflection
/// coefficients every 441 samples (20 ms at 22050 Hz, pre-emphasis 0.9), the excitation pulses
/// found in the LPC residual (`dt` = samples since the previous pulse, `amp` = signed ×100 of
/// the reference level) and the residual noise per frame (×100).
pub(crate) struct Src {
    len: usize,
    k: &'static [[i16; 20]],
    nz: &'static [u8],
    dt: &'static [u16],
    amp: &'static [i16],
    /// Residual colour: 129-tap linear-phase FIR (centre 64) ×32767 of its maximum.
    col: [i16; 129],
}

const SRC_HOP: f32 = 441.0;

/// How to play a source-filter template.
#[derive(Clone, Copy)]
struct Play {
    src: &'static Src,
    u0: f32,
    u1: f32,
    /// Output length in s (0 = natural).
    dur: f32,
    /// Pulse-rate multiplier (pitch / purr speed), independent of `dur`.
    rate: f32,
    pulses: f32,
    noise: f32,
    gain: f32,
}

const PLAY: Play = Play { src: &S_PURR_A, u0: 0.0, u1: 1.0, dur: 0.0, rate: 1.0, pulses: 1.0, noise: 1.0, gain: 1.0 };

fn play(o: &mut Vec<f32>, at: f32, p: &Play, pitch: f32, r: &mut Rng) {
    let s = p.src;
    let a = (p.u0 * s.len as f32) as usize;
    let b = ((p.u1 * s.len as f32) as usize).min(s.len);
    let slice = (b - a) as f32;
    let dur = if p.dur > 0.0 { p.dur } else { slice / SRF };
    let n = (dur * SRF) as usize;
    let start = (at * SRF) as usize;
    grow(o, start + n + 1);
    // pulse times (template samples from the slice start) and amplitudes
    let mut times = Vec::new();
    let mut t = 0usize;
    for (i, d) in s.dt.iter().enumerate() {
        t += *d as usize;
        if t >= a && t < b {
            times.push((t - a, s.amp[i] as f32 / 100.0));
        }
    }
    let kn = s.col.iter().map(|v| (*v as f32).powi(2)).sum::<f32>().sqrt().max(1.0);
    let col: Vec<f32> = s.col.iter().map(|v| *v as f32 / kn).collect();
    let frame_speed = slice / n as f32;
    let ev_speed = p.rate * pitch;
    // pass 1: white excitation (pulses + noise), then the measured residual colour
    let mut e = vec![0f32; n + 140];
    let mut ev_clock = 0.0f32;
    let mut ev_i = 0usize;
    let mut frames: Vec<[f32; 20]> = Vec::with_capacity(n / 32 + 1);
    let mut nzl = 0.0f32;
    for i in 0..n {
        if i % 32 == 0 {
            let tf = (a as f32 + i as f32 * frame_speed) / SRC_HOP - 0.5;
            let fi = tf.clamp(0.0, (s.k.len() - 1) as f32);
            let (f0, fw) = (fi as usize, fi.fract());
            let f1 = (f0 + 1).min(s.k.len() - 1);
            let mut kk = [0f32; 20];
            for j in 0..20 {
                kk[j] = (s.k[f0][j] as f32 * (1.0 - fw) + s.k[f1][j] as f32 * fw) / 32767.0 * 0.995;
            }
            frames.push(kk);
            nzl = (s.nz[f0] as f32 * (1.0 - fw) + s.nz[f1] as f32 * fw) / 100.0;
        }
        e[i] += r.next() * 1.732 * nzl * p.noise;
        ev_clock += ev_speed;
        while !times.is_empty() && ev_clock >= times[ev_i].0 as f32 {
            e[i] += times[ev_i].1 * p.pulses;
            ev_i += 1;
            if ev_i >= times.len() {
                ev_i = 0;
                ev_clock = (ev_clock - slice).max(0.0);
                break;
            }
        }
    }
    // pass 2: all-pole lattice, f_{m-1} = f_m - k_m b_{m-1}[n-1]; b_m[n] = b_{m-1}[n-1] + k_m f_{m-1}
    let mut ex = vec![0f32; n];
    for (i, v) in ex.iter_mut().enumerate() {
        let mut acc = 0.0;
        for (j, h) in col.iter().enumerate() {
            if i + 64 >= j {
                acc += h * e[i + 64 - j];
            }
        }
        *v = acc;
    }
    let mut bst = [0f32; 21];
    let mut de = 0.0f32;
    let fade = (0.01 * SRF) as usize;
    for i in 0..n {
        let kk = &frames[i / 32];
        let mut f = ex[i];
        for m in (1..=20).rev() {
            f -= kk[m - 1] * bst[m - 1];
            bst[m] = bst[m - 1] + kk[m - 1] * f;
        }
        bst[0] = f;
        de = f + 0.9 * de;
        let ef = (i.min(n - 1 - i) as f32 / fade as f32).min(1.0);
        o[start + i] += de * ef * p.gain * 0.05;
    }
}

/// Closed-mouth trill ("mrrr"): dark voice (H1 strongest) pulsed at `rate` Hz.
#[allow(clippy::too_many_arguments)]
fn trill(o: &mut Vec<f32>, r: &mut Rng, at: f32, dur: f32, f_a: f32, f_b: f32, rate: f32, gain: f32) {
    let n = (dur * SRF) as usize;
    let start = (at * SRF) as usize;
    grow(o, start + n + 1);
    const H: [f32; 6] = [1.0, 0.45, 0.22, 0.08, 0.035, 0.015];
    let mut ph = 0.0f32;
    let mut tp = r.unit();
    let mut nz = Svf::new(500.0, 0.8);
    for i in 0..n {
        let u = i as f32 / n as f32;
        let f = (f_a + (f_b - f_a) * u) * (1.0 + 0.006 * r.next());
        ph = (ph + f / SRF).fract();
        tp = (tp + rate * (1.0 + 0.05 * r.next()) / SRF).fract();
        let mut v = 0.0;
        for (k, a) in H.iter().enumerate() {
            v += a * (TAU * (k + 1) as f32 * ph).sin();
        }
        let am = 0.45 + 0.55 * (0.5 + 0.5 * (TAU * tp).sin()).powf(1.5);
        let env = smooth01(u / 0.15) * smooth01((1.0 - u) / 0.2);
        let nn = nz.run(r.next()).1;
        o[start + i] += gain * env * am * (v * 0.6 + nn * 0.25);
    }
}

/// Purr: `rate` Hz pulses (measured 25 Hz), breath cycle `cycle` s (measured ~1.45 s),
/// exhale louder than inhale, short dips at the switch; energy mostly 100–400 Hz.
/// `cry` > 0 mixes in a soft ≈380 Hz cry during exhale (solicitation purr).
#[allow(clippy::too_many_arguments)]
fn purr(o: &mut Vec<f32>, r: &mut Rng, at: f32, dur: f32, rate: f32, cycle: f32, cry: f32, pitch: f32) {
    let n = (dur * SRF) as usize;
    let start = (at * SRF) as usize;
    grow(o, start + n + 1);
    let (mut b1, mut b2, mut b3, mut b4) = (Svf::new(240.0, 1.1), Svf::new(130.0, 1.3), Svf::new(1150.0, 1.4), Svf::new(3000.0, 0.7));
    let mut lp = Svf::new(700.0, 0.6);
    let mut next = 0.0f32;
    let mut last = -1.0f32;
    let mut pa = 1.0f32;
    let mut cph = 0.0f32;
    let ph0 = 0.1;
    const SPLIT: f32 = 0.55;
    for i in 0..n {
        let t = i as f32 / SRF;
        let x = (t / cycle + ph0).fract();
        let exh = x < SPLIT;
        let shape = if exh { (PI * x / SPLIT).sin() } else { (PI * (x - SPLIT) / (1.0 - SPLIT)).sin() * 0.7 };
        let d_sw = (x.min(1.0 - x).min((x - SPLIT).abs())) * cycle;
        let dip = 1.0 - 0.65 * (-(d_sw / 0.05) * (d_sw / 0.05)).exp();
        let env = (0.35 + 0.65 * shape.max(0.0).sqrt()) * dip;
        let rt = if exh { rate } else { rate * 0.92 };
        let mut imp = 0.0;
        if t >= next {
            last = t;
            pa = 0.7 + 0.6 * r.unit();
            next = t + (1.0 + 0.05 * r.next()) / rt;
            imp = pa;
        }
        let dk = (-(t - last) / 0.009).exp();
        let e = imp * 2.0 + r.next() * dk * pa;
        let low = b1.run(e).1 + b2.run(e).1 * 0.8;
        let mid = b3.run(e).1 * 0.07;
        let air = b4.run(r.next()).1 * dk * 0.012;
        let mut v = lp.run(low).0 + mid + air;
        if cry > 0.0 && exh {
            cph = (cph + 380.0 * pitch * (1.0 + 0.02 * (TAU * 2.5 * t).sin()) / SRF).fract();
            let p = TAU * cph;
            let tone = p.sin() + 0.4 * (2.0 * p).sin() + 0.12 * (3.0 * p).sin();
            v += cry * shape.max(0.0) * tone * (0.6 + 0.4 * dk) * 0.12;
        }
        let fade = (t / 0.08).min((dur - t) / 0.15).clamp(0.0, 1.0);
        o[start + i] += v * env * fade;
    }
}

/// Hiss shaped after the measured snarl spectrum: flat-ish to 1.5 kHz, a dip at 2–4 kHz,
/// a second hump at 4–8 kHz. Fast attack, decaying, slight turbulence.
fn hiss(o: &mut Vec<f32>, r: &mut Rng, at: f32, dur: f32, level: f32) {
    let n = (dur * SRF) as usize;
    let start = (at * SRF) as usize;
    grow(o, start + n + 1);
    let (mut a, mut b, mut c, mut d) = (Svf::new(480.0, 0.6), Svf::new(220.0, 0.8), Svf::new(5800.0, 1.8), Svf::new(1100.0, 1.2));
    let mut lo = Svf::new(1500.0, 0.6);
    let mut turb = 0.0f32;
    for i in 0..n {
        let u = i as f32 / n as f32;
        let x = r.next();
        turb = turb * 0.997 + r.next() * 0.01;
        let body = lo.run(a.run(x).1 + b.run(x).1 * 0.5 + d.run(x).1 * 0.45).0;
        let s = body + c.run(x).1 * 0.4;
        let env = smooth01(u / 0.03) * (1.0 - 0.45 * u) * smooth01((1.0 - u) / 0.15);
        o[start + i] += s * env * level * (1.0 + turb * 5.0);
    }
}

/// Breath through the mouth: noise band-passed at `fc`, shaped by `env`.
fn breath(o: &mut Vec<f32>, r: &mut Rng, at: f32, dur: f32, env: &[(f32, f32)], fc: f32, level: f32) {
    let n = (dur * SRF) as usize;
    let start = (at * SRF) as usize;
    grow(o, start + n + 1);
    let (mut b1, mut b2) = (Svf::new(fc, 0.9), Svf::new(fc * 2.2, 1.2));
    let mut lp = Svf::new(fc * 2.5, 0.6);
    for i in 0..n {
        let u = i as f32 / n as f32;
        let x = r.next();
        o[start + i] += lp.run(b1.run(x).1 * 0.7 + b2.run(x).1 * 0.3).0 * curve(env, u) * level;
    }
}

fn click(o: &mut Vec<f32>, r: &mut Rng, at: f32, level: f32) {
    let n = (0.006 * SRF) as usize;
    let start = (at * SRF) as usize;
    grow(o, start + n + 1);
    let mut b = Svf::new(2500.0, 1.0);
    for i in 0..n {
        o[start + i] += b.run(r.next()).1 * (-(i as f32) / (0.0015 * SRF)).exp() * level;
    }
}

fn pop(o: &mut Vec<f32>, at: f32, f: f32, dur: f32, level: f32) {
    let n = (dur * SRF) as usize;
    let start = (at * SRF) as usize;
    grow(o, start + n + 1);
    for i in 0..n {
        let t = i as f32 / SRF;
        o[start + i] += (TAU * f * t).sin() * (-t / (dur * 0.3)).exp() * level;
    }
}

// ---------------------------------------------------------------- recipes

/// Renders a sound from `SOUNDS` as mono samples in -1..1 at `SR`.
pub fn render(id: &str, seed: u32) -> Option<Vec<f32>> {
    let mut r = Rng(seed.wrapping_mul(2_654_435_761).wrapping_add(0x9E37_79B9) | 1);
    for _ in 0..4 {
        r.next();
    }
    let p = if seed == 0 { 1.0 } else { 1.0 + r.next() * 0.04 };
    let mut o: Vec<f32> = Vec::new();
    let v = |o: &mut Vec<f32>, r: &mut Rng, at: f32, s: Sing| sing(o, at, &s, p, r);
    // the real short "mi" (#1895, ≈700–740 Hz, 0.18 s)
    let mi = Sing { tpl: &T_MI, ..SING };
    let level = match id {
        // ---- Mutlu
        "mutlu_tril" => {
            trill(&mut o, &mut r, 0.0, 0.24, 300.0 * p, 380.0 * p, 26.0, 0.9);
            v(&mut o, &mut r, 0.2, Sing { mul: 0.8, dur: 0.17, bend: &[(0.0, -1.0), (1.0, 1.5)], gain: 0.8, ..mi });
            0.8
        }
        "mutlu_miyav" => {
            v(&mut o, &mut r, 0.0, Sing { tpl: &T_MEW_A, mul: 1.25, dur: 0.5, bend: &[(0.0, 0.0), (0.6, 0.5), (1.0, 2.0)], ..SING });
            0.85
        }
        "mutlu_tril_miyav" => {
            trill(&mut o, &mut r, 0.0, 0.22, 320.0 * p, 420.0 * p, 27.0, 0.85);
            v(&mut o, &mut r, 0.18, Sing { u0: 0.15, dur: 0.6, bend: &[(0.0, 0.0), (1.0, 1.0)], ..SING });
            0.85
        }
        "mutlu_mirlama" => {
            purr(&mut o, &mut r, 0.0, 2.9, 25.0 * p, 1.45, 0.0, p);
            0.8
        }
        // ---- İstek
        "istek_soru" => {
            v(&mut o, &mut r, 0.0, Sing { tpl: &T_MEOW_B, dur: 0.85, bend: &[(0.0, 0.0), (0.55, 0.0), (1.0, 3.0)], ..SING });
            0.85
        }
        "istek_israr" => {
            v(&mut o, &mut r, 0.0, Sing { dur: 0.16, ..mi });
            v(&mut o, &mut r, 0.24, Sing { dur: 0.16, mul: 1.03, ..mi });
            v(&mut o, &mut r, 0.5, Sing { u0: 0.1, dur: 0.85, bend: &[(0.0, 0.0), (0.6, 0.0), (1.0, 2.0)], ..SING });
            0.9
        }
        "istek_uzun" => {
            v(&mut o, &mut r, 0.0, Sing { tpl: &T_MEOW_C, u0: 0.3, dur: 1.4, ..SING });
            0.85
        }
        "istek_mirlama" => {
            purr(&mut o, &mut r, 0.0, 2.9, 25.0 * p, 1.45, 1.0, p);
            0.8
        }
        // ---- Kızgın
        "kizgin_hirlama" => {
            v(&mut o, &mut r, 0.0, Sing { tpl: &T_GROWL, u0: 0.38, u1: 0.62, dur: 1.8, rough: 0.35, ..SING });
            0.85
        }
        "kizgin_tislama" => {
            hiss(&mut o, &mut r, 0.0, 0.5, 1.0);
            v(&mut o, &mut r, 0.0, Sing { tpl: &T_SNARL, u0: 0.1, u1: 0.6, dur: 0.48, gain: 0.08, ..SING });
            0.7
        }
        "kizgin_yowl" => {
            v(&mut o, &mut r, 0.0, Sing { tpl: &T_GROWL, u0: 0.4, u1: 0.5, dur: 0.55, rough: 0.35, ..SING });
            v(&mut o, &mut r, 0.45, Sing { tpl: &T_MOAN, mul: 0.85, dur: 1.3, rough: 0.25, bright: 1.0, ..SING });
            0.9
        }
        "kizgin_tukurme" => {
            v(&mut o, &mut r, 0.0, Sing { tpl: &T_SNARL, dur: 0.6, ..SING });
            hiss(&mut o, &mut r, 0.58, 0.09, 2.2);
            pop(&mut o, 0.58, 140.0, 0.05, 0.35);
            0.9
        }
        // ---- Üzgün
        "uzgun_miyav" => {
            v(&mut o, &mut r, 0.0, Sing { tpl: &T_MEW_B, mul: 0.85, dur: 0.95, bend: &[(0.0, 0.0), (0.5, 0.0), (1.0, -2.0)], breath: 0.08, ..SING });
            0.65
        }
        "uzgun_inleme" => {
            v(&mut o, &mut r, 0.0, Sing { tpl: &T_MEW_B, mul: 0.8, dur: 0.42, bend: &[(0.0, 0.0), (1.0, -1.5)], breath: 0.12, ..SING });
            v(&mut o, &mut r, 0.7, Sing { tpl: &T_MEW_B, mul: 0.72, dur: 0.48, bend: &[(0.0, 0.0), (1.0, -2.0)], breath: 0.15, gain: 0.8, ..SING });
            0.55
        }
        "uzgun_aglama" => {
            v(&mut o, &mut r, 0.0, Sing { tpl: &T_MOAN, mul: 0.75, dur: 1.6, bend: &[(0.0, 0.0), (0.6, 0.0), (1.0, -1.5)], breath: 0.08, ..SING });
            0.7
        }
        // ---- Yorgun
        "yorgun_esneme" => {
            breath(&mut o, &mut r, 0.0, 0.75, &[(0.0, 0.0), (0.3, 0.6), (0.8, 1.0), (1.0, 0.2)], 900.0, 0.45);
            v(&mut o, &mut r, 0.62, Sing { mul: 1.15, dur: 0.3, bend: &[(0.0, 0.0), (1.0, -6.0)], gain: 0.9, breath: 0.1, ..mi });
            0.5
        }
        "yorgun_mirildanma" => {
            trill(&mut o, &mut r, 0.0, 0.5, 260.0 * p, 210.0 * p, 22.0, 1.0);
            0.5
        }
        "yorgun_iccekme" => {
            breath(&mut o, &mut r, 0.0, 1.1, &[(0.0, 0.0), (0.12, 1.0), (0.5, 0.55), (1.0, 0.0)], 650.0, 0.6);
            v(&mut o, &mut r, 0.08, Sing { tpl: &T_MOAN, u0: 0.4, mul: 0.45, dur: 0.75, bright: -4.0, gain: 0.5, ..SING });
            0.5
        }
        "yorgun_uykulu_mir" => {
            purr(&mut o, &mut r, 0.0, 3.2, 22.0 * p, 1.9, 0.0, p);
            0.55
        }
        // ---- Meraklı
        "merakli_mrr" => {
            trill(&mut o, &mut r, 0.0, 0.16, 330.0 * p, 400.0 * p, 28.0, 0.8);
            v(&mut o, &mut r, 0.13, Sing { mul: 0.85, dur: 0.15, bend: &[(0.0, 0.0), (1.0, 3.0)], ..mi });
            0.8
        }
        "merakli_cik" => {
            v(&mut o, &mut r, 0.0, Sing { u0: 0.15, u1: 0.75, dur: 0.1, mul: 1.05, bend: &[(0.0, -2.0), (0.5, 1.0), (1.0, 0.0)], ..mi });
            v(&mut o, &mut r, 0.17, Sing { u0: 0.15, u1: 0.75, dur: 0.11, mul: 1.1, bend: &[(0.0, -2.0), (0.5, 1.0), (1.0, 0.0)], ..mi });
            0.8
        }
        "sasirmis_mi" => {
            v(&mut o, &mut r, 0.0, Sing { dur: 0.2, mul: 1.0, bend: &[(0.0, 0.0), (0.4, 0.0), (1.0, 3.0)], ..mi });
            0.85
        }
        // ---- Oyuncu
        "oyun_takirdama" => {
            let mut at = 0.0;
            for i in 0..9 {
                let g = 0.6 + 0.4 * r.unit();
                v(&mut o, &mut r, at, Sing { u0: 0.2, u1: 0.6, dur: 0.045, mul: 1.0 + i as f32 * 0.012, gain: g, ..mi });
                click(&mut o, &mut r, at, 0.25 * g);
                at += 0.09 + 0.012 * r.next();
            }
            0.75
        }
        "oyun_mrrp3" => {
            for i in 0..3 {
                let k = (2f32).powf(i as f32 * 2.0 / 12.0);
                let at = i as f32 * 0.26;
                trill(&mut o, &mut r, at, 0.13, 320.0 * k * p, 380.0 * k * p, 28.0, 0.8);
                v(&mut o, &mut r, at + 0.1, Sing { dur: 0.12, mul: 0.8 * k, bend: &[(0.0, 0.0), (1.0, 1.0)], gain: 0.8, ..mi });
            }
            0.8
        }
        "oyun_mya" => {
            v(&mut o, &mut r, 0.0, Sing { dur: 0.24, mul: 1.1, bright: 1.0, bend: &[(0.0, -2.0), (0.35, 1.0), (1.0, 0.0)], ..mi });
            0.9
        }
        _ => return None,
    };
    finish(&mut o, level);
    Some(o)
}

fn finish(o: &mut Vec<f32>, level: f32) {
    let tail = (0.03 * SRF) as usize;
    o.resize(o.len() + tail, 0.0);
    let peak = o.iter().fold(0.0f32, |m, x| m.max(x.abs())).max(1e-6);
    let rms = (o.iter().map(|x| x * x).sum::<f32>() / o.len().max(1) as f32).sqrt().max(1e-9);
    // peaky sounds (purr pulses) would end up too quiet: allow up to +12 dB towards a target
    // RMS and let tanh round off the peaks
    let gp = level * 0.9 / peak;
    let g = gp.max((0.11 * level / rms).min(gp * 4.0));
    let n = o.len();
    let edge = (0.003 * SRF) as usize;
    for (i, x) in o.iter_mut().enumerate() {
        let e = (i.min(n - 1 - i) as f32 / edge as f32).min(1.0);
        *x = (*x * g).tanh() * e;
    }
}

/// 16-bit mono PCM WAV file bytes (for `PlaySound(SND_MEMORY)` or saving).
pub fn wav(s: &[f32]) -> Vec<u8> {
    let data = s.len() as u32 * 2;
    let mut b = Vec::with_capacity(44 + data as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&SR.to_le_bytes());
    b.extend_from_slice(&(SR * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data.to_le_bytes());
    for x in s {
        b.extend_from_slice(&((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    b
}

/// Plain resynthesis of each source-filter template (preview only).
pub fn resynth_src_all() -> Vec<(&'static str, Vec<f32>)> {
    let list: [(&'static str, &'static Src); 16] = [
        ("S_PURR_A", &S_PURR_A), ("S_PURR_B", &S_PURR_B), ("S_PURR_C", &S_PURR_C), ("S_PURR_D", &S_PURR_D),
        ("S_GROWL_A", &S_GROWL_A), ("S_GROWL_B", &S_GROWL_B), ("S_GROWL_C", &S_GROWL_C), ("S_GROWL_D", &S_GROWL_D),
        ("S_HISS_A", &S_HISS_A), ("S_HISS_B", &S_HISS_B), ("S_HISS_C", &S_HISS_C), ("S_HISS_D", &S_HISS_D),
        ("S_TRILL_A", &S_TRILL_A), ("S_TRILL_B", &S_TRILL_B), ("S_TRILL_C", &S_TRILL_C), ("S_TRILL_D", &S_TRILL_D),
    ];
    list.iter()
        .map(|(n, t)| {
            let mut r = Rng(777);
            let mut o = Vec::new();
            play(&mut o, 0.0, &Play { src: t, ..PLAY }, 1.0, &mut r);
            finish(&mut o, 0.85);
            (*n, o)
        })
        .collect()
}

/// Plain resynthesis of each template (preview only: compare against the original recordings).
pub fn resynth_all() -> Vec<(&'static str, Vec<f32>)> {
    let list: [(&'static str, &'static Tpl); 10] = [("T_MEOW_A", &T_MEOW_A), ("T_MEOW_B", &T_MEOW_B), ("T_MEOW_C", &T_MEOW_C), ("T_MEW_A", &T_MEW_A), ("T_MEW_B", &T_MEW_B), ("T_MI", &T_MI), ("T_MOAN", &T_MOAN), ("T_ROUGH", &T_ROUGH), ("T_GROWL", &T_GROWL), ("T_SNARL", &T_SNARL)];
    list.iter()
        .map(|(n, t)| {
            let mut r = Rng(12345);
            let mut o = Vec::new();
            sing(&mut o, 0.0, &Sing { tpl: t, ..SING }, 1.0, &mut r);
            finish(&mut o, 0.85);
            (*n, o)
        })
        .collect()
}

// ---------------------------------------------------------------- listening rounds (preview)

/// One candidate in a listening round: the user picks the best per group on the choice page.
pub struct Variant {
    pub group: &'static str,
    pub id: &'static str,
    pub note: &'static str,
}

/// (group key, Turkish name, what it is for)
pub const ROUND1_GROUPS: &[(&str, &str, &str)] = &[
    ("hirlama", "Hırlama", "Kızgınken, uzun tutulunca. Yeni yöntem: gerçek kaydın darbe ritmi + ses yolu filtresi."),
    ("mirlama", "Mırlama", "Okşanırken, yatakta. Yeni yöntem, dört farklı kediden."),
    ("tislama", "Tıslama", "Fırlatılınca, korkunca. Yeni yöntem, dört farklı tıslama."),
    ("tril", "Tril (mrrrp)", "Selam, merak. Openverse'ten gerçek tril kayıtları, yeni yöntem."),
    ("m_mutlu", "Mutlu miyav", "Kısa, biraz tiz, sonu hafif yukarı."),
    ("m_istek", "Bir şey isteyen miyav", "Mama/dikkat: sonu soru gibi kalkan."),
    ("m_kizgin", "Kızgın miyav", "Pürüzlü, alçak, yakınan."),
    ("m_uzgun", "Üzgün miyav", "Pes, uzun, sonu aşağı."),
    ("m_yorgun", "Yorgun / uykulu", "Kısık, kısa, yavaş."),
    ("m_merakli", "Meraklı", "Çok kısa, soru gibi."),
    ("m_oyuncu", "Oyuncu", "Hızlı, kesik, yavru kedi gibi."),
];

pub const ROUND1: &[Variant] = &[
    Variant { group: "hirlama", id: "h_a", note: "Kayıt #1887 (BigSoundBank): çok koyu, 90–170 Hz." },
    Variant { group: "hirlama", id: "h_b", note: "Kayıt #1886: biraz daha tiz (150–280 Hz)." },
    Variant { group: "hirlama", id: "h_c", note: "Kayıt #1888: ≈300 Hz, inler gibi." },
    Variant { group: "hirlama", id: "h_d", note: "Freesound 'catGrowls': kısa kesik hırıltılar." },
    Variant { group: "mirlama", id: "p_a", note: "Kayıt #436: 8 aylık erkek kedi, koyu ve yakından." },
    Variant { group: "mirlama", id: "p_b", note: "Freesound 'Cat Purr'." },
    Variant { group: "mirlama", id: "p_c", note: "Freesound 'Cat purr domestic happy glad'." },
    Variant { group: "mirlama", id: "p_d", note: "Freesound 'Buster cat purr'." },
    Variant { group: "tislama", id: "s_a", note: "Wikimedia 'Cat hissing': geniş, uzun soluk." },
    Variant { group: "tislama", id: "s_b", note: "Freesound 'hiss2': kısa, keskin (2–4 kHz)." },
    Variant { group: "tislama", id: "s_c", note: "Freesound 'hiss3': orta uzunlukta." },
    Variant { group: "tislama", id: "s_d", note: "Kayıt #1881: hırıltılı tıslama (snarl)." },
    Variant { group: "tril", id: "t_a", note: "'Cat trill 1': uzun, titreşimli 'brrrp'." },
    Variant { group: "tril", id: "t_b", note: "'Cat trill 4': tiz başlayıp inen." },
    Variant { group: "tril", id: "t_c", note: "'Cat trill 5': çok kısa, tiz." },
    Variant { group: "tril", id: "t_d", note: "'Cat trill 6': alçak, yumuşak." },
    Variant { group: "m_mutlu", id: "mm_a", note: "2. sürümde beğendiğin 'Miyav↗' (aynen)." },
    Variant { group: "m_mutlu", id: "mm_b", note: "Yeni gerçek miyav (Freesound 'Cat Meow2'), sonu biraz yukarı." },
    Variant { group: "m_mutlu", id: "mm_c", note: "Kısa tril + yeni gerçek miyav ('Cat Meow1'), beğendiğin 'Mrrr-miyav' gibi." },
    Variant { group: "m_istek", id: "mi_a", note: "2. sürümde beğendiğin 'Miyaav?' (aynen)." },
    Variant { group: "m_istek", id: "mi_b", note: "Yeni uzun gerçek miyav ('Cat Meowing'), olduğu gibi." },
    Variant { group: "m_istek", id: "mi_c", note: "Aynı miyav biraz kısaltılmış, sonu soru gibi kalkıyor." },
    Variant { group: "m_kizgin", id: "mk_a", note: "Emi'nin pürüzlü miyavı (#1472), olduğu gibi." },
    Variant { group: "m_kizgin", id: "mk_b", note: "Uzun yakınma (#1885), biraz pes ve pürüzlü." },
    Variant { group: "m_kizgin", id: "mk_c", note: "Kısa hırlama + yakınma (yeni yöntem + eski)." },
    Variant { group: "m_uzgun", id: "mu_a", note: "Düşen miyav (#98), biraz pes." },
    Variant { group: "m_uzgun", id: "mu_b", note: "Uzun yakınma (#1885), daha pes." },
    Variant { group: "m_uzgun", id: "mu_c", note: "Alçak tonlu miyav ('meow_sample'), yavaşlatılmış, sonu aşağı." },
    Variant { group: "m_yorgun", id: "my_a", note: "Alçak tonlu kısa miyav, kısık." },
    Variant { group: "m_yorgun", id: "my_b", note: "Yumuşak tril ('Cat trill 6') yavaşlatılmış: uykulu 'mrr'." },
    Variant { group: "m_yorgun", id: "my_c", note: "Kısa miyav (#98) pes ve nefesli, sonu aşağı." },
    Variant { group: "m_merakli", id: "mq_a", note: "Kısa gerçek miyav ('Cat Meow2'), sonu soru gibi." },
    Variant { group: "m_merakli", id: "mq_b", note: "Çok kısa tril ('Cat trill 5')." },
    Variant { group: "m_merakli", id: "mq_c", note: "Tiz başlayıp inen tril ('Cat trill 4')." },
    Variant { group: "m_oyuncu", id: "mo_a", note: "Yavru kedi miyavı ('Cute Kitten Meow'), olduğu gibi." },
    Variant { group: "m_oyuncu", id: "mo_b", note: "Tril + kısa miyav, art arda." },
    Variant { group: "m_oyuncu", id: "mo_c", note: "İki hızlı kısa miyav." },
];

/// Renders one round-1 variant.
pub fn render_variant(id: &str) -> Option<Vec<f32>> {
    let mut r = Rng(0x5EED_1234);
    let mut o: Vec<f32> = Vec::new();
    let v = |o: &mut Vec<f32>, r: &mut Rng, at: f32, s: Sing| sing(o, at, &s, 1.0, r);
    let pl = |o: &mut Vec<f32>, r: &mut Rng, at: f32, p: Play| play(o, at, &p, 1.0, r);
    let level = match id {
        "h_a" => { pl(&mut o, &mut r, 0.0, Play { src: &S_GROWL_A, ..PLAY }); 0.85 }
        "h_b" => { pl(&mut o, &mut r, 0.0, Play { src: &S_GROWL_B, ..PLAY }); 0.85 }
        "h_c" => { pl(&mut o, &mut r, 0.0, Play { src: &S_GROWL_C, ..PLAY }); 0.85 }
        "h_d" => { pl(&mut o, &mut r, 0.0, Play { src: &S_GROWL_D, ..PLAY }); 0.85 }
        "p_a" => { pl(&mut o, &mut r, 0.0, Play { src: &S_PURR_A, ..PLAY }); 0.8 }
        "p_b" => { pl(&mut o, &mut r, 0.0, Play { src: &S_PURR_B, ..PLAY }); 0.8 }
        "p_c" => { pl(&mut o, &mut r, 0.0, Play { src: &S_PURR_C, ..PLAY }); 0.8 }
        "p_d" => { pl(&mut o, &mut r, 0.0, Play { src: &S_PURR_D, ..PLAY }); 0.8 }
        "s_a" => { pl(&mut o, &mut r, 0.0, Play { src: &S_HISS_A, ..PLAY }); 0.75 }
        "s_b" => { pl(&mut o, &mut r, 0.0, Play { src: &S_HISS_B, ..PLAY }); 0.75 }
        "s_c" => { pl(&mut o, &mut r, 0.0, Play { src: &S_HISS_C, ..PLAY }); 0.75 }
        "s_d" => { pl(&mut o, &mut r, 0.0, Play { src: &S_HISS_D, ..PLAY }); 0.75 }
        "t_a" => { pl(&mut o, &mut r, 0.0, Play { src: &S_TRILL_A, ..PLAY }); 0.8 }
        "t_b" => { pl(&mut o, &mut r, 0.0, Play { src: &S_TRILL_B, ..PLAY }); 0.8 }
        "t_c" => { pl(&mut o, &mut r, 0.0, Play { src: &S_TRILL_C, ..PLAY }); 0.8 }
        "t_d" => { pl(&mut o, &mut r, 0.0, Play { src: &S_TRILL_D, ..PLAY }); 0.8 }
        "mm_a" => return render("mutlu_miyav", 0),
        "mm_b" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_OV_MEOW2, bend: &[(0.0, 0.0), (0.6, 0.0), (1.0, 1.5)], ..SING }); 0.85 }
        "mm_c" => {
            trill(&mut o, &mut r, 0.0, 0.2, 340.0, 440.0, 27.0, 0.85);
            v(&mut o, &mut r, 0.16, Sing { tpl: &T_OV_MEOW1, ..SING });
            0.85
        }
        "mi_a" => return render("istek_soru", 0),
        "mi_b" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_OV_CAT, ..SING }); 0.85 }
        "mi_c" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_OV_CAT, dur: 0.95, bend: &[(0.0, 0.0), (0.6, 0.0), (1.0, 2.5)], ..SING }); 0.85 }
        "mk_a" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_ROUGH, ..SING }); 0.85 }
        "mk_b" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_MOAN, mul: 0.9, dur: 1.2, rough: 0.3, ..SING }); 0.85 }
        "mk_c" => {
            pl(&mut o, &mut r, 0.0, Play { src: &S_GROWL_B, u1: 0.4, ..PLAY });
            v(&mut o, &mut r, 0.45, Sing { tpl: &T_MOAN, mul: 0.85, dur: 1.1, rough: 0.2, gain: 0.8, ..SING });
            0.85
        }
        "mu_a" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_MEW_B, mul: 0.9, ..SING }); 0.7 }
        "mu_b" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_MOAN, mul: 0.8, ..SING }); 0.7 }
        "mu_c" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_OV_LOW, dur: 0.6, bend: &[(0.0, 0.0), (0.5, 0.0), (1.0, -2.0)], breath: 0.05, ..SING }); 0.7 }
        "my_a" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_OV_LOW, mul: 0.9, dur: 0.45, ..SING }); 0.5 }
        "my_b" => { pl(&mut o, &mut r, 0.0, Play { src: &S_TRILL_D, rate: 0.85, dur: 0.8, ..PLAY }); 0.5 }
        "my_c" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_MEW_A, mul: 0.8, dur: 0.6, bend: &[(0.0, 0.0), (1.0, -2.0)], breath: 0.1, ..SING }); 0.5 }
        "mq_a" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_OV_MEOW2, u1: 0.6, dur: 0.3, bend: &[(0.0, 0.0), (0.5, 0.0), (1.0, 2.5)], ..SING }); 0.8 }
        "mq_b" => { pl(&mut o, &mut r, 0.0, Play { src: &S_TRILL_C, ..PLAY }); 0.8 }
        "mq_c" => { pl(&mut o, &mut r, 0.0, Play { src: &S_TRILL_B, ..PLAY }); 0.8 }
        "mo_a" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_OV_KITTEN, ..SING }); 0.85 }
        "mo_b" => {
            pl(&mut o, &mut r, 0.0, Play { src: &S_TRILL_A, u0: 0.3, ..PLAY });
            v(&mut o, &mut r, 0.68, Sing { tpl: &T_OV_MEOW2, dur: 0.35, mul: 1.05, ..SING });
            0.85
        }
        "mo_c" => {
            let s = Sing { tpl: &T_OV_MEOW1, u0: 0.1, u1: 0.7, dur: 0.25, mul: 1.05, ..SING };
            v(&mut o, &mut r, 0.0, s);
            v(&mut o, &mut r, 0.32, Sing { mul: 1.1, ..s });
            0.85
        }
        _ => return None,
    };
    finish(&mut o, level);
    Some(o)
}

/// Round 2: only the groups that failed or needed a tweak in round 1.
pub const ROUND2_GROUPS: &[(&str, &str, &str)] = &[
    ("hirlama", "Hırlama", "1. turda 'rüzgar gibi' dedin. Bu sefer daha perdeli hırlamalar ve daha az gürültü."),
    ("m_kizgin", "Kızgın miyav", "Yeni kaynak: gerçek kızgın miyavlar ('Cat Annoyed Meow / Wail') ve perdeli bir hırlama-miyav."),
    ("tislama", "Tıslama", "A baştaki boşluk kesilmiş haliyle, C olduğu gibi."),
    ("m_merakli", "Meraklı", "Seçtiğin A ve iki daha uzun hali."),
    ("m_oyuncu", "Oyuncu", "Seçtiğin C ve gerçek yavru kedi miyavları ('kittens meowing')."),
];

pub const ROUND2: &[Variant] = &[
    Variant { group: "hirlama", id: "h2_a", note: "Kayıt #1888, gürültü yarıya indirildi (inler gibi, ≈300 Hz)." },
    Variant { group: "hirlama", id: "h2_b", note: "Freesound 'Cat Growl into Hiss': perdeli hırlama, 270–380 Hz." },
    Variant { group: "hirlama", id: "h2_c", note: "Aynı hırlama, gürültü daha da az (daha 'sesli')." },
    Variant { group: "hirlama", id: "h2_d", note: "Freesound 'Cat Growl 2': kısa hırlama-miyav." },
    Variant { group: "hirlama", id: "h2_e", note: "'Cat Growl into Hiss', miyavları iyi yapan harmonik yöntemle." },
    Variant { group: "m_kizgin", id: "mk2_a", note: "Gerçek kızgın miyav (#3), olduğu gibi: 370→440→390 Hz." },
    Variant { group: "m_kizgin", id: "mk2_b", note: "Aynı miyav biraz pes, uzun ve pürüzlü." },
    Variant { group: "m_kizgin", id: "mk2_c", note: "Gerçek kızgın miyav (#1), yeni yöntemle." },
    Variant { group: "m_kizgin", id: "mk2_d", note: "Hırlayarak yükselen 'mrrraav' (perdeli hırlama, harmonik yöntem)." },
    Variant { group: "tislama", id: "ts_a", note: "1. turdaki A, baştaki boşluk kesilmiş." },
    Variant { group: "tislama", id: "ts_c", note: "1. turdaki C, aynen." },
    Variant { group: "m_merakli", id: "mq2_a", note: "1. turda seçtiğin A (0,3 sn)." },
    Variant { group: "m_merakli", id: "mq2_b", note: "Aynı miyav, 0,4 sn." },
    Variant { group: "m_merakli", id: "mq2_c", note: "Aynı miyav, 0,5 sn." },
    Variant { group: "m_oyuncu", id: "mo2_a", note: "1. turda seçtiğin C (iki hızlı kısa miyav)." },
    Variant { group: "m_oyuncu", id: "mo2_b", note: "Gerçek yavru kedi miyavı (1), olduğu gibi." },
    Variant { group: "m_oyuncu", id: "mo2_c", note: "Gerçek yavru kedi miyavı (4), biraz daha tiz." },
    Variant { group: "m_oyuncu", id: "mo2_d", note: "Yavru kedi miyavı (2), iki kez hızlıca." },
];

/// Renders one round-2 variant.
pub fn render_variant2(id: &str) -> Option<Vec<f32>> {
    let mut r = Rng(0x5EED_2222);
    let mut o: Vec<f32> = Vec::new();
    let v = |o: &mut Vec<f32>, r: &mut Rng, at: f32, s: Sing| sing(o, at, &s, 1.0, r);
    let pl = |o: &mut Vec<f32>, r: &mut Rng, at: f32, p: Play| play(o, at, &p, 1.0, r);
    let level = match id {
        "h2_a" => { pl(&mut o, &mut r, 0.0, Play { src: &S_GROWL_C2, noise: 0.5, ..PLAY }); 0.85 }
        "h2_b" => { pl(&mut o, &mut r, 0.0, Play { src: &S_GROWL_H, ..PLAY }); 0.85 }
        "h2_c" => { pl(&mut o, &mut r, 0.0, Play { src: &S_GROWL_H, noise: 0.3, ..PLAY }); 0.85 }
        "h2_d" => { pl(&mut o, &mut r, 0.0, Play { src: &S_GROWL_2, ..PLAY }); 0.85 }
        "h2_e" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_GROWL_H, rough: 0.35, ..SING }); 0.85 }
        "mk2_a" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_ANNOY3, ..SING }); 0.85 }
        "mk2_b" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_ANNOY3, mul: 0.9, dur: 0.95, rough: 0.2, ..SING }); 0.85 }
        "mk2_c" => { pl(&mut o, &mut r, 0.0, Play { src: &S_ANNOY1, ..PLAY }); 0.85 }
        "mk2_d" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_GROWL_H, u0: 0.1, dur: 1.2, rough: 0.25, ..SING }); 0.85 }
        "ts_a" => { pl(&mut o, &mut r, 0.0, Play { src: &S_HISS_A, u0: 0.37, ..PLAY }); 0.75 }
        "ts_c" => { pl(&mut o, &mut r, 0.0, Play { src: &S_HISS_C, ..PLAY }); 0.75 }
        "mq2_a" => return render_variant("mq_a"),
        "mq2_b" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_OV_MEOW2, u1: 0.8, dur: 0.4, bend: &[(0.0, 0.0), (0.5, 0.0), (1.0, 2.5)], ..SING }); 0.8 }
        "mq2_c" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_OV_MEOW2, dur: 0.5, bend: &[(0.0, 0.0), (0.5, 0.0), (1.0, 2.5)], ..SING }); 0.8 }
        "mo2_a" => return render_variant("mo_c"),
        "mo2_b" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_KIT1, ..SING }); 0.85 }
        "mo2_c" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_KIT4, ..SING }); 0.85 }
        "mo2_d" => {
            let s = Sing { tpl: &T_KIT2, dur: 0.28, ..SING };
            v(&mut o, &mut r, 0.0, s);
            v(&mut o, &mut r, 0.33, Sing { mul: 1.04, ..s });
            0.85
        }
        _ => return None,
    };
    finish(&mut o, level);
    Some(o)
}

/// Round 3: variety around each winner, so Q can rotate sounds. The user marks every
/// variant that is acceptable ("Olur"), not just one.
pub const ROUND3_GROUPS: &[(&str, &str, &str)] = &[
    ("mutlu", "Mutlu miyav", "Kazanan: Miyav↗. 1. turda 'hepsi güzel' dediğin diğer ikisi de burada."),
    ("istek", "Bir şey isteyen miyav", "Kazanan: Miyaav?. Aynı miyavın kısa/uzun halleri ve bir kardeşi."),
    ("kizgin", "Kızgın miyav", "Kazanan: kızgın miyav #3 ('kızgın mı bilemedim'). Daha pes, daha sert, hırıltılı halleri."),
    ("uzgun", "Üzgün miyav", "Kazanan: alçak tonlu yavaş miyav. Daha uzun, daha kısa ve düşen bir başka miyav."),
    ("yorgun", "Yorgun / uykulu", "Kazanan: alçak tonlu kısa miyav. 1. turda 'fena değil' dediğin C de burada."),
    ("merakli", "Meraklı", "Kazanan: 0,5 sn'lik miyav. Daha çok soru gibi, başka bir miyav ve yavru kedi."),
    ("oyuncu", "Oyuncu", "Kazanan: yavru kedi miyavı (4). Diğer yavru miyavları ve ikili."),
    ("mirlama", "Mırlama", "Kazanan: #436. Biraz yavaş ve biraz hızlı hali."),
    ("tril", "Tril", "Kazanan: kısa tiz tril. Biraz pes ve biraz tiz hali."),
    ("hirlama", "Hırlama", "Kazanan: 'Cat Growl into Hiss' (az gürültülü). Daha da az gürültülü ve kaydın başka bir kısmı."),
];

pub const ROUND3: &[Variant] = &[
    Variant { group: "mutlu", id: "r3_mutlu_0", note: "Mevcut kazanan (Miyav↗)." },
    Variant { group: "mutlu", id: "r3_mutlu_1", note: "1. turda B: 'Cat Meow2', sonu biraz yukarı." },
    Variant { group: "mutlu", id: "r3_mutlu_2", note: "1. turda C: kısa tril + 'Cat Meow1'." },
    Variant { group: "mutlu", id: "r3_mutlu_3", note: "Kazananın biraz daha tiz ve uzun hali." },
    Variant { group: "istek", id: "r3_istek_0", note: "Mevcut kazanan (Miyaav?)." },
    Variant { group: "istek", id: "r3_istek_1", note: "Aynı miyav, daha kısa (0,75 sn)." },
    Variant { group: "istek", id: "r3_istek_2", note: "Aynı miyav, daha uzun ve biraz tiz (1 sn)." },
    Variant { group: "istek", id: "r3_istek_3", note: "Kardeş miyav (#1891, Mrrr-miyav'daki), sonu soru gibi." },
    Variant { group: "kizgin", id: "r3_kizgin_0", note: "Mevcut kazanan (kızgın miyav #3)." },
    Variant { group: "kizgin", id: "r3_kizgin_1", note: "Daha pes ve pürüzlü." },
    Variant { group: "kizgin", id: "r3_kizgin_2", note: "Pes, sonu sertçe aşağı iner." },
    Variant { group: "kizgin", id: "r3_kizgin_3", note: "Kısa hırlama, ardından kızgın miyav." },
    Variant { group: "uzgun", id: "r3_uzgun_0", note: "Mevcut kazanan." },
    Variant { group: "uzgun", id: "r3_uzgun_1", note: "Daha uzun ve daha çok aşağı inen." },
    Variant { group: "uzgun", id: "r3_uzgun_2", note: "Daha kısa." },
    Variant { group: "uzgun", id: "r3_uzgun_3", note: "Düşen miyav (#98), pes ve uzatılmış." },
    Variant { group: "yorgun", id: "r3_yorgun_0", note: "Mevcut kazanan." },
    Variant { group: "yorgun", id: "r3_yorgun_1", note: "1. turda C: pes, nefesli, sonu aşağı." },
    Variant { group: "yorgun", id: "r3_yorgun_2", note: "Kazananın daha pes ve nefesli hali." },
    Variant { group: "yorgun", id: "r3_yorgun_3", note: "Kazananın çok kısa hali." },
    Variant { group: "merakli", id: "r3_merakli_0", note: "Mevcut kazanan (0,5 sn)." },
    Variant { group: "merakli", id: "r3_merakli_1", note: "Aynı miyav, sonu daha çok yukarı (soru gibi)." },
    Variant { group: "merakli", id: "r3_merakli_2", note: "Başka bir miyav ('Cat Meow1'), sonu yukarı." },
    Variant { group: "merakli", id: "r3_merakli_3", note: "Yavru kedi miyavı, biraz pes, sonu yukarı." },
    Variant { group: "oyuncu", id: "r3_oyuncu_0", note: "Mevcut kazanan (yavru kedi 4)." },
    Variant { group: "oyuncu", id: "r3_oyuncu_1", note: "Yavru kedi miyavı (1)." },
    Variant { group: "oyuncu", id: "r3_oyuncu_2", note: "Yavru kedi miyavı (2)." },
    Variant { group: "oyuncu", id: "r3_oyuncu_3", note: "İki yavru miyavı art arda (4 + 1)." },
    Variant { group: "mirlama", id: "r3_mirlama_0", note: "Mevcut kazanan (#436)." },
    Variant { group: "mirlama", id: "r3_mirlama_1", note: "Biraz yavaş ve uzun (rahat, uykulu)." },
    Variant { group: "mirlama", id: "r3_mirlama_2", note: "Biraz hızlı (keyifli)." },
    Variant { group: "tril", id: "r3_tril_0", note: "Mevcut kazanan." },
    Variant { group: "tril", id: "r3_tril_1", note: "Biraz pes ve yavaş." },
    Variant { group: "tril", id: "r3_tril_2", note: "Biraz tiz ve hızlı." },
    Variant { group: "hirlama", id: "r3_hirlama_0", note: "Mevcut kazanan." },
    Variant { group: "hirlama", id: "r3_hirlama_1", note: "Daha da az gürültü." },
    Variant { group: "hirlama", id: "r3_hirlama_2", note: "Aynı kaydın başka kısmı, kısa." },
];

/// Renders one round-3 variant.
pub fn render_variant3(id: &str) -> Option<Vec<f32>> {
    let mut r = Rng(0x5EED_3333);
    let mut o: Vec<f32> = Vec::new();
    let v = |o: &mut Vec<f32>, r: &mut Rng, at: f32, s: Sing| sing(o, at, &s, 1.0, r);
    let pl = |o: &mut Vec<f32>, r: &mut Rng, at: f32, p: Play| play(o, at, &p, 1.0, r);
    let level = match id {
        "r3_mutlu_0" => return render_variant("mm_a"),
        "r3_mutlu_1" => return render_variant("mm_b"),
        "r3_mutlu_2" => return render_variant("mm_c"),
        "r3_mutlu_3" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_MEW_A, mul: 1.32, dur: 0.56, bend: &[(0.0, 0.0), (0.6, 0.5), (1.0, 2.5)], ..SING }); 0.85 }
        "r3_istek_0" => return render_variant("mi_a"),
        "r3_istek_1" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_MEOW_B, dur: 0.75, bend: &[(0.0, 0.0), (0.55, 0.0), (1.0, 2.5)], ..SING }); 0.85 }
        "r3_istek_2" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_MEOW_B, mul: 1.05, dur: 1.0, bend: &[(0.0, 0.0), (0.55, 0.0), (1.0, 3.0)], ..SING }); 0.85 }
        "r3_istek_3" => { v(&mut o, &mut r, 0.0, Sing { u0: 0.15, dur: 0.8, bend: &[(0.0, 0.0), (0.55, 0.0), (1.0, 3.0)], ..SING }); 0.85 }
        "r3_kizgin_0" => return render_variant2("mk2_a"),
        "r3_kizgin_1" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_ANNOY3, mul: 0.85, dur: 0.85, rough: 0.3, ..SING }); 0.85 }
        "r3_kizgin_2" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_ANNOY3, mul: 0.88, bend: &[(0.0, 0.0), (0.6, 0.0), (1.0, -3.0)], rough: 0.15, ..SING }); 0.85 }
        "r3_kizgin_3" => {
            pl(&mut o, &mut r, 0.0, Play { src: &S_GROWL_H, u0: 0.1, u1: 0.35, noise: 0.3, ..PLAY });
            v(&mut o, &mut r, 0.42, Sing { tpl: &T_ANNOY3, mul: 0.9, ..SING });
            0.85
        }
        "r3_uzgun_0" => return render_variant("mu_c"),
        "r3_uzgun_1" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_OV_LOW, mul: 0.95, dur: 0.78, bend: &[(0.0, 0.0), (0.45, 0.0), (1.0, -3.0)], breath: 0.06, ..SING }); 0.7 }
        "r3_uzgun_2" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_OV_LOW, mul: 1.03, dur: 0.48, bend: &[(0.0, 0.0), (0.5, 0.0), (1.0, -2.0)], breath: 0.05, ..SING }); 0.7 }
        "r3_uzgun_3" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_MEW_B, mul: 0.85, dur: 0.8, bend: &[(0.0, 0.0), (0.5, 0.0), (1.0, -1.5)], breath: 0.05, ..SING }); 0.7 }
        "r3_yorgun_0" => return render_variant("my_a"),
        "r3_yorgun_1" => return render_variant("my_c"),
        "r3_yorgun_2" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_OV_LOW, mul: 0.85, dur: 0.5, breath: 0.1, bend: &[(0.0, 0.0), (1.0, -1.0)], ..SING }); 0.5 }
        "r3_yorgun_3" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_OV_LOW, mul: 0.9, dur: 0.33, ..SING }); 0.5 }
        "r3_merakli_0" => return render_variant2("mq2_c"),
        "r3_merakli_1" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_OV_MEOW2, dur: 0.5, bend: &[(0.0, 0.0), (0.5, 0.0), (1.0, 3.5)], ..SING }); 0.8 }
        "r3_merakli_2" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_OV_MEOW1, dur: 0.45, bend: &[(0.0, 0.0), (0.5, 0.0), (1.0, 2.5)], ..SING }); 0.8 }
        "r3_merakli_3" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_KIT1, mul: 0.75, dur: 0.45, bend: &[(0.0, 0.0), (0.5, 0.0), (1.0, 2.0)], ..SING }); 0.8 }
        "r3_oyuncu_0" => return render_variant2("mo2_c"),
        "r3_oyuncu_1" => return render_variant2("mo2_b"),
        "r3_oyuncu_2" => { v(&mut o, &mut r, 0.0, Sing { tpl: &T_KIT2, ..SING }); 0.85 }
        "r3_oyuncu_3" => {
            v(&mut o, &mut r, 0.0, Sing { tpl: &T_KIT4, dur: 0.34, ..SING });
            v(&mut o, &mut r, 0.42, Sing { tpl: &T_KIT1, dur: 0.36, ..SING });
            0.85
        }
        "r3_mirlama_0" => return render_variant("p_a"),
        "r3_mirlama_1" => { pl(&mut o, &mut r, 0.0, Play { src: &S_PURR_A, rate: 0.9, dur: 2.6, ..PLAY }); 0.8 }
        "r3_mirlama_2" => { pl(&mut o, &mut r, 0.0, Play { src: &S_PURR_A, rate: 1.12, dur: 1.8, ..PLAY }); 0.8 }
        "r3_tril_0" => return render_variant("t_c"),
        "r3_tril_1" => { pl(&mut o, &mut r, 0.0, Play { src: &S_TRILL_C, rate: 0.9, dur: 0.46, ..PLAY }); 0.8 }
        "r3_tril_2" => { pl(&mut o, &mut r, 0.0, Play { src: &S_TRILL_C, rate: 1.1, dur: 0.36, ..PLAY }); 0.8 }
        "r3_hirlama_0" => return render_variant2("h2_c"),
        "r3_hirlama_1" => { pl(&mut o, &mut r, 0.0, Play { src: &S_GROWL_H, noise: 0.15, ..PLAY }); 0.85 }
        "r3_hirlama_2" => { pl(&mut o, &mut r, 0.0, Play { src: &S_GROWL_H, u0: 0.45, noise: 0.3, ..PLAY }); 0.85 }
        _ => return None,
    };
    finish(&mut o, level);
    Some(o)
}

// ---------------------------------------------------------------- the chosen set

/// Q's approved voice, picked by the user over three listening rounds (2026-11-27).
/// Per category, every sound the user marked "olur"; Q should rotate through them.
/// Ids are listening-round variants, rendered by `render_set`.
pub const VOICE_SET: &[(&str, &[&str])] = &[
    ("mutlu", &["r3_mutlu_0", "r3_mutlu_1", "r3_mutlu_2", "r3_mutlu_3"]),
    ("istek", &["r3_istek_0", "r3_istek_2", "r3_istek_3"]),
    ("kizgin", &["r3_kizgin_0"]),
    ("uzgun", &["r3_uzgun_0", "r3_uzgun_1", "r3_uzgun_2"]),
    ("yorgun", &["r3_yorgun_0", "r3_yorgun_1", "r3_yorgun_2"]),
    ("merakli", &["r3_merakli_0", "r3_merakli_1", "r3_merakli_2"]),
    ("oyuncu", &["r3_oyuncu_0", "r3_oyuncu_2", "r3_oyuncu_3"]),
    ("mirlama", &["r3_mirlama_0", "r3_mirlama_2"]),
    ("tril", &["r3_tril_0"]),
    ("hirlama", &["r3_hirlama_0", "r3_hirlama_2"]),
    ("tislama", &["ts_c"]),
];

/// Renders any sound id from `VOICE_SET` (or any listening-round variant).
pub fn render_set(id: &str) -> Option<Vec<f32>> {
    render_variant3(id).or_else(|| render_variant2(id)).or_else(|| render_variant(id))
}
