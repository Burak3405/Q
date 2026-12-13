use super::*;

fn screens() -> Screens {
    Screens { work: vec![[0.0, 0.0, 1920.0, 1040.0]] }
}

fn sim(seed: u64) -> Sim {
    let mut s = Sim::new(screens(), 1.0);
    s.rng = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    s.chat_t = 70.0;
    s
}

fn env(dt: f32, hour: u32) -> Env {
    Env {
        dt,
        cursor: (0.0, 0.0),
        music: false,
        track: None,
        game: None,
        beat: false,
        hour,
        user_idle: 0.0,
        scale: 1.0,
    }
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn stats_ok(s: &Sim) -> Result<(), String> {
    let st = s.stats;
    for (name, v) in [("happy", st.happy), ("energy", st.energy), ("study", st.study), ("food", st.food)] {
        if !(v.is_finite() && (0.0..=100.0).contains(&v)) {
            return Err(format!("{name} = {v}"));
        }
    }
    if st.level < 1 {
        return Err(format!("level = {}", st.level));
    }
    if !(s.bowl.is_finite() && (0.0..=1.0).contains(&s.bowl)) {
        return Err(format!("bowl = {}", s.bowl));
    }
    if !(s.x.is_finite() && s.y.is_finite()) {
        return Err(format!("konum = ({}, {})", s.x, s.y));
    }
    Ok(())
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.006
}

#[derive(Clone, Copy, Debug)]
enum Plan {
    Free,
    Study,
    Pomodoro,
    Music,
    Game,
    Petting,
    Starve,
}

fn run(plan: Plan, seed: u64, hours: f32) {
    let mut s = sim(seed);
    let dt = 0.1;
    let steps = (hours * 3600.0 / dt) as usize;
    let mut seen = Vec::new();
    if let Plan::Starve = plan {
        s.stats.food = 0.0;
        s.bowl = 0.0;
    }
    for i in 0..steps {
        let t = i as f32 * dt;
        let hour = (20 + (t / 3600.0) as u32) % 24;
        let mut e = env(dt, hour);
        match plan {
            Plan::Free | Plan::Starve => {}
            Plan::Study => {
                if i % 3000 == 0 {
                    s.order_study();
                }
            }
            Plan::Pomodoro => {
                if i % 600 == 0 && s.pomodoro.is_none() {
                    s.start_pomodoro();
                }
            }
            Plan::Music => {
                e.music = true;
                e.track = Some("Şarkı".into());
                e.beat = i % 5 == 0;
            }
            Plan::Game => {
                if (t / 3600.0) as u32 % 2 == 0 {
                    e.game = Some("Oyun".into());
                }
            }
            Plan::Petting => {
                if i % 20 == 0 {
                    s.pet();
                }
                if i % 6000 == 0 {
                    s.feed();
                }
            }
        }
        s.update(&e);
        if let Err(m) = stats_ok(&s) {
            panic!("{plan:?}, tohum {seed}, {t:.1}. saniye, {:?}: {m}", s.act);
        }
        if !seen.contains(&s.act) {
            seen.push(s.act);
        }
    }
    assert!(s.time > hours * 3600.0 * 0.99, "{plan:?}: simülasyon {} saniyede kaldı", s.time);
    assert!(seen.len() >= 5, "{plan:?}: sadece {seen:?}");
}

#[test]
fn stats_stay_in_range_free() {
    run(Plan::Free, 1, 6.0);
    run(Plan::Free, 2, 6.0);
}

#[test]
fn stats_stay_in_range_study() {
    run(Plan::Study, 3, 6.0);
    run(Plan::Pomodoro, 4, 6.0);
}

#[test]
fn stats_stay_in_range_music_and_game() {
    run(Plan::Music, 5, 6.0);
    run(Plan::Game, 6, 6.0);
}

#[test]
fn stats_stay_in_range_petting_and_starving() {
    run(Plan::Petting, 7, 6.0);
    run(Plan::Starve, 8, 6.0);
}

fn sorted(v: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = v.iter().map(|x| x.to_string()).collect();
    v.sort();
    v
}

fn check_deck(lines: &'static [&'static str], got: &[String]) {
    let n = lines.len();
    let want = sorted(lines);
    for (k, round) in got.chunks(n).enumerate() {
        let mut r = round.to_vec();
        r.sort();
        assert_eq!(r, want, "{}. tur her cümleyi bir kez vermedi", k + 1);
    }
    for w in got.windows(2) {
        assert_ne!(w[0], w[1], "aynı cümle art arda geldi");
    }
}

#[test]
fn deck_gives_each_line_once_per_round() {
    let lists: [&'static [&'static str]; 6] = [STUDY_LINES, IDLE_LINES, PET_LINES, AI_START, GAME_START, POMO_START];
    for seed in 1..=20 {
        for lines in lists {
            let mut s = sim(seed);
            let got: Vec<String> = (0..lines.len() * 40).map(|_| s.pick(lines)).collect();
            check_deck(lines, &got);
        }
    }
}

#[test]
fn deck_two_lines_alternate() {
    let mut s = sim(3);
    let got: Vec<String> = (0..50).map(|_| s.pick(POMO_START)).collect();
    for (i, l) in got.iter().enumerate() {
        assert_eq!(l, &got[i % 2]);
    }
}

#[test]
fn deck_lists_do_not_disturb_each_other() {
    let mut s = sim(9);
    let mut a = Vec::new();
    let mut b = Vec::new();
    for i in 0..STUDY_LINES.len() * PET_LINES.len() * 6 {
        a.push(s.pick(STUDY_LINES));
        if i % 3 == 0 {
            b.push(s.pick(PET_LINES));
        }
    }
    let nb = b.len() / PET_LINES.len() * PET_LINES.len();
    check_deck(STUDY_LINES, &a);
    check_deck(PET_LINES, &b[..nb]);
}

#[test]
fn deck_short_lists() {
    const ONE: &[&str] = &["Tek"];
    const NONE: &[&str] = &[];
    let mut s = sim(1);
    for _ in 0..5 {
        assert_eq!(s.pick(ONE), "Tek");
        assert_eq!(s.pick(NONE), "");
    }
}

#[test]
fn save_and_load_roundtrip() {
    let mut a = sim(7);
    a.stats = Stats { happy: 12.34, energy: 56.78, study: 99.99, food: 0.5, level: 4 };
    a.bowl = 0.123;
    a.station_x = 900.0;
    let text = a.save_string();
    let mut b = sim(8);
    b.load_string(&text);
    assert!(close(b.stats.happy, 12.34), "happy {}", b.stats.happy);
    assert!(close(b.stats.energy, 56.78), "energy {}", b.stats.energy);
    assert!(close(b.stats.study, 99.99), "study {}", b.stats.study);
    assert!(close(b.stats.food, 0.5), "food {}", b.stats.food);
    assert_eq!(b.stats.level, 4);
    assert!(close(b.bowl, 0.123), "bowl {}", b.bowl);
    assert_eq!(b.station_x, 900.0);
    assert_eq!((b.x, b.y), (900.0, 1040.0));
    let strip = |t: &str| t.lines().filter(|l| !l.starts_with("saved=")).map(String::from).collect::<Vec<_>>();
    assert_eq!(strip(&b.save_string()), strip(&text));
}

fn saved_text(happy: f32, energy: f32, food: f32, ago: u64) -> String {
    format!(
        "happy={happy}\nenergy={energy}\nstudy=10\nfood={food}\nlevel=2\nbowl=0.5\nstation_x=900\nsaved={}\n",
        now() - ago
    )
}

#[test]
fn load_short_break_changes_nothing() {
    let mut s = sim(1);
    s.load_string(&saved_text(75.0, 20.0, 80.0, 5 * 60));
    assert!(close(s.stats.happy, 75.0) && close(s.stats.energy, 20.0) && close(s.stats.food, 80.0));
    assert_eq!(s.bubble.as_ref().map(|b| b.text.as_str()), Some("Tekrar merhaba!"));
}

#[test]
fn load_two_hours_away() {
    let mut s = sim(1);
    s.load_string(&saved_text(75.0, 20.0, 80.0, 2 * 3600));
    assert!(close(s.stats.energy, 100.0), "energy {}", s.stats.energy);
    assert!(close(s.stats.food, 68.0), "food {}", s.stats.food);
    assert!(close(s.stats.happy, 72.6), "happy {}", s.stats.happy);
    assert!(s.bubble.is_some());
}

#[test]
fn load_long_absence_has_floors() {
    let mut s = sim(1);
    s.load_string(&saved_text(75.0, 20.0, 80.0, 2 * 24 * 3600));
    assert!(close(s.stats.food, 30.0), "food {}", s.stats.food);
    assert!(close(s.stats.happy, 40.0), "happy {}", s.stats.happy);
    let mut s = sim(1);
    s.load_string(&saved_text(10.0, 20.0, 10.0, 2 * 24 * 3600));
    assert!(close(s.stats.food, 10.0), "food {}", s.stats.food);
    assert!(close(s.stats.happy, 10.0), "happy {}", s.stats.happy);
}

#[test]
fn load_rejects_bad_values() {
    let mut s = sim(1);
    s.load_string("happy=500\nenergy=-3\nstudy=abc\nfood\n=5\nlevel=0\nbowl=7\nstation_x=99999\nsaved=xyz\n");
    assert_eq!(s.stats.happy, 100.0);
    assert_eq!(s.stats.energy, 0.0);
    assert_eq!(s.stats.study, 10.0);
    assert_eq!(s.stats.food, 80.0);
    assert_eq!(s.stats.level, 1);
    assert_eq!(s.bowl, 1.0);
    assert_eq!(s.station_x, 1750.0);
    stats_ok(&s).unwrap();
}

#[test]
fn load_rejects_nan_and_infinity() {
    let mut s = sim(1);
    s.load_string("happy=NaN\nenergy=inf\nstudy=-inf\nfood=NaN\nbowl=NaN\n");
    if let Err(m) = stats_ok(&s) {
        panic!("{m}");
    }
}

fn at(act: Act, spot: Spot) -> Sim {
    let mut s = sim(11);
    s.set_act(act, 100.0);
    s.spot = spot;
    s.bubble = None;
    s
}

#[test]
fn study_full_starts_exam() {
    let mut s = at(Act::Study, Spot::Desk);
    s.stats.study = 100.0;
    s.forced_transitions(&env(0.1, 14));
    assert_eq!(s.act, Act::Exam);
}

#[test]
fn study_full_waits_for_desk() {
    let mut s = at(Act::Study, Spot::Bed);
    s.stats.study = 100.0;
    s.forced_transitions(&env(0.1, 14));
    assert_ne!(s.act, Act::Exam);
}

#[test]
fn study_full_starts_exam_in_real_update() {
    let mut s = sim(12);
    s.set_act(Act::Study, 600.0);
    s.stats.study = 99.9;
    let e = env(0.1, 14);
    for _ in 0..600 {
        s.update(&e);
        if s.act == Act::Exam {
            return;
        }
    }
    panic!("60 saniyede sınav başlamadı: {:?}, study {}", s.act, s.stats.study);
}

#[test]
fn unhappy_sulks() {
    let mut s = at(Act::Idle, Spot::Desk);
    s.stats.happy = 0.0;
    s.forced_transitions(&env(0.1, 14));
    assert_eq!(s.act, Act::Sulk);
    let text = s.bubble.as_ref().map(|b| b.text.clone()).unwrap_or_default();
    assert!(SULK_LINES.contains(&text.as_str()), "{text}");
}

#[test]
fn exhausted_falls_asleep_where_it_is() {
    for (spot, want) in [
        (Spot::Desk, Act::DeskNap),
        (Spot::Bed, Act::Sleep),
        (Spot::Bowl, Act::FloorNap),
        (Spot::None, Act::FloorNap),
    ] {
        let mut s = at(Act::Idle, spot);
        s.stats.energy = 0.0;
        s.forced_transitions(&env(0.1, 14));
        assert_eq!(s.act, want, "{spot:?}");
    }
}

#[test]
fn full_happiness_starts_each_romp() {
    let mut seen = Vec::new();
    for seed in 1..=60 {
        let mut s = sim(seed);
        s.set_act(Act::Idle, 100.0);
        s.stats.happy = 100.0;
        s.stats.energy = 50.0;
        s.forced_transitions(&env(0.1, 14));
        assert!(matches!(s.act, Act::Zoomies | Act::TailChase | Act::Hunt), "{:?}", s.act);
        if !seen.contains(&s.act) {
            seen.push(s.act);
        }
    }
    assert_eq!(seen.len(), 3, "{seen:?}");
}

#[test]
fn tired_cat_does_not_romp() {
    let mut s = at(Act::Idle, Spot::Desk);
    s.stats.happy = 100.0;
    s.stats.energy = 10.0;
    s.forced_transitions(&env(0.1, 14));
    assert_eq!(s.act, Act::Idle);
}

#[test]
fn game_detected() {
    let mut s = at(Act::Study, Spot::Desk);
    let mut e = env(0.1, 14);
    e.game = Some("Uzay Oyunu".into());
    s.forced_transitions(&e);
    assert_eq!(s.act, Act::Game);
    let text = s.bubble.as_ref().map(|b| b.text.clone()).unwrap_or_default();
    assert!(text.contains("Uzay Oyunu") && !text.contains("{}"), "{text}");
}

#[test]
fn hungry_goes_to_bowl_or_begs() {
    let mut s = at(Act::Idle, Spot::Desk);
    s.stats.food = 15.0;
    s.bowl = 0.5;
    s.forced_transitions(&env(0.1, 14));
    assert_eq!(s.act, Act::Eat);
    let mut s = at(Act::Idle, Spot::Desk);
    s.stats.food = 15.0;
    s.bowl = 0.0;
    s.forced_transitions(&env(0.1, 14));
    assert_eq!(s.act, Act::Beg);
}

#[test]
fn exam_is_not_interrupted() {
    let mut s = at(Act::Exam, Spot::Desk);
    s.stats.happy = 0.0;
    s.stats.energy = 0.0;
    s.stats.food = 0.0;
    let mut e = env(0.1, 14);
    e.game = Some("Oyun".into());
    s.forced_transitions(&e);
    assert_eq!(s.act, Act::Exam);
}

struct Fp(u64);

impl Fp {
    fn bytes(&mut self, b: &[u8]) {
        for &x in b {
            self.0 ^= x as u64;
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    fn f(&mut self, v: f32) {
        self.bytes(&v.to_bits().to_le_bytes());
    }
    fn s(&mut self, t: &str) {
        self.bytes(t.as_bytes());
        self.bytes(&[0xff]);
    }
}

fn kind(d: String) -> String {
    d.split('(').next().unwrap_or("").to_string()
}

thread_local! {
    static LOOKS: std::cell::RefCell<Option<Vec<(CatLook, f32, f32)>>> = std::cell::RefCell::new(None);
    static FRAMES: std::cell::RefCell<Option<(f32, Vec<(CatLook, f32, f32, String, u32)>)>> = std::cell::RefCell::new(None);
}

struct Run {
    s: Sim,
    fp: Fp,
    hour: u32,
    cursor: (f32, f32),
    music: bool,
    track: Option<String>,
    game: Option<String>,
    idle: f32,
    beat_every: usize,
    frame: usize,
    phases: Vec<(&'static str, u64)>,
    seen: Vec<String>,
}

impl Run {
    fn new() -> Run {
        let mut s = Sim::new(Screens { work: vec![[0.0, 0.0, 1920.0, 1040.0], [1920.0, -120.0, 4480.0, 1320.0]] }, 1.25);
        s.rng = 0x5EED_0F_0001;
        s.chat_t = 70.0;
        Run {
            s,
            fp: Fp(0xcbf2_9ce4_8422_2325),
            hour: 14,
            cursor: (300.0, 300.0),
            music: false,
            track: None,
            game: None,
            idle: 0.0,
            beat_every: 0,
            frame: 0,
            phases: Vec::new(),
            seen: Vec::new(),
        }
    }

    fn mark(&mut self, tag: String) {
        if !self.seen.contains(&tag) {
            self.seen.push(tag);
        }
    }

    fn snap(&mut self) {
        let s = &self.s;
        let k = s.look();
        let fp = &mut self.fp;
        fp.s(&format!("{k:?}|{:?}|{:?}|{:?}|{:?}|{:?}", s.act, s.body, s.spot, s.hunt, s.cannon_stage));
        for v in [
            s.x, s.y, s.vx, s.vy, s.rot, s.rot_v, s.facing, s.act_t, s.act_dur, s.bowl, s.station_x, s.dizzy,
            s.lamp_reach, s.swap_t, s.stretch_t, s.hunt_t, s.cannon_t, s.tumble, s.spin, s.held_vel.0, s.held_vel.1,
            s.head_px.0, s.head_px.1, s.hop_offset(), s.cat_alpha(), s.stats.happy, s.stats.energy, s.stats.study,
            s.stats.food,
        ] {
            fp.f(v);
        }
        fp.s(&format!(
            "{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}",
            s.particles,
            s.mouse,
            s.cannon,
            s.cannon_head(),
            s.flight_vel(),
            s.fx(),
            s.timer_secs(),
            s.furniture,
            s.lamp_override,
            s.hop
        ));
        fp.s(&s.activity_text());
        if let Some(b) = &s.bubble {
            fp.s(&b.text);
            fp.f(b.t);
            fp.f(b.dur);
            fp.bytes(&[b.thought as u8]);
        }
        fp.bytes(&[
            s.animating() as u8,
            s.in_cannon() as u8,
            s.cannon_jumping() as u8,
            s.lamp_on(self.hour) as u8,
            s.hovering as u8,
            s.grade as u8,
            s.desk_moving as u8,
            s.rides_station() as u8,
            s.is_walking() as u8,
            s.knead as u8,
            s.launched as u8,
        ]);
        fp.bytes(&s.stats.level.to_le_bytes());
        fp.bytes(&s.bounces.to_le_bytes());
        fp.bytes(&s.rng.to_le_bytes());

        let tags = [
            format!("act {:?}", s.act),
            format!("body {:?}", s.body),
            format!("pose {:?}", k.pose),
            format!("eyes {:?}", k.eyes),
            kind(format!("mouth {:?}", k.mouth)),
            format!("paws {:?}", k.paws),
            format!("screen {:?}", k.screen),
            format!("hunt {:?}", s.hunt),
            format!("cannon {:?}", s.cannon_stage),
        ];
        for t in tags {
            self.mark(t);
        }
        let flags = [
            ("fare", self.s.mouse.is_some()),
            ("top", self.s.cannon.is_some()),
            ("topun içinde", self.s.in_cannon()),
            ("uçuş", self.s.flight_vel().is_some()),
            ("zıplama", self.s.hop.is_some()),
            ("mobilya değişimi", self.s.swap_t > 0.0),
            ("lambaya uzanma", self.s.lamp_reach > 0.0),
            ("gerinme", self.s.stretch_t > 0.0),
            ("yoğurma", self.s.kneading()),
            ("baş dönmesi", self.s.dizzy > 0.0),
            ("imleç üstünde", self.s.hovering),
            ("masa taşınıyor", self.s.desk_moving),
            ("yatak", self.s.furniture == Spot::Bed),
            ("lamba yanık", self.s.lamp_on(self.hour)),
            ("baloncuk düşünce", self.s.bubble.as_ref().map_or(false, |b| b.thought)),
        ];
        for (name, on) in flags {
            if on {
                self.mark(format!("+{name}"));
            }
        }
    }

    fn step(&mut self, dt: f32) {
        let e = Env {
            dt,
            cursor: self.cursor,
            music: self.music,
            track: self.track.clone(),
            game: self.game.clone(),
            beat: self.beat_every > 0 && self.frame % self.beat_every == 0,
            hour: self.hour,
            user_idle: self.idle,
            scale: 1.25,
        };
        self.s.update(&e);
        self.frame += 1;
        self.snap();
        let s = &self.s;
        let fps: u32 = if s.body != Body::Ground || s.is_walking() || s.animating() || s.laser.is_some() {
            60
        } else if self.music {
            30
        } else if matches!(s.act, Act::Sleep | Act::DeskNap | Act::FloorNap) {
            12
        } else {
            24
        };
        FRAMES.with(|f| {
            if let Some((acc, v)) = f.borrow_mut().as_mut() {
                *acc += dt;
                if *acc + 1e-4 >= 1.0 / fps as f32 && (self.frame % 600 < 150 || s.body != Body::Ground) {
                    *acc = 0.0;
                    let tag = match s.body {
                        Body::Ground => format!("{:?}", s.act),
                        b => format!("{:?} ({:?})", s.act, b),
                    };
                    v.push((s.look(), s.x.fract(), s.y.fract() + s.hop_offset(), tag, fps));
                }
            }
        });
        if self.frame % 600 < 30 {
            LOOKS.with(|l| {
                if let Some(v) = l.borrow_mut().as_mut() {
                    v.push((s.look(), s.x.fract(), s.y.fract() + s.hop_offset()));
                }
            });
        }
    }

    fn secs(&mut self, t: f32) {
        for _ in 0..(t * 60.0).round() as usize {
            self.step(1.0 / 60.0);
        }
    }

    fn until(&mut self, max: f32, done: impl Fn(&Sim) -> bool) {
        for _ in 0..(max * 60.0).round() as usize {
            if done(&self.s) {
                return;
            }
            self.step(1.0 / 60.0);
        }
    }

    fn settle(&mut self) {
        self.until(30.0, |s| s.body == Body::Ground && s.hop.is_none() && s.land_t <= 0.0 && s.dizzy <= 0.0);
    }

    fn drag(&mut self, t: f32, path: impl Fn(f32) -> (f32, f32)) {
        let n = (t * 60.0).round() as usize;
        for i in 0..n {
            let c = path(i as f32 / 60.0);
            self.cursor = c;
            self.s.drag_to(c, 1.0 / 60.0);
            self.step(1.0 / 60.0);
        }
    }

    fn throw(&mut self, hold: f32, path: impl Fn(f32) -> (f32, f32)) {
        self.settle();
        let c = path(0.0);
        self.cursor = c;
        self.s.grab(c);
        self.drag(hold, path);
        self.s.release();
        self.settle();
    }

    fn phase(&mut self, name: &'static str) {
        let save: String = self.s.save_string().lines().filter(|l| !l.starts_with("saved=")).collect();
        self.fp.s(&save);
        self.phases.push((name, self.fp.0));
    }
}

const ALL_LINES: &[&[&str]] = &[
    STUDY_LINES, STUDY_TIRED, AI_START, AI_GOOD, AI_WRONG, AI_END, SCROLL_START, SCROLL_MID, SCROLL_END, GAME_MID,
    SULK_LINES, IDLE_LINES, PET_LINES, LAND_LINES, HELD_LINES, LAMP_OFF, LAMP_AGAIN, LAMP_ASK, LAMP_THANKS,
    DESK_MOVE, DESK_CHASE, DESK_LAND, BEG_LINES, TAIL_START, TAIL_CAUGHT, TAIL_DIZZY, HUNT_SEE, HUNT_SHOW,
    HUNT_FREE, CANNON_START, CANNON_FLY, CANNON_LAND, GREET_BACK, FEED_THANKS, EAT_FULL, EAT_MORE, EAT_GO,
    HUNGRY_NAG, IDLE_HUNGRY, NAP_START, WAKE_MORNING, WAKE_LINES, WAKE_DESK, SLEEP_ORDER, WAKE_ORDER, STUDY_ORDER,
    LASER_START, LASER_GONE, GAME_START, GAME_END, NIGHT_NAG, POMO_START, POMO_DONE, POMO_STOP, ZOOM_START,
    ZOOM_END, FORGIVE, SULK_OVER, PET_ENOUGH, HARD_LAND, AI_CAUGHT, TRIALS,
];

fn fingerprint_run() -> Run {
    let mut r = Run::new();

    r.secs(600.0);
    r.phase("serbest 10 dk");

    let (hx, hy) = r.s.head_px;
    r.cursor = (hx, hy + 20.0);
    for i in 0..360 {
        let a = i as f32 * 0.21;
        r.cursor = (hx + a.cos() * 30.0, hy + 20.0 + a.sin() * 30.0);
        r.step(1.0 / 60.0);
    }
    for _ in 0..12 {
        r.s.pet();
        r.secs(0.4);
    }
    r.cursor = (300.0, 300.0);
    r.secs(5.0);
    r.phase("sevme");

    let (x0, y0) = (r.s.x, r.s.y - 70.0);
    r.throw(4.0, move |t| (x0 + (t * 5.0).sin() * 160.0, y0 - 40.0 - t * 20.0));
    r.secs(3.0);
    r.phase("tutup sallama");

    let (x0, y0) = (r.s.x, r.s.y - 70.0);
    r.throw(0.5, move |t| (x0 - t * 200.0, y0 - 100.0 - t * t * 2600.0));
    r.secs(3.0);
    r.phase("yukarı fırlatma");

    let (x0, y0) = (r.s.x, r.s.y - 70.0);
    r.throw(0.4, move |t| (x0 + t * t * 9000.0, y0 - 200.0 - t * 300.0));
    let (x0, y0) = (r.s.x, r.s.y - 70.0);
    r.throw(0.4, move |t| (x0 - t * t * 12000.0, y0 - 150.0));
    r.secs(3.0);
    r.phase("duvara fırlatma");

    r.secs(120.0);
    r.settle();
    r.s.desk_grabbed();
    for i in 0..150 {
        let (l, rr, _) = r.s.screens.bounds();
        let nx = (r.s.station_x - 4.0 - (i as f32 * 0.1).sin() * 3.0).clamp(l + 95.0 * 1.25, rr - 150.0 * 1.25);
        let dx = nx - r.s.station_x;
        let at = r.s.rides_station();
        let old_g = r.s.station_ground();
        r.s.station_x = nx;
        if at {
            r.s.x += dx;
            let ng = r.s.station_ground();
            r.s.y += ng - old_g;
        }
        r.step(1.0 / 60.0);
    }
    r.s.desk_dropped();
    r.secs(60.0);
    r.phase("masa taşıma");

    for i in 0..TRIALS.len() {
        r.settle();
        r.s.try_trial(i);
        if i == 11 {
            let cx = r.s.station_x - 500.0;
            r.cursor = (cx, 300.0);
            r.until(20.0, |s| s.in_cannon());
            r.secs(1.0);
            r.cursor = (cx + 300.0, 200.0);
            r.secs(0.6);
            r.s.cannon_press();
            r.secs(0.9);
            r.s.cannon_fire();
            r.secs(12.0);
            r.cursor = (300.0, 300.0);
        } else if i == 6 {
            r.hour = 22;
            r.secs(40.0);
            r.hour = 14;
        } else {
            r.secs(if i <= 2 { 50.0 } else { 25.0 });
        }
        r.phase(TRIALS[i]);
    }

    r.settle();
    r.s.start_cannon();
    r.until(20.0, |s| s.in_cannon());
    r.s.stop_cannon();
    r.secs(8.0);
    r.phase("top iptali");

    r.settle();
    r.s.start_laser();
    for i in 0..(14 * 60) {
        let t = i as f32 / 60.0;
        r.cursor = (r.s.station_x - 300.0 + (t * 1.7).sin() * 400.0, 900.0 + (t * 2.3).cos() * 80.0);
        r.step(1.0 / 60.0);
    }
    r.s.stop_laser();
    r.cursor = (300.0, 300.0);
    r.secs(10.0);
    r.phase("lazer");

    r.hour = 22;
    r.s.order_study();
    r.secs(30.0);
    r.s.toggle_lamp(r.hour);
    r.secs(90.0);
    r.s.toggle_lamp(r.hour);
    r.secs(10.0);
    r.s.toggle_lamp(r.hour);
    r.secs(5.0);
    r.s.toggle_lamp(r.hour);
    r.secs(20.0);
    r.hour = 14;
    r.phase("lamba");

    r.music = true;
    r.track = Some("Gece Şarkısı".into());
    r.beat_every = 30;
    r.secs(60.0);
    r.track = Some("Sabah Şarkısı".into());
    r.secs(60.0);
    r.music = false;
    r.track = None;
    r.beat_every = 0;
    r.game = Some("Uzay Oyunu".into());
    r.secs(90.0);
    r.game = None;
    r.secs(20.0);
    r.phase("müzik ve oyun");

    r.idle = 700.0;
    r.secs(5.0);
    r.idle = 0.0;
    r.secs(10.0);
    r.s.start_pomodoro();
    r.secs(30.0);
    r.s.stop_pomodoro();
    r.secs(5.0);
    r.s.order_sleep();
    r.secs(60.0);
    r.s.order_sleep();
    r.secs(20.0);
    r.s.stats.food = 30.0;
    r.s.feed();
    r.secs(60.0);
    r.phase("komutlar");

    r.s.stats.happy = 2.0;
    r.secs(30.0);
    r.s.stats.energy = 1.0;
    r.secs(30.0);
    r.s.stats.study = 99.9;
    r.s.stats.happy = 60.0;
    r.s.stats.energy = 80.0;
    r.s.order_study();
    r.secs(60.0);
    let (x0, y0) = (r.s.x, r.s.y - 70.0);
    r.throw(0.4, move |t| (x0 - t * 900.0, y0 - 60.0));
    r.s.stats.energy = 0.0;
    r.secs(40.0);
    r.s.order_sleep();
    r.secs(20.0);
    r.phase("eşikler");

    for i in 0..(3 * 36000) {
        r.hour = (14 + i / 4500) as u32 % 24;
        r.step(0.1);
    }
    r.phase("3 saat serbest");
    for list in ALL_LINES {
        for l in *list {
            r.fp.s(l);
        }
        r.fp.s("|");
    }
    r.phase("replik listeleri");
    r
}

const FINGERPRINT: &[(&str, u64)] = &[
    ("serbest 10 dk", 0xa27f408898cba9cf),
    ("sevme", 0xab820bcce76a620b),
    ("tutup sallama", 0x747094c6cdd8c841),
    ("yukarı fırlatma", 0x180c166a7157a341),
    ("duvara fırlatma", 0xefdc13602be4a524),
    ("masa taşıma", 0x09dd627b2ae3775c),
    ("Koşuşturma", 0xc92ed50a72f9321e),
    ("Kuyruk kovalama", 0x93a2ec97f20322b1),
    ("Fare avı", 0x04b54b79e2778194),
    ("Uyanınca gerinme", 0x8a0fefcd08584b10),
    ("Yatakta yoğurma", 0x809ec06e6a29d226),
    ("Sınav ve kutlama", 0x1711325fb57445ff),
    ("Lambayı kendisi açma", 0x570de70b26c4aed0),
    ("Mama bekleme", 0xae4c61fb47322632),
    ("Küsme", 0xcd1d6fc07e749123),
    ("Bayılıp uyuma", 0xd1e5862270d22215),
    ("Selamlama", 0x027d13b48276427f),
    ("Top atışı", 0x41e18e0b6a2b0e7e),
    ("top iptali", 0xede17ccda3cd73ab),
    ("lazer", 0xc8129446368c922f),
    ("lamba", 0x3f3fb0ab5fcce46f),
    ("müzik ve oyun", 0x2450cc06847471c1),
    ("komutlar", 0xab198f8fffc3c8a7),
    ("eşikler", 0x1f2796f310ab3626),
    ("3 saat serbest", 0xdc5782e0009ba93a),
    ("replik listeleri", 0x2da3550eba50f153),
];

#[test]
#[ignore]
fn fingerprint_unchanged() {
    let r = fingerprint_run();
    let got: Vec<(&str, u64)> = r.phases.clone();
    let mut now = String::new();
    for (n, h) in &got {
        now += &format!("    (\"{n}\", 0x{h:016x}),\n");
    }
    for (i, (want, have)) in FINGERPRINT.iter().zip(got.iter()).enumerate() {
        assert_eq!(want, have, "Q'nun davranışı {}. aşamada değişti: {}\nşimdiki değerler:\n{now}", i + 1, want.0);
    }
    assert_eq!(FINGERPRINT.len(), got.len(), "aşama sayısı değişti, şimdiki değerler:\n{now}");
}

#[test]
fn fingerprint_covers_everything() {
    let r = fingerprint_run();
    let mut missing = Vec::new();
    for a in [
        "act Idle", "act Study", "act PhoneAi", "act Scroll", "act Sleep", "act DeskNap", "act FloorNap", "act Game",
        "act Eat", "act Zoomies", "act Sulk", "act Exam", "act Celebrate", "act Chase", "act Greet", "act Beg",
        "act TailChase", "act Hunt", "act Cannon", "body Ground", "body Held", "body Air", "pose Sit", "pose Loaf",
        "pose Side(Stand)", "pose Side(Walk)", "pose Side(Run)", "pose Side(Spread)", "pose Side(Crouch)", "pose Hang",
        "pose Bow", "eyes Open", "eyes Happy", "eyes Closed", "eyes Sleepy", "eyes Wide", "eyes Flat", "eyes Sad",
        "eyes Dizzy", "eyes Sparkle", "eyes Glazed", "eyes Focus", "mouth W", "mouth Open", "mouth Flat", "mouth Frown",
        "mouth Tongue", "mouth Smile", "paws Down", "paws Table", "paws Write", "paws Phone", "paws Pad", "paws Cheer",
        "paws Wave", "paws Groom", "paws Exam", "paws Hidden", "paws Reach", "paws Stretch", "paws Knead",
        "paws HoldTail", "screen Ai", "screen AiWrong", "screen Feed", "hunt Peek", "hunt Stalk", "hunt Run",
        "hunt Pounce", "hunt Carry", "hunt Show", "hunt Free", "cannon Walk", "cannon Jump", "cannon Aim",
        "cannon Fly", "cannon Done", "+fare", "+top", "+topun içinde", "+uçuş", "+zıplama", "+mobilya değişimi",
        "+lambaya uzanma", "+gerinme", "+yoğurma", "+baş dönmesi", "+imleç üstünde", "+masa taşınıyor", "+yatak",
        "+lamba yanık", "+baloncuk düşünce",
    ] {
        if !r.seen.iter().any(|s| s == a) {
            missing.push(a.to_string());
        }
    }
    assert!(missing.is_empty(), "senaryoda hiç görülmedi: {missing:?}");
}

fn draw_cat(pm: &mut tiny_skia::Pixmap, color: usize, k: &CatLook, fx: f32, fy: f32, scale: f32, cached: bool) {
    crate::draw::HEAD_CACHE.with(|c| c.set(cached));
    pm.fill(tiny_skia::Color::TRANSPARENT);
    let oy = if k.pose == Pose::Hang { 128.0 } else { 222.0 };
    let base = tiny_skia::Transform::from_translate(120.0 * scale + fx, oy * scale + fy).pre_scale(scale, scale);
    let mut ctx = crate::draw::Ctx { pm, pal: crate::look::palette(color) };
    ctx.cat_back(base, k);
    ctx.cat_front(base, k);
}

fn pixel_diff(a: &[u8], b: &[u8]) -> (u8, usize, usize) {
    let mut mx = 0u8;
    let (mut n8, mut n32) = (0, 0);
    for (pa, pb) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
        let d = pa.iter().zip(pb).map(|(x, y)| x.abs_diff(*y)).max().unwrap_or(0);
        mx = mx.max(d);
        n8 += (d > 8) as usize;
        n32 += (d > 32) as usize;
    }
    (mx, n8, n32)
}

#[test]
#[ignore]
fn head_cache_looks_the_same() {
    LOOKS.with(|l| *l.borrow_mut() = Some(Vec::new()));
    fingerprint_run();
    let looks = LOOKS.with(|l| l.borrow_mut().take().unwrap());
    let scales = [0.8f32, 1.0, 1.25, 1.6, 2.4];
    let mut worst: Vec<(u8, usize, usize, usize)> = Vec::new();
    let mut maxes = Vec::new();
    let (mut sum8, mut sum32) = (0usize, 0usize);
    let mut bufs: Vec<(tiny_skia::Pixmap, tiny_skia::Pixmap)> = scales
        .iter()
        .map(|s| {
            let (w, h) = ((240.0 * s) as u32, (284.0 * s) as u32);
            (tiny_skia::Pixmap::new(w, h).unwrap(), tiny_skia::Pixmap::new(w, h).unwrap())
        })
        .collect();
    for (i, (k, fx, fy)) in looks.iter().enumerate() {
        let si = (i / 30) % scales.len();
        let color = (i / 150) % 5;
        let (a, b) = &mut bufs[si];
        draw_cat(a, color, k, *fx, *fy, scales[si], false);
        draw_cat(b, color, k, *fx, *fy, scales[si], true);
        draw_cat(b, color, k, *fx, *fy, scales[si], true);
        let (mx, n8, n32) = pixel_diff(a.data(), b.data());
        maxes.push(mx);
        sum8 += n8;
        sum32 += n32;
        worst.push((mx, n32, n8, i));
    }
    crate::draw::HEAD_CACHE.with(|c| c.set(true));
    maxes.sort();
    let n = maxes.len();
    worst.sort_by(|x, y| y.cmp(x));
    println!("kare {n}; en buyuk fark dagilimi: ortanca {} %90 {} %99 {} en kotu {}", maxes[n / 2], maxes[n * 9 / 10], maxes[n * 99 / 100], maxes[n - 1]);
    println!("kare basi ortalama: >8 farkli piksel {:.1}, >32 farkli piksel {:.2}", sum8 as f32 / n as f32, sum32 as f32 / n as f32);
    for w in worst.iter().take(8) {
        let (k, ..) = &looks[w.3];
        println!("  #{} max {} >32 {} >8 {} | {:?} {:?} {:?} tilt {:.1} rot {:.1} squash {:.2}", w.3, w.0, w.1, w.2, k.pose, k.eyes, k.mouth, k.head_tilt, k.rot, k.squash);
    }
    #[cfg(feature = "preview")]
    for (j, w) in worst.iter().take(4).enumerate() {
        let i = w.3;
        let (k, fx, fy) = &looks[i];
        let si = (i / 30) % scales.len();
        let color = (i / 150) % 5;
        let (a, b) = &mut bufs[si];
        draw_cat(a, color, k, *fx, *fy, scales[si], false);
        draw_cat(b, color, k, *fx, *fy, scales[si], true);
        draw_cat(b, color, k, *fx, *fy, scales[si], true);
        let (w0, h0) = (a.width() as usize, a.height() as usize);
        let (mut x0, mut y0, mut x1, mut y1) = (w0, h0, 0, 0);
        for (n, (pa, pb)) in a.data().chunks_exact(4).zip(b.data().chunks_exact(4)).enumerate() {
            if pa.iter().zip(pb).any(|(x, y)| x.abs_diff(*y) > 8) {
                let (x, y) = (n % w0, n / w0);
                x0 = x0.min(x);
                x1 = x1.max(x + 1);
                y0 = y0.min(y);
                y1 = y1.max(y + 1);
            }
        }
        let (x0, y0) = (x0.saturating_sub(4) as f32, y0.saturating_sub(4) as f32);
        let (cw, ch) = ((x1 + 4) as f32 - x0, (y1 + 4) as f32 - y0);
        let z = 6.0f32;
        let mut out = tiny_skia::Pixmap::new((cw * z * 2.0 + 20.0) as u32, (ch * z) as u32).unwrap();
        out.fill(tiny_skia::Color::from_rgba8(255, 255, 255, 255));
        let paint = tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Nearest, ..Default::default() };
        for (c, pm) in [&*a, &*b].iter().enumerate() {
            let ox = c as f32 * (cw * z + 20.0);
            let mut mask = tiny_skia::Mask::new(out.width(), out.height()).unwrap();
            if let Some(r) = tiny_skia::Rect::from_xywh(ox, 0.0, cw * z, ch * z) {
                mask.fill_path(&tiny_skia::PathBuilder::from_rect(r), tiny_skia::FillRule::Winding, false, tiny_skia::Transform::identity());
            }
            let t = tiny_skia::Transform::from_translate(ox, 0.0).pre_scale(z, z).pre_translate(-x0, -y0);
            out.draw_pixmap(0, 0, pm.as_ref(), &paint, t, Some(&mask));
        }
        out.save_png(format!("preview/bas_fark_{j}.png")).unwrap();
        println!("resim {j}: kare #{i}, olcek {}, bbox {x0} {y0} {cw} {ch}", scales[si]);
    }
    assert!(maxes[n - 1] <= 160, "baş önbelleği doğrudan çizimden çok farklı: en büyük fark {}", maxes[n - 1]);
    assert!(sum32 <= n * 150, "baş önbelleği doğrudan çizimden çok farklı: kare başı >32 farklı piksel {:.1}", sum32 as f32 / n as f32);
}


#[test]
#[ignore]
fn head_cache_speed() {
    let scale = 1.0f32;
    let (w, h) = ((240.0 * scale) as u32, (284.0 * scale) as u32);
    let mut a = tiny_skia::Pixmap::new(w, h).unwrap();
    let mut rows: Vec<(Act, u32, u32, f64, f64, u32)> = Vec::new();
    for seed in [3u64, 7, 21] {
        let mut s = sim(seed);
        let mut t = 0.0f32;
        while t < 1800.0 {
            let fps = if s.body != Body::Ground || s.is_walking() || s.animating() || s.laser.is_some() {
                60.0
            } else if matches!(s.act, Act::Sleep | Act::DeskNap | Act::FloorNap) {
                12.0
            } else {
                24.0
            };
            let dt = 1.0 / fps;
            s.update(&env(dt, 14));
            t += dt;
            let k = s.look();
            let (fx, fy) = (s.x.fract(), s.y.fract() + s.hop_offset());
            let t0 = std::time::Instant::now();
            draw_cat(&mut a, 0, &k, fx, fy, scale, false);
            let d_direct = t0.elapsed().as_secs_f64();
            let t1 = std::time::Instant::now();
            draw_cat(&mut a, 0, &k, fx, fy, scale, true);
            let d_cached = t1.elapsed().as_secs_f64();
            let st = crate::draw::HEAD_STATS.with(|c| c.replace([0; 3]));
            let hit = st[0];
            let i = match rows.iter().position(|r| r.0 == s.act && r.1 == fps as u32) {
                Some(i) => i,
                None => {
                    rows.push((s.act, fps as u32, 0, 0.0, 0.0, 0));
                    rows.len() - 1
                }
            };
            rows[i].2 += 1;
            rows[i].3 += d_direct;
            rows[i].4 += d_cached;
            rows[i].5 += hit;
        }
    }
    rows.sort_by_key(|r| std::cmp::Reverse(r.2));
    println!("hal fps kare | dogrudan ms/kare | onbellekli ms/kare | oran | bas yeniden kullanildi %");
    let (mut td, mut tc) = (0.0, 0.0);
    for (a, fps, n, d, c, hit) in rows {
        td += d;
        tc += c;
        if n < 200 {
            continue;
        }
        println!("{:?} {} {} | {:.3} | {:.3} | {:.2} | {:.0}", a, fps, n, d * 1e3 / n as f64, c * 1e3 / n as f64, c / d, hit as f64 * 100.0 / n as f64);
    }
    println!("toplam oran {:.2}", tc / td);
}

#[test]
#[ignore]
fn head_cache_speed_all_states() {
    FRAMES.with(|f| *f.borrow_mut() = Some((0.0, Vec::new())));
    fingerprint_run();
    let frames = FRAMES.with(|f| f.borrow_mut().take().unwrap().1);
    let scale = 0.8f32;
    let (w, h) = ((240.0 * scale) as u32, (284.0 * scale) as u32);
    let mut a = tiny_skia::Pixmap::new(w, h).unwrap();
    let mut rows: Vec<(String, u32, u32, f64, f64, u32)> = Vec::new();
    for round in 0..2 {
        for (j, (k, fx, fy, tag, fps)) in frames.iter().enumerate() {
            let (d_direct, d_cached);
            if (j + round) % 2 == 0 {
                let t0 = std::time::Instant::now();
                draw_cat(&mut a, 0, k, *fx, *fy, scale, false);
                d_direct = t0.elapsed().as_secs_f64();
                let t1 = std::time::Instant::now();
                draw_cat(&mut a, 0, k, *fx, *fy, scale, true);
                d_cached = t1.elapsed().as_secs_f64();
            } else {
                let t1 = std::time::Instant::now();
                draw_cat(&mut a, 0, k, *fx, *fy, scale, true);
                d_cached = t1.elapsed().as_secs_f64();
                let t0 = std::time::Instant::now();
                draw_cat(&mut a, 0, k, *fx, *fy, scale, false);
                d_direct = t0.elapsed().as_secs_f64();
            }
            let st = crate::draw::HEAD_STATS.with(|c| c.replace([0; 3]));
            let hit = st[0];
            let i = match rows.iter().position(|r| &r.0 == tag && r.1 == *fps) {
                Some(i) => i,
                None => {
                    rows.push((tag.clone(), *fps, 0, 0.0, 0.0, 0));
                    rows.len() - 1
                }
            };
            rows[i].2 += 1;
            rows[i].3 += d_direct;
            rows[i].4 += d_cached;
            rows[i].5 += hit;
        }
    }
    crate::draw::HEAD_CACHE.with(|c| c.set(true));
    rows.sort_by_key(|r| std::cmp::Reverse(r.2));
    println!("hal | fps | kare | dogrudan ms | onbellekli ms | oran | bas yeniden kullanildi %");
    let (mut td, mut tc, mut tn) = (0.0, 0.0, 0u32);
    for (tag, fps, n, d, c, hit) in &rows {
        td += d;
        tc += c;
        tn += n;
        println!("{} | {} | {} | {:.3} | {:.3} | {:.2} | {:.0}", tag, fps, n / 2, d * 1e3 / *n as f64, c * 1e3 / *n as f64, c / d, *hit as f64 * 100.0 / *n as f64);
    }
    println!("toplam {} kare, oran {:.2}", tn / 2, tc / td);
}
