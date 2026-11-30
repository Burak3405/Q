use std::cell::RefCell;
use tiny_skia::Pixmap;
use windows::core::{w, PCWSTR, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::*;
use windows::Win32::System::SystemInformation::{GetLocalTime, GetTickCount};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::{GetDpiForSystem, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, GetLastInputInfo, ReleaseCapture, SetCapture, LASTINPUTINFO, VK_ESCAPE};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    LDown(isize),
    LUp(isize),
    RUp(isize),
    Tray(u32),
    TrayReset,
    Display,
    CaptureLost,
}

pub const WM_TRAY: u32 = WM_APP + 1;

thread_local! {
    static EVENTS: RefCell<Vec<Ev>> = RefCell::new(Vec::new());
    static SNAPSHOT: RefCell<(String, String)> = RefCell::new((String::new(), String::new()));
    static TASKBAR_CREATED: RefCell<u32> = RefCell::new(0);
    static HAND: RefCell<HCURSOR> = RefCell::new(HCURSOR::default());
    static CROSS: RefCell<HCURSOR> = RefCell::new(HCURSOR::default());
    static AIM: RefCell<isize> = RefCell::new(0);
}

fn push(e: Ev) {
    EVENTS.with(|q| q.borrow_mut().push(e));
}

pub fn take_events() -> Vec<Ev> {
    EVENTS.with(|q| std::mem::take(&mut *q.borrow_mut()))
}

pub fn set_snapshot(path: &str, data: String) {
    SNAPSHOT.with(|s| *s.borrow_mut() = (path.to_string(), data));
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let h = hwnd.0 as isize;
    match msg {
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => push(Ev::LDown(h)),
        WM_LBUTTONUP => push(Ev::LUp(h)),
        WM_RBUTTONUP => push(Ev::RUp(h)),
        WM_CAPTURECHANGED => push(Ev::CaptureLost),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_SETCURSOR => {
            let aim = AIM.with(|a| *a.borrow()) == h;
            let cur = if aim { CROSS.with(|c| *c.borrow()) } else { HAND.with(|c| *c.borrow()) };
            SetCursor(cur);
            return LRESULT(1);
        }
        WM_TRAY => push(Ev::Tray((lp.0 as u32) & 0xffff)),
        WM_DISPLAYCHANGE => push(Ev::Display),
        WM_SETTINGCHANGE => {
            if wp.0 as u32 == SPI_SETWORKAREA.0 {
                push(Ev::Display)
            }
        }
        WM_QUERYENDSESSION => return LRESULT(1),
        WM_ENDSESSION => {
            if wp.0 != 0 {
                SNAPSHOT.with(|s| {
                    let s = s.borrow();
                    if !s.0.is_empty() {
                        let _ = std::fs::write(&s.0, &s.1);
                    }
                });
            }
            return LRESULT(0);
        }
        WM_CLOSE => return LRESULT(0),
        _ => {
            let tb = TASKBAR_CREATED.with(|t| *t.borrow());
            if tb != 0 && msg == tb {
                push(Ev::TrayReset);
            }
        }
    }
    DefWindowProcW(hwnd, msg, wp, lp)
}

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn init() -> bool {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        if let Ok(_m) = CreateMutexW(None, true, w!("Local\\Q_DesktopCat_SingleInstance")) {
            if GetLastError() == ERROR_ALREADY_EXISTS {
                return false;
            }
        }
        let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let hand = LoadCursorW(HINSTANCE::default(), IDC_HAND).unwrap_or_default();
        HAND.with(|c| *c.borrow_mut() = hand);
        let cross = LoadCursorW(HINSTANCE::default(), IDC_CROSS).unwrap_or_default();
        CROSS.with(|c| *c.borrow_mut() = cross);
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS,
            lpfnWndProc: Some(wndproc),
            hInstance: hinst,
            hCursor: hand,
            lpszClassName: w!("QCatWindow"),
            ..Default::default()
        };
        RegisterClassExW(&wc);
        let tb = RegisterWindowMessageW(w!("TaskbarCreated"));
        TASKBAR_CREATED.with(|t| *t.borrow_mut() = tb);
    }
    true
}

pub fn dpi_scale() -> f32 {
    unsafe { GetDpiForSystem() as f32 / 96.0 }
}

pub struct Surface {
    pub hwnd: HWND,
    pub w: u32,
    pub h: u32,
    pub pm: Pixmap,
    memdc: HDC,
    dib: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    pub shown: bool,
    pub x: i32,
    pub y: i32,
}

impl Surface {
    pub fn new(w: u32, h: u32, click_through: bool) -> Surface {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
            let mut ex = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            if click_through {
                ex |= WS_EX_TRANSPARENT;
            }
            let hwnd = CreateWindowExW(
                ex,
                w!("QCatWindow"),
                w!("Q"),
                WS_POPUP,
                0,
                0,
                w as i32,
                h as i32,
                HWND::default(),
                HMENU::default(),
                hinst,
                None,
            )
            .expect("CreateWindowExW");
            let memdc = CreateCompatibleDC(HDC::default());
            let mut s = Surface {
                hwnd,
                w: 0,
                h: 0,
                pm: Pixmap::new(1, 1).unwrap(),
                memdc,
                dib: HBITMAP::default(),
                old: HGDIOBJ::default(),
                bits: std::ptr::null_mut(),
                shown: false,
                x: i32::MIN,
                y: i32::MIN,
            };
            s.resize(w, h);
            s
        }
    }

    pub fn id(&self) -> isize {
        self.hwnd.0 as isize
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        if w == self.w && h == self.h {
            return;
        }
        unsafe {
            if !self.dib.is_invalid() {
                SelectObject(self.memdc, self.old);
                let _ = DeleteObject(self.dib);
            }
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w as i32,
                    biHeight: -(h as i32),
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
            let dib = CreateDIBSection(self.memdc, &bmi, DIB_RGB_COLORS, &mut bits, HANDLE::default(), 0).expect("dib");
            self.old = SelectObject(self.memdc, dib);
            self.dib = dib;
            self.bits = bits as *mut u8;
        }
        self.w = w;
        self.h = h;
        self.pm = Pixmap::new(w, h).unwrap();
    }

    pub fn present(&mut self, x: i32, y: i32) {
        unsafe {
            let n = (self.w * self.h) as usize;
            let src = self.pm.data();
            let dst = std::slice::from_raw_parts_mut(self.bits, n * 4);
            for (d, s) in dst.chunks_exact_mut(4).zip(src.chunks_exact(4)) {
                d[0] = s[2];
                d[1] = s[1];
                d[2] = s[0];
                d[3] = s[3];
            }
            let pt = POINT { x, y };
            let size = SIZE { cx: self.w as i32, cy: self.h as i32 };
            let src_pt = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let _ = UpdateLayeredWindow(
                self.hwnd,
                HDC::default(),
                Some(&pt),
                Some(&size),
                self.memdc,
                Some(&src_pt),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
            self.x = x;
            self.y = y;
            if !self.shown {
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                self.shown = true;
                self.topmost();
            }
        }
    }

    pub fn move_to(&mut self, x: i32, y: i32) {
        if x == self.x && y == self.y {
            return;
        }
        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            );
        }
        self.x = x;
        self.y = y;
    }

    pub fn hide(&mut self) {
        if self.shown {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
            self.shown = false;
        }
    }

    pub fn topmost(&self) {
        unsafe {
            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }
}

pub struct Overlay {
    hwnd: HWND,
    pub shown: bool,
}

impl Overlay {
    pub fn new() -> Overlay {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("QCatWindow"),
                w!("Q"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                HWND::default(),
                HMENU::default(),
                hinst,
                None,
            )
            .expect("CreateWindowExW");
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 1, LWA_ALPHA);
            AIM.with(|a| *a.borrow_mut() = hwnd.0 as isize);
            Overlay { hwnd, shown: false }
        }
    }

    pub fn id(&self) -> isize {
        self.hwnd.0 as isize
    }

    pub fn show(&mut self) {
        unsafe {
            let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
            let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
            let w = GetSystemMetrics(SM_CXVIRTUALSCREEN);
            let h = GetSystemMetrics(SM_CYVIRTUALSCREEN);
            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        }
        self.shown = true;
    }

    pub fn hide(&mut self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
            let _ = SetWindowPos(self.hwnd, HWND::default(), 0, 0, 1, 1, SWP_NOACTIVATE | SWP_NOZORDER);
        }
        self.shown = false;
    }
}

pub fn esc_down() -> bool {
    unsafe { (GetAsyncKeyState(VK_ESCAPE.0 as i32) as u16) & 0x8000 != 0 }
}

pub fn capture(id: isize) {
    unsafe {
        SetCapture(HWND(id as *mut _));
    }
}
pub fn release_capture() {
    unsafe {
        let _ = ReleaseCapture();
    }
}

pub fn cursor() -> (f32, f32) {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (p.x as f32, p.y as f32)
}

pub struct Pump {
    timer: HANDLE,
}

impl Pump {
    pub fn new() -> Pump {
        let timer = unsafe {
            CreateWaitableTimerExW(None, PCWSTR::null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0)
                .or_else(|_| CreateWaitableTimerExW(None, PCWSTR::null(), 0, TIMER_ALL_ACCESS.0))
                .unwrap_or_default()
        };
        Pump { timer }
    }

    pub fn pump(&self) -> bool {
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, HWND::default(), 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    return false;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        true
    }

    pub fn wait(&self, secs: f32) {
        unsafe {
            if self.timer.is_invalid() {
                MsgWaitForMultipleObjects(None, false, (secs * 1000.0) as u32, QS_ALLINPUT);
                return;
            }
            let due: i64 = -((secs.max(0.001) * 10_000_000.0) as i64);
            let _ = SetWaitableTimer(self.timer, &due, 0, None, None, false);
            MsgWaitForMultipleObjects(Some(&[self.timer]), false, INFINITE, QS_ALLINPUT);
        }
    }
}

pub fn quit() {
    unsafe { PostQuitMessage(0) }
}

pub enum MenuItem {
    Item(u32, String, bool),
    Disabled(String),
    Sep,
    Sub(String, Vec<MenuItem>),
}

unsafe fn build_menu(items: &[MenuItem]) -> HMENU {
    let m = CreatePopupMenu().unwrap_or_default();
    for it in items {
        match it {
            MenuItem::Item(id, text, checked) => {
                let w = wide(text);
                let mut f = MF_STRING;
                if *checked {
                    f |= MF_CHECKED;
                }
                let _ = AppendMenuW(m, f, *id as usize, PCWSTR(w.as_ptr()));
            }
            MenuItem::Disabled(text) => {
                let w = wide(text);
                let _ = AppendMenuW(m, MF_STRING | MF_GRAYED, 0, PCWSTR(w.as_ptr()));
            }
            MenuItem::Sep => {
                let _ = AppendMenuW(m, MF_SEPARATOR, 0, PCWSTR::null());
            }
            MenuItem::Sub(text, sub) => {
                let w = wide(text);
                let sm = build_menu(sub);
                let _ = AppendMenuW(m, MF_POPUP, sm.0 as usize, PCWSTR(w.as_ptr()));
            }
        }
    }
    m
}

pub fn popup(owner: isize, items: &[MenuItem]) -> u32 {
    unsafe {
        let hwnd = HWND(owner as *mut _);
        let m = build_menu(items);
        let (x, y) = cursor();
        let _ = SetForegroundWindow(hwnd);
        let r = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY, x as i32, y as i32, 0, hwnd, None);
        let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(m);
        r.0 as u32
    }
}

pub struct Tray {
    owner: HWND,
    icon: HICON,
}

pub fn make_icon(pm: &Pixmap) -> HICON {
    unsafe {
        let (w, h) = (pm.width(), pm.height());
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w as i32,
                biHeight: -(h as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let color = match CreateDIBSection(HDC::default(), &bmi, DIB_RGB_COLORS, &mut bits, HANDLE::default(), 0) {
            Ok(c) => c,
            Err(_) => return HICON::default(),
        };
        let dst = std::slice::from_raw_parts_mut(bits as *mut u8, (w * h * 4) as usize);
        for (d, s) in dst.chunks_exact_mut(4).zip(pm.data().chunks_exact(4)) {
            d[0] = s[2];
            d[1] = s[1];
            d[2] = s[0];
            d[3] = s[3];
        }
        let mask = CreateBitmap(w as i32, h as i32, 1, 1, None);
        let ii = ICONINFO { fIcon: TRUE, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
        let icon = CreateIconIndirect(&ii).unwrap_or_default();
        let _ = DeleteObject(mask);
        let _ = DeleteObject(color);
        icon
    }
}

impl Tray {
    pub fn new(owner: isize, icon: HICON) -> Tray {
        let t = Tray { owner: HWND(owner as *mut _), icon };
        t.add();
        t
    }

    fn data(&self) -> NOTIFYICONDATAW {
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.owner,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: WM_TRAY,
            hIcon: self.icon,
            ..Default::default()
        };
        let tip = wide("Q - masaüstü kedin");
        for (i, c) in tip.iter().take(127).enumerate() {
            nid.szTip[i] = *c;
        }
        nid
    }

    pub fn add(&self) {
        unsafe {
            let _ = Shell_NotifyIconW(NIM_ADD, &self.data());
        }
    }

    pub fn remove(&self) {
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &self.data());
        }
    }
}

pub fn screens() -> Vec<[f32; 4]> {
    unsafe extern "system" fn cb(m: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
        let v = &mut *(data.0 as *mut Vec<[f32; 4]>);
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetMonitorInfoW(m, &mut mi).as_bool() {
            let r = mi.rcWork;
            v.push([r.left as f32, r.top as f32, r.right as f32, r.bottom as f32]);
        }
        TRUE
    }
    let mut v: Vec<[f32; 4]> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(HDC::default(), None, Some(cb), LPARAM(&mut v as *mut _ as isize));
    }
    v.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap_or(std::cmp::Ordering::Equal));
    v
}

pub fn local_hour() -> u32 {
    unsafe { GetLocalTime().wHour as u32 }
}

pub fn local_stamp() -> String {
    let t = unsafe { GetLocalTime() };
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}

pub fn thread_cycles() -> u64 {
    let mut c = 0u64;
    unsafe {
        let _ = windows::Win32::System::WindowsProgramming::QueryThreadCycleTime(GetCurrentThread(), &mut c);
    }
    c
}

pub fn process_cycles() -> u64 {
    let mut c = 0u64;
    unsafe {
        let _ = windows::Win32::System::WindowsProgramming::QueryProcessCycleTime(GetCurrentProcess(), &mut c);
    }
    c
}

pub fn private_bytes() -> u64 {
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
    let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
    let cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
    unsafe {
        let _ = GetProcessMemoryInfo(GetCurrentProcess(), &mut m as *mut _ as *mut PROCESS_MEMORY_COUNTERS, cb);
    }
    m.PrivateUsage as u64
}

pub fn user_idle_secs() -> f32 {
    unsafe {
        let mut lii = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        if GetLastInputInfo(&mut lii).as_bool() {
            GetTickCount().wrapping_sub(lii.dwTime) as f32 / 1000.0
        } else {
            0.0
        }
    }
}

pub fn fullscreen_monitor(own: &[isize]) -> Option<[f32; 4]> {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() || own.contains(&(fg.0 as isize)) {
            return None;
        }
        let d3d = matches!(SHQueryUserNotificationState(), Ok(QUNS_RUNNING_D3D_FULL_SCREEN) | Ok(QUNS_PRESENTATION_MODE));
        if !IsWindowVisible(fg).as_bool() || IsIconic(fg).as_bool() {
            return None;
        }
        if IsZoomed(fg).as_bool() && !d3d {
            return None;
        }
        let mut buf = [0u16; 64];
        let n = GetClassNameW(fg, &mut buf);
        let class = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
        if matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
            return None;
        }
        let mut r = RECT::default();
        if GetWindowRect(fg, &mut r).is_err() {
            return None;
        }
        let mon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(mon, &mut mi).as_bool() {
            return None;
        }
        let m = mi.rcMonitor;
        if r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom {
            Some([m.left as f32, m.top as f32, m.right as f32, m.bottom as f32])
        } else {
            None
        }
    }
}

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");

pub fn autostart_enabled() -> bool {
    unsafe {
        let mut hk = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, RUN_KEY, 0, KEY_READ, &mut hk).is_err() {
            return false;
        }
        let r = RegQueryValueExW(hk, w!("Q"), None, None, None, None);
        let _ = RegCloseKey(hk);
        r.is_ok()
    }
}

pub fn set_autostart(on: bool) {
    unsafe {
        let mut hk = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, RUN_KEY, 0, KEY_SET_VALUE, &mut hk).is_err() {
            return;
        }
        if on {
            if let Ok(exe) = std::env::current_exe() {
                let cmd = format!("\"{}\"", exe.display());
                let w = wide(&cmd);
                let bytes = std::slice::from_raw_parts(w.as_ptr() as *const u8, w.len() * 2);
                let _ = RegSetValueExW(hk, w!("Q"), 0, REG_SZ, Some(bytes));
            }
        } else {
            let _ = RegDeleteValueW(hk, w!("Q"));
        }
        let _ = RegCloseKey(hk);
    }
}

pub struct Meter {
    en: Option<IMMDeviceEnumerator>,
    meter: Option<IAudioMeterInformation>,
    refresh: f32,
}

impl Meter {
    pub fn new() -> Meter {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let en: Option<IMMDeviceEnumerator> = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok();
            let mut m = Meter { en, meter: None, refresh: 0.0 };
            m.acquire();
            m
        }
    }

    fn acquire(&mut self) {
        unsafe {
            self.meter = None;
            if let Some(en) = &self.en {
                if let Ok(dev) = en.GetDefaultAudioEndpoint(eRender, eConsole) {
                    self.meter = dev.Activate::<IAudioMeterInformation>(CLSCTX_ALL, None).ok();
                }
            }
        }
    }

    pub fn peak(&mut self, dt: f32) -> f32 {
        self.refresh += dt;
        if self.refresh > 6.0 {
            self.refresh = 0.0;
            self.acquire();
        }
        match &self.meter {
            Some(m) => unsafe { m.GetPeakValue().unwrap_or(0.0) },
            None => 0.0,
        }
    }
}

pub fn process_paths(cache: &mut std::collections::HashMap<u32, Option<String>>) -> Vec<String> {
    use windows::Win32::System::Diagnostics::ToolHelp::*;
    let mut found = Vec::new();
    let mut alive = std::collections::HashSet::new();
    unsafe {
        let snap = match CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            Ok(s) => s,
            Err(_) => return found,
        };
        let mut pe = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut ok = Process32FirstW(snap, &mut pe).is_ok();
        while ok {
            let pid = pe.th32ProcessID;
            alive.insert(pid);
            let entry = cache.entry(pid).or_insert_with(|| {
                let mut path = None;
                if let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                    let mut buf = [0u16; 520];
                    let mut len = buf.len() as u32;
                    if QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok() {
                        path = Some(String::from_utf16_lossy(&buf[..len as usize]));
                    }
                    let _ = CloseHandle(h);
                }
                path
            });
            if let Some(p) = entry {
                found.push(p.clone());
            }
            ok = Process32NextW(snap, &mut pe).is_ok();
        }
        let _ = CloseHandle(snap);
    }
    cache.retain(|k, _| alive.contains(k));
    found
}
