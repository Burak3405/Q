#![windows_subsystem = "windows"]

mod draw;
mod look;
mod olc;
mod platform;
mod sense;
mod sim;
mod text;
mod voice;

use draw::{Ctx, PanelInfo, SceneInfo};
use look::*;
use platform::{Ev, MenuItem, Surface};
use sim::{Act, Body, PKind, Sim};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use text::{Face, Text};
use tiny_skia::{Color, Pixmap, Transform};

const CAT_W: f32 = 240.0;
const CAT_H: f32 = 252.0;
const CAT_CX: f32 = 120.0;
const CAT_GY: f32 = 222.0;
const CAT_HANG_Y: f32 = 128.0;
const CAT_HELD_H: f32 = 284.0;
const DESK_W: f32 = 305.0;
const DESK_H: f32 = 262.0;
const DESK_OX: f32 = 125.0;
const DESK_GY: f32 = 254.0;
const MOUSE_W: f32 = 64.0;
const MOUSE_H: f32 = 34.0;
const MOUSE_CX: f32 = 32.0;
const MOUSE_GY: f32 = 30.0;
const CANNON_W: f32 = 260.0;
const CANNON_H: f32 = 210.0;
const CANNON_CX: f32 = 130.0;
const CANNON_GY: f32 = 206.0;

#[derive(Clone, Copy, PartialEq)]
enum Target {
    Cat,
    Station,
    Lamp,
    Bowl,
}

struct Press {
    start: (f32, f32),
    target: Target,
    dragging: bool,
    station_off: f32,
}

struct App {
    sim: Sim,
    text: Text,
    cat: Surface,
    desk: Surface,
    laser: Surface,
    mouse: Surface,
    cannon: Option<Surface>,
    aim: Option<platform::Overlay>,
    aim_press: bool,
    tray: platform::Tray,
    dpi: f32,
    color: usize,
    size: f32,
    hide_fs: bool,
    hidden_user: bool,
    hidden_fs: bool,
    press: Option<Press>,
    sense: Arc<Mutex<sense::SenseState>>,
    meter: platform::Meter,
    beat_slow: f32,
    beat_last: f32,
    save_path: String,
    save_t: f32,
    fs_t: f32,
    top_t: f32,
    scr_t: f32,
    desk_key: u64,
    desk_was_live: bool,
    props: Props,
    hour: u32,
    hour_t: f32,
    test: bool,
    olc: Option<olc::Olc>,
    quit: bool,
}

struct Layer {
    pm: Pixmap,
    x: i32,
    y: i32,
}

impl Layer {
    fn render(w: u32, h: u32, pal: Palette, f: impl FnOnce(&mut Ctx)) -> Option<Layer> {
        let mut full = Pixmap::new(w, h)?;
        f(&mut Ctx { pm: &mut full, pal });
        let (w, h) = (w as usize, h as usize);
        let data = full.data();
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
        for y in 0..h {
            for x in 0..w {
                if data[(y * w + x) * 4 + 3] != 0 {
                    x0 = x0.min(x);
                    x1 = x1.max(x + 1);
                    y0 = y0.min(y);
                    y1 = y1.max(y + 1);
                }
            }
        }
        if x1 <= x0 {
            return None;
        }
        let cw = x1 - x0;
        let mut pm = Pixmap::new(cw as u32, (y1 - y0) as u32)?;
        let out = pm.data_mut();
        for y in y0..y1 {
            let src = &data[(y * w + x0) * 4..(y * w + x1) * 4];
            out[(y - y0) * cw * 4..(y - y0 + 1) * cw * 4].copy_from_slice(src);
        }
        Some(Layer { pm, x: x0 as i32, y: y0 as i32 })
    }

    fn blit(l: &Option<Layer>, dst: &mut Pixmap) {
        if let Some(l) = l {
            dst.draw_pixmap(l.x, l.y, l.pm.as_ref(), &tiny_skia::PixmapPaint::default(), Transform::identity(), None);
        }
    }
}

#[derive(Default)]
struct Props {
    key: u64,
    kotatsu: Option<Layer>,
    lamp: Option<Layer>,
    bowl: Option<Layer>,
    bed_back: Option<Layer>,
    bed_front: Option<Layer>,
}

fn save_path() -> String {
    let base = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
    let dir = format!("{}\\Q", base);
    let _ = std::fs::create_dir_all(&dir);
    format!("{}\\q.ini", dir)
}

fn tray_icon(color: usize) -> windows::Win32::UI::WindowsAndMessaging::HICON {
    let mut pm = Pixmap::new(32, 32).unwrap();
    let k = CatLook::default();
    {
        let mut ctx = Ctx { pm: &mut pm, pal: palette(color) };
        ctx.head(Transform::from_translate(16.0, 18.5).pre_scale(0.39, 0.39), &k);
    }
    platform::make_icon(&pm)
}

impl App {
    fn new() -> App {
        let dpi = platform::dpi_scale();
        let screens = sim::Screens { work: platform::screens() };
        let save_path = save_path();
        let saved = std::fs::read_to_string(&save_path).unwrap_or_default();
        let mut color = 0usize;
        let mut size = 1.0f32;
        let mut hide_fs = true;
        for line in saved.lines() {
            let mut it = line.splitn(2, '=');
            match (it.next(), it.next()) {
                (Some("color"), Some(v)) => color = v.trim().parse().unwrap_or(0).min(COLOR_NAMES.len() - 1),
                (Some("size"), Some(v)) => size = v.trim().parse::<f32>().ok().filter(|f| f.is_finite()).unwrap_or(1.0).clamp(0.6, 1.6),
                (Some("hidefs"), Some(v)) => hide_fs = v.trim() == "1",
                _ => {}
            }
        }
        let scale = dpi * size;
        let mut sim = Sim::new(screens, scale);
        sim.load_string(&saved);
        let cat = Surface::new((CAT_W * scale) as u32, (CAT_H * scale) as u32, false);
        let desk = Surface::new((DESK_W * scale) as u32, (DESK_H * scale) as u32, false);
        let laser = Surface::new((40.0 * dpi) as u32, (40.0 * dpi) as u32, true);
        let mouse = Surface::new((MOUSE_W * scale) as u32, (MOUSE_H * scale) as u32, true);
        let tray = platform::Tray::new(desk.id(), tray_icon(color));
        let olc = olc::Olc::new(save_path.rsplit_once('\\').map_or(".", |p| p.0), scale);
        App {
            sim,
            text: Text::new(),
            cat,
            desk,
            laser,
            mouse,
            cannon: None,
            aim: None,
            aim_press: false,
            tray,
            dpi,
            color,
            size,
            hide_fs,
            hidden_user: false,
            hidden_fs: false,
            press: None,
            sense: sense::spawn(),
            meter: platform::Meter::new(),
            beat_slow: 0.0,
            beat_last: 0.0,
            save_path,
            save_t: 0.0,
            fs_t: 0.0,
            top_t: 0.0,
            scr_t: 0.0,
            desk_key: 0,
            desk_was_live: true,
            props: Props::default(),
            hour: platform::local_hour(),
            hour_t: 0.0,
            test: std::env::args().any(|a| a == "--dene"),
            olc,
            quit: false,
        }
    }

    fn scale(&self) -> f32 {
        self.dpi * self.size
    }

    fn save_data(&self) -> String {
        format!(
            "{}color={}\nsize={:.2}\nhidefs={}\n",
            self.sim.save_string(),
            self.color,
            self.size,
            self.hide_fs as u8
        )
    }

    fn save(&mut self) {
        let d = self.save_data();
        let _ = std::fs::write(&self.save_path, &d);
        platform::set_snapshot(&self.save_path, d);
    }

    fn cat_in_desk(&self) -> bool {
        let s = self.scale();
        let sm = &self.sim;
        if sm.body != Body::Ground {
            return false;
        }
        if (sm.y - sm.station_ground()).abs() > 1.5 {
            return false;
        }
        let rel = (sm.x - sm.station_x) / s;
        rel > -68.0 && rel < 124.0
    }

    fn set_scale_dependent(&mut self) {
        let s = self.scale();
        self.cat.resize((CAT_W * s) as u32, (CAT_H * s) as u32);
        self.desk.resize((DESK_W * s) as u32, (DESK_H * s) as u32);
        self.mouse.resize((MOUSE_W * s) as u32, (MOUSE_H * s) as u32);
        self.desk_key = 0;
    }

    fn handle(&mut self, ev: Ev) {
        let s = self.scale();
        match ev {
            Ev::LDown(h) => {
                if self.sim.in_cannon() {
                    platform::capture(h);
                    self.aim_press = true;
                    self.sim.cannon_press();
                    return;
                }
                let c = platform::cursor();
                let in_desk = self.cat_in_desk();
                let cat_here = (h == self.cat.id() && !in_desk) || (h == self.desk.id() && in_desk);
                let (hx, hy) = self.sim.head_px;
                let on_cat = cat_here && (c.0 - hx).abs() < 46.0 * s && c.1 - hy > -46.0 * s && c.1 - hy < 78.0 * s;
                let target = if on_cat || h == self.cat.id() {
                    Target::Cat
                } else if h == self.desk.id() {
                    let ux = (c.0 - self.sim.station_x) / s;
                    let uy = (c.1 - self.sim.station_ground()) / s;
                    if self.sim.furniture == Spot::Desk && (26.0..90.0).contains(&ux) && (-114.0..-44.0).contains(&uy) {
                        Target::Lamp
                    } else if (100.0..146.0).contains(&ux) && (-32.0..4.0).contains(&uy) {
                        Target::Bowl
                    } else {
                        Target::Station
                    }
                } else {
                    return;
                };
                platform::capture(h);
                self.press = Some(Press { start: c, target, dragging: false, station_off: 0.0 });
            }
            Ev::LUp(_) => {
                if self.aim_press {
                    self.aim_press = false;
                    platform::release_capture();
                    self.sim.cannon_fire();
                    return;
                }
                if let Some(p) = self.press.take() {
                    platform::release_capture();
                    if p.dragging {
                        match p.target {
                            Target::Cat => self.sim.release(),
                            _ => {
                                self.sim.desk_dropped();
                                self.save()
                            }
                        }
                    } else {
                        match p.target {
                            Target::Cat => self.sim.pet(),
                            Target::Lamp => self.sim.toggle_lamp(self.hour),
                            Target::Bowl => self.sim.feed(),
                            Target::Station => {}
                        }
                    }
                }
            }
            Ev::CaptureLost => {
                if self.aim_press {
                    self.aim_press = false;
                    self.sim.cannon_fire();
                }
                if let Some(p) = self.press.take() {
                    if p.dragging && p.target == Target::Cat {
                        self.sim.release();
                    }
                    self.sim.desk_dropped();
                }
            }
            Ev::RUp(_) => {
                if self.sim.in_cannon() {
                    self.sim.stop_cannon();
                } else if self.press.is_none() {
                    self.menu();
                }
            }
            Ev::Tray(m) => {
                if m == 0x0202 {
                    self.hidden_user = !self.hidden_user;
                } else if m == 0x0205 {
                    self.menu();
                }
            }
            Ev::TrayReset => self.tray.add(),
            Ev::Display => {
                self.sim.screens = sim::Screens { work: platform::screens() };
            }
        }
    }

    fn menu(&mut self) {
        let st = self.sim.stats;
        let sleeping = matches!(self.sim.act, Act::Sleep | Act::DeskNap | Act::FloorNap);
        let colors: Vec<MenuItem> =
            COLOR_NAMES.iter().enumerate().map(|(i, n)| MenuItem::Item(10 + i as u32, n.to_string(), i == self.color)).collect();
        let mut look = colors;
        look.push(MenuItem::Sep);
        for (i, (n, v)) in [("Küçük", 0.8f32), ("Orta", 1.0), ("Büyük", 1.25)].iter().enumerate() {
            look.push(MenuItem::Item(20 + i as u32, n.to_string(), (self.size - v).abs() < 0.01));
        }
        let mut items = vec![
            MenuItem::Disabled(format!("Q  ·  {}. sınıf  ·  {}", st.level, self.sim.activity_text())),
            MenuItem::Disabled(format!(
                "Mutluluk {:.0}  ·  Enerji {:.0}  ·  Ders {:.0}  ·  Tokluk {:.0}",
                st.happy, st.energy, st.study, st.food
            )),
            MenuItem::Sep,
            MenuItem::Item(1, "Sev".into(), false),
            MenuItem::Item(2, "Mama ver".into(), false),
            MenuItem::Item(3, "Ders çalış!".into(), false),
            MenuItem::Item(
                4,
                if self.sim.pomodoro.is_some() { "Pomodoro'yu bitir".into() } else { "Birlikte çalış (Pomodoro 25 dk)".into() },
                self.sim.pomodoro.is_some(),
            ),
            MenuItem::Item(5, if self.sim.laser.is_some() { "Lazeri kapat".into() } else { "Lazerle oyna".into() }, false),
            MenuItem::Item(7, if self.sim.cannon.is_some() { "Topu kaldır".into() } else { "Top atışı".into() }, false),
            MenuItem::Item(6, if sleeping { "Uyandır".into() } else { "Uyu".into() }, false),
            MenuItem::Sep,
            MenuItem::Sub("Görünüm".into(), look),
            MenuItem::Item(30, "Tam ekran uygulamalarda gizlen".into(), self.hide_fs),
            MenuItem::Item(31, "Windows açılınca başlat".into(), platform::autostart_enabled()),
            MenuItem::Item(33, "Masayı sağ alt köşeye taşı".into(), false),
            MenuItem::Item(32, if self.hidden_user { "Göster".into() } else { "Gizle".into() }, false),
            MenuItem::Sep,
            MenuItem::Item(99, "Çıkış".into(), false),
        ];
        if self.test {
            let tests = sim::TRIALS.iter().enumerate().map(|(i, n)| MenuItem::Item(40 + i as u32, n.to_string(), false)).collect();
            items.insert(2, MenuItem::Sub("Dene".into(), tests));
        }
        let id = platform::popup(self.desk.id(), &items);
        self.command(id);
    }

    fn command(&mut self, id: u32) {
        match id {
            1 => self.sim.pet(),
            2 => self.sim.feed(),
            3 => self.sim.order_study(),
            4 => {
                if self.sim.pomodoro.is_some() {
                    self.sim.stop_pomodoro()
                } else {
                    self.sim.start_pomodoro()
                }
            }
            5 => {
                if self.sim.laser.is_some() {
                    self.sim.stop_laser()
                } else {
                    self.sim.start_laser()
                }
            }
            6 => self.sim.order_sleep(),
            7 => {
                if self.sim.cannon.is_some() {
                    self.sim.stop_cannon()
                } else {
                    self.sim.start_cannon()
                }
            }
            10..=14 => {
                self.color = (id - 10) as usize;
                self.tray.remove();
                self.tray = platform::Tray::new(self.desk.id(), tray_icon(self.color));
                self.desk_key = 0;
                self.save();
            }
            20..=22 => {
                self.size = [0.8, 1.0, 1.25][(id - 20) as usize];
                self.set_scale_dependent();
                self.save();
            }
            30 => {
                self.hide_fs = !self.hide_fs;
                self.save();
            }
            31 => platform::set_autostart(!platform::autostart_enabled()),
            32 => self.hidden_user = !self.hidden_user,
            33 => {
                let s = self.scale();
                let mon = self.sim.screens.mon_at(f32::MAX);
                self.sim.station_x = mon[2] - 170.0 * s;
                self.sim.body = Body::Ground;
                self.sim.x = self.sim.station_x;
                self.sim.y = self.sim.station_ground();
                self.save();
            }
            40..=69 => self.sim.try_trial((id - 40) as usize),
            99 => self.quit = true,
            _ => {}
        }
    }

    fn fps(&self) -> f32 {
        if self.hidden_user || self.hidden_fs {
            return 4.0;
        }
        let sm = &self.sim;
        if self.press.is_some() || sm.body != Body::Ground || sm.is_walking() || sm.animating() || sm.laser.is_some() {
            60.0
        } else if sm.music {
            30.0
        } else if matches!(sm.act, Act::Sleep | Act::DeskNap | Act::FloorNap) {
            12.0
        } else {
            24.0
        }
    }

    fn frame(&mut self, dt: f32) {
        let s = self.scale();
        self.hour_t -= dt;
        if self.hour_t <= 0.0 {
            self.hour_t = 30.0;
            self.hour = platform::local_hour();
        }
        let snap = self.sense.lock().map(|g| g.clone()).unwrap_or_default();
        let mut beat = false;
        if snap.music {
            let peak = self.meter.peak(dt);
            self.beat_slow += (peak - self.beat_slow) * (dt * 2.5).min(1.0);
            let now = self.sim.time;
            if peak > self.beat_slow * 1.3 + 0.02 && peak > 0.04 && now - self.beat_last > 0.28 {
                beat = true;
                self.beat_last = now;
            } else if now - self.beat_last > 1.2 && peak > 0.01 {
                beat = true;
                self.beat_last = now - 0.6;
            }
        }
        let c = platform::cursor();
        if let Some(p) = &mut self.press {
            let moved = ((c.0 - p.start.0).powi(2) + (c.1 - p.start.1).powi(2)).sqrt();
            if !p.dragging && moved > 6.0 * s {
                p.dragging = true;
                match p.target {
                    Target::Cat => self.sim.grab(c),
                    Target::Station => {
                        p.station_off = p.start.0 - self.sim.station_x;
                        self.sim.desk_grabbed();
                    }
                    _ => p.dragging = false,
                }
            }
            if p.dragging {
                match p.target {
                    Target::Cat => self.sim.drag_to(c, dt),
                    Target::Station => {
                        let (l, r, _) = self.sim.screens.bounds();
                        let nx = (c.0 - p.station_off).clamp(l + 95.0 * s, r - 150.0 * s);
                        let dx = nx - self.sim.station_x;
                        let at_station = self.sim.rides_station();
                        let old_g = self.sim.station_ground();
                        self.sim.station_x = nx;
                        if at_station {
                            self.sim.x += dx;
                            let ng = self.sim.station_ground();
                            self.sim.y += ng - old_g;
                        }
                    }
                    _ => {}
                }
            }
        }
        let env = sim::Env {
            dt,
            cursor: c,
            music: snap.music,
            track: snap.track.clone(),
            game: snap.game.clone(),
            beat,
            hour: self.hour,
            user_idle: platform::user_idle_secs(),
            scale: s,
        };
        self.sim.update(&env);
        olc::enter(olc::Seg::Other);
        if self.sim.in_cannon() && platform::esc_down() {
            self.sim.stop_cannon();
        }
        let want_aim = self.sim.in_cannon() && !self.hidden_user && !self.hidden_fs;
        let aim_shown = self.aim.as_ref().map_or(false, |a| a.shown);
        if want_aim && !aim_shown {
            self.aim.get_or_insert_with(platform::Overlay::new).show();
        } else if !want_aim && aim_shown {
            if let Some(a) = &mut self.aim {
                a.hide();
            }
            if self.aim_press {
                self.aim_press = false;
                platform::release_capture();
            }
        }

        self.fs_t -= dt;
        if self.fs_t <= 0.0 {
            self.fs_t = 1.0;
            self.hidden_fs = false;
            if self.hide_fs {
                let mut own = vec![self.cat.id(), self.desk.id(), self.laser.id(), self.mouse.id()];
                own.extend(self.cannon.as_ref().map(|c| c.id()));
                own.extend(self.aim.as_ref().map(|a| a.id()));
                if let Some(m) = platform::fullscreen_monitor(&own) {
                    let x = self.sim.station_x;
                    self.hidden_fs = x >= m[0] && x < m[2];
                }
            }
        }
        self.scr_t -= dt;
        if self.scr_t <= 0.0 {
            self.scr_t = 20.0;
            self.sim.screens = sim::Screens { work: platform::screens() };
        }
        self.save_t -= dt;
        if self.save_t <= 0.0 {
            self.save_t = 30.0;
            self.save();
        }

        self.render();

        self.top_t -= dt;
        if self.top_t <= 0.0 {
            self.top_t = 3.0;
            if self.cat.shown {
                self.cat.topmost();
            }
            if self.desk.shown {
                self.desk.topmost();
            }
            if self.mouse.shown {
                self.mouse.topmost();
            }
            if let Some(c) = self.cannon.as_ref().filter(|c| c.shown) {
                c.topmost();
            }
        }
    }

    fn render(&mut self) {
        olc::enter(olc::Seg::Desk);
        if self.hidden_user || self.hidden_fs {
            self.cat.hide();
            self.desk.hide();
            self.laser.hide();
            self.mouse.hide();
            if let Some(c) = &mut self.cannon {
                c.hide();
            }
            return;
        }
        let s = self.scale();
        let pal = palette(self.color);
        let k = self.sim.look();
        let in_desk = self.cat_in_desk();
        let sg = self.sim.station_ground();
        let lamp = self.sim.lamp_on(self.hour);

        let panel_data = if self.sim.hovering && self.sim.body == Body::Ground { Some(self.panel_info()) } else { None };

        let dx = (self.sim.station_x - DESK_OX * s).round() as i32;
        let dy = (sg - DESK_GY * s).round() as i32;
        let exam = (self.sim.act == Act::Exam && self.sim.spot == Spot::Desk) || self.sim.grade;
        let timer = self.sim.timer_secs();
        let key = {
            let mut h: u64 = 1469598103934665603;
            for v in [
                self.sim.stats.level as u64,
                lamp as u64,
                (self.sim.bowl * 20.0) as u64,
                exam as u64,
                self.sim.grade as u64,
                timer.unwrap_or(99999) as u64,
                self.color as u64,
                (s * 100.0) as u64,
                (self.sim.furniture == Spot::Bed) as u64,
            ] {
                h = (h ^ v).wrapping_mul(1099511628211);
            }
            h
        };
        if in_desk || self.sim.swap_t > 0.0 || key != self.desk_key || self.desk_was_live || !self.desk.shown {
            let sc = SceneInfo {
                level: self.sim.stats.level,
                lamp,
                bowl: self.sim.bowl,
                exam,
                grade: self.sim.grade,
                timer,
                animate: in_desk,
                time: self.sim.time,
            };
            let t = Transform::from_translate(DESK_OX * s, DESK_GY * s).pre_scale(s, s);
            let App { desk, text, sim, props, .. } = self;
            if props.key != key {
                let (w, h) = (desk.pm.width(), desk.pm.height());
                let still = SceneInfo { animate: false, ..sc };
                *props = Props { key, ..Props::default() };
                if sim.furniture == Spot::Bed {
                    props.bed_back = Layer::render(w, h, pal, |c| c.bed_back(t));
                    props.bed_front = Layer::render(w, h, pal, |c| c.bed_front(t));
                } else {
                    props.kotatsu = Layer::render(w, h, pal, |c| c.kotatsu(t, &still, text, s));
                    props.lamp = Layer::render(w, h, pal, |c| c.lamp(t, lamp));
                }
                props.bowl = Layer::render(w, h, pal, |c| c.bowl(t, sim.bowl, text, s));
            }
            desk.pm.fill(Color::TRANSPARENT);
            let mut ctx = Ctx { pm: &mut desk.pm, pal };
            let lift = match sim.spot {
                Spot::Desk => -sim::DESK_LIFT,
                Spot::Bed => sim::BED_SINK,
                _ => 0.0,
            };
            let ct = Transform::from_translate(
                DESK_OX * s + (sim.x - sim.station_x),
                DESK_GY * s + (sim.y - sg) + sim.hop_offset() + lift * s,
            )
            .pre_scale(s, s);
            let mut head = None;
            if sim.furniture == Spot::Bed {
                Layer::blit(&props.bed_back, ctx.pm);
                let cat_here = in_desk && sim.spot == Spot::Bed;
                if cat_here {
                    head = Some(ctx.cat_back(ct, &k));
                    if !k.over_bed() {
                        ctx.cat_front(ct, &k);
                    }
                }
                Layer::blit(&props.bed_front, ctx.pm);
                if cat_here && k.over_bed() {
                    ctx.cat_front(ct, &k);
                }
            } else {
                if in_desk && sim.spot == Spot::Desk {
                    head = Some(ctx.cat_back(ct, &k));
                }
                Layer::blit(&props.kotatsu, ctx.pm);
                if sc.animate {
                    ctx.steam(t, sc.time);
                }
                if in_desk && sim.spot == Spot::Desk {
                    ctx.cat_front(ct, &k);
                }
                Layer::blit(&props.lamp, ctx.pm);
            }
            if sim.swap_t > 0.0 {
                ctx.puff(t, 1.0 - sim.swap_t / sim::SWAP_DUR);
            }
            if in_desk && sim.spot == Spot::Bowl {
                head = Some(ctx.cat_back(ct, &k));
                ctx.cat_front(ct, &k);
            }
            Layer::blit(&props.bowl, ctx.pm);
            if in_desk && sim.spot == Spot::None {
                head = Some(ctx.cat_back(ct, &k));
                ctx.cat_front(ct, &k);
            }
            if let Some(hp) = head {
                fx(&mut ctx, text, sim, hp, (dx as f32, dy as f32), s, panel_data.as_ref());
                sim.head_px = (hp.0 + dx as f32, hp.1 + dy as f32);
            }
            olc::enter(olc::Seg::Present);
            desk.present(dx, dy);
            olc::enter(olc::Seg::Desk);
            self.desk_key = key;
        } else if (dx, dy) != (self.desk.x, self.desk.y) {
            olc::enter(olc::Seg::Present);
            self.desk.move_to(dx, dy);
        }
        olc::enter(olc::Seg::Other);
        self.desk_was_live = in_desk;

        if in_desk || self.sim.in_cannon() {
            self.cat.hide();
        } else {
            let (oy, ch) = if k.pose == Pose::Hang { (CAT_HANG_Y, CAT_HELD_H) } else { (CAT_GY, CAT_H) };
            self.cat.resize((CAT_W * s) as u32, (ch * s) as u32);
            let wx = (self.sim.x - CAT_CX * s).round() as i32;
            let wy = (self.sim.y - oy * s).round() as i32;
            let App { cat, text, sim, .. } = self;
            cat.pm.fill(Color::TRANSPARENT);
            let mut ctx = Ctx { pm: &mut cat.pm, pal };
            let base = Transform::from_translate(CAT_CX * s, oy * s + sim.hop_offset()).pre_scale(s, s);
            let hp = ctx.cat_back(base, &k);
            ctx.cat_front(base, &k);
            fx(&mut ctx, text, sim, hp, (wx as f32, wy as f32), s, panel_data.as_ref());
            sim.head_px = (hp.0 + wx as f32, hp.1 + wy as f32);
            let a = sim.cat_alpha();
            if a < 0.999 {
                for px in cat.pm.data_mut().iter_mut() {
                    *px = (*px as f32 * a) as u8;
                }
            }
            olc::enter(olc::Seg::Present);
            cat.present(wx, wy);
            olc::enter(olc::Seg::Other);
        }

        if let Some(c) = self.sim.cannon {
            self.cannon.get_or_insert_with(|| Surface::new(1, 1, true)).resize((CANNON_W * s) as u32, (CANNON_H * s) as u32);
            let g = self.sim.screens.ground(c.x);
            let head = if c.loaded { Some(self.sim.cannon_head()) } else { None };
            let App { cannon, text, sim, .. } = self;
            let Some(cannon) = cannon.as_mut() else { return };
            cannon.pm.fill(Color::TRANSPARENT);
            let mut ctx = Ctx { pm: &mut cannon.pm, pal };
            let t = Transform::from_translate(CANNON_CX * s, CANNON_GY * s).pre_scale(s, s);
            let hp = ctx.cannon(t, &c, head.as_ref(), sim.time);
            if let (Some(hp), Some(b), true) = (hp, &sim.bubble, sim.in_cannon()) {
                let a = ((b.dur - b.t) / 0.3).min(b.t / 0.15).clamp(0.0, 1.0);
                draw::bubble(&mut ctx, text, s, hp.0, hp.1 - 16.0 * s, &b.text, b.thought, a);
            }
            cannon.present((c.x - CANNON_CX * s).round() as i32, (g - CANNON_GY * s).round() as i32);
            if sim.cannon_jumping() {
                cannon.topmost();
            }
        } else if let Some(cs) = self.cannon.as_mut().filter(|c| c.shown) {
            cs.hide();
            cs.resize(1, 1);
        }

        if self.sim.laser.is_some() {
            let c = platform::cursor();
            let d = self.dpi;
            self.laser.pm.fill(Color::TRANSPARENT);
            {
                let mut ctx = Ctx { pm: &mut self.laser.pm, pal };
                ctx.laser(Transform::from_translate(20.0 * d, 20.0 * d).pre_scale(d, d));
            }
            self.laser.present((c.0 - 20.0 * d) as i32, (c.1 - 20.0 * d) as i32);
        } else {
            self.laser.hide();
        }

        if let Some(m) = self.sim.mouse {
            let g = self.sim.screens.ground(m.x);
            let time = self.sim.time;
            let pm = &mut self.mouse.pm;
            pm.fill(Color::TRANSPARENT);
            {
                let mut ctx = Ctx { pm, pal };
                let t = Transform::from_translate(MOUSE_CX * s, MOUSE_GY * s).pre_scale(s * m.face.signum(), s);
                ctx.mouse(t, m.phase, m.run, time);
            }
            if m.alpha < 0.999 {
                let a = m.alpha.clamp(0.0, 1.0);
                for px in self.mouse.pm.data_mut().iter_mut() {
                    *px = (*px as f32 * a) as u8;
                }
            }
            self.mouse.present((m.x - MOUSE_CX * s).round() as i32, (g - MOUSE_GY * s).round() as i32);
        } else {
            self.mouse.hide();
        }
    }

    fn panel_info(&self) -> PanelInfo<'static> {
        let st = self.sim.stats;
        let extra = if let Some(p) = self.sim.pomodoro {
            Some(format!("Pomodoro: {:02}:{:02} kaldı", (p / 60.0) as u32, (p % 60.0) as u32))
        } else if let Ok(g) = self.sense.lock() {
            if let Some(game) = &g.game {
                Some(format!("Oyun: {}", game))
            } else if g.music {
                Some(format!("♪ {}", g.track.clone().unwrap_or_else(|| "Müzik çalıyor".into())))
            } else {
                None
            }
        } else {
            None
        };
        PanelInfo {
            title: format!("Q  ·  {}. sınıf", st.level),
            sub: self.sim.activity_text(),
            stats: [
                ("Mutluluk", st.happy, [255, 130, 160]),
                ("Enerji", st.energy, [250, 196, 70]),
                ("Ders", st.study, [110, 160, 250]),
                ("Tokluk", st.food, [120, 200, 120]),
            ],
            extra,
        }
    }

    fn olc_frame(&mut self, fps: f32) {
        if self.olc.is_none() {
            return;
        }
        let desk = self.cat_in_desk();
        let hidden = self.hidden_user || self.hidden_fs;
        let (act, music) = (self.sim.act, self.sim.music);
        if let Some(o) = &mut self.olc {
            o.frame(fps, act, music, desk, hidden);
        }
    }

    fn shutdown(&mut self) {
        if let Some(o) = &mut self.olc {
            o.finish();
        }
        self.save();
        self.tray.remove();
    }
}

fn fx(ctx: &mut Ctx, text: &mut Text, sim: &Sim, head: (f32, f32), win: (f32, f32), s: f32, panel: Option<&PanelInfo>) {
    let (hx, hy) = head;
    let (dizzy, rain, clock) = sim.fx();
    let t = sim.time;
    if dizzy {
        for i in 0..3 {
            let a = t * 4.0 + i as f32 * 2.094;
            let x = hx + a.cos() * 30.0 * s;
            let y = hy - 30.0 * s + a.sin() * 7.0 * s;
            ctx.star(Transform::from_translate(x, y).pre_scale(s, s).pre_rotate(a * 40.0), 1.0);
        }
    }
    if rain {
        ctx.cloud(Transform::from_translate(hx, hy - 62.0 * s).pre_scale(s, s), t);
    }
    if clock {
        ctx.clock(Transform::from_translate(hx + 36.0 * s, hy - 44.0 * s).pre_scale(s, s), t);
    }
    for p in &sim.particles {
        let f = p.life / p.max;
        let a = if f > 0.6 { (1.0 - f) / 0.4 } else { 1.0 } * (p.life / 0.12).min(1.0);
        let (x, y) = (p.x - win.0, p.y - win.1);
        let tr = Transform::from_translate(x, y).pre_scale(s, s);
        match p.kind {
            PKind::Heart => ctx.heart(tr.pre_scale(0.9, 0.9), a),
            PKind::Note => ctx.note(tr, p.col, a),
            PKind::Zee => ctx.zee(tr.pre_scale(0.7 + f * 0.6, 0.7 + f * 0.6), a),
            PKind::Dust => ctx.dust(tr.pre_scale(0.6 + f, 0.6 + f), a),
            PKind::Confetti => ctx.confetti(tr.pre_rotate(p.rot), p.col, a),
            PKind::Drop => ctx.drop(tr, a),
            PKind::Question | PKind::Bang => {
                let ch = if p.kind == PKind::Question { "?" } else { "!" };
                let col = if p.kind == PKind::Question { [110, 120, 230] } else { [235, 70, 80] };
                text.draw_centered(ctx.pm, Face::Bold, 18.0 * s, x, y, ch, [col[0], col[1], col[2], (a * 255.0) as u8]);
            }
        }
    }
    if let Some((vx, vy)) = sim.flight_vel() {
        let v = (vx * vx + vy * vy).sqrt();
        if v > 500.0 * s {
            let (ux, uy) = (-vx / v, -vy / v);
            let (cx, cy) = (sim.x - win.0 + ux * 44.0 * s, sim.y - 31.0 * s - win.1 + uy * 44.0 * s);
            let a = ((v / s - 500.0) / 900.0).clamp(0.0, 1.0) * 0.55;
            for i in [-1.0f32, 0.0, 1.0] {
                let (x0, y0) = (cx - uy * i * 13.0 * s, cy + ux * i * 13.0 * s);
                let l = if i == 0.0 { 26.0 } else { 16.0 } * s;
                ctx.stroke(draw::seg(x0, y0, x0 + ux * l, y0 + uy * l), draw::c4([255, 255, 255], a), 3.2 * s, Transform::identity());
            }
        }
    }
    let top = hy - 42.0 * s;
    if let Some(info) = panel {
        draw::panel(ctx, text, s, hx, top, info);
    } else if let Some(b) = &sim.bubble {
        if sim.body != Body::Air || sim.flight_vel().is_some() {
            let a = ((b.dur - b.t) / 0.3).min(b.t / 0.15).clamp(0.0, 1.0);
            let top = if sim.body == Body::Held { hy - 46.0 * s } else { top };
            draw::bubble(ctx, text, s, hx, top, &b.text, b.thought, a);
        }
    }
}

fn main() {
    if std::env::args().any(|a| a == "--preview") {
        #[cfg(feature = "preview")]
        preview::run();
        return;
    }
    if !platform::init() {
        return;
    }
    let mut app = App::new();
    let pump = platform::Pump::new();
    let mut last = Instant::now();
    loop {
        if !pump.pump() {
            break;
        }
        for ev in platform::take_events() {
            app.handle(ev);
        }
        if app.quit {
            break;
        }
        let left = 1.0 / app.fps() - last.elapsed().as_secs_f32();
        if left > 0.001 {
            pump.wait(left);
            continue;
        }
        olc::enter(olc::Seg::Sim);
        let now = Instant::now();
        let dt = (now - last).as_secs_f32();
        last = now;
        app.frame(dt);
        olc::enter(olc::Seg::Pump);
        let fps = app.fps();
        app.olc_frame(fps);
    }
    app.shutdown();
    platform::quit();
}

#[cfg(feature = "preview")]
mod preview {
    use super::*;

    pub fn run() {
        let s = 2.0f32;
        let cols = 4;
        let cell = (CAT_W * s) as u32;
        let looks: Vec<(&str, CatLook)> = vec![
            ("sit", CatLook { paws: Paws::Down, ..Default::default() }),
            ("happy", CatLook { eyes: Eyes::Happy, blush: 1.0, mouth: Mouth::Smile, paws: Paws::Cheer, cap: true, ..Default::default() }),
            ("walk", CatLook { pose: Pose::Side(Legs::Walk), walk: 0.8, ..Default::default() }),
            ("run", CatLook { pose: Pose::Side(Legs::Run), walk: 2.0, eyes: Eyes::Sparkle, mouth: Mouth::Smile, ..Default::default() }),
            ("hang", CatLook { pose: Pose::Hang, eyes: Eyes::Flat, mouth: Mouth::Flat, rot: 12.0, ..Default::default() }),
            ("air", CatLook { pose: Pose::Side(Legs::Spread), eyes: Eyes::Wide, mouth: Mouth::Open(0.7), rot: 35.0, ..Default::default() }),
            ("loaf sleep", CatLook { pose: Pose::Loaf, eyes: Eyes::Closed, head_dy: 11.0, head_tilt: -9.0, ..Default::default() }),
            ("scroll", CatLook { pose: Pose::Loaf, paws: Paws::Phone, eyes: Eyes::Glazed, head_dy: -4.0, ..Default::default() }),
            ("groom", CatLook { paws: Paws::Groom, eyes: Eyes::Closed, mouth: Mouth::Tongue, head_tilt: 8.0, ..Default::default() }),
            ("music", CatLook { headphones: true, eyes: Eyes::Happy, mouth: Mouth::W, paws: Paws::Wave, time: 0.3, ..Default::default() }),
            ("dizzy", CatLook { pose: Pose::Side(Legs::Stand), eyes: Eyes::Dizzy, mouth: Mouth::Open(0.25), ..Default::default() }),
            ("sad", CatLook { pose: Pose::Loaf, eyes: Eyes::Sad, mouth: Mouth::Frown, ears: -1.0, ..Default::default() }),
            ("beg", CatLook { eyes: Eyes::Sparkle, ears: -0.2, head_tilt: 7.0, mouth: Mouth::Open(0.35), ..Default::default() }),
            ("reach", CatLook { paws: Paws::Reach, eyes: Eyes::Flat, mouth: Mouth::Frown, ears: -0.6, look: (0.9, -0.5), head_tilt: -6.0, time: 0.1, ..Default::default() }),
            ("bow half", CatLook { pose: Pose::Bow, stretch: 0.5, eyes: Eyes::Sleepy, ..Default::default() }),
            ("bow", CatLook { pose: Pose::Bow, stretch: 1.0, eyes: Eyes::Closed, mouth: Mouth::Open(1.0), ears: -0.3, head_tilt: -10.0, tail: 0.6, ..Default::default() }),
            ("stretch up", CatLook { paws: Paws::Stretch, stretch: 1.0, squash: 1.05, eyes: Eyes::Closed, mouth: Mouth::Open(1.0), head_dy: -2.0, ears: -0.3, ..Default::default() }),
            ("knead", CatLook { paws: Paws::Knead, eyes: Eyes::Happy, blush: 0.6, time: 0.2, ..Default::default() }),
            ("quake", CatLook { paws: Paws::Table, eyes: Eyes::Wide, mouth: Mouth::Open(0.3), ears: -0.5, look: (0.0, -0.3), ..Default::default() }),
            ("tail look", CatLook { eyes: Eyes::Wide, ears: 0.8, look: (1.0, 0.6), head_tilt: 8.0, tail: 0.7, ..Default::default() }),
            ("tail crouch", CatLook { pose: Pose::Side(Legs::Crouch), curl: 1.0, eyes: Eyes::Wide, ears: 0.6, ..Default::default() }),
            ("tail spin", CatLook { pose: Pose::Side(Legs::Run), curl: 1.0, walk: 1.2, eyes: Eyes::Wide, mouth: Mouth::Open(0.35), tail: 0.5, ..Default::default() }),
            ("tail spin turn", CatLook { pose: Pose::Side(Legs::Run), curl: 1.0, walk: 2.4, facing: -0.4, eyes: Eyes::Wide, mouth: Mouth::Open(0.35), ..Default::default() }),
            ("hold tail", CatLook { paws: Paws::HoldTail, eyes: Eyes::Happy, blush: 1.0, ears: 0.4, time: 0.3, ..Default::default() }),
            ("stalk", CatLook { pose: Pose::Side(Legs::Crouch), eyes: Eyes::Wide, look: (0.8, 0.2), ears: 0.6, squash: 0.95, ..Default::default() }),
            ("pounce", CatLook { pose: Pose::Side(Legs::Spread), rot: 10.0, eyes: Eyes::Wide, mouth: Mouth::Open(0.6), ears: -0.3, tail: 1.0, ..Default::default() }),
            ("carry", CatLook { pose: Pose::Side(Legs::Walk), walk: 0.8, prey: true, eyes: Eyes::Happy, look: (0.7, 0.0), ..Default::default() }),
            ("show", CatLook { prey: true, eyes: Eyes::Happy, blush: 1.0, ears: 0.5, time: 0.2, ..Default::default() }),
            ("free", CatLook { paws: Paws::Wave, eyes: Eyes::Happy, mouth: Mouth::Smile, look: (-1.0, 0.6), time: 0.3, ..Default::default() }),
        ];
        let rows = (looks.len() + cols - 1) / cols;
        for ci in 0..COLOR_NAMES.len() {
            let mut pm = Pixmap::new(cell * cols as u32, (CAT_HELD_H * s) as u32 * rows as u32).unwrap();
            pm.fill(Color::from_rgba8(238, 236, 244, 255));
            let mut text = Text::new();
            for (i, (name, k)) in looks.iter().enumerate() {
                let (cx, cy) = ((i % cols) as f32 * cell as f32, (i / cols) as f32 * CAT_HELD_H * s);
                let oy = if k.pose == Pose::Hang { CAT_HANG_Y } else { CAT_GY };
                let base = Transform::from_translate(cx + CAT_CX * s, cy + oy * s).pre_scale(s, s);
                let mut ctx = Ctx { pm: &mut pm, pal: palette(ci) };
                ctx.cat_back(base, k);
                ctx.cat_front(base, k);
                text.draw(&mut pm, Face::Ui, 22.0, cx + 10.0, cy + 30.0, name, [60, 60, 80, 255]);
            }
            pm.save_png(format!("preview_cat_{}.png", ci)).unwrap();
        }
        let mut text = Text::new();
        let scenes: Vec<(&str, CatLook, Spot)> = vec![
            ("study", CatLook { paws: Paws::Write, eyes: Eyes::Focus, look: (0.2, 0.9), head_dy: 2.0, ..Default::default() }, Spot::Desk),
            ("ai", CatLook { paws: Paws::Phone, screen: PhoneScreen::Ai, eyes: Eyes::Sparkle, ..Default::default() }, Spot::Desk),
            ("game", CatLook { paws: Paws::Pad, eyes: Eyes::Focus, mouth: Mouth::Tongue, headphones: true, ears: 0.4, ..Default::default() }, Spot::Desk),
            ("poof", CatLook { eyes: Eyes::Sparkle, mouth: Mouth::Open(0.3), look: (0.0, -0.8), ears: 0.6, ..Default::default() }, Spot::None),
            ("bed", CatLook { pose: Pose::Loaf, paws: Paws::Phone, eyes: Eyes::Glazed, head_dy: -4.0, glow: 0.7, ..Default::default() }, Spot::Bed),
            ("bowl", CatLook { eyes: Eyes::Happy, paws: Paws::Hidden, head_dy: 13.0, look: (0.0, 1.0), ..Default::default() }, Spot::Bowl),
            ("reach", CatLook { paws: Paws::Reach, eyes: Eyes::Flat, mouth: Mouth::Frown, ears: -0.6, look: (0.9, -0.5), head_tilt: -6.0, time: 0.1, ..Default::default() }, Spot::Desk),
            ("beg", CatLook { eyes: Eyes::Sparkle, ears: -0.2, head_tilt: 7.0, mouth: Mouth::Open(0.35), ..Default::default() }, Spot::Bowl),
            ("bed bow", CatLook { pose: Pose::Bow, stretch: 1.0, eyes: Eyes::Closed, mouth: Mouth::Open(1.0), ears: -0.3, head_tilt: -10.0, tail: 0.6, ..Default::default() }, Spot::Bed),
            ("bed knead", CatLook { paws: Paws::Knead, eyes: Eyes::Happy, blush: 0.6, time: 0.2, ..Default::default() }, Spot::Bed),
            ("desk stretch", CatLook { paws: Paws::Stretch, stretch: 1.0, squash: 1.05, eyes: Eyes::Closed, mouth: Mouth::Open(1.0), head_dy: -2.0, ears: -0.3, ..Default::default() }, Spot::Desk),
            ("bed bow half", CatLook { pose: Pose::Bow, stretch: 0.4, eyes: Eyes::Sleepy, facing: -1.0, ..Default::default() }, Spot::Bed),
        ];
        let w = (DESK_W * s) as u32;
        let h = (DESK_H * s) as u32;
        let mut sheet = Pixmap::new(w * 2, h * ((scenes.len() as u32 + 1) / 2)).unwrap();
        sheet.fill(Color::from_rgba8(70, 90, 120, 255));
        for (i, (name, k, spot)) in scenes.iter().enumerate() {
            let ox = (i % 2) as f32 * w as f32;
            let oy = (i / 2) as f32 * h as f32;
            let t = Transform::from_translate(ox + DESK_OX * s, oy + DESK_GY * s).pre_scale(s, s);
            let (cxu, lift) = match spot {
                Spot::Desk => (0.0, -sim::DESK_LIFT),
                Spot::Bed => (sim::BED_X, sim::BED_SINK),
                Spot::Bowl => (sim::BOWL_X, 0.0),
                _ => (0.0, 0.0),
            };
            let ct = Transform::from_translate(ox + DESK_OX * s + cxu * s, oy + DESK_GY * s + lift * s).pre_scale(s, s);
            let sc = SceneInfo { level: 4, lamp: i % 2 == 1, bowl: 0.7, exam: false, grade: false, timer: if i == 0 { Some(1234) } else { None }, animate: true, time: 1.0 };
            let mut ctx = Ctx { pm: &mut sheet, pal: palette(0) };
            if *spot == Spot::Bed || *spot == Spot::None {
                ctx.bed_back(t);
                if *spot == Spot::Bed {
                    ctx.cat_back(ct, k);
                    if !k.over_bed() {
                        ctx.cat_front(ct, k);
                    }
                }
                ctx.bed_front(t);
                if *spot == Spot::Bed && k.over_bed() {
                    ctx.cat_front(ct, k);
                }
            } else {
                if *spot == Spot::Desk {
                    ctx.cat_back(ct, k);
                }
                ctx.kotatsu(t, &sc, &mut text, s);
                if *spot == Spot::Desk {
                    ctx.cat_front(ct, k);
                }
                ctx.lamp(t, sc.lamp);
            }
            if *spot == Spot::None {
                ctx.puff(t, 0.3);
                ctx.cat_back(ct, k);
                ctx.cat_front(ct, k);
            }
            if *spot == Spot::Bowl {
                ctx.cat_back(ct, k);
                ctx.cat_front(ct, k);
            }
            ctx.bowl(t, 0.7, &mut text, s);
            if i == 0 {
                draw::bubble(&mut ctx, &mut text, s, ox + DESK_OX * s, oy + 60.0 * s, "Integral... integral...", true, 1.0);
            }
            if i == 1 {
                let info = PanelInfo {
                    title: "Q  ·  4. sınıf".into(),
                    sub: "Yapay zekaya soruyor".into(),
                    stats: [("Mutluluk", 72.0, [255, 130, 160]), ("Enerji", 40.0, [250, 196, 70]), ("Ders", 55.0, [110, 160, 250]), ("Tokluk", 88.0, [120, 200, 120])],
                    extra: Some("♪ Lofi Beats - Chillhop".into()),
                };
                draw::panel(&mut ctx, &mut text, s, ox + DESK_OX * s, oy + 140.0 * s, &info);
            }
            if i == 2 {
                draw::bubble(&mut ctx, &mut text, s, ox + DESK_OX * s, oy + 140.0 * s, "Hollow Knight mı? Ben de oynayacağım!", false, 1.0);
            }
            text.draw(&mut sheet, Face::Ui, 22.0, ox + 10.0, oy + 30.0, name, [255, 255, 255, 255]);
        }
        sheet.save_png("preview_desk.png").unwrap();
        let ms = 5.0f32;
        let mut mice = Pixmap::new((MOUSE_W * ms) as u32 * 4, (MOUSE_H * ms) as u32).unwrap();
        mice.fill(Color::from_rgba8(238, 236, 244, 255));
        for (i, (face, ph, run)) in [(1.0f32, 0.0f32, false), (1.0, 0.8, true), (1.0, 2.4, true), (-1.0, 0.0, false)].iter().enumerate() {
            let mut ctx = Ctx { pm: &mut mice, pal: palette(0) };
            let t = Transform::from_translate(i as f32 * MOUSE_W * ms + MOUSE_CX * ms, MOUSE_GY * ms).pre_scale(ms * face, ms);
            ctx.mouse(t, *ph, *run, 0.15);
        }
        mice.save_png("preview_mouse.png").unwrap();
        let cs = 2.0f32;
        let base = Cannon { x: 0.0, angle: -2.2, charge: 0.0, charging: false, loaded: false, appear: 1.0, load_t: 1.0, shot: -1.0, fade: 1.0 };
        let shots: Vec<(&str, Cannon)> = vec![
            ("bos", base),
            ("dolu", Cannon { loaded: true, ..base }),
            ("yarim", Cannon { loaded: true, charging: true, charge: 0.5, angle: -1.2, ..base }),
            ("tam", Cannon { loaded: true, charging: true, charge: 1.0, angle: -0.5, ..base }),
            ("ates", Cannon { shot: 0.04, angle: -2.6, ..base }),
            ("duman", Cannon { shot: 0.5, angle: -1.9, ..base }),
            ("belir", Cannon { appear: 0.2, ..base }),
            ("kaybol", Cannon { fade: 0.5, shot: 2.0, ..base }),
        ];
        let (cw, ch) = ((CANNON_W * cs) as u32, (CANNON_H * cs) as u32);
        let mut sheet = Pixmap::new(cw * 4, ch * 2).unwrap();
        sheet.fill(Color::from_rgba8(238, 236, 244, 255));
        for (i, (name, c)) in shots.iter().enumerate() {
            let (ox, oy) = ((i % 4) as f32 * cw as f32, (i / 4) as f32 * ch as f32);
            let mut ctx = Ctx { pm: &mut sheet, pal: palette(0) };
            let t = Transform::from_translate(ox + CANNON_CX * cs, oy + CANNON_GY * cs).pre_scale(cs, cs);
            let k = CatLook { eyes: if c.charge > 0.55 { Eyes::Closed } else { Eyes::Sparkle }, mouth: Mouth::Smile, ears: 0.5 - c.charge, ..Default::default() };
            ctx.cannon(t, c, if c.loaded { Some(&k) } else { None }, 0.3);
            text.draw(&mut sheet, Face::Ui, 22.0, ox + 10.0, oy + 30.0, name, [60, 60, 80, 255]);
        }
        sheet.save_png("preview_cannon.png").unwrap();
        sounds();
    }

    fn sounds() {
        use std::fmt::Write as _;
        std::fs::create_dir_all("sounds").unwrap();
        let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        let mut js = String::from("window.Q_MOODS=[");
        for m in voice::Mood::ALL {
            let _ = write!(js, "{{key:\"{}\",name:\"{}\",rule:\"{}\"}},", m.key(), esc(m.name()), esc(m.rule()));
        }
        js.push_str("];\nwindow.Q_SOUNDS=[");
        let (cols, cw, ch) = (5u32, 460u32, 310u32);
        let rows = (voice::SOUNDS.len() as u32).div_ceil(cols);
        let mut sheet = Pixmap::new(cols * cw, rows * ch).unwrap();
        sheet.fill(Color::from_rgba8(20, 18, 34, 255));
        let mut text = Text::new();
        for (i, snd) in voice::SOUNDS.iter().enumerate() {
            let s = voice::render(snd.id, 0).unwrap();
            std::fs::write(format!("sounds/{}.wav", snd.id), voice::wav(&s)).unwrap();
            let spec = spectrogram(&s);
            spec.save_png(format!("sounds/{}.png", snd.id)).unwrap();
            let (x, y) = ((i as u32 % cols) * cw, (i as u32 / cols) * ch);
            sheet.draw_pixmap(x as i32, y as i32 + 28, spec.as_ref(), &tiny_skia::PixmapPaint::default(), Transform::identity(), None);
            text.draw(&mut sheet, Face::Ui, 18.0, x as f32 + 6.0, y as f32 + 20.0, &format!("{}  {}", snd.id, snd.name), [255, 255, 255, 255]);
            let dur = s.len() as f32 / voice::SR as f32;
            let _ = write!(js, "{{id:\"{}\",mood:\"{}\",name:\"{}\",note:\"{}\",when:\"{}\",dur:{:.2}}},", snd.id, snd.mood.key(), esc(snd.name), esc(snd.note), esc(snd.when), dur);
        }
        js.push_str("];\n");
        std::fs::write("sounds/catalog.js", js).unwrap();
        type Render = fn(&str) -> Option<Vec<f32>>;
        let rounds: [(&str, &[(&str, &str, &str)], &[voice::Variant], Render); 3] = [
            ("r1", voice::ROUND1_GROUPS, voice::ROUND1, voice::render_variant),
            ("r2", voice::ROUND2_GROUPS, voice::ROUND2, voice::render_variant2),
            ("r3", voice::ROUND3_GROUPS, voice::ROUND3, voice::render_variant3),
        ];
        for (dir, groups, variants, render) in rounds {
            std::fs::create_dir_all(format!("sounds/{dir}")).unwrap();
            let mut rj = String::from("window.Q_GROUPS=[");
            for (k, n, d) in groups {
                let _ = write!(rj, "{{key:\"{}\",name:\"{}\",desc:\"{}\"}},", k, esc(n), esc(d));
            }
            rj.push_str("];\nwindow.Q_VARIANTS=[");
            for v in variants {
                let s = render(v.id).unwrap();
                std::fs::write(format!("sounds/{dir}/{}.wav", v.id), voice::wav(&s)).unwrap();
                spectrogram(&s).save_png(format!("sounds/{dir}/{}.png", v.id)).unwrap();
                let _ = write!(rj, "{{id:\"{}\",group:\"{}\",note:\"{}\",dur:{:.2}}},", v.id, v.group, esc(v.note), s.len() as f32 / voice::SR as f32);
            }
            rj.push_str("];\n");
            std::fs::write(format!("sounds/{dir}/round.js"), rj).unwrap();
        }
        std::fs::create_dir_all("sounds/set").unwrap();
        for (cat, ids) in voice::VOICE_SET {
            for (n, id) in ids.iter().enumerate() {
                let s = voice::render_set(id).unwrap_or_else(|| panic!("VOICE_SET id {id} does not render"));
                std::fs::write(format!("sounds/set/{cat}_{n}.wav"), voice::wav(&s)).unwrap();
            }
        }
        if let Ok(dir) = std::env::var("Q_RESYNTH") {
            std::fs::create_dir_all(&dir).unwrap();
            for (name, s) in voice::resynth_all().into_iter().chain(voice::resynth_src_all()) {
                std::fs::write(format!("{dir}/{name}.wav"), voice::wav(&s)).unwrap();
            }
        }
        sheet.save_png("preview_sounds.png").unwrap();
    }

    fn spectrogram(s: &[f32]) -> Pixmap {
        const N: usize = 512;
        const HOP: usize = 128;
        const BINS: usize = 140;
        let frames = (s.len().saturating_sub(N) / HOP + 1).max(1);
        let win: Vec<f32> = (0..N).map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / N as f32).cos()).collect();
        let (cos, sin): (Vec<f32>, Vec<f32>) = (0..N).map(|i| {
            let a = std::f32::consts::TAU * i as f32 / N as f32;
            (a.cos(), a.sin())
        }).unzip();
        let mut db = vec![0f32; frames * BINS];
        let mut buf = [0f32; N];
        for f in 0..frames {
            for i in 0..N {
                buf[i] = s.get(f * HOP + i).copied().unwrap_or(0.0) * win[i];
            }
            for b in 0..BINS {
                let (mut re, mut im) = (0.0, 0.0);
                for (i, x) in buf.iter().enumerate() {
                    let k = (b * i) % N;
                    re += x * cos[k];
                    im -= x * sin[k];
                }
                db[f * BINS + b] = 10.0 * (re * re + im * im + 1e-12).log10();
            }
        }
        let top = db.iter().cloned().fold(-200.0f32, f32::max);
        let stops: [(f32, [f32; 3]); 5] = [(0.0, [14.0, 12.0, 30.0]), (0.35, [80.0, 30.0, 110.0]), (0.6, [200.0, 60.0, 90.0]), (0.8, [250.0, 150.0, 60.0]), (1.0, [252.0, 240.0, 180.0])];
        let h = (BINS * 2) as u32;
        let mut pm = Pixmap::new(frames as u32, h).unwrap();
        let px = pm.pixels_mut();
        for f in 0..frames {
            for y in 0..h as usize {
                let b = BINS - 1 - y / 2;
                let t = ((db[f * BINS + b] - top + 65.0) / 65.0).clamp(0.0, 1.0);
                let j = stops.iter().rposition(|st| st.0 <= t).unwrap().min(3);
                let k = (t - stops[j].0) / (stops[j + 1].0 - stops[j].0);
                let c: Vec<u8> = (0..3).map(|q| (stops[j].1[q] + (stops[j + 1].1[q] - stops[j].1[q]) * k) as u8).collect();
                px[y * frames + f] = tiny_skia::PremultipliedColorU8::from_rgba(c[0], c[1], c[2], 255).unwrap();
            }
        }
        pm
    }
}
