#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pose {
    Sit,
    Loaf,
    Side(Legs),
    Hang,
    Bow,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Legs {
    Stand,
    Walk,
    Run,
    Spread,
    Crouch,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Eyes {
    Open,
    Happy,
    Closed,
    Sleepy,
    Wide,
    Flat,
    Sad,
    Dizzy,
    Sparkle,
    Glazed,
    Focus,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mouth {
    W,
    Open(f32),
    Flat,
    Frown,
    Tongue,
    Smile,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Paws {
    Down,
    Table,
    Write,
    Phone,
    Pad,
    Cheer,
    Wave,
    Groom,
    Exam,
    Hidden,
    Reach,
    Stretch,
    Knead,
    HoldTail,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PhoneScreen {
    Ai,
    AiWrong,
    Feed,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot {
    None,
    Desk,
    Bed,
    Bowl,
}

#[derive(Clone, Copy, Debug)]
pub struct CatLook {
    pub pose: Pose,
    pub facing: f32,
    pub rot: f32,
    pub squash: f32,
    pub breathe: f32,
    pub eyes: Eyes,
    pub look: (f32, f32),
    pub blink: f32,
    pub mouth: Mouth,
    pub ears: f32,
    pub blush: f32,
    pub head_tilt: f32,
    pub head_dy: f32,
    pub tail: f32,
    pub paws: Paws,
    pub screen: PhoneScreen,
    pub headphones: bool,
    pub cap: bool,
    pub walk: f32,
    pub stretch: f32,
    pub curl: f32,
    pub prey: bool,
    pub glow: f32,
    pub time: f32,
}

impl CatLook {
    pub fn over_bed(&self) -> bool {
        self.pose == Pose::Bow
    }
}

impl Default for CatLook {
    fn default() -> Self {
        CatLook {
            pose: Pose::Sit,
            facing: 1.0,
            rot: 0.0,
            squash: 1.0,
            breathe: 0.0,
            eyes: Eyes::Open,
            look: (0.0, 0.0),
            blink: 0.0,
            mouth: Mouth::W,
            ears: 0.0,
            blush: 0.0,
            head_tilt: 0.0,
            head_dy: 0.0,
            tail: 0.0,
            paws: Paws::Down,
            screen: PhoneScreen::Feed,
            headphones: false,
            cap: false,
            walk: 0.0,
            stretch: 0.0,
            curl: 0.0,
            prey: false,
            glow: 0.0,
            time: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Cannon {
    pub x: f32,
    pub angle: f32,
    pub charge: f32,
    pub charging: bool,
    pub loaded: bool,
    pub appear: f32,
    pub load_t: f32,
    pub shot: f32,
    pub fade: f32,
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub fur: [u8; 3],
    pub dark: [u8; 3],
    pub belly: [u8; 3],
    pub ear: [u8; 3],
    pub nose: [u8; 3],
    pub iris: [u8; 3],
    pub pupil: bool,
    pub ink: [u8; 3],
    pub line: [u8; 3],
}

pub const COLOR_NAMES: [&str; 5] = ["Turuncu", "Gri", "Siyah", "Krem", "Tekir"];

pub fn palette(i: usize) -> Palette {
    match i {
        1 => Palette {
            fur: [160, 170, 184],
            dark: [118, 128, 143],
            belly: [243, 245, 248],
            ear: [246, 184, 190],
            nose: [240, 148, 160],
            iris: [58, 48, 66],
            pupil: false,
            ink: [52, 48, 64],
            line: [52, 48, 64],
        },
        2 => Palette {
            fur: [58, 54, 66],
            dark: [40, 37, 46],
            belly: [245, 242, 240],
            ear: [214, 150, 162],
            nose: [226, 128, 146],
            iris: [246, 200, 80],
            pupil: true,
            ink: [24, 21, 28],
            line: [196, 188, 204],
        },
        3 => Palette {
            fur: [252, 243, 230],
            dark: [236, 212, 180],
            belly: [255, 255, 255],
            ear: [248, 180, 186],
            nose: [242, 140, 150],
            iris: [84, 150, 205],
            pupil: true,
            ink: [84, 66, 66],
            line: [84, 66, 66],
        },
        4 => Palette {
            fur: [182, 142, 108],
            dark: [124, 86, 58],
            belly: [244, 234, 220],
            ear: [238, 170, 168],
            nose: [228, 128, 128],
            iris: [70, 130, 60],
            pupil: true,
            ink: [58, 40, 34],
            line: [58, 40, 34],
        },
        _ => Palette {
            fur: [246, 166, 92],
            dark: [222, 120, 56],
            belly: [255, 245, 228],
            ear: [248, 178, 172],
            nose: [240, 134, 134],
            iris: [56, 42, 52],
            pupil: false,
            ink: [62, 40, 40],
            line: [62, 40, 40],
        },
    }
}
