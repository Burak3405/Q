use crate::look::*;
use crate::text::{Face, Text};
use tiny_skia::*;

pub const OL: f32 = 2.3;

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn c3(c: [u8; 3]) -> Color {
    Color::from_rgba8(c[0], c[1], c[2], 255)
}
pub fn c4(c: [u8; 3], a: f32) -> Color {
    Color::from_rgba8(c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0) as u8)
}

pub struct P(PathBuilder);
impl P {
    pub fn new() -> Self {
        P(PathBuilder::new())
    }
    pub fn m(mut self, x: f32, y: f32) -> Self {
        self.0.move_to(x, y);
        self
    }
    pub fn l(mut self, x: f32, y: f32) -> Self {
        self.0.line_to(x, y);
        self
    }
    pub fn q(mut self, x1: f32, y1: f32, x: f32, y: f32) -> Self {
        self.0.quad_to(x1, y1, x, y);
        self
    }
    pub fn c(mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) -> Self {
        self.0.cubic_to(x1, y1, x2, y2, x, y);
        self
    }
    pub fn z(mut self) -> Self {
        self.0.close();
        self
    }
    pub fn p(self) -> Option<Path> {
        self.0.finish()
    }
}

pub fn oval(cx: f32, cy: f32, rx: f32, ry: f32) -> Option<Path> {
    Rect::from_xywh(cx - rx, cy - ry, rx * 2.0, ry.max(0.01) * 2.0).and_then(PathBuilder::from_oval)
}
pub fn circle(cx: f32, cy: f32, r: f32) -> Option<Path> {
    PathBuilder::from_circle(cx, cy, r.max(0.01))
}
pub fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0);
    P::new()
        .m(x + r, y)
        .l(x + w - r, y)
        .q(x + w, y, x + w, y + r)
        .l(x + w, y + h - r)
        .q(x + w, y + h, x + w - r, y + h)
        .l(x + r, y + h)
        .q(x, y + h, x, y + h - r)
        .l(x, y + r)
        .q(x, y, x + r, y)
        .z()
        .p()
}
pub fn seg(x1: f32, y1: f32, x2: f32, y2: f32) -> Option<Path> {
    P::new().m(x1, y1).l(x2, y2).p()
}

fn paint(c: Color) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(c);
    p.anti_alias = true;
    p
}

pub fn map(t: Transform, x: f32, y: f32) -> (f32, f32) {
    let mut pts = [Point::from_xy(x, y)];
    t.map_points(&mut pts);
    (pts[0].x, pts[0].y)
}

const WHITE: [u8; 3] = [255, 255, 255];
const DARKEYE: [u8; 3] = [30, 24, 34];
const MOUSE_FUR: [u8; 3] = [214, 208, 224];
const MOUSE_DARK: [u8; 3] = [180, 172, 194];
const MOUSE_BELLY: [u8; 3] = [250, 246, 252];
const MOUSE_PINK: [u8; 3] = [248, 176, 192];
const MOUSE_NOSE: [u8; 3] = [240, 120, 146];

const HEAD_HW: f32 = 50.0;
const HEAD_HH: f32 = 58.0;
const HEAD_SS: f32 = 2.0;

struct HeadCache {
    key: u64,
    last: u64,
    s: f32,
    pm: Option<Pixmap>,
}

thread_local! {
    static HEAD: std::cell::RefCell<HeadCache> = std::cell::RefCell::new(HeadCache { key: 0, last: 0, s: 0.0, pm: None });
    pub static HEAD_CACHE: std::cell::Cell<bool> = std::cell::Cell::new(true);
}

#[cfg(test)]
thread_local! {
    pub static HEAD_STATS: std::cell::Cell<[u32; 3]> = std::cell::Cell::new([0; 3]);
}

#[cfg(test)]
fn head_stat(i: usize) {
    HEAD_STATS.with(|c| {
        let mut v = c.get();
        v[i] += 1;
        c.set(v);
    });
}

pub struct Ctx<'a> {
    pub pm: &'a mut Pixmap,
    pub pal: Palette,
}

impl<'a> Ctx<'a> {
    pub fn fill(&mut self, p: Option<Path>, c: Color, t: Transform) {
        if let Some(p) = p {
            self.pm.fill_path(&p, &paint(c), FillRule::Winding, t, None);
        }
    }
    pub fn stroke(&mut self, p: Option<Path>, c: Color, w: f32, t: Transform) {
        if let Some(p) = p {
            let st = Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
            self.pm.stroke_path(&p, &paint(c), &st, t, None);
        }
    }
    pub fn fo(&mut self, p: Option<Path>, c: Color, t: Transform) {
        self.fow(p, c, OL, t);
    }
    pub fn fow(&mut self, p: Option<Path>, c: Color, w: f32, t: Transform) {
        if let Some(p) = p {
            self.pm.fill_path(&p, &paint(c), FillRule::Winding, t, None);
            let st = Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
            self.pm.stroke_path(&p, &paint(c3(self.pal.ink)), &st, t, None);
        }
    }
    pub fn limb(&mut self, p: Option<Path>, c: Color, w: f32, t: Transform) {
        if let Some(p) = p {
            let ink = c3(self.pal.ink);
            let st = Stroke { width: w + OL * 2.0, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
            self.pm.stroke_path(&p, &paint(ink), &st, t, None);
            let st = Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
            self.pm.stroke_path(&p, &paint(c), &st, t, None);
        }
    }
    pub fn glow(&mut self, cx: f32, cy: f32, r: f32, c: [u8; 3], a: f32, t: Transform) {
        let stops = vec![GradientStop::new(0.0, c4(c, a)), GradientStop::new(1.0, c4(c, 0.0))];
        if let Some(sh) =
            RadialGradient::new(Point::from_xy(cx, cy), Point::from_xy(cx, cy), r, stops, SpreadMode::Pad, Transform::identity())
        {
            let mut p = Paint::default();
            p.shader = sh;
            p.anti_alias = true;
            if let Some(path) = circle(cx, cy, r) {
                self.pm.fill_path(&path, &p, FillRule::Winding, t, None);
            }
        }
    }

    fn ink(&self) -> Color {
        c3(self.pal.ink)
    }
    fn fur(&self) -> Color {
        c3(self.pal.fur)
    }
    fn dark(&self) -> Color {
        c3(self.pal.dark)
    }
    fn belly(&self) -> Color {
        c3(self.pal.belly)
    }

    fn ear(&mut self, t: Transform, ears: f32, mirror: bool) {
        let t = if mirror { t.pre_scale(-1.0, 1.0) } else { t };
        let ang = if ears < 0.0 { ears * 40.0 } else { ears * 7.0 };
        let t = t.pre_rotate_at(ang, -18.0, -16.0);
        let outer = P::new().m(-31.0, -3.0).l(-29.0, -33.0).q(-28.5, -42.5, -20.5, -37.5).l(-5.0, -25.0).z().p();
        self.fo(outer, self.fur(), t);
        let inner = P::new().m(-25.5, -10.0).l(-24.6, -30.0).q(-24.2, -35.0, -19.5, -32.0).l(-11.5, -23.0).z().p();
        self.fill(inner, c3(self.pal.ear), t);
    }

    fn eye(&mut self, t: Transform, k: &CatLook, side: f32) {
        let cx = 13.0 * side;
        let cy = 0.0;
        let lx = k.look.0.clamp(-1.0, 1.0) * 2.3;
        let ly = k.look.1.clamp(-1.0, 1.0) * 1.7;
        let ink = c3(self.pal.line);
        let open = (1.0 - k.blink).clamp(0.0, 1.0);
        let closed_line = |s: &mut Self| {
            s.stroke(P::new().m(cx - 5.0, cy + 1.0).q(cx, cy + 4.0, cx + 5.0, cy + 1.0).p(), ink, 2.4, t);
        };
        match k.eyes {
            Eyes::Happy => {
                self.stroke(P::new().m(cx - 5.2, cy + 2.5).q(cx, cy - 6.0, cx + 5.2, cy + 2.5).p(), ink, 2.6, t);
            }
            Eyes::Closed => closed_line(self),
            Eyes::Flat => {
                self.stroke(seg(cx - 5.5, cy + 1.0, cx + 5.5, cy + 1.0), ink, 2.6, t);
            }
            Eyes::Dizzy => {
                let mut p = P::new();
                let rot = k.time * 6.0 * side;
                for i in 0..=28 {
                    let a = i as f32 / 28.0 * 3.6 * std::f32::consts::PI;
                    let r = 0.6 + a * 0.55;
                    let (x, y) = (cx + (a + rot).cos() * r, cy + (a + rot).sin() * r);
                    p = if i == 0 { p.m(x, y) } else { p.l(x, y) };
                }
                self.stroke(p.p(), ink, 1.8, t);
            }
            Eyes::Wide => {
                if open < 0.3 {
                    return closed_line(self);
                }
                self.fow(oval(cx, cy, 7.0, 8.4 * open), c3(WHITE), 1.8, t);
                self.fill(circle(cx + lx * 1.2, cy + ly, 2.9), c3(DARKEYE), t);
                self.fill(circle(cx + lx * 1.2 - 1.0, cy + ly - 1.2, 1.0), c3(WHITE), t);
            }
            _ => {
                if open < 0.3 {
                    return closed_line(self);
                }
                let rx = 6.4;
                let ry = 8.0 * open;
                let ex = cx + if self.pal.pupil { lx * 0.3 } else { lx * 0.55 };
                let ey = cy + ly * 0.4;
                self.fill(oval(ex, ey, rx, ry), c3(self.pal.iris), t);
                if self.pal.pupil {
                    self.stroke(oval(ex, ey, rx, ry), ink, 1.5, t);
                    let pr = if k.eyes == Eyes::Sparkle { 3.6 } else { 2.5 };
                    self.fill(oval(ex + lx * 0.6, ey + ly * 0.4, pr, ry * 0.78), c3(DARKEYE), t);
                }
                match k.eyes {
                    Eyes::Glazed => {
                        self.fill(rrect(ex - 3.0 + lx * 0.4, ey - 4.0, 4.6, 3.4, 0.8), c4([170, 225, 255], 0.95), t);
                    }
                    Eyes::Sparkle => {
                        self.fill(circle(ex - 2.0 + lx * 0.5, ey - ry * 0.4, 3.0), c3(WHITE), t);
                        self.fill(circle(ex + 2.4, ey + ry * 0.35, 1.5), c3(WHITE), t);
                        let (sx, sy) = (ex + 2.6, ey - ry * 0.55);
                        let star = P::new()
                            .m(sx, sy - 2.6)
                            .q(sx, sy, sx + 2.6, sy)
                            .q(sx, sy, sx, sy + 2.6)
                            .q(sx, sy, sx - 2.6, sy)
                            .q(sx, sy, sx, sy - 2.6)
                            .z()
                            .p();
                        self.fill(star, c3(WHITE), t);
                    }
                    _ => {
                        self.fill(circle(ex - 1.9 + lx * 0.5, ey - ry * 0.42 + ly * 0.3, 2.4), c3(WHITE), t);
                        self.fill(circle(ex + 2.2 + lx * 0.3, ey + ry * 0.33, 1.15), c4(WHITE, 0.9), t);
                    }
                }
                let lid = match k.eyes {
                    Eyes::Sleepy => 0.55,
                    Eyes::Glazed => 0.3,
                    Eyes::Focus => 0.2,
                    Eyes::Sad => 0.3,
                    _ => 0.0,
                };
                if lid > 0.0 {
                    let y0 = ey - ry - 3.0;
                    let yl = ey - ry + 2.0 * ry * lid;
                    let (yin, yout) = if k.eyes == Eyes::Sad {
                        (yl - 2.5, yl + 2.5)
                    } else {
                        (yl, yl)
                    };
                    let (yl_l, yl_r) = if side < 0.0 { (yout, yin) } else { (yin, yout) };
                    let lidp = P::new()
                        .m(ex - rx - 1.6, y0)
                        .l(ex + rx + 1.6, y0)
                        .l(ex + rx + 1.6, yl_r)
                        .l(ex - rx - 1.6, yl_l)
                        .z()
                        .p();
                    self.fill(lidp, self.fur(), t);
                    self.stroke(seg(ex - rx + 0.3, yl_l, ex + rx - 0.3, yl_r), ink, 2.0, t);
                }
            }
        }
    }

    pub fn head(&mut self, t: Transform, k: &CatLook) {
        self.head_parts(t, k, true);
    }

    fn tassel(&mut self, t: Transform, time: f32) {
        let sw = (time * 3.0).sin() * 1.5;
        self.stroke(P::new().m(0.0, -31.5).l(17.0, -29.0).l(17.5 + sw, -18.0).p(), c3([245, 197, 66]), 1.8, t);
        self.fill(circle(17.5 + sw, -17.0, 2.0), c3([245, 197, 66]), t);
    }

    fn head_parts(&mut self, t: Transform, k: &CatLook, tassel: bool) {
        let ink = self.ink();
        self.ear(t, k.ears, false);
        self.ear(t, k.ears, true);
        for m in [1.0f32, -1.0] {
            let tf = t.pre_scale(m, 1.0);
            let tuft = P::new().m(-29.0, -3.0).l(-37.5, 5.0).l(-31.5, 6.5).l(-35.5, 12.5).l(-25.0, 14.0).z().p();
            self.fo(tuft, self.fur(), tf);
        }
        let shape = P::new()
            .m(-32.0, 2.0)
            .c(-32.0, -16.0, -18.0, -26.0, 0.0, -26.0)
            .c(18.0, -26.0, 32.0, -16.0, 32.0, 2.0)
            .c(32.0, 18.0, 18.0, 24.0, 0.0, 24.0)
            .c(-18.0, 24.0, -32.0, 18.0, -32.0, 2.0)
            .z()
            .p();
        self.fo(shape, self.fur(), t);
        let d = self.dark();
        self.stroke(seg(0.0, -24.5, 0.0, -17.5), d, 2.8, t);
        self.stroke(seg(-7.5, -23.5, -6.2, -18.5), d, 2.5, t);
        self.stroke(seg(7.5, -23.5, 6.2, -18.5), d, 2.5, t);
        self.stroke(seg(-31.0, -3.0, -25.5, -1.5), d, 2.2, t);
        self.stroke(seg(31.0, -3.0, 25.5, -1.5), d, 2.2, t);
        let b = self.belly();
        self.fill(circle(-5.2, 11.0, 7.2), b, t);
        self.fill(circle(5.2, 11.0, 7.2), b, t);
        self.fill(oval(0.0, 15.5, 6.5, 5.0), b, t);
        if k.blush > 0.01 {
            let pk = [255, 128, 146];
            self.fill(oval(-21.0, 9.5, 5.2, 3.2), c4(pk, 0.55 * k.blush), t);
            self.fill(oval(21.0, 9.5, 5.2, 3.2), c4(pk, 0.55 * k.blush), t);
        }
        self.eye(t, k, -1.0);
        self.eye(t, k, 1.0);
        let nose = P::new().m(-3.3, 4.6).q(0.0, 3.7, 3.3, 4.6).q(1.3, 8.2, 0.0, 8.2).q(-1.3, 8.2, -3.3, 4.6).z().p();
        self.fow(nose, c3(self.pal.nose), 1.2, t);
        match k.mouth {
            Mouth::W | Mouth::Tongue => {
                if k.mouth == Mouth::Tongue {
                    self.fow(oval(1.6, 13.4, 2.4, 3.0), c3([246, 120, 140]), 1.3, t);
                }
                self.stroke(seg(0.0, 8.0, 0.0, 9.8), ink, 1.6, t);
                self.stroke(P::new().m(-6.0, 9.0).q(-3.0, 13.0, 0.0, 9.8).q(3.0, 13.0, 6.0, 9.0).p(), ink, 1.6, t);
            }
            Mouth::Open(f) => {
                let f = f.clamp(0.0, 1.0);
                self.stroke(seg(0.0, 8.0, 0.0, 9.0), ink, 1.6, t);
                self.fow(oval(0.0, 12.0 + f * 1.5, 3.4 + f * 1.4, 2.4 + f * 3.6), c3([122, 40, 58]), 1.5, t);
                self.fill(oval(0.0, 13.5 + f * 3.0, 2.4 + f, 1.2 + f * 1.2), c3([246, 120, 140]), t);
            }
            Mouth::Smile => {
                self.stroke(seg(0.0, 8.0, 0.0, 9.0), ink, 1.6, t);
                let p = P::new().m(-5.5, 9.4).q(0.0, 17.5, 5.5, 9.4).z().p();
                self.fow(p, c3([122, 40, 58]), 1.5, t);
                self.fill(oval(0.0, 13.0, 2.6, 1.5), c3([246, 120, 140]), t);
            }
            Mouth::Flat => {
                self.stroke(seg(0.0, 8.0, 0.0, 10.0), ink, 1.6, t);
                self.stroke(seg(-4.0, 11.0, 4.0, 11.0), ink, 1.6, t);
            }
            Mouth::Frown => {
                self.stroke(seg(0.0, 8.0, 0.0, 9.5), ink, 1.6, t);
                self.stroke(P::new().m(-5.0, 13.0).q(0.0, 8.8, 5.0, 13.0).p(), ink, 1.6, t);
            }
        }
        let wc = c4(self.pal.ink, 0.65);
        for m in [1.0f32, -1.0] {
            let tf = t.pre_scale(m, 1.0);
            self.stroke(P::new().m(17.0, 7.0).q(26.0, 4.0, 35.0, 4.5).p(), wc, 1.2, tf);
            self.stroke(P::new().m(17.0, 10.5).q(26.0, 10.0, 34.0, 13.0).p(), wc, 1.2, tf);
        }
        if k.prey {
            let mt = t.pre_rotate_at((k.time * 3.1).sin() * 7.0, 0.0, 11.0).pre_translate(0.0, 11.0).pre_scale(1.3, 1.3).pre_translate(0.0, -11.0);
            self.mouse_hang(mt, k.time);
        }
        if k.glow > 0.01 {
            self.glow(0.0, 14.0, 30.0, [150, 205, 255], 0.38 * k.glow, t);
        }
        if k.headphones {
            let band = P::new().m(-30.0, -1.0).c(-31.0, -36.0, 31.0, -36.0, 30.0, -1.0).p();
            self.limb(band, c3([255, 143, 177]), 3.6, t);
            for m in [1.0f32, -1.0] {
                let tf = t.pre_scale(m, 1.0);
                self.fo(rrect(26.0, -7.0, 11.5, 19.0, 5.0), c3([255, 143, 177]), tf);
                self.fill(rrect(28.5, -4.0, 6.0, 13.0, 3.0), c3([255, 205, 220]), tf);
            }
        }
        if k.cap {
            let navy = c3([45, 48, 72]);
            self.fo(rrect(-12.0, -31.0, 24.0, 9.0, 2.0), navy, t);
            let board = P::new().m(-25.0, -31.0).l(0.0, -40.0).l(25.0, -31.0).l(0.0, -23.5).z().p();
            self.fo(board, navy, t);
            if tassel {
                self.tassel(t, k.time);
            }
        }
    }

    fn tail(&mut self, p: Option<Path>, t: Transform) {
        self.limb(p, self.fur(), 7.8, t);
    }

    fn paw(&mut self, x: f32, y: f32, t: Transform) {
        self.fo(oval(x, y, 6.6, 4.8), self.belly(), t);
        self.stroke(seg(x - 1.6, y + 1.0, x - 1.6, y + 3.6), c4(self.pal.ink, 0.6), 1.0, t);
        self.stroke(seg(x + 1.6, y + 1.0, x + 1.6, y + 3.6), c4(self.pal.ink, 0.6), 1.0, t);
    }

    fn arm(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, t: Transform) {
        self.limb(seg(x1, y1, x2, y2), self.fur(), 9.5, t);
        self.paw(x2, y2, t);
    }

    fn phone(&mut self, cx: f32, cy: f32, rot: f32, scr: PhoneScreen, time: f32, t: Transform) {
        let t = t.pre_translate(cx, cy).pre_rotate(rot);
        self.fo(rrect(-8.0, -13.0, 16.0, 26.0, 3.5), c3([45, 45, 60]), t);
        let sc = match scr {
            PhoneScreen::Ai => [190, 235, 210],
            PhoneScreen::AiWrong => [255, 196, 190],
            PhoneScreen::Feed => [170, 214, 255],
        };
        self.fill(rrect(-6.0, -10.5, 12.0, 20.0, 2.0), c3(sc), t);
        match scr {
            PhoneScreen::Feed => {
                let off = (time * 1.6).fract() * 8.0;
                for i in 0..3 {
                    let y = -9.0 + i as f32 * 8.0 - off + 8.0;
                    if y < 6.0 {
                        self.fill(rrect(-4.5, y, 9.0, 5.0, 1.2), c4([255, 255, 255], 0.85), t);
                    }
                }
            }
            PhoneScreen::Ai => {
                self.fill(rrect(-4.5, -7.5, 7.0, 3.5, 1.5), c4([255, 255, 255], 0.9), t);
                self.fill(rrect(-2.0, -2.5, 6.5, 3.5, 1.5), c4([90, 170, 120], 0.9), t);
                self.fill(rrect(-4.5, 2.5, 8.0, 3.5, 1.5), c4([255, 255, 255], 0.9), t);
            }
            PhoneScreen::AiWrong => {
                self.stroke(seg(0.0, -6.0, 0.0, 1.0), c3([220, 50, 60]), 2.4, t);
                self.fill(circle(0.0, 5.0, 1.4), c3([220, 50, 60]), t);
            }
        }
    }

    fn gamepad(&mut self, time: f32, t: Transform) {
        let col = c3([124, 134, 255]);
        self.fo(oval(-15.0, -38.0, 7.0, 7.0), col, t);
        self.fo(oval(15.0, -38.0, 7.0, 7.0), col, t);
        self.fo(rrect(-20.0, -51.0, 40.0, 15.0, 7.0), col, t);
        let dk = c3([50, 52, 90]);
        self.fill(rrect(-14.0, -45.5, 8.0, 2.6, 1.0), dk, t);
        self.fill(rrect(-11.3, -48.2, 2.6, 8.0, 1.0), dk, t);
        self.fill(circle(9.0, -46.5, 1.9), c3([255, 96, 110]), t);
        self.fill(circle(13.2, -43.5, 1.9), c3([110, 220, 140]), t);
        let blink = ((time * 2.0).sin() > 0.0) as i32 as f32;
        self.fill(circle(0.0, -47.0, 1.0), c4([255, 255, 160], 0.5 + 0.5 * blink), t);
    }

    fn pencil(&mut self, px: f32, py: f32, t: Transform) {
        let body = seg(px + 1.0, py - 3.0, px + 8.0, py - 17.0);
        self.limb(body, c3([246, 201, 69]), 3.2, t);
        self.fill(circle(px + 8.3, py - 17.6, 2.0), c3([246, 150, 170]), t);
        self.fill(circle(px + 0.4, py - 1.6, 1.2), self.ink(), t);
    }

    pub fn cat_back(&mut self, base: Transform, k: &CatLook) -> (f32, f32) {
        let sx = 1.0 + (1.0 - k.squash) * 0.7;
        let base = base.pre_scale(sx, k.squash);
        let prev = crate::olc::enter(crate::olc::Seg::Cat);
        let head = match k.pose {
            Pose::Sit => self.sit_back(base, k),
            Pose::Loaf => self.loaf_back(base, k),
            Pose::Side(legs) => self.side(base, k, legs),
            Pose::Hang => self.hang(base, k),
            Pose::Bow => self.bow_back(base, k),
        };
        crate::olc::enter(prev);
        head
    }

    pub fn cat_front(&mut self, base: Transform, k: &CatLook) {
        let sx = 1.0 + (1.0 - k.squash) * 0.7;
        let base = base.pre_scale(sx, k.squash);
        let prev = crate::olc::enter(crate::olc::Seg::Cat);
        match k.pose {
            Pose::Sit => self.sit_front(base, k),
            Pose::Loaf => self.loaf_front(base, k),
            Pose::Bow => self.bow_front(base, k),
            _ => {}
        }
        crate::olc::enter(prev);
    }

    fn head_key(&self, s: f32, k: &CatLook) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let p = &self.pal;
        (p.fur, p.dark, p.belly, p.ear, p.nose, p.iris, p.pupil, p.ink, p.line).hash(&mut h);
        let mouth = if let Mouth::Open(f) = k.mouth { f } else { 0.0 };
        let timed = k.prey || k.eyes == Eyes::Dizzy;
        for v in [s, k.ears, k.look.0, k.look.1, k.blink, k.blush, k.glow, mouth, if timed { k.time } else { 0.0 }] {
            v.to_bits().hash(&mut h);
        }
        std::mem::discriminant(&k.eyes).hash(&mut h);
        std::mem::discriminant(&k.mouth).hash(&mut h);
        (k.prey, k.headphones, k.cap).hash(&mut h);
        h.finish() | 1
    }

    fn head_c(&mut self, t: Transform, k: &CatLook) {
        let s0 = (t.sx * t.sy - t.kx * t.ky).abs().sqrt();
        if !HEAD_CACHE.with(|c| c.get()) || !(s0 > 0.05) {
            return self.head(t, k);
        }
        let pal = self.pal;
        let done = HEAD.with(|hc| {
            let mut hc = hc.borrow_mut();
            let s = if hc.s > 0.0 && (s0 / hc.s - 1.0).abs() < 0.03 { hc.s } else { s0 };
            let key = self.head_key(s, k);
            #[cfg(test)]
            if key == hc.key {
                head_stat(0);
            }
            if key != hc.key {
                if key != hc.last {
                    hc.last = key;
                    #[cfg(test)]
                    head_stat(2);
                    return false;
                }
                #[cfg(test)]
                head_stat(1);
                let r = s * HEAD_SS;
                let (w, h) = ((HEAD_HW * r).ceil() as u32 * 2, (HEAD_HH * r).ceil() as u32 * 2);
                if hc.pm.as_ref().map_or(true, |p| p.width() != w || p.height() != h) {
                    hc.pm = Pixmap::new(w, h);
                }
                let Some(pm) = hc.pm.as_mut() else { return false };
                pm.fill(Color::TRANSPARENT);
                Ctx { pm, pal }.head_parts(Transform::from_row(r, 0.0, 0.0, r, (w / 2) as f32, (h / 2) as f32), k, false);
                hc.key = key;
                hc.s = s;
            }
            hc.last = key;
            let Some(pm) = hc.pm.as_ref() else { return false };
            let r = hc.s * HEAD_SS;
            let (cw, ch) = ((pm.width() / 2) as f32, (pm.height() / 2) as f32);
            let mut d = Transform::from_row(t.sx / r, t.ky / r, t.kx / r, t.sy / r, t.tx, t.ty).pre_translate(-cw, -ch);
            if d.is_translate() && (d.tx.fract() != 0.0 || d.ty.fract() != 0.0) {
                d.sx = 1.000_004;
            }
            let paint = PixmapPaint { quality: FilterQuality::Bilinear, ..Default::default() };
            self.pm.draw_pixmap(0, 0, pm.as_ref(), &paint, d, None);
            true
        });
        if !done {
            self.head(t, k);
        } else if k.cap {
            self.tassel(t, k.time);
        }
    }

    fn head_t(&self, base: Transform, x: f32, y: f32, k: &CatLook) -> Transform {
        base.pre_translate(x, y + k.head_dy).pre_rotate(k.head_tilt)
    }

    fn sit_back(&mut self, base: Transform, k: &CatLook) -> (f32, f32) {
        let br = k.breathe;
        let tw = k.tail;
        if k.paws != Paws::HoldTail {
            let tail = P::new().m(18.0, -8.0).c(46.0, -4.0, 54.0 + 8.0 * tw, -26.0, 41.0 + 12.0 * tw, -49.0 + 3.0 * tw.abs()).p();
            self.tail(tail, base);
        }
        let tb = base.pre_scale(1.0 + 0.015 * br, 1.0 + 0.022 * br);
        let body = P::new()
            .m(-29.0, -2.0)
            .c(-31.0, -26.0, -22.0, -50.0, 0.0, -52.0)
            .c(22.0, -50.0, 31.0, -26.0, 29.0, -2.0)
            .q(0.0, 3.0, -29.0, -2.0)
            .z()
            .p();
        self.fo(body, self.fur(), tb);
        self.fill(oval(0.0, -23.0, 13.5, 17.5), self.belly(), tb);
        let d = self.dark();
        self.stroke(P::new().m(-27.5, -26.0).q(-22.0, -24.0, -20.0, -19.0).p(), d, 2.4, tb);
        self.stroke(P::new().m(27.5, -26.0).q(22.0, -24.0, 20.0, -19.0).p(), d, 2.4, tb);
        self.fo(oval(-18.5, -3.0, 10.5, 5.6), self.belly(), base);
        self.fo(oval(18.5, -3.0, 10.5, 5.6), self.belly(), base);
        let ht = self.head_t(base, 0.0, -64.0 - br * 0.8, k);
        self.head_c(ht, k);
        map(ht, 0.0, 0.0)
    }

    fn sit_front(&mut self, base: Transform, k: &CatLook) {
        let t = k.time;
        match k.paws {
            Paws::Down => {
                self.arm(-9.0, -31.0, -8.5, -5.0, base);
                self.arm(9.0, -31.0, 8.5, -5.0, base);
            }
            Paws::Hidden => {}
            Paws::Table => {
                self.arm(-9.0, -46.0, -12.0, -34.0, base);
                self.arm(9.0, -46.0, 12.0, -34.0, base);
            }
            Paws::Write | Paws::Exam => {
                let sp = if k.paws == Paws::Exam { 16.0 } else { 9.0 };
                self.arm(-9.0, -46.0, -13.0, -34.0, base);
                let px = 11.0 + 2.6 * (t * sp).sin();
                let py = -35.0 + 1.0 * (t * sp * 1.3).cos();
                self.pencil(px, py, base);
                self.arm(9.0, -46.0, px, py, base);
            }
            Paws::Phone => {
                let scr = k.screen;
                self.phone(1.0, -49.0, -8.0, scr, t, base);
                self.arm(-9.0, -42.0, -8.0, -43.0, base);
                self.arm(9.0, -42.0, 9.5, -44.0, base);
            }
            Paws::Pad => {
                self.gamepad(t, base);
                let j1 = (t * 17.0).sin() * 0.9;
                let j2 = (t * 13.0 + 1.0).sin() * 0.9;
                self.arm(-10.0, -46.0, -15.0 + j1, -41.0, base);
                self.arm(10.0, -46.0, 15.0 + j2, -41.0, base);
            }
            Paws::Cheer => {
                let w = (t * 10.0).sin() * 3.0;
                self.arm(-13.0, -44.0, -34.0, -64.0 + w, base);
                self.arm(13.0, -44.0, 34.0, -64.0 - w, base);
            }
            Paws::Wave => {
                self.arm(-9.0, -31.0, -8.5, -5.0, base);
                let w = (t * 9.0).sin() * 4.5;
                self.arm(13.0, -44.0, 34.0 + w, -66.0, base);
            }
            Paws::Reach => {
                self.arm(-9.0, -46.0, -12.0, -34.0, base);
                let tap = (t * 14.0).sin().max(0.0) * 3.0;
                self.arm(12.0, -47.0, 47.0 + tap * 0.4, -50.0 - tap, base);
            }
            Paws::Groom => {
                self.arm(-9.0, -31.0, -8.5, -5.0, base);
                let w = (t * 12.0).sin() * 1.6;
                self.arm(9.0, -42.0, 5.0 + w, -53.0 + k.head_dy, base);
            }
            Paws::Stretch => {
                let a = k.stretch.clamp(0.0, 1.0);
                let w = (t * 31.0).sin() * 0.8 * a;
                for m in [-1.0f32, 1.0] {
                    let (x1, y1) = (lerp(9.0, 13.0, a) * m, lerp(-31.0, -46.0, a));
                    let (x2, y2) = (lerp(8.5, 35.0, a) * m + w * m, lerp(-5.0, -92.0, a) - w);
                    self.arm(x1, y1, x2, y2, base);
                }
            }
            Paws::Knead => {
                let p = t * 6.5;
                for (m, l) in [(-1.0f32, p.sin()), (1.0, -p.sin())] {
                    let lift = l.max(0.0) * 7.0;
                    self.arm(9.0 * m, -31.0, 11.0 * m, -14.0 - lift, base);
                }
            }
            Paws::HoldTail => {
                let w = (t * 5.0).sin() * 1.5;
                let tail = P::new().m(20.0, -6.0).c(46.0, -6.0, 38.0 + w, -40.0, 6.0, -53.0).p();
                self.tail(tail, base);
                self.arm(-9.0, -42.0, 12.0, -45.0, base);
                self.arm(10.0, -38.0, 27.0, -33.0, base);
            }
        }
    }

    fn loaf_back(&mut self, base: Transform, k: &CatLook) -> (f32, f32) {
        let br = k.breathe;
        let tb = base.pre_scale(1.0 + 0.02 * br, 1.0 + 0.035 * br);
        self.fo(oval(0.0, -18.0, 41.0, 19.0), self.fur(), tb);
        let d = self.dark();
        self.stroke(P::new().m(-22.0, -33.0).q(-18.0, -26.0, -21.0, -20.0).p(), d, 2.6, tb);
        self.stroke(P::new().m(24.0, -32.0).q(19.0, -26.0, 22.0, -20.0).p(), d, 2.6, tb);
        self.stroke(P::new().m(33.0, -26.0).q(29.0, -22.0, 31.0, -16.0).p(), d, 2.4, tb);
        let hy = -43.0 - br * 0.6;
        let ht = self.head_t(base, 0.0, hy, k);
        self.head_c(ht, k);
        map(ht, 0.0, 0.0)
    }

    fn loaf_front(&mut self, base: Transform, k: &CatLook) {
        let tw = k.tail * 3.0;
        let tail = P::new().m(36.0, -10.0).c(42.0, 0.0, 12.0, 1.0 + tw * 0.3, -24.0 + tw, -1.0).p();
        if k.paws == Paws::Phone {
            self.tail(tail, base);
            self.phone(0.0, -21.0, -6.0, k.screen, k.time, base);
            self.paw(-9.5, -18.0, base);
            self.paw(9.5, -19.0, base);
        } else {
            self.paw(-10.0, -3.5, base);
            self.paw(10.0, -3.5, base);
            self.tail(tail, base);
        }
    }

    fn side(&mut self, base: Transform, k: &CatLook, legs: Legs) -> (f32, f32) {
        let t = base.pre_scale(k.facing, 1.0);
        let ph = k.walk;
        let (amp, lift, bob) = match legs {
            Legs::Walk => (7.0, 5.0, (ph * 2.0).sin().abs() * 1.2),
            Legs::Run => (13.0, 8.0, (ph).sin().abs() * 4.0),
            _ => (0.0, 0.0, 0.0),
        };
        let crouch = legs == Legs::Crouch;
        let by = if crouch { -21.0 } else { -31.0 - bob };
        let t = t.pre_rotate_at(k.rot * k.facing, 0.0, by);
        let leg = |s: &mut Self, x: f32, phase: f32, near: bool| {
            let (dx, dy, top) = match legs {
                Legs::Spread => (if x > 0.0 { 12.0 } else { -12.0 }, -6.0, by + 4.0),
                Legs::Crouch => (if x > 0.0 { 5.0 } else { -5.0 }, 0.0, by + 4.0),
                Legs::Stand => (0.0, 0.0, by + 4.0),
                _ => (phase.sin() * amp, -(phase.cos().max(0.0)) * lift, by + 4.0),
            };
            let col = if near { s.fur() } else { s.dark() };
            s.limb(seg(x, top, x + dx, -4.5 + dy), col, 9.0, t);
            s.fo(oval(x + dx + 1.5, -4.0 + dy, 5.8, 4.0), if near { s.belly() } else { s.dark() }, t);
        };
        let tw = k.tail;
        let pts: [(f32, f32); 3] = if legs == Legs::Run {
            [(-46.0, by - 6.0), (-58.0, by - 14.0 + 6.0 * tw), (-66.0, by - 22.0 + 8.0 * tw)]
        } else {
            [(-46.0, by - 8.0), (-50.0 + 4.0 * tw, by - 30.0), (-40.0 + 6.0 * tw, by - 44.0)]
        };
        let cu = k.curl.clamp(0.0, 1.0);
        let curled = [(-52.0, by - 12.0), (-50.0 + 3.0 * tw, by - 48.0), (-27.0 + 4.0 * tw, by - 47.0 + 3.0 * tw)];
        let p = [0, 1, 2].map(|i| (lerp(pts[i].0, curled[i].0, cu), lerp(pts[i].1, curled[i].1, cu)));
        let tail = P::new().m(-30.0, by - 4.0).c(p[0].0, p[0].1, p[1].0, p[1].1, p[2].0, p[2].1).p();
        self.tail(tail, t);
        leg(self, 20.0, ph + std::f32::consts::PI, false);
        leg(self, -20.0, ph, false);
        let (rx, ry) = if legs == Legs::Run { (36.0, 16.5) } else { (33.0, 18.0) };
        self.fo(oval(0.0, by, rx, ry), self.fur(), t);
        self.fill(oval(4.0, by + 9.0, 20.0, 7.0), self.belly(), t);
        let d = self.dark();
        for x in [-14.0f32, -4.0, 6.0] {
            self.stroke(P::new().m(x, by - 17.0).q(x + 3.0, by - 11.0, x + 1.0, by - 6.0).p(), d, 2.4, t);
        }
        leg(self, 20.0, ph, true);
        leg(self, -20.0, ph + std::f32::consts::PI, true);
        let mut kk = *k;
        if legs == Legs::Run {
            kk.ears = kk.ears.min(-0.5);
        }
        let hx = lerp(26.0, 5.0, cu) * k.facing;
        let ht = base
            .pre_rotate_at(k.rot * k.facing, 0.0, by)
            .pre_translate(hx, by - 19.0 - 9.0 * cu + k.head_dy)
            .pre_rotate(k.head_tilt * k.facing)
            .pre_scale(0.92, 0.92);
        kk.look = (lerp(k.look.0 * 0.4 + k.facing.signum() * 0.7, -k.facing.signum(), cu), k.look.1);
        self.head_c(ht, &kk);
        map(ht, 0.0, 0.0)
    }

    fn bow_frame(&self, base: Transform, k: &CatLook) -> (Transform, f32, (f32, f32), f32) {
        let a = k.stretch.clamp(0.0, 1.0);
        let t = base.pre_scale(k.facing, 1.0);
        let (bx, by, rot) = (lerp(0.0, -1.0, a), lerp(-31.0, -30.0, a), 26.0 * a);
        (t, a, (bx, by), rot)
    }

    fn bow_pt(c: (f32, f32), rot: f32, px: f32, py: f32) -> (f32, f32) {
        let (sn, cs) = rot.to_radians().sin_cos();
        (c.0 + px * cs - py * sn, c.1 + px * sn + py * cs)
    }

    fn bow_back(&mut self, base: Transform, k: &CatLook) -> (f32, f32) {
        let (t, a, c, rot) = self.bow_frame(base, k);
        let bt = t.pre_translate(c.0, c.1).pre_rotate(rot);
        let tw = k.tail;
        let (rx, ry) = Self::bow_pt(c, rot, -30.0, -4.0);
        let tail = P::new()
            .m(rx, ry)
            .c(rx - 16.0, ry - 4.0 - 6.0 * a, rx - 20.0 + 4.0 * tw, ry - 26.0 - 12.0 * a, rx - 10.0 + 6.0 * tw - 4.0 * a, ry - 40.0 - 14.0 * a)
            .p();
        self.tail(tail, t);
        let hip = Self::bow_pt(c, rot, -20.0, 4.0);
        let sh = Self::bow_pt(c, rot, 20.0, 4.0);
        let d = self.dark();
        self.limb(seg(hip.0 - 3.0, hip.1, -23.0 - 2.0 * a, -4.5), d, 9.0, t);
        self.fo(oval(-21.5 - 2.0 * a, -4.0, 5.8, 4.0), d, t);
        let (el, pw) = self.bow_arm(sh, a, -1.5);
        self.limb(P::new().m(sh.0 - 2.0, sh.1).l(el.0, el.1).l(pw.0, pw.1).p(), d, 9.0, t);
        self.fo(oval(pw.0 + 1.5, pw.1 + 0.5, 5.8, 4.0), d, t);
        self.fo(oval(0.0, 0.0, 33.0, 18.0), self.fur(), bt);
        self.fill(oval(4.0, 9.0, 20.0, 7.0), self.belly(), bt);
        for x in [-14.0f32, -4.0, 6.0] {
            self.stroke(P::new().m(x, -17.0).q(x + 3.0, -11.0, x + 1.0, -6.0).p(), d, 2.4, bt);
        }
        self.limb(seg(hip.0, hip.1, -20.0 - 3.0 * a, -4.5), self.fur(), 9.0, t);
        self.fo(oval(-18.5 - 3.0 * a, -4.0, 5.8, 4.0), self.belly(), t);
        let (el, _) = self.bow_arm(sh, a, 0.0);
        self.limb(seg(sh.0, sh.1, el.0, el.1), self.fur(), 9.0, t);
        let mut kk = *k;
        kk.look = (k.look.0 * 0.4 + k.facing * 0.7, k.look.1);
        let ht = base
            .pre_translate(lerp(26.0, 37.0, a) * k.facing, lerp(-50.0, -30.0, a) + k.head_dy)
            .pre_rotate(k.head_tilt * k.facing)
            .pre_scale(0.92, 0.92);
        self.head_c(ht, &kk);
        map(ht, 0.0, 0.0)
    }

    fn bow_arm(&self, sh: (f32, f32), a: f32, back: f32) -> ((f32, f32), (f32, f32)) {
        let foot = (20.0 + back, -4.5);
        let el = (lerp((sh.0 + foot.0) * 0.5, 25.0 + back, a), lerp((sh.1 + foot.1) * 0.5, -6.0, a));
        let pw = (lerp(foot.0, 58.0 + back * 3.0, a), lerp(foot.1, -5.5, a));
        (el, pw)
    }

    fn bow_front(&mut self, base: Transform, k: &CatLook) {
        let (t, a, c, rot) = self.bow_frame(base, k);
        let sh = Self::bow_pt(c, rot, 20.0, 4.0);
        let (el, pw) = self.bow_arm(sh, a, 0.0);
        self.limb(seg(el.0, el.1, pw.0, pw.1), self.fur(), 9.0, t);
        self.fo(oval(pw.0 + 1.5, pw.1 + 0.5, 5.8, 4.0), self.belly(), t);
    }

    fn hang(&mut self, base: Transform, k: &CatLook) -> (f32, f32) {
        let t = base.pre_rotate(k.rot);
        let sw = (k.time * 2.2).sin();
        let tail = P::new().m(0.0, 98.0).c(5.0, 118.0, -8.0 + sw * 8.0, 128.0, 3.0 + sw * 10.0, 146.0).p();
        self.tail(tail, t);
        for m in [-1.0f32, 1.0] {
            self.limb(seg(12.0 * m, 92.0, 13.0 * m, 108.0), self.fur(), 9.5, t);
            self.fo(oval(13.5 * m, 111.0, 6.4, 5.0), self.belly(), t);
        }
        self.fo(oval(0.0, 70.0, 20.0, 31.0), self.fur(), t);
        self.fill(oval(0.0, 75.0, 11.5, 20.0), self.belly(), t);
        for m in [-1.0f32, 1.0] {
            let dang = (k.time * 3.0 + m).sin() * 1.5;
            self.arm(10.0 * m, 50.0, 13.0 * m + dang, 80.0, t);
        }
        let ht = t.pre_translate(0.0, 24.0 + k.head_dy).pre_rotate(k.head_tilt);
        self.head_c(ht, k);
        map(ht, 0.0, 0.0)
    }

    pub fn bed_back(&mut self, t: Transform) {
        let rim = c3([170, 150, 224]);
        self.fo(oval(0.0, -15.0, 53.0, 15.0), rim, t);
        self.fill(oval(0.0, -13.5, 43.0, 9.5), c3([238, 228, 252]), t);
        self.fo(rrect(-40.0, -27.0, 23.0, 12.0, 6.0), c3([255, 214, 226]), t);
        self.stroke(seg(-35.0, -21.0, -22.0, -21.0), c4([230, 150, 180], 0.8), 1.2, t);
    }

    pub fn bed_front(&mut self, t: Transform) {
        let rim = c3([170, 150, 224]);
        let p = P::new()
            .m(-53.0, -15.0)
            .q(-52.0, 3.5, 0.0, 3.5)
            .q(52.0, 3.5, 53.0, -15.0)
            .q(36.0, -4.0, 0.0, -4.0)
            .q(-36.0, -4.0, -53.0, -15.0)
            .z()
            .p();
        self.fo(p, rim, t);
        self.stroke(P::new().m(-38.0, -6.0).q(0.0, 1.5, 38.0, -6.0).p(), c4([255, 255, 255], 0.35), 2.0, t);
    }

    pub fn puff(&mut self, t: Transform, p: f32) {
        let a = (1.0 - p).powf(0.7);
        let grow = 0.6 + p * 0.8;
        for i in 0..9 {
            let ang = i as f32 * 0.698 + p * 1.5;
            let d = (18.0 + 40.0 * p) * if i % 2 == 0 { 1.0 } else { 0.7 };
            let (x, y) = (ang.cos() * d * 1.6, -38.0 + ang.sin() * d * 0.8);
            let r = (13.0 + (i % 3) as f32 * 4.0) * grow;
            self.fill(circle(x, y, r), c4([255, 255, 255], 0.92 * a), t);
            self.stroke(circle(x, y, r), c4([200, 196, 214], 0.6 * a), 1.5, t);
        }
        for i in 0..5 {
            let ang = i as f32 * 1.26 + 0.4;
            let d = 30.0 + 70.0 * p;
            self.star(t.pre_translate(ang.cos() * d * 1.4, -40.0 + ang.sin() * d * 0.7).pre_scale(0.8, 0.8), a);
        }
    }

    pub fn bowl(&mut self, t: Transform, fill: f32, text: &mut Text, scale: f32) {
        if fill > 0.01 {
            let h = 3.0 + 3.5 * fill;
            self.fo(oval(122.0, -12.0 - h * 0.4, 14.0, h), c3([196, 134, 82]), t);
            for (x, y) in [(-6.0f32, -1.0f32), (0.0, -2.5), (5.0, -0.5), (-2.0, 1.0)] {
                self.fill(circle(122.0 + x, -12.0 - h * 0.4 + y, 1.6), c3([150, 96, 56]), t);
            }
        }
        let p = P::new().m(104.0, -13.0).l(140.0, -13.0).q(140.0, -3.0, 133.0, 0.5).l(111.0, 0.5).q(104.0, -3.0, 104.0, -13.0).z().p();
        self.fo(p, c3([236, 104, 126]), t);
        let (x, y) = map(t, 122.0, -2.5);
        text.draw_centered(self.pm, Face::Bold, 9.0 * scale, x, y, "Q", [255, 255, 255, 230]);
    }

    pub fn lamp(&mut self, t: Transform, on: bool) {
        if on {
            self.glow(52.0, -92.0, 78.0, [255, 214, 130], 0.42, t);
            self.fill(oval(30.0, -45.0, 52.0, 8.0), c4([255, 230, 150], 0.28), t);
        }
        let metal = c3([110, 116, 140]);
        self.limb(P::new().m(74.0, -49.0).l(76.0, -96.0).l(62.0, -104.0).p(), metal, 2.6, t);
        self.fo(oval(74.0, -49.0, 10.5, 3.4), metal, t);
        let st = t.pre_translate(57.0, -103.0).pre_rotate(-28.0);
        let shade = P::new().m(-7.0, -6.0).l(7.0, -6.0).l(13.0, 6.0).l(-13.0, 6.0).z().p();
        self.fo(shade, c3([255, 196, 92]), st);
        if on {
            self.fill(oval(0.0, 6.5, 7.0, 2.3), c3([255, 250, 214]), st);
        }
    }

    pub fn kotatsu(&mut self, t: Transform, sc: &SceneInfo, text: &mut Text, scale: f32) {
        let blanket = P::new()
            .m(-84.0, -37.0)
            .l(84.0, -37.0)
            .q(91.0, -17.0, 88.0, -2.0)
            .q(66.0, 4.5, 44.0, -1.0)
            .q(22.0, 4.5, 0.0, -1.0)
            .q(-22.0, 4.5, -44.0, -1.0)
            .q(-66.0, 4.5, -88.0, -2.0)
            .q(-91.0, -17.0, -84.0, -37.0)
            .z()
            .p();
        self.fo(blanket, c3([232, 112, 112]), t);
        let stripe = c4([250, 168, 150], 0.75);
        for x in [-56.0f32, -28.0, 0.0, 28.0, 56.0] {
            self.stroke(seg(x * 1.02, -35.0, x * 1.05, -4.0), stripe, 3.4, t);
        }
        self.stroke(seg(-86.0, -20.0, 87.0, -20.0), c4([200, 80, 90], 0.45), 2.6, t);
        let top = P::new().m(-76.0, -48.0).l(76.0, -48.0).l(87.0, -39.0).l(-87.0, -39.0).z().p();
        self.fo(top, c3([216, 164, 112]), t);
        self.fo(rrect(-88.0, -40.0, 176.0, 6.0, 2.0), c3([178, 122, 78]), t);

        let cols = [[120, 160, 230], [130, 200, 150], [240, 190, 90], [200, 130, 210], [240, 120, 110], [110, 200, 210]];
        let n = sc.level.min(6) as usize;
        for i in 0..n {
            let y = -48.0 - i as f32 * 5.0;
            let off = if i % 2 == 0 { 0.0 } else { 1.5 };
            self.fo(rrect(-80.0 + off, y - 5.0, 22.0, 5.0, 1.2), c3(cols[i % 6]), t);
            self.stroke(seg(-77.0 + off, y - 2.5, -61.0 + off, y - 2.5), c4([255, 255, 255], 0.6), 1.0, t);
        }
        if sc.level >= 3 {
            let y = -48.0 - n as f32 * 5.0;
            let gold = c3([246, 196, 70]);
            self.fo(rrect(-74.0, y - 4.0, 10.0, 4.0, 1.0), gold, t);
            self.fo(rrect(-70.5, y - 8.0, 3.0, 4.0, 0.5), gold, t);
            self.fo(P::new().m(-76.0, y - 16.0).l(-62.0, y - 16.0).q(-62.0, y - 7.0, -69.0, y - 7.0).q(-76.0, y - 7.0, -76.0, y - 16.0).z().p(), gold, t);
        }

        self.stroke(P::new().m(-44.0, -57.0).q(-38.0, -54.0, -44.0, -50.0).p(), self.ink(), 2.4, t);
        self.fo(rrect(-57.0, -61.0, 14.0, 15.0, 3.0), c3([132, 184, 232]), t);
        self.fill(circle(-50.0, -54.0, 2.4), c4([255, 255, 255], 0.75), t);
        if sc.animate {
            self.steam(t, sc.time);
        }

        let paper = c3([255, 251, 238]);
        let lines = c4([150, 150, 170], 0.7);
        if sc.exam {
            let p = P::new().m(-19.0, -47.5).l(19.0, -48.0).l(23.0, -40.0).l(-22.0, -39.5).z().p();
            self.fow(p, paper, 1.6, t);
            for i in 0..3 {
                let y = -46.0 + i as f32 * 2.3;
                self.stroke(seg(-15.0, y, 12.0, y), lines, 0.8, t);
            }
            if sc.grade {
                let (x, y) = map(t, 15.0, -40.5);
                text.draw_centered(self.pm, Face::Bold, 10.0 * scale, x, y, "A+", [228, 50, 60, 255]);
            }
        } else {
            let lp = P::new().m(-1.5, -48.0).l(-29.0, -47.0).l(-32.0, -40.0).l(-1.5, -40.6).z().p();
            let rp = P::new().m(1.5, -48.0).l(29.0, -47.0).l(32.0, -40.0).l(1.5, -40.6).z().p();
            self.fill(seg(-1.5, -48.0, 1.5, -48.0), paper, t);
            self.fow(lp, paper, 1.6, t);
            self.fow(rp, paper, 1.6, t);
            for i in 0..3 {
                let f = i as f32;
                self.stroke(seg(-25.0 - f, -45.5 + f * 1.9, -5.0, -45.8 + f * 1.9), lines, 0.8, t);
                self.stroke(seg(5.0, -45.8 + f * 1.9, 25.0 + f, -45.5 + f * 1.9), lines, 0.8, t);
            }
        }

        if let Some(secs) = sc.timer {
            self.fo(rrect(36.0, -49.0, 30.0, 11.0, 3.0), c3([58, 62, 84]), t);
            let (x, y) = map(t, 51.0, -40.5);
            let s = format!("{:02}:{:02}", secs / 60, secs % 60);
            text.draw_centered(self.pm, Face::Bold, 8.5 * scale, x, y, &s, [140, 255, 170, 255]);
        }
    }

    pub fn steam(&mut self, t: Transform, time: f32) {
        for i in 0..2 {
            let ph = time * 1.4 + i as f32 * 1.7;
            let a = 0.35 * (1.0 - (ph * 0.5).fract());
            let x = -52.0 + i as f32 * 4.0;
            let st = P::new().m(x, -64.0).q(x + 3.0 * ph.sin(), -70.0, x, -76.0).q(x - 3.0 * ph.cos(), -81.0, x + 1.0, -86.0).p();
            self.stroke(st, c4([255, 255, 255], a + 0.15), 2.0, t);
        }
    }

    pub fn heart(&mut self, t: Transform, a: f32) {
        let p = P::new().m(0.0, 4.5).c(-9.0, -2.0, -5.0, -9.0, 0.0, -4.5).c(5.0, -9.0, 9.0, -2.0, 0.0, 4.5).z().p();
        let ink = c4(self.pal.ink, a);
        if let Some(p) = p {
            self.pm.fill_path(&p, &paint(c4([255, 102, 136], a)), FillRule::Winding, t, None);
            let st = Stroke { width: 1.6, line_join: LineJoin::Round, ..Default::default() };
            self.pm.stroke_path(&p, &paint(ink), &st, t, None);
        }
    }

    pub fn note(&mut self, t: Transform, col: [u8; 3], a: f32) {
        self.fill(oval(-2.5, 3.0, 3.6, 2.8), c4(col, a), t.pre_rotate(-20.0));
        self.stroke(seg(0.8, 2.0, 0.8, -9.0), c4(col, a), 1.8, t);
        self.stroke(P::new().m(0.8, -9.0).q(5.0, -7.0, 5.0, -3.0).p(), c4(col, a), 1.8, t);
    }

    pub fn zee(&mut self, t: Transform, a: f32) {
        let p = P::new().m(-4.0, -4.0).l(4.0, -4.0).l(-4.0, 4.0).l(4.0, 4.0).p();
        self.stroke(p, c4([120, 140, 230], a), 2.2, t);
    }

    pub fn star(&mut self, t: Transform, a: f32) {
        let mut p = P::new();
        for i in 0..10 {
            let ang = i as f32 * std::f32::consts::PI / 5.0 - std::f32::consts::FRAC_PI_2;
            let r = if i % 2 == 0 { 5.0 } else { 2.2 };
            let (x, y) = (ang.cos() * r, ang.sin() * r);
            p = if i == 0 { p.m(x, y) } else { p.l(x, y) };
        }
        let p = p.z().p();
        self.fow(p, c4([255, 214, 70], a), 1.2, t);
    }

    pub fn drop(&mut self, t: Transform, a: f32) {
        let p = P::new().m(0.0, -5.0).q(4.5, 1.0, 0.0, 3.5).q(-4.5, 1.0, 0.0, -5.0).z().p();
        self.fow(p, c4([120, 190, 255], a), 1.2, t);
    }

    pub fn cloud(&mut self, t: Transform, time: f32) {
        let g = c3([150, 158, 175]);
        for (x, y, r) in [(-10.0f32, 0.0f32, 8.0f32), (0.0, -4.0, 10.0), (11.0, 0.0, 8.0)] {
            self.fo(circle(x, y, r), g, t);
        }
        self.fill(rrect(-14.0, -2.0, 30.0, 9.0, 4.0), g, t);
        for i in 0..3 {
            let ph = (time * 1.8 + i as f32 * 0.33).fract();
            let x = -8.0 + i as f32 * 8.0;
            self.stroke(seg(x, 10.0 + ph * 16.0, x - 1.0, 13.0 + ph * 16.0), c4([110, 170, 240], 1.0 - ph), 1.8, t);
        }
    }

    pub fn clock(&mut self, t: Transform, time: f32) {
        self.fo(circle(0.0, 0.0, 9.0), c3([255, 255, 255]), t);
        let a1 = time * 9.0;
        let a2 = time * 0.75;
        self.stroke(seg(0.0, 0.0, a1.sin() * 6.5, -a1.cos() * 6.5), self.ink(), 1.4, t);
        self.stroke(seg(0.0, 0.0, a2.sin() * 4.0, -a2.cos() * 4.0), self.ink(), 2.0, t);
    }

    pub fn dust(&mut self, t: Transform, a: f32) {
        self.fill(circle(0.0, 0.0, 5.0), c4([220, 215, 205], a * 0.8), t);
    }

    pub fn confetti(&mut self, t: Transform, col: [u8; 3], a: f32) {
        self.fill(rrect(-2.5, -1.5, 5.0, 3.0, 0.6), c4(col, a), t);
    }

    pub fn mouse(&mut self, t: Transform, phase: f32, run: bool, time: f32) {
        let fur = c3(MOUSE_FUR);
        let pink = c3(MOUSE_PINK);
        let bob = if run { -(phase.sin().abs()) * 1.6 } else { 0.0 };
        let sniff = if run { 0.0 } else { ((time * 9.0).sin().max(0.0)) * 0.9 };
        let tw = (time * 4.0).sin() * 2.0;
        self.limb(P::new().m(-10.0, -5.0 + bob).q(-22.0, -1.0, -26.0, -9.0 + tw).q(-28.5, -15.0, -23.0, -16.5 + tw).p(), pink, 1.6, t);
        let (f1, f2) = if run { (phase.sin() * 3.5, -phase.sin() * 3.5) } else { (0.0, 0.0) };
        let lift = |v: f32| if run { -v.max(0.0) * 0.5 } else { 0.0 };
        self.fow(oval(-6.0 + f1, -1.4 + lift(f1), 3.0, 1.7), pink, 1.4, t);
        self.fow(oval(5.0 + f2, -1.4 + lift(f2), 3.0, 1.7), pink, 1.4, t);
        let b = t.pre_translate(0.0, bob);
        self.fow(circle(9.5, -16.5, 4.4), c3(MOUSE_DARK), 1.6, b);
        self.fow(oval(0.0, -7.5, 12.0, 7.5), fur, 1.8, b);
        self.fill(oval(3.0, -4.6, 7.0, 3.2), c3(MOUSE_BELLY), b);
        let h = b.pre_translate(sniff, 0.0);
        self.fow(oval(10.5, -10.0, 7.2, 6.0), fur, 1.8, h);
        self.fill(oval(9.0, -5.8, 4.4, 2.2), fur, h);
        self.fow(circle(5.0, -17.0, 5.0), fur, 1.6, h);
        self.fill(circle(5.3, -16.8, 3.0), pink, h);
        self.fow(circle(17.6, -10.2, 1.7), c3(MOUSE_NOSE), 1.0, h);
        self.fill(circle(13.0, -11.6, 1.45), c3(DARKEYE), h);
        self.fill(circle(12.6, -12.1, 0.5), c3(WHITE), h);
        self.fill(oval(12.4, -7.8, 2.0, 1.1), c4([255, 128, 146], 0.55), h);
        let wc = c4(self.pal.ink, 0.5);
        self.stroke(P::new().m(16.5, -9.5).q(20.0, -11.0, 23.0, -11.5).p(), wc, 0.8, h);
        self.stroke(P::new().m(16.5, -9.0).q(20.0, -8.5, 23.0, -7.0).p(), wc, 0.8, h);
    }

    pub fn mouse_hang(&mut self, t: Transform, time: f32) {
        let fur = c3(MOUSE_FUR);
        let pink = c3(MOUSE_PINK);
        let sw = (time * 5.0).sin();
        self.limb(P::new().m(1.5, 31.0).q(9.0, 35.0 + sw, 7.0, 41.0).q(5.0, 46.0, 10.5, 46.5).p(), pink, 1.5, t);
        self.fow(oval(-3.8 + sw * 0.6, 34.2, 2.2, 1.8), pink, 1.3, t);
        self.fow(oval(3.8 - sw * 0.6, 34.2, 2.2, 1.8), pink, 1.3, t);
        self.fow(oval(0.0, 26.5, 6.6, 7.6), fur, 1.7, t);
        self.fill(oval(0.0, 28.0, 4.0, 5.0), c3(MOUSE_BELLY), t);
        self.fow(circle(-3.2, 24.0, 1.7), pink, 1.1, t);
        self.fow(circle(3.2, 24.0, 1.7), pink, 1.1, t);
        for m in [-1.0f32, 1.0] {
            self.fow(circle(8.2 * m, 12.8, 4.3), fur, 1.5, t);
            self.fill(circle(8.4 * m, 13.0, 2.6), pink, t);
        }
        self.fow(circle(0.0, 17.0, 7.4), fur, 1.7, t);
        self.fill(circle(-2.7, 17.0, 1.35), c3(DARKEYE), t);
        self.fill(circle(2.7, 17.0, 1.35), c3(DARKEYE), t);
        self.fill(circle(-3.1, 16.5, 0.5), c3(WHITE), t);
        self.fill(circle(2.3, 16.5, 0.5), c3(WHITE), t);
        self.fill(oval(-4.6, 19.8, 1.6, 0.9), c4([255, 128, 146], 0.6), t);
        self.fill(oval(4.6, 19.8, 1.6, 0.9), c4([255, 128, 146], 0.6), t);
        self.fow(circle(0.0, 20.0, 1.3), c3(MOUSE_NOSE), 0.9, t);
    }

    pub fn cannon(&mut self, t: Transform, c: &Cannon, head: Option<&CatLook>, time: f32) -> Option<(f32, f32)> {
        let a = (c.appear / 0.35).min(1.0) - 1.0;
        let pop = 1.0 + 2.7 * a * a * a + 1.7 * a * a;
        let fade = c.fade.clamp(0.0, 1.0);
        let sc = pop * (0.3 + 0.7 * fade);
        let shake = if c.charging { (time * 55.0).sin() * 1.4 * c.charge } else { 0.0 };
        let base = t.pre_translate(shake, 0.0).pre_scale(sc, sc);
        let pv = base.pre_translate(0.0, -30.0);
        let ang = c.angle.to_degrees();
        let rc = if c.shot < 0.0 {
            0.0
        } else if c.shot < 0.05 {
            12.0 * c.shot / 0.05
        } else {
            12.0 * (1.0 - ((c.shot - 0.05) / 0.5).min(1.0)).powi(2)
        };
        let flip = if c.angle.cos() < 0.0 { -1.0 } else { 1.0 };
        let bt = pv.pre_rotate(ang).pre_scale(1.0, flip).pre_translate(-rc, 0.0);
        let wood = c3([186, 116, 74]);
        let wood_d = c3([142, 84, 52]);
        let gold = c3([246, 196, 80]);
        let navy = c3([72, 82, 140]);
        let hole = c3([40, 36, 58]);

        let cart = P::new().m(-32.0, -3.0).l(32.0, -3.0).l(20.0, -33.0).l(-20.0, -33.0).z().p();
        self.fo(cart, wood, base);
        self.stroke(seg(-26.0, -12.0, 26.0, -12.0), c4([255, 255, 255], 0.18), 2.0, base);

        let fuse_tip = (-26.0, -25.0);
        self.stroke(P::new().m(-18.0, -12.0).q(-22.0, -21.0, fuse_tip.0, fuse_tip.1).p(), c3([90, 74, 60]), 2.4, bt);
        let barrel = P::new().m(-18.0, -14.0).l(52.0, -11.0).l(52.0, 11.0).l(-18.0, 14.0).q(-27.0, 14.0, -27.0, 0.0).q(-27.0, -14.0, -18.0, -14.0).z().p();
        self.fo(circle(-29.0, 0.0, 4.5), gold, bt);
        self.fo(barrel, navy, bt);
        for x in [-12.0f32, 40.0] {
            self.fo(rrect(x, -14.0, 6.0, 28.0, 2.5), gold, bt);
        }
        self.stroke(seg(-16.0, -9.0, 48.0, -7.5), c4([255, 255, 255], 0.3), 2.6, bt);
        if c.loaded || c.charge > 0.0 {
            self.fill(rrect(-2.0, -4.5, 38.0, 9.0, 4.5), c4([30, 28, 44], 0.85), bt);
            let k = c.charge.clamp(0.0, 1.0);
            if k > 0.01 {
                let col = if k < 0.5 {
                    [lerp(120.0, 250.0, k * 2.0) as u8, lerp(210.0, 200.0, k * 2.0) as u8, lerp(120.0, 70.0, k * 2.0) as u8]
                } else {
                    [lerp(250.0, 240.0, k * 2.0 - 1.0) as u8, lerp(200.0, 84.0, k * 2.0 - 1.0) as u8, lerp(70.0, 76.0, k * 2.0 - 1.0) as u8]
                };
                self.fill(rrect(-0.5, -3.0, 35.0 * k, 6.0, 3.0), c3(col), bt);
            }
        } else {
            self.star(bt.pre_translate(16.0, 0.0).pre_scale(1.2, 1.2), 1.0);
        }
        self.fill(oval(63.0, 0.0, 3.2, 11.5), hole, bt);
        let mut hp = None;
        if let Some(k) = head {
            let gulp = (1.0 - c.load_t / 0.25).clamp(0.0, 1.0);
            let x = 70.0 - 5.0 * c.charge - 10.0 * gulp;
            let ht = bt.pre_translate(x, 0.0).pre_rotate(90.0).pre_scale(0.44, 0.44);
            self.head(ht, k);
            hp = Some(map(ht, 0.0, -10.0));
        }
        self.fo(rrect(50.0, -14.5, 13.0, 29.0, 4.0), navy, bt);
        self.fo(rrect(56.0, -15.0, 7.0, 30.0, 3.0), gold, bt);

        self.fo(circle(0.0, -15.0, 15.0), wood_d, base);
        self.stroke(circle(0.0, -15.0, 10.5), c4([255, 255, 255], 0.22), 1.5, base);
        for i in 0..6 {
            let a = i as f32 * std::f32::consts::PI / 3.0 + 0.3;
            self.stroke(seg(0.0, -15.0, a.cos() * 12.0, -15.0 + a.sin() * 12.0), wood, 2.2, base);
        }
        self.fo(circle(0.0, -15.0, 4.0), gold, base);
        self.fo(circle(0.0, 0.0, 5.0), gold, pv);

        if c.loaded {
            let (fx, fy) = fuse_tip;
            let fl = 0.6 + 0.4 * (time * 31.0).sin().abs();
            let r = if c.charging { 9.0 + 7.0 * c.charge } else { 6.0 };
            self.glow(fx, fy, r * fl, [255, 190, 80], 0.9, bt);
            self.star(bt.pre_translate(fx, fy).pre_rotate(time * 400.0).pre_scale(0.5 + 0.4 * fl, 0.5 + 0.4 * fl), 1.0);
        }

        if c.shot >= 0.0 {
            let u = c.shot;
            let sm = pv.pre_rotate(ang);
            if u < 0.15 {
                let f = 1.0 - u / 0.15;
                self.glow(68.0, 0.0, 34.0 * f + 6.0, [255, 170, 60], 0.95, sm);
                self.star(sm.pre_translate(72.0, 0.0).pre_scale(2.6 * f + 0.4, 2.6 * f + 0.4), f);
            }
            let fa = (1.0 - u / 1.3).max(0.0);
            if fa > 0.0 {
                let d = 36.0 * (1.0 - (-u * 3.0).exp());
                let (ca, sa) = (c.angle.cos(), c.angle.sin());
                for i in 0..6 {
                    let o = (i as f32 - 2.5) * 0.32;
                    let dd = d * (0.6 + 0.15 * (i % 3) as f32);
                    let (lx, ly) = (68.0 + o.cos() * dd, o.sin() * dd * 1.4);
                    let x = ca * lx - sa * ly;
                    let y = sa * lx + ca * ly - 26.0 * u;
                    let r = 6.0 + 12.0 * (u / 0.9).min(1.0) + (i % 2) as f32 * 2.0;
                    self.fill(circle(x, y, r), c4([255, 255, 255], 0.9 * fa), pv);
                    self.stroke(circle(x, y, r), c4([200, 196, 214], 0.6 * fa), 1.5, pv);
                }
            }
        }
        if c.appear < 0.6 {
            self.puff(t.pre_scale(0.6, 0.6), c.appear / 0.6);
        }
        if fade < 1.0 {
            self.puff(t.pre_scale(0.6, 0.6), 1.0 - fade);
        }
        hp
    }

    pub fn laser(&mut self, t: Transform) {
        self.glow(0.0, 0.0, 10.0, [255, 40, 40], 0.6, t);
        self.fill(circle(0.0, 0.0, 3.0), c3([255, 70, 70]), t);
        self.fill(circle(-0.8, -0.8, 1.2), c3([255, 220, 220]), t);
    }
}

pub struct SceneInfo {
    pub level: u32,
    pub lamp: bool,
    pub bowl: f32,
    pub exam: bool,
    pub grade: bool,
    pub timer: Option<u32>,
    pub animate: bool,
    pub time: f32,
}

pub fn bubble(ctx: &mut Ctx, text: &mut Text, scale: f32, hx: f32, top: f32, msg: &str, thought: bool, alpha: f32) {
    let px = 13.0 * scale;
    let max_w = 170.0 * scale;
    let lines = text.wrap(Face::Hand, px, msg, max_w);
    let lh = text.line_height(Face::Hand, px) * 0.92;
    let w = lines.iter().map(|l| text.width(Face::Hand, px, l)).fold(0.0f32, f32::max) + 18.0 * scale;
    let h = lh * lines.len() as f32 + 10.0 * scale;
    let pw = ctx.pm.width() as f32;
    let tip_y = top;
    let by = tip_y - 10.0 * scale - h;
    let bx = (hx - w / 2.0).clamp(3.0, (pw - w - 3.0).max(3.0));
    let t = Transform::identity();
    let fillc = c4([255, 255, 255], alpha);
    let ink = c4(ctx.pal.ink, alpha);
    let body = rrect(bx, by, w, h, 10.0 * scale);
    if thought {
        for (i, r) in [(0, 2.6f32), (1, 4.0)] {
            let cy = tip_y - 2.0 * scale - i as f32 * 6.0 * scale;
            ctx.fow(circle(hx + 4.0 * scale * i as f32, cy, r * scale), fillc, 1.6 * scale, t);
        }
        if let Some(p) = body {
            ctx.pm.fill_path(&p, &paint(fillc), FillRule::Winding, t, None);
            ctx.pm.stroke_path(&p, &paint(ink), &Stroke { width: 1.8 * scale, ..Default::default() }, t, None);
        }
    } else {
        let tx = hx.clamp(bx + 12.0 * scale, bx + w - 12.0 * scale);
        let tail = P::new().m(tx - 6.0 * scale, by + h - 1.0).l(tx, tip_y).l(tx + 6.0 * scale, by + h - 1.0).z().p();
        if let (Some(b), Some(tl)) = (body, tail) {
            let st = Stroke { width: 1.8 * scale * 2.0, line_join: LineJoin::Round, ..Default::default() };
            ctx.pm.stroke_path(&b, &paint(ink), &st, t, None);
            ctx.pm.stroke_path(&tl, &paint(ink), &st, t, None);
            ctx.pm.fill_path(&b, &paint(fillc), FillRule::Winding, t, None);
            ctx.pm.fill_path(&tl, &paint(fillc), FillRule::Winding, t, None);
        }
    }
    let asc = text.ascent(Face::Hand, px);
    let a8 = (alpha * 255.0) as u8;
    for (i, l) in lines.iter().enumerate() {
        let lw = text.width(Face::Hand, px, l);
        let y = by + 5.0 * scale + asc * 0.95 + i as f32 * lh;
        text.draw(ctx.pm, Face::Hand, px, bx + (w - lw) / 2.0, y, l, [62, 44, 52, a8]);
    }
}

pub struct PanelInfo<'a> {
    pub title: String,
    pub sub: String,
    pub stats: [(&'a str, f32, [u8; 3]); 4],
    pub extra: Option<String>,
}

pub fn panel(ctx: &mut Ctx, text: &mut Text, scale: f32, hx: f32, top: f32, info: &PanelInfo) {
    let s = scale;
    let w = 168.0 * s;
    let rows = 4.0;
    let extra_h = if info.extra.is_some() { 15.0 * s } else { 0.0 };
    let h = 40.0 * s + rows * 15.0 * s + extra_h + 6.0 * s;
    let pw = ctx.pm.width() as f32;
    let bx = (hx - w / 2.0).clamp(3.0, (pw - w - 3.0).max(3.0));
    let by = (top - h - 8.0 * s).max(2.0);
    let t = Transform::identity();
    ctx.fill(rrect(bx + 2.0 * s, by + 3.0 * s, w, h, 11.0 * s), c4([0, 0, 0], 0.18), t);
    ctx.fill(rrect(bx, by, w, h, 11.0 * s), c4([255, 252, 246], 0.97), t);
    ctx.stroke(rrect(bx, by, w, h, 11.0 * s), c4(ctx.pal.ink, 0.9), 1.6 * s, t);
    let ink = [62, 44, 52, 255];
    text.draw(ctx.pm, Face::Bold, 13.0 * s, bx + 10.0 * s, by + 18.0 * s, &info.title, ink);
    text.draw(ctx.pm, Face::Ui, 10.5 * s, bx + 10.0 * s, by + 32.0 * s, &info.sub, [120, 100, 110, 255]);
    let mut y = by + 40.0 * s;
    for (label, v, col) in info.stats.iter() {
        text.draw(ctx.pm, Face::Ui, 10.5 * s, bx + 10.0 * s, y + 10.0 * s, label, ink);
        let bx2 = bx + 70.0 * s;
        let bw = w - 80.0 * s;
        ctx.fill(rrect(bx2, y + 2.5 * s, bw, 8.0 * s, 4.0 * s), c4([230, 222, 214], 1.0), t);
        let fw = (bw * (v / 100.0).clamp(0.0, 1.0)).max(0.0);
        if fw > 1.0 {
            ctx.fill(rrect(bx2, y + 2.5 * s, fw.max(8.0 * s), 8.0 * s, 4.0 * s), c3(*col), t);
        }
        y += 15.0 * s;
    }
    if let Some(e) = &info.extra {
        let mut e = e.clone();
        while text.width(Face::Ui, 10.0 * s, &e) > w - 20.0 * s && e.chars().count() > 4 {
            let n = e.chars().count();
            e = e.chars().take(n - 2).collect::<String>();
            e.push('…');
            e = e.replace("……", "…");
        }
        text.draw(ctx.pm, Face::Ui, 10.0 * s, bx + 10.0 * s, y + 11.0 * s, &e, [150, 90, 140, 255]);
    }
}
