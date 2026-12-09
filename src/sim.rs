mod appearance;
mod games;
mod lines;
mod physics;
mod save;
use crate::look::*;
use lines::*;

pub const DESK_X: f32 = 0.0;
pub const BED_X: f32 = 0.0;
pub const BOWL_X: f32 = 122.0;
pub const BED_SINK: f32 = 6.0;
pub const DESK_LIFT: f32 = 10.0;
pub const SWAP_DUR: f32 = 0.8;
const STRETCH_DUR: f32 = 3.4;
const KNEAD_DUR: f32 = 4.5;
const TC_LOOK: f32 = 0.9;
const TC_SPIN: f32 = 1.4;
const TC_CAUGHT: f32 = 6.4;
const TC_DUR: f32 = 8.4;
const POUNCE_DUR: f32 = 0.42;
pub const CANNON_PIVOT: f32 = 30.0;
pub const CANNON_LEN: f32 = 66.0;
const CANNON_JUMP: f32 = 0.6;
const CANNON_FULL: f32 = 1.4;
const CANNON_WAIT: f32 = 30.0;
const CANNON_MIN_A: f32 = 0.15;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Idle,
    Study,
    PhoneAi,
    Scroll,
    Sleep,
    DeskNap,
    FloorNap,
    Game,
    Eat,
    Zoomies,
    Sulk,
    Exam,
    Celebrate,
    Chase,
    Greet,
    Beg,
    TailChase,
    Hunt,
    Cannon,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Body {
    Ground,
    Held,
    Air,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum IdleKind {
    Look,
    Groom,
    Yawn,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum HuntStage {
    Peek,
    Stalk,
    Run,
    Pounce,
    Carry,
    Show,
    Free,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum CannonStage {
    Walk,
    Jump,
    Aim,
    Fly,
    Done,
}

#[derive(Clone, Copy, Debug)]
pub struct Mouse {
    pub x: f32,
    pub face: f32,
    pub run: bool,
    pub phase: f32,
    pub alpha: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PKind {
    Heart,
    Note,
    Zee,
    Dust,
    Confetti,
    Drop,
    Question,
    Bang,
}

#[derive(Clone, Copy, Debug)]
pub struct Particle {
    pub kind: PKind,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max: f32,
    pub rot: f32,
    pub col: [u8; 3],
}

pub struct Bubble {
    pub text: String,
    pub t: f32,
    pub dur: f32,
    pub thought: bool,
}

#[derive(Clone, Copy)]
pub struct Stats {
    pub happy: f32,
    pub energy: f32,
    pub study: f32,
    pub food: f32,
    pub level: u32,
}

#[derive(Clone, Default)]
pub struct Screens {
    pub work: Vec<[f32; 4]>,
}

impl Screens {
    pub fn mon_at(&self, x: f32) -> [f32; 4] {
        let mut best = self.work.first().copied().unwrap_or([0.0, 0.0, 1920.0, 1040.0]);
        let mut bd = f32::MAX;
        for w in &self.work {
            let d = if x < w[0] {
                w[0] - x
            } else if x > w[2] {
                x - w[2]
            } else {
                0.0
            };
            if d < bd {
                bd = d;
                best = *w;
            }
        }
        best
    }
    pub fn ground(&self, x: f32) -> f32 {
        self.mon_at(x)[3]
    }
    pub fn bounds(&self) -> (f32, f32, f32) {
        let mut l = f32::MAX;
        let mut r = f32::MIN;
        let mut t = f32::MAX;
        for w in &self.work {
            l = l.min(w[0]);
            r = r.max(w[2]);
            t = t.min(w[1]);
        }
        if self.work.is_empty() {
            (0.0, 1920.0, 0.0)
        } else {
            (l, r, t)
        }
    }
}

pub struct Env {
    pub dt: f32,
    pub cursor: (f32, f32),
    pub music: bool,
    pub track: Option<String>,
    pub game: Option<String>,
    pub beat: bool,
    pub hour: u32,
    pub user_idle: f32,
    pub scale: f32,
}

struct Deck {
    lines: &'static [&'static str],
    order: Vec<u8>,
    pos: usize,
}

pub struct Sim {
    pub stats: Stats,
    pub act: Act,
    pub act_t: f32,
    pub act_dur: f32,
    pub body: Body,
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    pub rot: f32,
    rot_v: f32,
    pub facing: f32,
    pub spot: Spot,
    hop: Option<(f32, Spot, bool)>,
    walk_phase: f32,
    pub station_x: f32,
    pub bowl: f32,
    pub particles: Vec<Particle>,
    pub bubble: Option<Bubble>,
    pub time: f32,
    blink_t: f32,
    blink_next: f32,
    pub dizzy: f32,
    land_t: f32,
    held_t: f32,
    held_vel: (f32, f32),
    held_prev: (f32, f32),
    pet_t: f32,
    pets_recent: f32,
    pub head_px: (f32, f32),
    chat_t: f32,
    decks: Vec<Deck>,
    pub pomodoro: Option<f32>,
    pub lamp_override: Option<bool>,
    pub furniture: Spot,
    pub swap_t: f32,
    hungry_nag: f32,
    starving_t: f32,
    music_prev: bool,
    track_prev: Option<String>,
    game_prev: Option<String>,
    beat_t: f32,
    beat_side: f32,
    zoom_target: f32,
    pub laser: Option<f32>,
    pub laser_pos: (f32, f32),
    cap_t: f32,
    idle_kind: IdleKind,
    wander: (f32, f32),
    wander_t: f32,
    away: bool,
    night_nag: f32,
    pub grade: bool,
    hover_t: f32,
    pub hovering: bool,
    stroke_acc: f32,
    last_cursor: (f32, f32),
    phone_check: f32,
    pub scale: f32,
    pub music: bool,
    rng: u64,
    pub screens: Screens,
    resume_after_land: bool,
    lamp_nag: f32,
    lamp_stage: u8,
    pub lamp_reach: f32,
    lamp_fixed_t: f32,
    pub desk_moving: bool,
    desk_move_t: f32,
    desk_react_cd: f32,
    desk_said: bool,
    stretch_t: f32,
    knead: bool,
    trial: bool,
    trial_lamp: bool,
    spin: f32,
    spin_cx: f32,
    hunt: HuntStage,
    hunt_t: f32,
    hunt_dir: f32,
    hunt_home: f32,
    hunt_from: f32,
    pub mouse: Option<Mouse>,
    pub cannon: Option<Cannon>,
    cannon_stage: CannonStage,
    cannon_t: f32,
    cannon_from: f32,
    launched: bool,
    bounces: u32,
    tumble: f32,
}

pub const TRIALS: &[&str] = &[
    "Koşuşturma",
    "Kuyruk kovalama",
    "Fare avı",
    "Uyanınca gerinme",
    "Yatakta yoğurma",
    "Sınav ve kutlama",
    "Lambayı kendisi açma",
    "Mama bekleme",
    "Küsme",
    "Bayılıp uyuma",
    "Selamlama",
    "Top atışı",
];

fn is_dark(hour: u32) -> bool {
    hour >= 19 || hour < 7
}

pub fn act_name(a: Act) -> &'static str {
    match a {
        Act::Idle => "Takılıyor",
        Act::Study => "Ders çalışıyor",
        Act::PhoneAi => "Yapay zekaya soruyor",
        Act::Scroll => "Reels kaydırıyor",
        Act::Sleep => "Uyuyor",
        Act::DeskNap => "Masada uyuyakaldı",
        Act::FloorNap => "Yerde sızdı",
        Act::Game => "Oyun oynuyor",
        Act::Eat => "Mama yiyor",
        Act::Zoomies => "Çılgınlar gibi koşuyor",
        Act::Sulk => "Küstü",
        Act::Exam => "Sınavda!",
        Act::Celebrate => "Kutluyor",
        Act::Chase => "Lazeri kovalıyor",
        Act::Greet => "Seni selamlıyor",
        Act::Beg => "Mama bekliyor",
        Act::TailChase => "Kuyruğunu kovalıyor",
        Act::Hunt => "Fare avlıyor",
        Act::Cannon => "Top atışında",
    }
}

fn need_spot(a: Act) -> Spot {
    match a {
        Act::Study | Act::PhoneAi | Act::DeskNap | Act::Exam | Act::Game => Spot::Desk,
        Act::Sleep | Act::Scroll | Act::Sulk => Spot::Bed,
        Act::Eat | Act::Beg => Spot::Bowl,
        Act::Zoomies | Act::Chase => Spot::None,
        _ => Spot::None,
    }
}

fn free_roam(a: Act) -> bool {
    matches!(a, Act::Zoomies | Act::Chase)
}

fn romp(a: Act) -> bool {
    matches!(a, Act::Zoomies | Act::TailChase | Act::Hunt)
}

fn on_floor(a: Act) -> bool {
    matches!(a, Act::TailChase | Act::Hunt | Act::Cannon)
}

fn sleeping(a: Act) -> bool {
    matches!(a, Act::Sleep | Act::DeskNap | Act::FloorNap)
}

impl Sim {
    pub fn new(screens: Screens, scale: f32) -> Sim {
        let w = screens.mon_at(f32::MAX);
        let sx = w[2] - 170.0 * scale;
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(12345)
            | 1;
        let mut s = Sim {
            stats: Stats { happy: 75.0, energy: 85.0, study: 10.0, food: 80.0, level: 1 },
            act: Act::Greet,
            act_t: 0.0,
            act_dur: 3.0,
            body: Body::Ground,
            x: sx,
            y: w[3],
            vx: 0.0,
            vy: 0.0,
            rot: 0.0,
            rot_v: 0.0,
            facing: -1.0,
            spot: Spot::Desk,
            hop: None,
            walk_phase: 0.0,
            station_x: sx,
            bowl: 0.6,
            particles: Vec::new(),
            bubble: None,
            time: 0.0,
            blink_t: 0.0,
            blink_next: 2.0,
            dizzy: 0.0,
            land_t: 0.0,
            stretch_t: 0.0,
            knead: false,
            trial: false,
            trial_lamp: false,
            spin: 0.0,
            spin_cx: sx,
            hunt: HuntStage::Peek,
            hunt_t: 0.0,
            hunt_dir: -1.0,
            hunt_home: sx,
            hunt_from: sx,
            mouse: None,
            cannon: None,
            cannon_stage: CannonStage::Done,
            cannon_t: 0.0,
            cannon_from: sx,
            launched: false,
            bounces: 0,
            tumble: 0.0,
            held_t: 0.0,
            held_vel: (0.0, 0.0),
            held_prev: (0.0, 0.0),
            pet_t: 0.0,
            pets_recent: 0.0,
            head_px: (sx, w[3] - 80.0),
            chat_t: 0.0,
            decks: Vec::new(),
            pomodoro: None,
            lamp_override: None,
            furniture: Spot::Desk,
            swap_t: 0.0,
            hungry_nag: 0.0,
            starving_t: 0.0,
            music_prev: false,
            track_prev: None,
            game_prev: None,
            beat_t: 9.0,
            beat_side: 1.0,
            zoom_target: sx,
            laser: None,
            laser_pos: (0.0, 0.0),
            cap_t: 0.0,
            idle_kind: IdleKind::Look,
            wander: (0.0, 0.0),
            wander_t: 0.0,
            away: false,
            night_nag: 600.0,
            grade: false,
            hover_t: 0.0,
            hovering: false,
            stroke_acc: 0.0,
            last_cursor: (0.0, 0.0),
            phone_check: 0.0,
            scale,
            music: false,
            rng: seed,
            screens,
            resume_after_land: false,
            lamp_nag: 60.0,
            lamp_stage: 0,
            lamp_reach: 0.0,
            lamp_fixed_t: 0.0,
            desk_moving: false,
            desk_move_t: 0.0,
            desk_react_cd: 0.0,
            desk_said: false,
        };
        s.chat_t = 40.0 + s.rand() * 60.0;
        s
    }

    pub fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.rand()
    }
    fn pick(&mut self, lines: &'static [&'static str]) -> String {
        let n = lines.len();
        if n <= 1 {
            return lines.first().map_or(String::new(), |l| l.to_string());
        }
        let mut decks = std::mem::take(&mut self.decks);
        let i = match decks.iter().position(|d| std::ptr::eq(d.lines, lines) || d.lines == lines) {
            Some(i) => i,
            None => {
                decks.push(Deck { lines, order: Vec::with_capacity(n), pos: 0 });
                decks.len() - 1
            }
        };
        let d = &mut decks[i];
        if d.pos >= d.order.len() {
            let last = d.order.last().copied();
            d.order.clear();
            d.order.extend(0..n as u8);
            for k in (1..n).rev() {
                let j = ((self.rand() * (k + 1) as f32) as usize).min(k);
                d.order.swap(k, j);
            }
            if Some(d.order[0]) == last {
                d.order.swap(0, n - 1);
            }
            d.pos = 0;
        }
        let l = lines[d.order[d.pos] as usize];
        d.pos += 1;
        self.decks = decks;
        l.to_string()
    }
    pub fn say(&mut self, text: impl Into<String>, dur: f32) {
        self.bubble = Some(Bubble { text: text.into(), t: 0.0, dur, thought: false });
        self.chat_t = self.chat_t.max(60.0);
    }
    pub fn think(&mut self, text: impl Into<String>, dur: f32) {
        self.bubble = Some(Bubble { text: text.into(), t: 0.0, dur, thought: true });
    }
    fn say_pick(&mut self, lines: &'static [&'static str], dur: f32) {
        let l = self.pick(lines);
        self.say(l, dur);
    }
    fn think_pick(&mut self, lines: &'static [&'static str], dur: f32) {
        let l = self.pick(lines);
        self.think(l, dur);
    }

    pub fn station_ground(&self) -> f32 {
        self.screens.ground(self.station_x)
    }
    fn spot_x(&self, s: Spot) -> f32 {
        let u = match s {
            Spot::Desk => DESK_X,
            Spot::Bed => BED_X,
            Spot::Bowl => BOWL_X,
            Spot::None => 0.0,
        };
        self.station_x + u * self.scale
    }

    fn spawn(&mut self, kind: PKind, x: f32, y: f32, vx: f32, vy: f32, life: f32, col: [u8; 3]) {
        if self.particles.len() > 80 {
            self.particles.remove(0);
        }
        let rot = self.range(-30.0, 30.0);
        self.particles.push(Particle { kind, x, y, vx, vy, life: 0.0, max: life, rot, col });
    }

    fn hearts(&mut self, n: usize) {
        let s = self.scale;
        for _ in 0..n {
            let (hx, hy) = self.head_px;
            let vx = self.range(-30.0, 30.0) * s;
            let vy = self.range(-70.0, -45.0) * s;
            let ox = self.range(-14.0, 14.0) * s;
            self.spawn(PKind::Heart, hx + ox, hy - 22.0 * s, vx, vy, 1.4, [0; 3]);
        }
    }

    pub fn set_act(&mut self, a: Act, dur: f32) {
        if self.act == Act::Exam && a != Act::Celebrate {
            self.grade = false;
        }
        self.act = a;
        self.act_t = 0.0;
        self.act_dur = dur;
        self.knead = a == Act::Sleep;
        self.trial = false;
        self.mouse = None;
        self.hunt = HuntStage::Peek;
        self.hunt_t = 0.0;
        if a == Act::Idle {
            let r = self.rand();
            self.idle_kind = if r < 0.45 {
                IdleKind::Look
            } else if r < 0.8 {
                IdleKind::Groom
            } else {
                IdleKind::Yawn
            };
        }
    }

    pub fn animating(&self) -> bool {
        self.hop.is_some()
            || self.land_t > 0.0
            || self.dizzy > 0.0
            || self.swap_t > 0.0
            || self.lamp_reach > 0.0
            || self.stretch_t > 0.0
            || self.kneading()
            || self.cannon.is_some()
            || matches!(self.act, Act::Zoomies | Act::Chase | Act::TailChase | Act::Hunt | Act::Cannon)
    }

    fn kneading(&self) -> bool {
        self.knead && self.act == Act::Sleep && self.spot == Spot::Bed && self.act_t < KNEAD_DUR && self.body == Body::Ground && self.hop.is_none()
    }

    fn wake_stretch(&mut self) {
        if self.body == Body::Ground && self.hop.is_none() {
            self.stretch_t = STRETCH_DUR;
        }
    }

    pub fn rides_station(&self) -> bool {
        self.body == Body::Ground && (self.spot != Spot::None || matches!(self.hop, Some((_, t, false)) if t != Spot::None))
    }

    pub fn is_walking(&self) -> bool {
        if self.body != Body::Ground || self.hop.is_some() || self.land_t > 0.0 || self.dizzy > 0.0 || self.swap_t > 0.0 {
            return false;
        }
        if free_roam(self.act) {
            return (self.roam_target() - self.x).abs() > 3.0 * self.scale;
        }
        let need = need_spot(self.act);
        need != Spot::None && self.spot != need
    }

    fn roam_target(&self) -> f32 {
        match self.act {
            Act::Chase => self.laser_pos.0,
            _ => self.zoom_target,
        }
    }

    pub fn activity_text(&self) -> String {
        if self.body == Body::Held {
            return "Havada asılı!".into();
        }
        if self.body == Body::Air {
            return "Uçuyor!".into();
        }
        if self.is_walking() && !free_roam(self.act) {
            return match need_spot(self.act) {
                Spot::Desk => "Masasına gidiyor",
                Spot::Bed => "Yatağına gidiyor",
                Spot::Bowl => "Mama kabına gidiyor",
                Spot::None => "Yürüyor",
            }
            .into();
        }
        if self.act == Act::Study && self.pomodoro.is_some() {
            return "Pomodoro: odak modu".into();
        }
        if self.in_cannon() {
            return "Topun içinde, atışa hazır".into();
        }
        act_name(self.act).into()
    }

    pub fn lamp_on(&self, hour: u32) -> bool {
        self.lamp_override.unwrap_or(is_dark(hour))
    }

    fn set_lamp(&mut self, on: bool, hour: u32) {
        self.lamp_override = if on == is_dark(hour) { None } else { Some(on) };
    }

    pub fn toggle_lamp(&mut self, hour: u32) {
        let on = !self.lamp_on(hour);
        self.set_lamp(on, hour);
        self.lamp_reach = 0.0;
        if !is_dark(hour) {
            return;
        }
        let awake = !sleeping(self.act) && self.body == Body::Ground && self.furniture == Spot::Desk;
        if on {
            if self.lamp_stage > 0 && awake {
                self.say_pick(LAMP_THANKS, 2.5);
            }
            self.lamp_stage = 0;
        } else {
            self.lamp_stage = 0;
            self.lamp_nag = 60.0;
            if awake {
                if self.lamp_fixed_t > 0.0 {
                    self.say_pick(LAMP_AGAIN, 2.8);
                    self.stats.happy = (self.stats.happy - 2.0).max(0.0);
                } else {
                    self.say_pick(LAMP_OFF, 2.8);
                }
            }
        }
    }

    fn lamp_watch(&mut self, hour: u32, dt: f32) {
        self.lamp_fixed_t = (self.lamp_fixed_t - dt).max(0.0);
        if self.lamp_reach > 0.0 {
            let before = self.lamp_reach;
            self.lamp_reach = (self.lamp_reach - dt).max(0.0);
            if before > 0.7 && self.lamp_reach <= 0.7 {
                self.set_lamp(true, hour);
                let s = self.scale;
                let (lx, ly) = (self.station_x + 60.0 * s, self.station_ground() - 112.0 * s);
                self.spawn(PKind::Bang, lx, ly, 0.0, -30.0 * s, 0.8, [0; 3]);
            }
            return;
        }
        if self.trial_lamp {
            if self.spot == Spot::Desk && self.furniture == Spot::Desk && self.body == Body::Ground && self.hop.is_none() {
                self.trial_lamp = false;
                self.say("Of! Tamam, kendim açarım!", 3.0);
                self.lamp_reach = 1.6;
            }
            return;
        }
        if !is_dark(hour) || self.lamp_on(hour) {
            self.lamp_stage = 0;
            self.lamp_nag = self.lamp_nag.max(60.0);
            return;
        }
        if self.spot != Spot::Desk || self.furniture != Spot::Desk || sleeping(self.act) || self.body != Body::Ground {
            return;
        }
        self.lamp_nag -= dt;
        if self.lamp_nag > 0.0 || self.bubble.is_some() {
            return;
        }
        match self.lamp_stage {
            0 => {
                self.say_pick(LAMP_ASK, 3.5);
                self.lamp_stage = 1;
                self.lamp_nag = 90.0;
            }
            1 => {
                self.say("Hâlâ karanlık... Lütfen lambayı aç!", 3.5);
                self.stats.happy = (self.stats.happy - 2.0).max(0.0);
                self.lamp_stage = 2;
                self.lamp_nag = 60.0;
            }
            _ => {
                self.say("Of! Tamam, kendim açarım!", 3.0);
                self.stats.happy = (self.stats.happy - 3.0).max(0.0);
                self.lamp_stage = 0;
                self.lamp_nag = 60.0;
                self.lamp_reach = 1.6;
                self.lamp_fixed_t = 600.0;
            }
        }
    }

    pub fn desk_grabbed(&mut self) {
        self.desk_moving = true;
        self.desk_move_t = 0.0;
        self.desk_said = false;
        if sleeping(self.act) || self.body != Body::Ground || self.desk_react_cd > 0.0 {
            return;
        }
        self.desk_react_cd = 25.0;
        self.desk_said = true;
        if self.rides_station() {
            self.say_pick(DESK_MOVE, 2.5);
        } else {
            self.say_pick(DESK_CHASE, 2.5);
        }
    }

    pub fn desk_dropped(&mut self) {
        if !self.desk_moving {
            return;
        }
        self.desk_moving = false;
        self.stroke_acc = 0.0;
        if self.desk_said && self.desk_move_t > 0.8 && self.rides_station() && !sleeping(self.act) && self.rand() < 0.6 {
            self.say_pick(DESK_LAND, 2.5);
        }
        self.desk_said = false;
    }

    pub fn pet(&mut self) {
        self.pets_recent += 1.0;
        if self.body != Body::Ground || self.in_cannon() {
            return;
        }
        match self.act {
            Act::Scroll => {
                self.say_pick(SCROLL_END, 3.5);
                self.choose_after_phone();
                return;
            }
            Act::PhoneAi => {
                self.say_pick(AI_CAUGHT, 3.0);
                let d = self.range(150.0, 300.0);
                self.set_act(Act::Study, d);
                return;
            }
            _ => {}
        }
        if self.pets_recent > 9.0 {
            if self.bubble.is_none() {
                self.say_pick(PET_ENOUGH, 2.5);
            }
            return;
        }
        let gain = if self.act == Act::Sulk { 8.0 } else { 4.0 } / (1.0 + self.pets_recent * 0.15);
        self.stats.happy = (self.stats.happy + gain).min(100.0);
        self.pet_t = 1.3;
        self.hearts(if sleeping(self.act) { 1 } else { 2 });
        if self.rand() < 0.2 && self.bubble.is_none() && !sleeping(self.act) {
            self.say_pick(PET_LINES, 2.0);
        }
        if self.act == Act::Sulk && self.stats.happy > 25.0 {
            self.say_pick(FORGIVE, 3.0);
            self.set_act(Act::Idle, 20.0);
        }
    }

    pub fn feed(&mut self) {
        self.bowl = 1.0;
        if self.stats.food > 85.0 {
            if !sleeping(self.act) {
                self.say("Teşekkürler! Sonra yerim, tokum şimdi.", 3.0);
            }
        } else if !sleeping(self.act) && !matches!(self.act, Act::Exam | Act::Celebrate | Act::Game | Act::Cannon) {
            self.say_pick(FEED_THANKS, 2.5);
            self.set_act(Act::Eat, 30.0);
        }
    }

    pub fn order_study(&mut self) {
        if self.stats.happy < 15.0 {
            self.say("Moralim yok... önce biraz sev beni.", 3.0);
            return;
        }
        if self.stats.energy < 10.0 {
            self.say("Çok uykum var... gözlerim kapanıyor.", 3.0);
            return;
        }
        self.say_pick(STUDY_ORDER, 2.5);
        let d = self.range(240.0, 420.0);
        self.set_act(Act::Study, d);
    }

    pub fn order_sleep(&mut self) {
        if sleeping(self.act) {
            let slept = self.act_t > 1.0;
            self.say_pick(WAKE_ORDER, 2.2);
            self.set_act(Act::Idle, 15.0);
            if slept {
                self.wake_stretch();
            }
        } else {
            self.say_pick(SLEEP_ORDER, 2.5);
            self.set_act(Act::Sleep, 120.0);
        }
    }

    pub fn start_pomodoro(&mut self) {
        self.pomodoro = Some(25.0 * 60.0);
        self.say_pick(POMO_START, 3.5);
        self.set_act(Act::Study, 25.0 * 60.0 + 5.0);
    }
    pub fn stop_pomodoro(&mut self) {
        self.pomodoro = None;
        self.say_pick(POMO_STOP, 2.5);
        self.set_act(Act::Idle, 30.0);
    }

    pub fn start_laser(&mut self) {
        self.laser = Some(25.0);
        if !sleeping(self.act) || self.stats.energy > 15.0 {
            self.say_pick(LASER_START, 2.5);
            self.set_act(Act::Chase, 25.0);
        }
    }

    pub fn stop_laser(&mut self) {
        self.laser = None;
        if self.act == Act::Chase {
            self.say_pick(LASER_GONE, 2.5);
            self.set_act(Act::Idle, 10.0);
        }
    }

    pub fn update(&mut self, env: &Env) {
        let dt = env.dt.min(0.1);
        self.scale = env.scale;
        let s = self.scale;
        self.time += dt;
        self.music = env.music;

        self.blink_t += dt;
        if self.blink_t > self.blink_next {
            self.blink_t = 0.0;
            self.blink_next = self.range(2.0, 6.0);
        }

        self.pet_t = (self.pet_t - dt).max(0.0);
        self.pets_recent = (self.pets_recent - dt * 0.12).max(0.0);
        self.cap_t = (self.cap_t - dt).max(0.0);
        if let Some(b) = &mut self.bubble {
            b.t += dt;
            if b.t > b.dur {
                self.bubble = None;
            }
        }

        let (hx, hy) = self.head_px;
        let dxc = env.cursor.0 - hx;
        let dyc = env.cursor.1 - (hy + 20.0 * s);
        let over = dxc.abs() < 42.0 * s && dyc.abs() < 48.0 * s && self.body == Body::Ground && !self.desk_moving && !self.in_cannon();
        let moved = ((env.cursor.0 - self.last_cursor.0).powi(2) + (env.cursor.1 - self.last_cursor.1).powi(2)).sqrt();
        self.last_cursor = env.cursor;
        if over {
            self.hover_t += dt;
            self.stroke_acc += moved;
            if self.stroke_acc > 420.0 * s {
                self.stroke_acc = 0.0;
                self.pet();
            }
        } else {
            self.hover_t = 0.0;
            self.stroke_acc = (self.stroke_acc - dt * 200.0 * s).max(0.0);
        }
        self.hovering = self.hover_t > 0.45;

        self.env_reactions(env);
        self.lamp_watch(env.hour, dt);
        self.desk_react_cd = (self.desk_react_cd - dt).max(0.0);
        if self.desk_moving {
            self.desk_move_t += dt;
        }

        match self.body {
            Body::Held => {
                self.held_t += dt;
                if self.held_t > 4.0 && self.bubble.is_none() && self.rand() < dt * 0.5 {
                    self.say_pick(HELD_LINES, 2.0);
                }
                let target = (self.held_vel.0 * 0.028 / s).clamp(-42.0, 42.0) + (self.time * 2.3).sin() * 2.5;
                self.rot_v += ((target - self.rot) * 34.0 - self.rot_v * 2.4) * dt;
                self.rot = (self.rot + self.rot_v * dt).clamp(-80.0, 80.0);
            }
            Body::Air => self.update_air(dt),
            Body::Ground => self.update_ground(env, dt),
        }

        self.update_stats(env, dt);
        self.update_particles(dt);
        if let Some(l) = &mut self.laser {
            *l -= dt;
            if *l <= 0.0 {
                self.laser = None;
                if self.act == Act::Chase {
                    self.say_pick(LASER_GONE, 2.5);
                    self.set_act(Act::Idle, 10.0);
                }
            }
        }
        self.laser_pos = env.cursor;
        self.update_cannon(env, dt);
    }

    fn env_reactions(&mut self, env: &Env) {
        if env.music && !self.music_prev && !sleeping(self.act) {
            let t = env.track.clone().unwrap_or_default();
            if t.is_empty() {
                self.say("♪ Müzik! Kulaklığımı takayım.", 3.0);
            } else {
                self.say(format!("♪ {}", t), 3.5);
            }
        } else if env.music && env.track.is_some() && env.track != self.track_prev && self.music_prev && !sleeping(self.act) {
            if let Some(t) = &env.track {
                self.say(format!("♪ {}", t), 3.0);
            }
        }
        self.music_prev = env.music;
        self.track_prev = env.track.clone();
        if env.beat {
            self.beat_t = 0.0;
            self.beat_side = -self.beat_side;
            if env.music && !sleeping(self.act) && self.rand() < 0.22 {
                let (hx, hy) = self.head_px;
                let s = self.scale;
                let cols = [[255, 120, 170], [120, 170, 255], [140, 210, 140], [250, 180, 80]];
                let c = cols[(self.rand() * 4.0) as usize % 4];
                let side = if self.rand() < 0.5 { -1.0 } else { 1.0 };
                let vx = side * self.range(15.0, 35.0) * s;
                self.spawn(PKind::Note, hx + side * 34.0 * s, hy - 10.0 * s, vx, -40.0 * s, 1.8, c);
            }
        }
        self.beat_t += env.dt;

        if env.game != self.game_prev {
            if env.game.is_none() && self.act == Act::Game {
                self.say_pick(GAME_END, 3.0);
                self.set_act(Act::Idle, 20.0);
            }
            self.game_prev = env.game.clone();
        }

        if env.user_idle > 600.0 {
            self.away = true;
        } else if self.away && env.user_idle < 2.0 {
            self.away = false;
            if !sleeping(self.act) && self.body == Body::Ground {
                self.say_pick(GREET_BACK, 3.0);
                if matches!(self.act, Act::Idle | Act::Study) {
                    self.set_act(Act::Greet, 2.8);
                }
            }
        }

        self.night_nag -= env.dt;
        if env.hour < 5 && self.night_nag <= 0.0 && !sleeping(self.act) && self.bubble.is_none() && env.user_idle < 60.0 {
            self.night_nag = 45.0 * 60.0;
            self.say_pick(NIGHT_NAG, 4.0);
        }
    }

    fn update_ground(&mut self, env: &Env, dt: f32) {
        let s = self.scale;
        let gy = self.screens.ground(self.x);
        self.y = gy;
        if self.land_t > 0.0 {
            self.land_t -= dt;
            return;
        }
        if self.dizzy > 0.0 {
            self.dizzy -= dt;
            return;
        }
        if self.swap_t > 0.0 {
            self.swap_t = (self.swap_t - dt).max(0.0);
            return;
        }
        if let Some((t, target, leaving)) = &mut self.hop {
            *t += dt;
            let dur = 0.42;
            if *t >= dur * 0.5 {
                self.spot = if *leaving { Spot::None } else { *target };
            }
            if *t >= dur {
                self.hop = None;
            }
            return;
        }
        if self.spot != Spot::None && (self.x - self.spot_x(self.spot)).abs() > 2.0 * s {
            self.spot = Spot::None;
        }
        if self.stretch_t > 0.0 {
            self.stretch_t -= dt;
            return;
        }

        self.forced_transitions(env);

        let need = need_spot(self.act);
        if on_floor(self.act) && self.spot != Spot::None {
            self.hop = Some((0.0, Spot::None, true));
            return;
        }
        if free_roam(self.act) {
            if self.spot != Spot::None {
                self.hop = Some((0.0, Spot::None, true));
                return;
            }
            let (l, r, _) = self.screens.bounds();
            let mon = self.screens.mon_at(self.x);
            if self.act == Act::Zoomies && (self.zoom_target - self.x).abs() < 6.0 * s {
                let a = mon[0].max(l) + 60.0 * s;
                let b = mon[2].min(r) - 60.0 * s;
                self.zoom_target = self.range(a, b.max(a + 1.0));
            }
            let target = self.roam_target().clamp(mon[0] + 40.0 * s, mon[2] - 40.0 * s);
            let speed = if self.act == Act::Chase { 330.0 } else { 300.0 } * s;
            self.walk_toward(target, speed, dt);
        } else if need != Spot::None && self.spot != need {
            if self.spot != Spot::None {
                self.hop = Some((0.0, Spot::None, true));
                return;
            }
            let tx = self.spot_x(need);
            if self.walk_toward(tx, 78.0 * s, dt) {
                if need == Spot::Bowl {
                    self.spot = Spot::Bowl;
                } else if self.furniture != need {
                    self.furniture = need;
                    self.swap_t = SWAP_DUR;
                } else {
                    self.hop = Some((0.0, need, false));
                }
            }
            return;
        }

        self.act_t += dt;
        self.run_activity(env, dt);
        if self.act_t >= self.act_dur {
            self.finish_act();
        }

        self.chat_t -= dt;
        if self.chat_t <= 0.0 {
            self.chat_t = self.range(150.0, 320.0);
            if self.bubble.is_none() {
                self.chatter();
            }
        }
    }

    fn walk_toward(&mut self, tx: f32, speed: f32, dt: f32) -> bool {
        let dx = tx - self.x;
        if dx.abs() <= speed * dt + 0.5 {
            self.x = tx;
            return true;
        }
        self.facing = dx.signum();
        self.x += dx.signum() * speed * dt;
        let stride = if speed > 200.0 * self.scale { 34.0 } else { 26.0 } * self.scale;
        self.walk_phase += speed * dt / stride * 2.0;
        false
    }

    fn forced_transitions(&mut self, env: &Env) {
        let st = self.stats;
        if matches!(self.act, Act::Exam | Act::Celebrate | Act::Cannon) {
            return;
        }
        if let Some(g) = &env.game {
            if self.act != Act::Game && !(sleeping(self.act) && st.energy < 8.0) {
                let g = g.clone();
                let l = self.pick(GAME_START).replace("{}", &g);
                self.say(l, 3.5);
                self.set_act(Act::Game, 1e9);
                return;
            }
        }
        if st.energy <= 0.5 && !sleeping(self.act) {
            self.say("Zzz...", 1.5);
            let a = match self.spot {
                Spot::Desk => Act::DeskNap,
                Spot::Bed => Act::Sleep,
                _ => Act::FloorNap,
            };
            self.set_act(a, 1e9);
            self.knead = false;
            return;
        }
        if st.happy <= 0.5
            && !matches!(self.act, Act::Sulk | Act::Game | Act::Eat | Act::Chase)
            && !romp(self.act)
            && !sleeping(self.act)
        {
            self.say_pick(SULK_LINES, 3.5);
            self.set_act(Act::Sulk, 1e9);
            return;
        }
        if st.happy >= 99.5
            && st.energy > 20.0
            && !matches!(self.act, Act::Game | Act::Chase)
            && !romp(self.act)
            && !sleeping(self.act)
        {
            let r = self.rand();
            let a = if r < 1.0 / 3.0 {
                Act::Zoomies
            } else if r < 2.0 / 3.0 {
                Act::TailChase
            } else {
                Act::Hunt
            };
            self.romp(a);
            return;
        }
        if st.study >= 100.0 && matches!(self.act, Act::Study | Act::PhoneAi) && self.spot == Spot::Desk {
            self.say("Sınav zamanı! Çok heyecanlıyım...", 3.0);
            self.set_act(Act::Exam, 8.0);
            return;
        }
        if st.food < 20.0
            && self.bowl > 0.05
            && !matches!(self.act, Act::Eat | Act::Game | Act::Chase)
            && !romp(self.act)
            && !sleeping(self.act)
        {
            self.say_pick(EAT_GO, 2.5);
            self.set_act(Act::Eat, 30.0);
            return;
        }
        if st.food < 20.0 && self.bowl < 0.05 && self.act == Act::Idle {
            self.think("Karnım guruldadı...", 2.5);
            let d = self.range(60.0, 120.0);
            self.set_act(Act::Beg, d);
        }
    }

    fn run_activity(&mut self, env: &Env, dt: f32) {
        let s = self.scale;
        let (hx, hy) = self.head_px;
        match self.act {
            Act::Study => {
                if let Some(p) = &mut self.pomodoro {
                    *p -= dt;
                    if *p <= 0.0 {
                        self.pomodoro = None;
                        self.say_pick(POMO_DONE, 3.5);
                        self.stats.happy = (self.stats.happy + 10.0).min(100.0);
                        self.set_act(Act::Celebrate, 4.0);
                        return;
                    }
                } else {
                    self.phone_check += dt;
                    if self.phone_check > 50.0 {
                        self.phone_check = 0.0;
                        if self.rand() < 0.17 && self.act_t > 30.0 {
                            self.say_pick(AI_START, 2.8);
                            let d = self.range(70.0, 120.0);
                            self.set_act(Act::PhoneAi, d);
                        }
                    }
                }
            }
            Act::PhoneAi => {
                let split = self.act_dur * 0.45;
                if self.act_t - dt < split && self.act_t >= split {
                    self.say_pick(AI_WRONG, 3.0);
                    for i in 0..3 {
                        let ox = (i as f32 - 1.0) * 14.0 * s;
                        self.spawn(PKind::Question, hx + ox, hy - 30.0 * s, ox * 0.5, -35.0 * s, 1.6, [0; 3]);
                    }
                } else if self.act_t - dt < 4.0 && self.act_t >= 4.0 && self.bubble.is_none() {
                    self.think_pick(AI_GOOD, 2.5);
                }
            }
            Act::Scroll => {
                let t = self.act_t;
                if (t % 2.2) < dt && t < self.act_dur * 0.6 {
                    let vx = self.range(-12.0, 12.0) * s;
                    self.spawn(PKind::Heart, hx + 4.0 * s, hy + 10.0 * s, vx, -45.0 * s, 1.0, [0; 3]);
                }
                if (t - dt) < self.act_dur * 0.45 && t >= self.act_dur * 0.45 && self.bubble.is_none() {
                    self.think_pick(SCROLL_MID, 2.5);
                }
            }
            Act::Sleep | Act::DeskNap | Act::FloorNap => {
                if self.kneading() {
                    if self.act_t <= dt && self.bubble.is_none() && self.rand() < 0.5 {
                        self.think("Prrr... prrr...", 2.0);
                    }
                    return;
                }
                if (self.act_t % 1.7) < dt {
                    self.spawn(PKind::Zee, hx + 26.0 * s, hy - 16.0 * s, 16.0 * s, -26.0 * s, 2.4, [0; 3]);
                }
                let wake = match self.act {
                    Act::Sleep => 97.0,
                    Act::DeskNap => 65.0,
                    _ => 55.0,
                };
                if (self.stats.energy >= wake && self.act_t > 30.0) || (self.trial && self.act_t > 8.0) {
                    match self.act {
                        Act::DeskNap => {
                            self.say_pick(WAKE_DESK, 3.5);
                            if !self.trial {
                                self.stats.happy = (self.stats.happy - 3.0).max(0.0);
                            }
                        }
                        _ => {
                            if (6..12).contains(&env.hour) {
                                self.say_pick(WAKE_MORNING, 3.0);
                            } else {
                                self.say_pick(WAKE_LINES, 3.0);
                            }
                        }
                    }
                    self.set_act(Act::Idle, 12.0);
                    self.wake_stretch();
                }
            }
            Act::Eat => {
                if self.bowl <= 0.01 || self.stats.food >= 99.0 {
                    if self.bowl <= 0.01 && self.stats.food < 60.0 {
                        self.say_pick(EAT_MORE, 2.5);
                        let d = self.range(60.0, 120.0);
                        self.set_act(Act::Beg, d);
                    } else {
                        self.say_pick(EAT_FULL, 2.2);
                        self.set_act(Act::Idle, 15.0);
                    }
                } else {
                    let take = (dt * 0.09).min(self.bowl);
                    self.bowl -= take;
                    self.stats.food = (self.stats.food + take * 50.0).min(100.0);
                    if self.rand() < dt * 3.0 {
                        let vx = self.range(-30.0, 30.0) * s;
                        self.spawn(PKind::Dust, hx, hy + 30.0 * s, vx, -20.0 * s, 0.4, [0; 3]);
                    }
                }
            }
            Act::Game => {
                if env.game.is_none() {
                    self.set_act(Act::Idle, 15.0);
                }
            }
            Act::Beg => {
                if self.trial {
                    if (self.act_t - dt < 2.0 && self.act_t >= 2.0) || (self.act_t - dt < 10.0 && self.act_t >= 10.0) {
                        self.say_pick(BEG_LINES, 2.5);
                    }
                } else if self.bowl > 0.05 {
                    self.set_act(Act::Eat, 30.0);
                } else if self.stats.food >= 50.0 {
                    self.set_act(Act::Idle, 15.0);
                } else if [2.0, 40.0, 80.0].iter().any(|&m| self.act_t - dt < m && self.act_t >= m) && self.bubble.is_none() {
                    self.say_pick(BEG_LINES, 2.5);
                }
            }
            Act::Sulk => {
                if !self.trial && self.stats.happy > 30.0 {
                    self.say_pick(SULK_OVER, 2.5);
                    self.set_act(Act::Idle, 15.0);
                }
            }
            Act::Exam => {
                if (self.act_t % 1.4) < dt {
                    self.spawn(PKind::Drop, hx + 24.0 * s, hy - 8.0 * s, 8.0 * s, 20.0 * s, 0.9, [0; 3]);
                }
            }
            Act::Celebrate => {
                if self.rand() < dt * 18.0 && self.cap_t > 0.0 {
                    let cols = [[255, 99, 132], [255, 205, 86], [75, 192, 192], [153, 102, 255], [255, 159, 64]];
                    let c = cols[(self.rand() * 5.0) as usize % 5];
                    let ox = self.range(-60.0, 60.0) * s;
                    let vx = self.range(-40.0, 40.0) * s;
                    self.spawn(PKind::Confetti, hx + ox, hy - 70.0 * s, vx, 40.0 * s, 2.2, c);
                }
            }
            Act::TailChase => self.run_tail(dt),
            Act::Hunt => self.run_hunt(dt),
            Act::Cannon => self.run_cannon(dt),
            Act::Idle => {
                self.wander_t -= dt;
                if self.wander_t <= 0.0 {
                    self.wander_t = self.range(0.8, 2.5);
                    self.wander = (self.range(-1.0, 1.0), self.range(-0.5, 0.6));
                }
            }
            _ => {}
        }
    }

    fn choose_after_phone(&mut self) {
        if self.stats.energy > 25.0 && self.stats.happy > 15.0 {
            let d = self.range(150.0, 300.0);
            self.set_act(Act::Study, d);
        } else {
            self.set_act(Act::Idle, 20.0);
        }
    }

    pub fn try_trial(&mut self, i: usize) {
        if self.body != Body::Ground {
            return;
        }
        self.trial_lamp = false;
        match i {
            0 => self.romp(Act::Zoomies),
            1 => self.romp(Act::TailChase),
            2 => self.romp(Act::Hunt),
            3 => {
                self.say_pick(WAKE_ORDER, 2.2);
                self.set_act(Act::Idle, 15.0);
                self.wake_stretch();
            }
            4 => {
                self.say_pick(SLEEP_ORDER, 2.5);
                self.set_act(Act::Sleep, 1e9);
            }
            5 => {
                self.say("Sınav zamanı! Çok heyecanlıyım...", 3.0);
                self.set_act(Act::Exam, 8.0);
            }
            6 => {
                self.lamp_override = Some(false);
                self.lamp_reach = 0.0;
                self.trial_lamp = true;
                if !matches!(self.act, Act::Study | Act::PhoneAi | Act::Exam | Act::Game) {
                    self.set_act(Act::Study, 300.0);
                }
            }
            7 => {
                self.think("Karnım guruldadı...", 2.5);
                self.set_act(Act::Beg, 20.0);
            }
            8 => {
                self.say_pick(SULK_LINES, 3.5);
                self.set_act(Act::Sulk, 12.0);
            }
            9 => {
                self.say("Zzz...", 1.5);
                let a = match self.spot {
                    Spot::Desk => Act::DeskNap,
                    Spot::Bed => Act::Sleep,
                    _ => Act::FloorNap,
                };
                self.set_act(a, 1e9);
                self.knead = false;
            }
            10 => {
                self.say_pick(GREET_BACK, 3.0);
                self.set_act(Act::Greet, 2.8);
            }
            11 => self.start_cannon(),
            _ => return,
        }
        if (3..=10).contains(&i) || (i == 11 && self.act == Act::Cannon) {
            self.trial = true;
        }
    }

    fn finish_act(&mut self) {
        match self.act {
            Act::PhoneAi => {
                self.say_pick(AI_END, 3.0);
                self.choose_after_phone();
                return;
            }
            Act::Scroll => {
                self.say_pick(SCROLL_END, 3.5);
                self.choose_after_phone();
                return;
            }
            Act::Exam => {
                let l = if self.trial {
                    self.cap_t = 20.0;
                    self.stats.level + 1
                } else {
                    self.stats.level += 1;
                    self.stats.study = 0.0;
                    self.stats.happy = (self.stats.happy + 25.0).min(100.0);
                    self.cap_t = 150.0;
                    self.stats.level
                };
                self.grade = true;
                self.say(format!("Sınavı geçtim!! Artık {}. sınıfım!", l), 5.0);
                self.set_act(Act::Celebrate, 7.0);
                return;
            }
            Act::Celebrate => {
                self.grade = false;
            }
            Act::Zoomies => {
                self.stats.happy = self.stats.happy.min(85.0);
                self.say_pick(ZOOM_END, 2.5);
            }
            Act::TailChase => {
                self.stats.happy = self.stats.happy.min(85.0);
                self.say_pick(TAIL_DIZZY, 2.8);
                self.dizzy = 1.8;
            }
            Act::Hunt => {
                self.stats.happy = self.stats.happy.min(85.0);
            }
            _ => {}
        }
        let a = self.choose_next();
        let d = match a {
            Act::Study => self.range(180.0, 420.0),
            Act::Scroll => self.range(150.0, 330.0) * 1.6,
            Act::Sleep => 1e9,
            Act::Idle => self.range(15.0, 45.0),
            Act::Eat => 30.0,
            Act::Beg => self.range(60.0, 120.0),
            _ => 30.0,
        };
        if a == Act::Scroll {
            self.think_pick(SCROLL_START, 2.5);
        }
        if a == Act::Sleep && self.bubble.is_none() {
            self.think_pick(NAP_START, 2.2);
        }
        self.set_act(a, d);
    }

    fn choose_next(&mut self) -> Act {
        let st = self.stats;
        let e = st.energy / 100.0;
        let h = st.happy / 100.0;
        let mut opts: Vec<(Act, f32)> = Vec::new();
        if st.energy > 22.0 && st.happy > 15.0 {
            opts.push((Act::Study, 4.0 * e.sqrt() * (0.35 + h)));
        }
        opts.push((Act::Scroll, 0.7 + 2.2 * (1.0 - h) + if st.energy < 50.0 { 0.8 } else { 0.0 }));
        if st.energy < 35.0 {
            opts.push((Act::Sleep, (35.0 - st.energy) / 4.0));
        } else if st.energy < 60.0 {
            opts.push((Act::Sleep, 0.3));
        }
        opts.push((Act::Idle, 1.2));
        if st.food < 55.0 && self.bowl > 0.05 {
            opts.push((Act::Eat, 3.5));
        }
        if st.food < 45.0 && self.bowl < 0.05 {
            opts.push((Act::Beg, 2.0 + (45.0 - st.food) / 8.0));
        }
        let total: f32 = opts.iter().map(|o| o.1).sum();
        let mut r = self.rand() * total;
        for (a, w) in &opts {
            if r < *w {
                return *a;
            }
            r -= w;
        }
        Act::Idle
    }

    fn chatter(&mut self) {
        match self.act {
            Act::Study => {
                if self.stats.energy < 30.0 {
                    self.think_pick(STUDY_TIRED, 3.0)
                } else {
                    self.think_pick(STUDY_LINES, 3.0)
                }
            }
            Act::Game => self.say_pick(GAME_MID, 2.5),
            Act::Sulk => self.think_pick(SULK_LINES, 3.0),
            Act::Beg => self.say_pick(BEG_LINES, 2.5),
            Act::Idle => {
                if self.stats.food < 25.0 && self.bowl < 0.05 {
                    self.say_pick(IDLE_HUNGRY, 3.5);
                } else {
                    self.say_pick(IDLE_LINES, 2.5)
                }
            }
            _ => {}
        }
    }

    fn update_stats(&mut self, env: &Env, dt: f32) {
        let m = dt / 60.0;
        let mut dh = 0.0;
        let mut de = -0.15;
        let mut dd = 0.0;
        let df = -0.33;
        let performing = self.body == Body::Ground && !self.is_walking() && self.hop.is_none();
        if performing {
            match self.act {
                Act::Idle | Act::Greet => {
                    dh += 0.25;
                }
                Act::Study => {
                    let mul = if self.pomodoro.is_some() { 1.5 } else { 1.0 } * if env.music { 1.12 } else { 1.0 };
                    dh -= if env.music { 0.45 } else { 1.0 };
                    de -= 1.3;
                    dd += 1.2 * mul;
                }
                Act::PhoneAi => {
                    if self.act_t < self.act_dur * 0.45 {
                        dd += 2.8;
                        dh -= 0.1;
                    } else {
                        dd -= 1.9;
                        dh -= 0.8;
                    }
                    de -= 0.9;
                }
                Act::Scroll => {
                    let t = self.act_t / 60.0;
                    dh += if t < 2.0 {
                        3.0
                    } else if t < 5.0 {
                        0.7
                    } else {
                        -1.0
                    };
                    de -= 1.1;
                    dd -= 0.1;
                }
                Act::Sleep => {
                    de += 6.5;
                    dh += 0.3;
                }
                Act::DeskNap => de += 3.5,
                Act::FloorNap => de += 4.0,
                Act::Game => {
                    dh += 2.6;
                    de -= 1.5;
                }
                Act::Eat => dh += 2.0,
                Act::Zoomies | Act::TailChase | Act::Hunt => de -= 6.0,
                Act::Sulk => {
                    dh += 0.7;
                    de += 0.4;
                }
                Act::Chase => {
                    dh += 5.0;
                    de -= 3.0;
                }
                _ => {}
            }
        } else if self.is_walking() {
            de -= 0.3;
        }
        if env.music && !sleeping(self.act) {
            dh += 0.25;
        }
        if env.hour < 6 && de < 0.0 {
            de *= 1.4;
        }
        if self.stats.food < 20.0 {
            dh -= 0.6;
        }
        if self.stats.energy < 20.0 && !sleeping(self.act) {
            dh -= 0.3;
        }
        let st = &mut self.stats;
        st.happy = (st.happy + dh * m).clamp(0.0, 100.0);
        st.energy = (st.energy + de * m).clamp(0.0, 100.0);
        st.study = (st.study + dd * m).clamp(0.0, 100.0);
        st.food = (st.food + df * m).clamp(0.0, 100.0);

        if self.stats.food < 15.0 && self.bowl < 0.05 {
            self.hungry_nag -= dt;
            if self.hungry_nag <= 0.0 && !sleeping(self.act) && self.body == Body::Ground {
                self.hungry_nag = 8.0 * 60.0;
                self.say_pick(HUNGRY_NAG, 4.0);
            }
        }
        if self.stats.food <= 0.0 {
            self.starving_t += dt;
            if self.starving_t > 20.0 * 60.0 {
                self.starving_t = 0.0;
                self.stats.food = 25.0;
                if !sleeping(self.act) {
                    self.say("Çekmecedeki gizli atıştırmalığımı buldum!", 3.5);
                }
            }
        } else {
            self.starving_t = 0.0;
        }
    }

    fn update_particles(&mut self, dt: f32) {
        let s = self.scale;
        for p in &mut self.particles {
            p.life += dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            match p.kind {
                PKind::Confetti => {
                    p.vx *= 1.0 - dt;
                    p.rot += 300.0 * dt;
                    p.x += (p.life * 6.0 + p.rot * 0.01).sin() * 20.0 * s * dt;
                }
                PKind::Dust => {
                    p.vx *= 1.0 - 3.0 * dt;
                    p.vy *= 1.0 - 3.0 * dt;
                }
                PKind::Drop => p.vy += 60.0 * s * dt,
                PKind::Zee | PKind::Note | PKind::Heart => {
                    p.x += (p.life * 3.0).sin() * 12.0 * s * dt;
                }
                _ => {}
            }
        }
        self.particles.retain(|p| p.life < p.max);
    }

    pub fn timer_secs(&self) -> Option<u32> {
        self.pomodoro.map(|p| p.max(0.0) as u32)
    }
}

#[cfg(test)]
mod tests;
