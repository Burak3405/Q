use super::*;

impl Sim {
    pub fn grab(&mut self, c: (f32, f32)) {
        if sleeping(self.act) {
            self.stats.happy = (self.stats.happy - 3.0).max(0.0);
            self.set_act(Act::Idle, 20.0);
            self.resume_after_land = false;
        } else {
            self.resume_after_land = true;
        }
        if on_floor(self.act) {
            self.set_act(Act::Idle, 15.0);
        }
        if self.act == Act::Exam || self.act == Act::Celebrate {
            self.grade = false;
            let d = self.range(120.0, 240.0);
            self.set_act(Act::Study, d);
        }
        self.body = Body::Held;
        self.stretch_t = 0.0;
        self.spot = Spot::None;
        self.hop = None;
        self.held_t = 0.0;
        self.rot = 0.0;
        self.rot_v = 0.0;
        self.held_prev = c;
        self.held_vel = (0.0, 0.0);
        self.x = c.0;
        self.y = c.1;
        self.dizzy = 0.0;
        self.launched = false;
        let s = self.scale;
        self.spawn(PKind::Bang, c.0 + 28.0 * s, c.1 - 6.0 * s, 0.0, -30.0 * s, 0.8, [0; 3]);
    }

    pub fn drag_to(&mut self, c: (f32, f32), dt: f32) {
        if self.body != Body::Held {
            return;
        }
        let dt = dt.max(1.0 / 240.0);
        let v = ((c.0 - self.held_prev.0) / dt, (c.1 - self.held_prev.1) / dt);
        self.held_vel.0 += (v.0 - self.held_vel.0) * (dt * 14.0).min(1.0);
        self.held_vel.1 += (v.1 - self.held_vel.1) * (dt * 14.0).min(1.0);
        self.held_prev = c;
        self.x = c.0;
        self.y = c.1;
    }

    pub fn release(&mut self) {
        if self.body != Body::Held {
            return;
        }
        let s = self.scale;
        self.body = Body::Air;
        let lim = 2600.0 * s;
        self.vx = self.held_vel.0.clamp(-lim, lim);
        self.vy = self.held_vel.1.clamp(-lim, lim);
        self.y += 100.0 * s;
        self.facing = if self.vx.abs() > 60.0 { self.vx.signum() } else { self.facing };
        self.rot_v = self.rot_v * 0.5 + self.vx.abs() * 0.15 / s;
        if self.rot.abs() < 25.0 && self.vy < -300.0 * s {
            self.rot = 150.0 * if self.rand() < 0.5 { 1.0 } else { -1.0 };
        }
    }

    pub(super) fn update_air(&mut self, dt: f32) {
        let s = self.scale;
        let g = 2300.0 * s;
        let lp = self.launched;
        self.vy += g * dt;
        self.vx *= 1.0 - if lp { 0.12 } else { 0.25 } * dt;
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        if lp {
            self.tumble = (self.tumble - 720.0 * dt).max(0.0);
            if self.vx.abs() > 20.0 * s {
                self.facing = self.vx.signum();
            }
            let f = self.facing;
            let base = (self.vy * f).atan2(self.vx * f).to_degrees().clamp(-80.0, 80.0);
            self.rot = if self.tumble > 0.0 { base + f * (360.0 - self.tumble) } else { base };
        } else {
            let k = 34.0;
            self.rot_v += (-self.rot * k - self.rot_v * 2.0 * k.sqrt()) * dt;
            self.rot += self.rot_v * dt;
        }
        let (l, r, top) = self.screens.bounds();
        let wall = if lp { 0.8 } else { 0.5 };
        if self.x < l + 40.0 * s {
            self.x = l + 40.0 * s;
            if lp && self.vx < -300.0 * s {
                self.bonk(-1.0);
            }
            self.vx = self.vx.abs() * wall;
            self.facing = 1.0;
        }
        if self.x > r - 40.0 * s {
            self.x = r - 40.0 * s;
            if lp && self.vx > 300.0 * s {
                self.bonk(1.0);
            }
            self.vx = -self.vx.abs() * wall;
            self.facing = -1.0;
        }
        if self.y < top + 60.0 * s {
            self.y = top + 60.0 * s;
            if lp && self.vy < -300.0 * s {
                self.bonk(0.0);
            }
            self.vy = self.vy.abs() * if lp { 0.5 } else { 0.3 };
        }
        let gy = self.screens.ground(self.x);
        if self.y >= gy && lp && self.vy > 700.0 * s && self.bounces < 3 {
            self.y = gy;
            self.vy = -self.vy * 0.45;
            self.vx *= 0.8;
            self.bounces += 1;
            self.tumble = 360.0;
            for i in 0..6 {
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let vx = side * self.range(40.0, 110.0) * s;
                let vy = self.range(-40.0, -10.0) * s;
                self.spawn(PKind::Dust, self.x + side * 20.0 * s, gy - 4.0 * s, vx, vy, 0.6, [0; 3]);
            }
            return;
        }
        if self.y >= gy {
            let impact = self.vy;
            self.y = gy;
            self.body = Body::Ground;
            self.vx = 0.0;
            self.vy = 0.0;
            self.rot = 0.0;
            self.rot_v = 0.0;
            self.land_t = 0.55;
            for i in 0..6 {
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let vx = side * self.range(40.0, 110.0) * s;
                let vy = self.range(-40.0, -10.0) * s;
                self.spawn(PKind::Dust, self.x + side * 20.0 * s, gy - 4.0 * s, vx, vy, 0.6, [0; 3]);
            }
            if lp {
                self.launched = false;
            } else if impact > 2300.0 * s {
                self.dizzy = 2.4;
                self.stats.happy = (self.stats.happy - 2.0).max(0.0);
                self.say_pick(HARD_LAND, 2.5);
            } else if impact > 1100.0 * s && self.rand() < 0.45 {
                self.say_pick(LAND_LINES, 2.2);
            }
        }
    }
}
