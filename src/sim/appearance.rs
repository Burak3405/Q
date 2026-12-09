use super::*;

impl Sim {
    fn cannon_look(&self, k: &mut CatLook) {
        let t = self.time;
        match self.cannon_stage {
            CannonStage::Walk => {
                if self.cannon_t < 0.6 {
                    k.eyes = Eyes::Wide;
                    k.ears = 0.8;
                    k.mouth = Mouth::Open(0.3);
                    let side = self.cannon.map_or(0.0, |c| (c.x - self.x).signum());
                    k.look = (side, 0.2);
                } else {
                    k.pose = Pose::Side(Legs::Run);
                    k.walk = self.walk_phase;
                    k.eyes = Eyes::Sparkle;
                    k.mouth = Mouth::Smile;
                    k.tail = (t * 6.0).sin();
                    k.look = (0.7, 0.0);
                }
            }
            CannonStage::Jump => {
                let p = (self.cannon_t / CANNON_JUMP).min(1.0);
                k.pose = Pose::Side(Legs::Spread);
                k.rot = self.facing * (-35.0 + 115.0 * p);
                k.eyes = Eyes::Sparkle;
                k.mouth = Mouth::Open(0.5);
                k.ears = -0.4;
                k.tail = 1.0;
            }
            _ => {
                k.eyes = Eyes::Happy;
                k.mouth = Mouth::Smile;
                k.blush = 0.8;
            }
        }
    }

    fn tail_look(&self, k: &mut CatLook) {
        let t = self.time;
        let a = self.act_t;
        if a < TC_LOOK {
            k.eyes = Eyes::Wide;
            k.ears = 0.8;
            k.look = (1.0, 0.6);
            k.head_tilt = 8.0;
            k.tail = (t * 14.0).sin() * 0.9;
        } else if a < TC_SPIN {
            k.pose = Pose::Side(Legs::Crouch);
            k.curl = ((a - TC_LOOK) / 0.3).min(1.0);
            k.eyes = Eyes::Wide;
            k.squash = 0.95 + (t * 15.0).sin() * 0.03;
            k.tail = (t * 12.0).sin();
            k.ears = 0.6;
        } else if a < TC_CAUGHT {
            k.pose = Pose::Side(Legs::Run);
            k.curl = 1.0;
            k.walk = self.walk_phase;
            k.eyes = Eyes::Wide;
            k.mouth = Mouth::Open(0.35);
            k.tail = (t * 9.0).sin();
        } else {
            k.paws = Paws::HoldTail;
            k.eyes = Eyes::Happy;
            k.blush = 1.0;
            k.head_tilt = (t * 2.0).sin() * 3.0;
            k.ears = 0.4;
            k.look = (0.0, 0.0);
        }
    }

    fn hunt_look(&self, k: &mut CatLook) {
        let t = self.time;
        let ht = self.hunt_t;
        let dir = self.hunt_dir;
        match self.hunt {
            HuntStage::Peek => {
                if ht >= 0.8 {
                    k.eyes = Eyes::Wide;
                    k.ears = 0.9;
                    k.look = (dir, 0.4);
                    k.head_tilt = 5.0 * dir;
                    k.tail = (t * 8.0).sin() * 0.5;
                }
            }
            HuntStage::Stalk => {
                k.pose = Pose::Side(Legs::Crouch);
                k.eyes = Eyes::Wide;
                k.look = (0.8, 0.2);
                k.squash = 0.95 + (t * 15.0).sin() * 0.03;
                k.tail = (t * 10.0).sin();
                k.ears = 0.6;
            }
            HuntStage::Run => {
                k.pose = Pose::Side(Legs::Run);
                k.walk = self.walk_phase;
                k.eyes = Eyes::Wide;
                k.mouth = Mouth::Open(0.3);
                k.tail = (t * 6.0).sin();
                k.look = (0.7, 0.0);
            }
            HuntStage::Pounce => {
                let p = (ht / POUNCE_DUR).min(1.0);
                k.pose = Pose::Side(Legs::Spread);
                k.rot = -18.0 + 36.0 * p;
                k.eyes = Eyes::Wide;
                k.mouth = Mouth::Open(0.6);
                k.ears = -0.3;
                k.tail = 1.0;
            }
            HuntStage::Carry => {
                k.prey = true;
                k.eyes = Eyes::Happy;
                if ht < 0.7 {
                    k.pose = Pose::Side(Legs::Crouch);
                    k.squash = if ht < 0.12 { 0.8 + ht * 1.6 } else { 1.0 };
                } else {
                    k.pose = Pose::Side(Legs::Walk);
                    k.walk = self.walk_phase;
                    k.tail = (t * 2.2).sin();
                    k.look = (0.7, 0.0);
                }
            }
            HuntStage::Show => {
                k.prey = true;
                k.eyes = Eyes::Happy;
                k.blush = 1.0;
                k.ears = 0.5;
                k.head_tilt = (t * 1.6).sin() * 4.0;
                k.tail = (t * 3.0).sin() * 0.8;
                k.look = (0.0, 0.0);
            }
            HuntStage::Free => {
                k.eyes = Eyes::Happy;
                k.mouth = Mouth::Smile;
                k.look = (dir, 0.6);
                if ht > 0.4 {
                    k.paws = Paws::Wave;
                }
            }
        }
    }

    pub fn hop_offset(&self) -> f32 {
        if let Some((t, _, _)) = self.hop {
            -(std::f32::consts::PI * (t / 0.42).min(1.0)).sin() * 24.0 * self.scale
        } else if self.act == Act::Hunt && self.hunt == HuntStage::Pounce && self.body == Body::Ground {
            -(std::f32::consts::PI * (self.hunt_t / POUNCE_DUR).min(1.0)).sin() * 34.0 * self.scale
        } else if let (Some(c), true) = (self.cannon, self.cannon_jumping()) {
            let p = (self.cannon_t / CANNON_JUMP).min(1.0);
            let s = self.scale;
            let to = self.muzzle(&c).1 + 31.0 * s - self.screens.ground(self.x);
            to * p * p - (std::f32::consts::PI * p).sin() * 46.0 * s
        } else {
            0.0
        }
    }

    pub fn look(&self) -> CatLook {
        let mut k = CatLook::default();
        let t = self.time;
        k.time = t;
        k.breathe = (t * 2.1).sin();
        k.tail = (t * 1.3).sin();
        k.facing = self.facing;
        k.headphones = self.music;
        k.cap = self.cap_t > 0.0;
        let bt = self.blink_t;
        k.blink = if bt < 0.14 { 1.0 - (bt / 0.07 - 1.0).abs() } else { 0.0 };

        let (hx, hy) = self.head_px;
        let (dx, dy) = (self.last_cursor.0 - hx, self.last_cursor.1 - hy);
        let dist = (dx * dx + dy * dy).sqrt().max(1.0);
        let s = self.scale;
        let to_cursor = (dx / dist * (dist / (90.0 * s)).min(1.0), dy / dist * (dist / (90.0 * s)).min(1.0));
        let near = dist < 170.0 * s;
        let notice = dist < 650.0 * s;

        match self.body {
            Body::Held => {
                k.pose = Pose::Hang;
                k.rot = self.rot;
                k.ears = -0.35;
                if self.rot.abs() > 62.0 {
                    k.eyes = Eyes::Dizzy;
                    k.mouth = Mouth::Open(0.5);
                } else if self.held_t < 0.6 {
                    k.eyes = Eyes::Wide;
                    k.mouth = Mouth::Open(0.4);
                } else {
                    k.eyes = Eyes::Flat;
                    k.mouth = Mouth::Flat;
                }
                k.look = (0.0, 0.3);
                k.tail = 0.0;
                return k;
            }
            Body::Air if self.launched => {
                k.pose = Pose::Side(Legs::Spread);
                k.rot = self.rot;
                k.eyes = if self.tumble > 0.0 { Eyes::Dizzy } else { Eyes::Sparkle };
                k.mouth = Mouth::Open(0.8);
                k.ears = -0.7;
                k.look = (1.0, 0.0);
                k.tail = 1.0;
                k.blush = 0.6;
                return k;
            }
            Body::Air => {
                k.pose = Pose::Side(Legs::Spread);
                k.rot = self.rot;
                k.eyes = Eyes::Wide;
                k.mouth = Mouth::Open(0.7);
                k.ears = 0.8;
                k.look = (0.6, 0.7);
                k.tail = 1.0;
                return k;
            }
            Body::Ground => {}
        }

        if self.land_t > 0.0 {
            let lt = 0.55 - self.land_t;
            k.pose = Pose::Side(if lt < 0.3 { Legs::Crouch } else { Legs::Stand });
            k.squash = if lt < 0.12 { 0.78 + lt * 1.8 } else { 1.0 };
            k.eyes = if lt < 0.25 { Eyes::Closed } else { Eyes::Open };
            k.mouth = Mouth::W;
            k.look = (0.6, 0.2);
            return k;
        }
        if self.dizzy > 0.0 {
            k.pose = Pose::Side(Legs::Stand);
            k.eyes = Eyes::Dizzy;
            k.mouth = Mouth::Open(0.25);
            k.head_tilt = (t * 5.0).sin() * 8.0;
            k.ears = -0.4;
            return k;
        }
        if self.swap_t > 0.0 {
            k.pose = Pose::Sit;
            k.eyes = Eyes::Sparkle;
            k.mouth = Mouth::Open(0.3);
            k.look = (0.0, -0.8);
            k.ears = 0.6;
            return k;
        }
        if self.hop.is_some() {
            if self.spot == Spot::None {
                k.pose = Pose::Side(Legs::Spread);
                k.look = (0.6, 0.0);
            } else {
                k.pose = if self.spot == Spot::Bed { Pose::Loaf } else { Pose::Sit };
                k.paws = if self.spot == Spot::Desk { Paws::Table } else { Paws::Down };
                k.ears = 0.4;
            }
            k.eyes = Eyes::Open;
            return k;
        }
        if self.is_walking() {
            let run = free_roam(self.act);
            k.pose = Pose::Side(if run { Legs::Run } else { Legs::Walk });
            k.walk = self.walk_phase;
            k.tail = (t * if run { 6.0 } else { 2.2 }).sin();
            k.look = (0.7, 0.0);
            if run {
                k.eyes = if self.act == Act::Chase { Eyes::Wide } else { Eyes::Sparkle };
                k.mouth = Mouth::Smile;
            } else if self.stats.energy < 25.0 {
                k.eyes = Eyes::Sleepy;
            }
            return k;
        }

        if self.stretch_t > 0.0 {
            let e = STRETCH_DUR - self.stretch_t;
            let ss = |a: f32, b: f32, x: f32| {
                let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
                u * u * (3.0 - 2.0 * u)
            };
            let a = ss(0.0, 0.7, e) * (1.0 - ss(2.5, 3.1, e));
            k.stretch = a * (1.0 - 0.04 * (t * 29.0).sin().abs() * a);
            let y = ((e - 0.8) / 1.5).clamp(0.0, 1.0);
            let yawn = (y * std::f32::consts::PI).sin();
            k.mouth = if yawn > 0.05 { Mouth::Open(yawn) } else { Mouth::W };
            k.eyes = if yawn > 0.05 {
                Eyes::Closed
            } else if e < 0.8 {
                Eyes::Sleepy
            } else {
                Eyes::Open
            };
            k.ears = -0.35 * yawn;
            k.look = (0.0, 0.0);
            if self.spot == Spot::Desk {
                k.pose = Pose::Sit;
                k.paws = Paws::Stretch;
                k.squash = 1.0 + 0.05 * a;
                k.head_dy = -2.0 * yawn;
            } else {
                k.pose = Pose::Bow;
                k.head_tilt = -10.0 * yawn;
                k.tail = 0.6 * a;
            }
            return k;
        }
        if self.kneading() {
            k.pose = Pose::Sit;
            k.paws = Paws::Knead;
            k.eyes = if self.act_t > KNEAD_DUR - 1.2 { Eyes::Sleepy } else { Eyes::Happy };
            k.blush = 0.6;
            k.head_tilt = (t * 6.5).sin() * 3.0;
            k.head_dy = (t * 13.0).sin().abs() * 1.2;
            k.tail = (t * 0.8).sin() * 0.4;
            return k;
        }

        let at_desk = self.spot == Spot::Desk;
        let in_bed = self.spot == Spot::Bed;
        k.pose = if in_bed { Pose::Loaf } else { Pose::Sit };
        k.paws = if at_desk { Paws::Table } else { Paws::Down };
        k.look = if notice { to_cursor } else { (0.0, 0.0) };

        match self.act {
            Act::Idle | Act::Greet => {
                if !notice {
                    k.look = self.wander;
                }
                match self.idle_kind {
                    IdleKind::Groom if !in_bed && self.act_t > 2.0 && self.act_t < 9.0 => {
                        k.paws = Paws::Groom;
                        k.eyes = Eyes::Closed;
                        k.mouth = Mouth::Tongue;
                        k.head_tilt = 8.0;
                        k.head_dy = 2.0;
                    }
                    IdleKind::Yawn if self.act_t > 1.5 && self.act_t < 3.5 => {
                        let f = ((self.act_t - 1.5) / 2.0 * std::f32::consts::PI).sin();
                        k.mouth = Mouth::Open(f);
                        k.eyes = Eyes::Closed;
                        k.head_dy = -2.0 * f;
                        k.ears = -0.3 * f;
                    }
                    _ => {
                        if self.stats.energy < 25.0 {
                            k.eyes = Eyes::Sleepy;
                        }
                        if self.stats.happy < 25.0 {
                            k.mouth = Mouth::Frown;
                            k.ears = -0.4;
                        }
                    }
                }
                if self.act == Act::Greet {
                    k.paws = Paws::Wave;
                    k.eyes = Eyes::Happy;
                    k.mouth = Mouth::Smile;
                    if in_bed {
                        k.pose = Pose::Sit;
                    }
                }
            }
            Act::Study => {
                k.paws = Paws::Write;
                k.eyes = if self.stats.energy < 28.0 { Eyes::Sleepy } else { Eyes::Focus };
                k.look = if near { to_cursor } else { (0.2, 0.9) };
                k.head_dy = 2.0;
                if self.stats.energy < 28.0 {
                    let n = ((t * 0.7).sin() * 0.5 + 0.5).powi(6);
                    k.head_dy += n * 7.0;
                }
                if self.stats.happy < 30.0 {
                    k.mouth = Mouth::Frown;
                }
                k.tail = (t * 0.8).sin() * 0.6;
            }
            Act::PhoneAi => {
                k.paws = Paws::Phone;
                let wrong = self.act_t >= self.act_dur * 0.45;
                k.screen = if wrong { PhoneScreen::AiWrong } else { PhoneScreen::Ai };
                k.look = (0.1, 0.4);
                if wrong {
                    k.eyes = if self.act_t < self.act_dur * 0.45 + 3.0 { Eyes::Wide } else { Eyes::Flat };
                    k.mouth = Mouth::Frown;
                    k.ears = -0.5;
                    k.head_tilt = 6.0;
                } else {
                    k.eyes = Eyes::Sparkle;
                    k.mouth = Mouth::W;
                }
                k.glow = 0.4;
            }
            Act::Scroll => {
                k.paws = Paws::Phone;
                k.screen = PhoneScreen::Feed;
                k.eyes = Eyes::Glazed;
                k.look = (0.0, 0.6);
                k.head_dy = -4.0;
                let tt = self.act_t / 60.0;
                k.mouth = if tt < 2.0 && (t * 0.5).sin() > 0.6 { Mouth::Smile } else { Mouth::W };
                if tt > 5.0 {
                    k.mouth = Mouth::Flat;
                }
                k.glow = 0.7;
            }
            Act::Sleep | Act::FloorNap => {
                k.pose = Pose::Loaf;
                k.paws = Paws::Down;
                k.eyes = Eyes::Closed;
                k.head_dy = 11.0;
                k.head_tilt = -9.0;
                k.ears = -0.25;
                k.breathe = (t * 1.1).sin() * 1.6;
                k.tail = 0.0;
                k.look = (0.0, 0.0);
            }
            Act::DeskNap => {
                k.paws = Paws::Table;
                k.eyes = Eyes::Closed;
                k.head_dy = 9.0;
                k.head_tilt = 20.0;
                k.mouth = Mouth::Open(0.05);
                k.breathe = (t * 1.1).sin() * 1.6;
                k.tail = 0.0;
            }
            Act::Game => {
                k.paws = Paws::Pad;
                k.eyes = if (t * 0.3).sin() > 0.7 { Eyes::Sparkle } else { Eyes::Focus };
                k.mouth = if (t * 0.45).sin() > 0.4 { Mouth::Tongue } else { Mouth::W };
                k.look = (0.0, 0.7);
                k.ears = 0.4;
                k.head_tilt = (t * 2.3).sin() * 4.0;
                k.tail = (t * 3.0).sin();
            }
            Act::Eat => {
                k.paws = Paws::Hidden;
                k.eyes = Eyes::Happy;
                k.head_dy = 13.0 + (t * 11.0).sin().abs() * 2.5;
                k.mouth = Mouth::W;
                k.look = (0.0, 1.0);
            }
            Act::Sulk => {
                k.eyes = Eyes::Sad;
                k.mouth = Mouth::Frown;
                k.ears = -1.0;
                k.head_dy = 6.0;
                k.look = (0.0, 0.7);
                k.tail = 0.0;
            }
            Act::Exam => {
                k.paws = Paws::Exam;
                k.eyes = Eyes::Wide;
                k.mouth = Mouth::Flat;
                k.look = (0.0, 0.9);
                k.ears = -0.2;
            }
            Act::Celebrate => {
                k.paws = Paws::Cheer;
                k.eyes = Eyes::Happy;
                k.mouth = Mouth::Smile;
                k.blush = 0.8;
                k.head_dy = -((t * 7.0).sin().abs()) * 3.0;
                k.ears = 0.6;
                if in_bed {
                    k.pose = Pose::Sit;
                }
            }
            Act::Chase => {
                k.pose = Pose::Side(Legs::Crouch);
                k.eyes = Eyes::Wide;
                k.look = (0.8, -0.4);
                k.tail = (t * 9.0).sin();
                k.squash = 0.96 + (t * 14.0).sin() * 0.03;
            }
            Act::Zoomies => {
                k.pose = Pose::Side(Legs::Stand);
                k.eyes = Eyes::Sparkle;
                k.mouth = Mouth::Smile;
            }
            Act::TailChase => self.tail_look(&mut k),
            Act::Hunt => self.hunt_look(&mut k),
            Act::Cannon => self.cannon_look(&mut k),
            Act::Beg => {
                k.eyes = Eyes::Sparkle;
                k.ears = -0.2;
                k.head_tilt = 7.0;
                k.tail = (t * 0.9).sin() * 0.5;
                let c = self.act_t % 7.0;
                if c > 5.6 {
                    k.look = (-0.2, 1.0);
                    k.head_dy = 4.0;
                    k.head_tilt = 0.0;
                    k.eyes = Eyes::Open;
                } else {
                    k.look = to_cursor;
                    if (2.6..3.2).contains(&c) {
                        k.mouth = Mouth::Open(0.35);
                    }
                }
            }
        }
        if self.lamp_reach > 0.0 && at_desk {
            k.paws = Paws::Reach;
            k.eyes = Eyes::Flat;
            k.mouth = Mouth::Frown;
            k.ears = -0.6;
            k.look = (0.9, -0.5);
            k.head_tilt = -6.0;
        }
        if self.desk_moving && self.rides_station() && !sleeping(self.act) {
            k.eyes = Eyes::Wide;
            k.mouth = Mouth::Open(0.3);
            k.ears = -0.5;
            k.look = (0.0, -0.3);
            k.head_dy += (t * 23.0).sin() * 1.2;
        }

        if self.music && !sleeping(self.act) && self.act != Act::Sulk {
            let b = (1.0 - self.beat_t / 0.22).max(0.0);
            k.head_dy -= b * 2.5;
            k.head_tilt += b * 4.0 * self.beat_side;
        }
        if self.pet_t > 0.0 {
            k.blush = 1.0;
            if !sleeping(self.act) {
                k.eyes = Eyes::Happy;
                k.mouth = Mouth::W;
                k.ears = 0.3;
            }
        } else if self.hovering && !sleeping(self.act) {
            k.ears = k.ears.max(0.5);
        }
        if self.stats.happy > 80.0 && k.blush < 0.4 {
            k.blush = 0.4;
        }
        k
    }

    pub fn fx(&self) -> (bool, bool, bool) {
        (
            self.dizzy > 0.0 || (self.body == Body::Held && self.rot.abs() > 62.0),
            self.act == Act::Sulk && self.body == Body::Ground && !self.is_walking(),
            self.act == Act::Scroll && self.act_t > 90.0 && !self.is_walking() && self.body == Body::Ground,
        )
    }
}
