use crate::platform;
use crate::sim::Act;
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

#[derive(Clone, Copy)]
pub enum Seg {
    Pump,
    Sim,
    Desk,
    Cat,
    Present,
    Other,
}

const N: usize = 6;
const SEGS: [Seg; N] = [Seg::Pump, Seg::Sim, Seg::Desk, Seg::Cat, Seg::Present, Seg::Other];
const NAMES: [&str; N] = ["pompa", "beyin", "masa", "kedi", "bas", "diger"];
const EVERY: f32 = 10.0;

static ON: AtomicBool = AtomicBool::new(false);
static LAST: AtomicU64 = AtomicU64::new(0);
static CUR: AtomicUsize = AtomicUsize::new(0);
static ACC: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];

pub fn enter(s: Seg) -> Seg {
    if !ON.load(Relaxed) {
        return s;
    }
    let now = platform::thread_cycles();
    let prev = LAST.swap(now, Relaxed);
    let cur = CUR.swap(s as usize, Relaxed);
    ACC[cur].fetch_add(now.wrapping_sub(prev), Relaxed);
    SEGS[cur]
}

fn acc() -> [u64; N] {
    std::array::from_fn(|i| ACC[i].load(Relaxed))
}

#[derive(Clone, Copy)]
struct Mark {
    at: Instant,
    proc: u64,
    acc: [u64; N],
}

impl Mark {
    fn now() -> Mark {
        Mark { at: Instant::now(), proc: platform::process_cycles(), acc: acc() }
    }
}

#[derive(Default)]
struct Tally {
    frames: u32,
    want: f32,
    music: u32,
    desk: u32,
    hidden: u32,
    acts: Vec<(Act, u32)>,
}

impl Tally {
    fn add(&mut self, fps: f32, act: Act, music: bool, desk: bool, hidden: bool) {
        self.frames += 1;
        self.want += fps;
        self.music += music as u32;
        self.desk += desk as u32;
        self.hidden += hidden as u32;
        match self.acts.iter_mut().find(|(a, _)| *a == act) {
            Some((_, n)) => *n += 1,
            None => self.acts.push((act, 1)),
        }
    }
}

pub struct Olc {
    file: std::fs::File,
    hz: f64,
    first: Mark,
    last: Mark,
    part: Tally,
    all: Tally,
}

impl Olc {
    pub fn new(dir: &str, scale: f32) -> Option<Olc> {
        if !std::env::args().any(|a| a == "--olc") {
            return None;
        }
        let path = format!("{}\\olc.log", dir);
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).ok()?;
        let t = Instant::now();
        let c = platform::thread_cycles();
        while t.elapsed().as_secs_f64() < 0.1 {}
        let hz = (platform::thread_cycles() - c) as f64 / t.elapsed().as_secs_f64();
        let _ = writeln!(
            file,
            "\n# Q {} --olc  {}  saat {:.2} GHz  olcek {:.2}",
            env!("CARGO_PKG_VERSION"),
            platform::local_stamp(),
            hz / 1e9,
            scale
        );
        LAST.store(platform::thread_cycles(), Relaxed);
        ON.store(true, Relaxed);
        let m = Mark::now();
        Some(Olc { file, hz, first: m, last: m, part: Tally::default(), all: Tally::default() })
    }

    pub fn frame(&mut self, fps: f32, act: Act, music: bool, desk: bool, hidden: bool) {
        self.part.add(fps, act, music, desk, hidden);
        self.all.add(fps, act, music, desk, hidden);
        if self.last.at.elapsed().as_secs_f32() >= EVERY {
            let now = Mark::now();
            let line = self.line(&self.last, &now, &self.part, "");
            let _ = writeln!(self.file, "{}", line);
            let _ = self.file.flush();
            self.last = now;
            self.part = Tally::default();
        }
    }

    pub fn finish(&mut self) {
        let now = Mark::now();
        let line = self.line(&self.first, &now, &self.all, "TOPLAM ");
        let _ = writeln!(self.file, "{}", line);
        let _ = self.file.flush();
    }

    fn line(&self, a: &Mark, b: &Mark, t: &Tally, tag: &str) -> String {
        let dt = (b.at - a.at).as_secs_f64().max(1e-6);
        let pct = |c: u64| c as f64 / self.hz / dt * 100.0;
        let segs: [u64; N] = std::array::from_fn(|i| b.acc[i].wrapping_sub(a.acc[i]));
        let main: u64 = segs.iter().sum();
        let frames = t.frames.max(1) as f64;
        let mut s = format!(
            "{}{}  {:>5.0}s  fps {:>4.1} (hedef {:>4.1})  surec %{:.2}  ana %{:.2} =",
            tag,
            &platform::local_stamp()[11..],
            (b.at - self.first.at).as_secs_f64(),
            t.frames as f64 / dt,
            t.want as f64 / frames,
            pct(b.proc.wrapping_sub(a.proc)),
            pct(main)
        );
        for (i, c) in segs.iter().enumerate() {
            s += &format!(" {} {:.2}", NAMES[i], pct(*c));
        }
        let mut acts = t.acts.clone();
        acts.sort_by(|x, y| y.1.cmp(&x.1));
        s += &format!(
            "  kare {:.3} ms  bellek {:.2} MB  muzik {}/{}  masada {}/{}  gizli {}  |",
            main as f64 / self.hz / frames * 1000.0,
            platform::private_bytes() as f64 / 1048576.0,
            t.music,
            t.frames,
            t.desk,
            t.frames,
            t.hidden
        );
        for (a, n) in acts {
            s += &format!(" {:?} {}", a, n);
        }
        s
    }
}
