//! Background sensing thread: what is the user doing on the PC?
//! - media playback (Spotify, browser, any app using Windows media controls)
//! - running games (Steam / Epic libraries)
//! Polls slowly (every 2-6 s) so it costs practically nothing.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

#[derive(Default, Clone)]
pub struct SenseState {
    pub music: bool,
    pub track: Option<String>,
    pub game: Option<String>,
}

pub fn spawn() -> Arc<Mutex<SenseState>> {
    let state = Arc::new(Mutex::new(SenseState::default()));
    let st = state.clone();
    std::thread::Builder::new()
        .name("q-sense".into())
        .stack_size(256 * 1024)
        .spawn(move || run(st))
        .ok();
    state
}

fn run(state: Arc<Mutex<SenseState>>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let mut mgr: Option<Manager> = None;
    let mut cache: HashMap<u32, Option<String>> = HashMap::new();
    let mut tick: u32 = 0;
    loop {
        if mgr.is_none() {
            mgr = Manager::RequestAsync().and_then(|op| op.get()).ok();
        }
        let (music, track) = match &mgr {
            Some(m) => media(m).unwrap_or((false, None)),
            None => (false, None),
        };
        let game = if tick % 3 == 0 {
            Some(find_game(&mut cache))
        } else {
            None
        };
        if let Ok(mut s) = state.lock() {
            s.music = music;
            s.track = track;
            if let Some(g) = game {
                s.game = g;
            }
        }
        tick = tick.wrapping_add(1);
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
}

fn media(m: &Manager) -> windows::core::Result<(bool, Option<String>)> {
    let sessions = m.GetSessions()?;
    for s in sessions {
        let playing = s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).map(|st| st == Status::Playing).unwrap_or(false);
        if !playing {
            continue;
        }
        let mut track = None;
        if let Ok(props) = s.TryGetMediaPropertiesAsync().and_then(|op| op.get()) {
            let title = props.Title().map(|t| t.to_string_lossy()).unwrap_or_default();
            let artist = props.Artist().map(|t| t.to_string_lossy()).unwrap_or_default();
            if !title.is_empty() {
                let mut t = if artist.is_empty() { title } else { format!("{} - {}", title, artist) };
                if t.chars().count() > 40 {
                    t = t.chars().take(38).collect::<String>() + "…";
                }
                track = Some(t);
            }
        }
        return Ok((true, track));
    }
    Ok((false, None))
}

const IGNORE: &[&str] = &[
    "wallpaper_engine",
    "wallpaper engine",
    "steamworks shared",
    "_commonredist",
    "crash",
    "easyanticheat",
    "battleye",
    "\\epic games\\launcher\\",
    "\\steamvr\\",
    "redist",
    "setup",
    "install",
];

fn find_game(cache: &mut HashMap<u32, Option<String>>) -> Option<String> {
    for path in crate::platform::process_paths(cache) {
        let low = path.to_ascii_lowercase();
        if IGNORE.iter().any(|i| low.contains(i)) {
            continue;
        }
        for marker in ["\\steamapps\\common\\", "\\epic games\\"] {
            if let Some(i) = low.find(marker) {
                let rest = &path[i + marker.len()..];
                if let Some(name) = rest.split('\\').next() {
                    if !name.is_empty() && rest.contains('\\') {
                        return Some(name.to_string());
                    }
                }
            }
        }
    }
    None
}
