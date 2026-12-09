use super::*;

fn screens() -> Screens {
    Screens { work: vec![[0.0, 0.0, 1920.0, 1040.0]] }
}

fn sim(seed: u64) -> Sim {
    let mut s = Sim::new(screens(), 1.0);
    s.rng = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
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
