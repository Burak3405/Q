use super::*;

impl Sim {
    pub fn romp(&mut self, a: Act) {
        match a {
            Act::TailChase => {
                self.think_pick(TAIL_START, 2.5);
                self.set_act(Act::TailChase, TC_DUR);
            }
            Act::Hunt => self.set_act(Act::Hunt, 1e9),
            _ => {
                self.say_pick(ZOOM_START, 2.5);
                self.zoom_target = self.x;
                let d = self.range(8.0, 12.0);
                self.set_act(Act::Zoomies, d);
            }
        }
    }

    pub(super) fn run_tail(&mut self, dt: f32) {
        let s = self.scale;
        let t = self.act_t;
        let prev = t - dt;
        if prev < 0.3 && t >= 0.3 {
            let (hx, hy) = self.head_px;
            self.spawn(PKind::Bang, hx + 26.0 * s, hy - 30.0 * s, 0.0, -30.0 * s, 0.8, [0; 3]);
        }
        if prev < TC_LOOK && t >= TC_LOOK {
            self.spin_cx = self.x;
            self.spin = if self.facing >= 0.0 { 0.0 } else { std::f32::consts::PI };
        }
        if t >= TC_SPIN && t < TC_CAUGHT {
            let u = t - TC_SPIN;
            let w = 14.0 * (u / 0.8).min(1.0) * ((TC_CAUGHT - t) / 0.6).clamp(0.2, 1.0);
            self.spin += w * dt;
            self.x = self.spin_cx + self.spin.sin() * 9.0 * s;
            let c = self.spin.cos();
            self.facing = c.signum() * c.abs().max(0.3);
            self.walk_phase += w * dt * 1.6;
            if self.rand() < dt * 7.0 {
                let side = if self.rand() < 0.5 { -1.0 } else { 1.0 };
                let vx = side * self.range(30.0, 80.0) * s;
                let vy = self.range(-30.0, -10.0) * s;
                self.spawn(PKind::Dust, self.x + side * 18.0 * s, self.y - 4.0 * s, vx, vy, 0.5, [0; 3]);
            }
        }
        if prev < TC_CAUGHT && t >= TC_CAUGHT {
            self.facing = if self.facing >= 0.0 { 1.0 } else { -1.0 };
            self.say_pick(TAIL_CAUGHT, 2.2);
            self.hearts(3);
        }
    }

    pub(super) fn run_hunt(&mut self, dt: f32) {
        let s = self.scale;
        let mon = self.screens.mon_at(self.x);
        let (lo, hi) = (mon[0] + 40.0 * s, mon[2] - 40.0 * s);
        if self.hunt == HuntStage::Peek && self.mouse.is_none() {
            let (room_l, room_r) = (self.x - lo, hi - self.x);
            self.hunt_dir = if room_l > 260.0 * s && room_r > 260.0 * s {
                if self.rand() < 0.5 { -1.0 } else { 1.0 }
            } else if room_l > room_r {
                -1.0
            } else {
                1.0
            };
            self.hunt_home = self.x;
            let d = self.range(150.0, 200.0) * s;
            self.hunt_from = (self.x + self.hunt_dir * d).clamp(lo, hi);
            let start = (self.x + self.hunt_dir * (d + 80.0 * s)).clamp(lo, hi);
            self.mouse = Some(Mouse { x: start, face: -self.hunt_dir, run: true, phase: 0.0, alpha: 0.0 });
        }
        self.hunt_t += dt;
        let ht = self.hunt_t;
        let dir = self.hunt_dir;
        let next = |sm: &mut Sim, st: HuntStage| {
            sm.hunt = st;
            sm.hunt_t = 0.0;
        };
        match self.hunt {
            HuntStage::Peek => {
                let goal = self.hunt_from;
                if let Some(m) = &mut self.mouse {
                    m.alpha = (m.alpha + dt * 4.0).min(1.0);
                    let step = 150.0 * s * dt;
                    if (goal - m.x).abs() <= step {
                        m.x = goal;
                        m.run = false;
                    } else {
                        m.x += (goal - m.x).signum() * step;
                        m.run = true;
                        m.phase += step / (5.0 * s);
                    }
                }
                if ht - dt < 0.8 && ht >= 0.8 {
                    self.facing = dir;
                    let (hx, hy) = self.head_px;
                    self.spawn(PKind::Bang, hx + dir * 24.0 * s, hy - 30.0 * s, 0.0, -30.0 * s, 0.8, [0; 3]);
                    self.think_pick(HUNT_SEE, 2.2);
                }
                if ht >= 2.2 {
                    next(self, HuntStage::Stalk);
                }
            }
            HuntStage::Stalk => {
                self.facing = dir;
                if ht >= 1.4 {
                    next(self, HuntStage::Run);
                    if let Some(m) = self.mouse {
                        self.spawn(PKind::Bang, m.x, self.y - 34.0 * s, 0.0, -30.0 * s, 0.7, [0; 3]);
                    }
                }
            }
            HuntStage::Run => {
                let mut mx = self.x;
                if let Some(m) = &mut self.mouse {
                    let nx = (m.x + dir * 120.0 * s * dt).clamp(lo, hi);
                    m.phase += (nx - m.x).abs() / (5.0 * s);
                    m.run = (nx - m.x).abs() > 0.01;
                    m.x = nx;
                    m.face = dir;
                    mx = m.x;
                }
                self.walk_toward(mx, 320.0 * s, dt);
                if (mx - self.x).abs() < 70.0 * s || ht > 4.0 {
                    self.hunt_from = self.x;
                    if let Some(m) = &mut self.mouse {
                        m.run = false;
                        m.face = -dir;
                    }
                    next(self, HuntStage::Pounce);
                }
            }
            HuntStage::Pounce => {
                let p = (ht / POUNCE_DUR).min(1.0);
                let to = self.mouse.map(|m| m.x).unwrap_or(self.x) - dir * 22.0 * s;
                let e = p * p * (3.0 - 2.0 * p);
                self.x = self.hunt_from + (to - self.hunt_from) * e;
                if p >= 1.0 {
                    self.mouse = None;
                    for i in 0..6 {
                        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                        let vx = side * self.range(40.0, 100.0) * s;
                        let vy = self.range(-40.0, -10.0) * s;
                        self.spawn(PKind::Dust, self.x + side * 20.0 * s, self.y - 4.0 * s, vx, vy, 0.6, [0; 3]);
                    }
                    next(self, HuntStage::Carry);
                }
            }
            HuntStage::Carry => {
                if ht > 0.7 && self.walk_toward(self.hunt_home, 100.0 * s, dt) {
                    self.say_pick(HUNT_SHOW, 3.0);
                    self.hearts(3);
                    next(self, HuntStage::Show);
                }
            }
            HuntStage::Show => {
                if ht > 1.0 && (ht % 1.3) < dt {
                    self.hearts(1);
                }
                if ht >= 4.0 {
                    self.mouse = Some(Mouse { x: self.x + dir * 18.0 * s, face: dir, run: false, phase: 0.0, alpha: 1.0 });
                    self.say_pick(HUNT_FREE, 2.8);
                    next(self, HuntStage::Free);
                }
            }
            HuntStage::Free => {
                if let Some(m) = &mut self.mouse {
                    if ht > 0.5 {
                        let step = 170.0 * s * dt;
                        m.x += dir * step;
                        m.run = true;
                        m.phase += step / (5.0 * s);
                    }
                    m.alpha = (1.0 - (ht - 1.3) / 1.0).clamp(0.0, 1.0);
                }
                if ht >= 2.5 {
                    self.mouse = None;
                    self.act_t = self.act_dur;
                }
            }
        }
    }

    pub fn in_cannon(&self) -> bool {
        self.act == Act::Cannon
            && self.cannon_stage == CannonStage::Aim
            && self.body == Body::Ground
            && self.cannon.map_or(false, |c| c.loaded)
    }

    pub fn cannon_jumping(&self) -> bool {
        self.act == Act::Cannon && self.cannon_stage == CannonStage::Jump && self.body == Body::Ground
    }

    pub fn flight_vel(&self) -> Option<(f32, f32)> {
        if self.launched && self.body == Body::Air {
            Some((self.vx, self.vy))
        } else {
            None
        }
    }

    pub fn cat_alpha(&self) -> f32 {
        if self.cannon_jumping() {
            (1.0 - (self.cannon_t / CANNON_JUMP - 0.72) / 0.28).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    fn cannon_side(&self, c: &Cannon) -> f32 {
        if c.x < self.station_x {
            -1.0
        } else {
            1.0
        }
    }

    pub(super) fn muzzle(&self, c: &Cannon) -> (f32, f32) {
        let s = self.scale;
        let gy = self.screens.ground(c.x);
        (c.x + c.angle.cos() * CANNON_LEN * s, gy - CANNON_PIVOT * s + c.angle.sin() * CANNON_LEN * s)
    }

    pub fn start_cannon(&mut self) {
        if self.body != Body::Ground || self.cannon.is_some() {
            return;
        }
        if sleeping(self.act) && self.stats.energy <= 15.0 {
            self.think("Zzz... şimdi olmaz...", 2.0);
            return;
        }
        if matches!(self.act, Act::Exam | Act::Celebrate) {
            self.say("Şimdi olmaz, sınavdayım!", 2.5);
            return;
        }
        let s = self.scale;
        let mon = self.screens.mon_at(self.station_x);
        let left = self.station_x - 185.0 * s;
        let right = self.station_x + 235.0 * s;
        let x = if left - 70.0 * s >= mon[0] {
            left
        } else if right + 70.0 * s <= mon[2] {
            right
        } else {
            left.max(mon[0] + 70.0 * s)
        };
        let side = if x < self.station_x { -1.0 } else { 1.0 };
        self.laser = None;
        self.cannon = Some(Cannon {
            x,
            angle: -std::f32::consts::FRAC_PI_2 + side * 0.6,
            charge: 0.0,
            charging: false,
            loaded: false,
            appear: 0.0,
            load_t: 0.0,
            shot: -1.0,
            fade: 1.0,
        });
        self.say_pick(CANNON_START, 2.5);
        self.set_act(Act::Cannon, 1e9);
        self.cannon_stage = CannonStage::Walk;
        self.cannon_t = 0.0;
        self.stretch_t = 0.0;
        let (hx, hy) = self.head_px;
        self.spawn(PKind::Bang, hx + 26.0 * s, hy - 30.0 * s, 0.0, -30.0 * s, 0.8, [0; 3]);
    }

    pub fn stop_cannon(&mut self) {
        if let Some(c) = &mut self.cannon {
            c.fade = c.fade.min(0.999);
            c.charging = false;
        }
        if self.act == Act::Cannon && self.body == Body::Ground {
            self.say("Peki, başka zaman.", 2.0);
            self.set_act(Act::Idle, 15.0);
        }
    }

    pub fn cannon_press(&mut self) {
        if !self.in_cannon() {
            return;
        }
        if let Some(c) = &mut self.cannon {
            c.charging = true;
            c.charge = 0.0;
        }
        self.bubble = None;
    }

    pub fn cannon_fire(&mut self) {
        if !self.in_cannon() {
            return;
        }
        let Some(c) = self.cannon else { return };
        if !c.charging {
            return;
        }
        let s = self.scale;
        let (mx, my) = self.muzzle(&c);
        let v = (750.0 + 2150.0 * c.charge) * s;
        self.body = Body::Air;
        self.x = mx;
        self.y = my + 31.0 * s;
        self.vx = c.angle.cos() * v;
        self.vy = c.angle.sin() * v;
        self.facing = if self.vx >= 0.0 { 1.0 } else { -1.0 };
        let f = self.facing;
        self.rot = (self.vy * f).atan2(self.vx * f).to_degrees().clamp(-80.0, 80.0);
        self.rot_v = 0.0;
        self.launched = true;
        self.bounces = 0;
        self.tumble = 0.0;
        self.spot = Spot::None;
        self.hop = None;
        self.land_t = 0.0;
        if let Some(c) = &mut self.cannon {
            c.loaded = false;
            c.charging = false;
            c.shot = 0.0;
        }
        self.cannon_stage = CannonStage::Fly;
        self.cannon_t = 0.0;
        self.say_pick(CANNON_FLY, 1.4);
        if !self.trial {
            self.stats.energy = (self.stats.energy - 2.0).max(0.0);
        }
    }

    pub fn cannon_head(&self) -> CatLook {
        let mut k = CatLook::default();
        k.time = self.time;
        let bt = self.blink_t;
        k.blink = if bt < 0.14 { 1.0 - (bt / 0.07 - 1.0).abs() } else { 0.0 };
        if let Some(c) = self.cannon {
            if c.charging {
                let hard = c.charge > 0.55;
                k.eyes = if hard { Eyes::Closed } else { Eyes::Wide };
                k.mouth = if hard { Mouth::W } else { Mouth::Open(0.3) };
                k.ears = -0.7 * c.charge;
                k.blush = c.charge;
            } else {
                k.eyes = Eyes::Sparkle;
                k.mouth = Mouth::Smile;
                k.ears = 0.5;
                k.blush = 0.5;
            }
        }
        k
    }

    pub(super) fn bonk(&mut self, side: f32) {
        let s = self.scale;
        self.tumble = 360.0;
        let (bx, by) = if side == 0.0 { (self.x, self.y - 70.0 * s) } else { (self.x + side * 30.0 * s, self.y - 31.0 * s) };
        self.spawn(PKind::Bang, bx, by, -side * 20.0 * s, -40.0 * s, 0.7, [0; 3]);
        for _ in 0..5 {
            let a = self.range(0.0, std::f32::consts::TAU);
            let sp = self.range(40.0, 110.0) * s;
            self.spawn(PKind::Dust, bx, by, a.cos() * sp, a.sin() * sp, 0.5, [0; 3]);
        }
    }

    fn pop_out(&mut self) {
        let s = self.scale;
        if let Some(c) = self.cannon {
            let side = self.cannon_side(&c);
            let (l, r, _) = self.screens.bounds();
            self.x = (c.x - side * 60.0 * s).clamp(l + 40.0 * s, r - 40.0 * s);
            self.facing = -side;
        }
        if let Some(c) = &mut self.cannon {
            c.loaded = false;
            c.charging = false;
        }
        let gy = self.screens.ground(self.x);
        self.y = gy;
        self.land_t = 0.55;
        for i in 0..4 {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let vx = side * self.range(40.0, 90.0) * s;
            self.spawn(PKind::Dust, self.x + side * 16.0 * s, gy - 4.0 * s, vx, -20.0 * s, 0.5, [0; 3]);
        }
    }

    pub(super) fn update_cannon(&mut self, env: &Env, dt: f32) {
        let s = self.scale;
        if self.act != Act::Cannon && self.cannon_stage != CannonStage::Done {
            if matches!(self.cannon_stage, CannonStage::Jump | CannonStage::Aim) && self.body == Body::Ground {
                self.pop_out();
            }
            self.cannon_stage = CannonStage::Done;
        }
        let Some(c0) = self.cannon else { return };
        let stage = self.cannon_stage;
        let keep = self.act == Act::Cannon
            && (matches!(stage, CannonStage::Walk | CannonStage::Jump | CannonStage::Aim)
                || (stage == CannonStage::Fly && self.body == Body::Air));
        let mut target = None;
        if stage == CannonStage::Aim && c0.loaded {
            use std::f32::consts::{FRAC_PI_2, PI};
            let py = self.screens.ground(c0.x) - CANNON_PIVOT * s;
            let mut a = (env.cursor.1 - py).atan2(env.cursor.0 - c0.x);
            if a > 0.0 {
                a = if a > FRAC_PI_2 { -PI } else { 0.0 };
            }
            target = Some(a.clamp(-PI + CANNON_MIN_A, -CANNON_MIN_A));
        }
        let mut gone = false;
        if let Some(c) = &mut self.cannon {
            c.appear += dt;
            if c.loaded {
                c.load_t += dt;
            }
            if c.shot >= 0.0 {
                c.shot += dt;
            }
            if c.charging {
                c.charge = (c.charge + dt / CANNON_FULL).min(1.0);
            }
            if let Some(a) = target {
                c.angle += (a - c.angle) * (dt * 14.0).min(1.0);
            }
            if !keep || c.fade < 1.0 {
                c.fade -= dt * 2.0;
                gone = c.fade <= 0.0;
            }
        }
        if gone {
            self.cannon = None;
        }
    }

    pub(super) fn run_cannon(&mut self, dt: f32) {
        let s = self.scale;
        self.cannon_t += dt;
        let t = self.cannon_t;
        let stage = self.cannon_stage;
        if matches!(stage, CannonStage::Walk | CannonStage::Jump | CannonStage::Aim) && self.cannon.is_none() {
            self.set_act(Act::Idle, 15.0);
            return;
        }
        match stage {
            CannonStage::Walk => {
                let Some(c) = self.cannon else { return };
                let side = self.cannon_side(&c);
                if t < 0.6 {
                    if (c.x - self.x).abs() > 4.0 * s {
                        self.facing = (c.x - self.x).signum();
                    }
                } else if self.walk_toward(c.x - side * 52.0 * s, 220.0 * s, dt) {
                    self.facing = side;
                    self.cannon_from = self.x;
                    self.cannon_stage = CannonStage::Jump;
                    self.cannon_t = 0.0;
                }
            }
            CannonStage::Jump => {
                let Some(c) = self.cannon else { return };
                let p = (t / CANNON_JUMP).min(1.0);
                let e = p * p * (3.0 - 2.0 * p);
                self.x = self.cannon_from + (self.muzzle(&c).0 - self.cannon_from) * e;
                if p >= 1.0 {
                    self.x = c.x;
                    if let Some(c) = &mut self.cannon {
                        c.loaded = true;
                        c.load_t = 0.0;
                        c.charge = 0.0;
                    }
                    self.cannon_stage = CannonStage::Aim;
                    self.cannon_t = 0.0;
                    self.say("Hazırım! Basılı tut, güç topla, bırak!", 3.5);
                }
            }
            CannonStage::Aim => {
                let charging = self.cannon.map_or(false, |c| c.charging);
                if !charging && t > CANNON_WAIT {
                    self.say("Sıkıldım... başka zaman!", 2.5);
                    self.set_act(Act::Idle, 15.0);
                }
            }
            CannonStage::Fly => {
                if self.body == Body::Ground {
                    self.dizzy = 1.8;
                    self.say_pick(CANNON_LAND, 2.8);
                    self.hearts(3);
                    if !self.trial {
                        self.stats.happy = (self.stats.happy + 8.0).min(100.0);
                    }
                    self.cannon_stage = CannonStage::Done;
                    self.cannon_t = 0.0;
                }
            }
            CannonStage::Done => self.set_act(Act::Idle, 15.0),
        }
    }
}
