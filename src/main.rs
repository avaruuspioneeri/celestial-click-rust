#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(windows))]
mod linux;

#[cfg(not(windows))]
fn main() { linux::run(); }

#[cfg(windows)]
mod windows {

use std::collections::VecDeque;
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

type Handle = *mut c_void;
type Hwnd = Handle;
type Hdc = Handle;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Point { x: i32, y: i32 }
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect { left: i32, top: i32, right: i32, bottom: i32 }
#[repr(C)]
struct WndClass {
    style: u32,
    proc: Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize>,
    class_extra: i32, window_extra: i32, instance: Handle, icon: Handle,
    cursor: Handle, brush: Handle, menu_name: *const u16, class_name: *const u16,
}
#[repr(C)]
struct CreateStruct {
    create_params: *mut c_void, instance: Handle, menu: Handle, parent: Handle,
    cy: i32, cx: i32, y: i32, x: i32, style: i32,
    name: *const u16, class: *const u16, ex_style: u32,
}
#[repr(C)]
struct Message { window: Hwnd, message: u32, wparam: usize, lparam: isize,
                 time: u32, pt: Point, private: u32 }
#[repr(C)]
struct PaintStruct { dc: Hdc, erase: i32, paint: Rect, restore: i32, update: i32, reserved: [u8; 32] }
#[repr(C)]
struct TrackMouseEvent { size: u32, flags: u32, window: Hwnd, hover_time: u32 }
#[repr(C)]
struct MinMaxInfo { reserved: Point, max_size: Point, max_position: Point,
                    min_track: Point, max_track: Point }
#[repr(C)]
struct MonitorInfo { size: u32, monitor: Rect, work: Rect, flags: u32 }
#[repr(C)]
struct WindowPlacement { size: u32, flags: u32, show: u32, min: Point, max: Point,
                         normal: Rect, device: Rect }
#[repr(C)]
struct KeyboardEvent { vk: u32, scan: u32, flags: u32, time: u32, extra: usize }
#[repr(C)]
#[derive(Clone, Copy)]
struct MouseInput { dx: i32, dy: i32, data: u32, flags: u32, time: u32, extra: usize }
#[repr(C)]
union InputData { mouse: MouseInput, bytes: [u64; 4] }
#[repr(C)]
struct Input { kind: u32, data: InputData }
#[repr(C)]
struct SystemTime { year: u16, month: u16, day_of_week: u16, day: u16,
                    hour: u16, minute: u16, second: u16, milliseconds: u16 }

#[link(name = "user32")]
extern "system" {
    fn SetProcessDPIAware() -> i32;
    fn RegisterClassW(class: *const WndClass) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32,
        x: i32, y: i32, w: i32, h: i32, parent: Hwnd, menu: Handle,
        instance: Handle, params: *mut c_void) -> Hwnd;
    fn DefWindowProcW(window: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn SetWindowLongPtrW(window: Hwnd, index: i32, value: isize) -> isize;
    fn GetWindowLongPtrW(window: Hwnd, index: i32) -> isize;
    fn ShowWindow(window: Hwnd, command: i32) -> i32;
    fn UpdateWindow(window: Hwnd) -> i32;
    fn GetMessageW(message: *mut Message, window: Hwnd, first: u32, last: u32) -> i32;
    fn TranslateMessage(message: *const Message) -> i32;
    fn DispatchMessageW(message: *const Message) -> isize;
    fn PostQuitMessage(code: i32);
    fn PostMessageW(window: Hwnd, message: u32, wparam: usize, lparam: isize) -> i32;
    fn BeginPaint(window: Hwnd, ps: *mut PaintStruct) -> Hdc;
    fn EndPaint(window: Hwnd, ps: *const PaintStruct) -> i32;
    fn GetClientRect(window: Hwnd, rect: *mut Rect) -> i32;
    fn GetWindowRect(window: Hwnd, rect: *mut Rect) -> i32;
    fn GetCursorPos(point: *mut Point) -> i32;
    fn PtInRect(rect: *const Rect, point: Point) -> i32;
    fn IsWindowVisible(window: Hwnd) -> i32;
    fn IsIconic(window: Hwnd) -> i32;
    fn InvalidateRect(window: Hwnd, rect: *const Rect, erase: i32) -> i32;
    fn FillRect(dc: Hdc, rect: *const Rect, brush: Handle) -> i32;
    fn FrameRect(dc: Hdc, rect: *const Rect, brush: Handle) -> i32;
    fn DrawTextW(dc: Hdc, text: *const u16, count: i32, rect: *mut Rect, flags: u32) -> i32;
    fn GetDC(window: Hwnd) -> Hdc;
    fn ReleaseDC(window: Hwnd, dc: Hdc) -> i32;
    fn SetTimer(window: Hwnd, id: usize, ms: u32, proc: *const c_void) -> usize;
    fn KillTimer(window: Hwnd, id: usize) -> i32;
    fn SetWindowsHookExW(kind: i32,
        proc: Option<unsafe extern "system" fn(i32, usize, isize) -> isize>,
        module: Handle, thread: u32) -> Handle;
    fn UnhookWindowsHookEx(hook: Handle) -> i32;
    fn CallNextHookEx(hook: Handle, code: i32, wparam: usize, lparam: isize) -> isize;
    fn TrackMouseEvent(event: *const TrackMouseEvent) -> i32;
    fn LoadCursorW(instance: Handle, name: *const u16) -> Handle;
    fn LoadImageW(instance: Handle, name: *const u16, kind: u32,
                  width: i32, height: i32, flags: u32) -> Handle;
    fn SetCursor(cursor: Handle) -> Handle;
    fn SendInput(count: u32, inputs: *const Input, input_size: i32) -> u32;
    fn MessageBoxW(window: Hwnd, text: *const u16, title: *const u16, flags: u32) -> i32;
    fn GetWindowPlacement(window: Hwnd, placement: *mut WindowPlacement) -> i32;
    fn SetWindowPlacement(window: Hwnd, placement: *const WindowPlacement) -> i32;
    fn MonitorFromWindow(window: Hwnd, flags: u32) -> Handle;
    fn GetMonitorInfoW(monitor: Handle, info: *mut MonitorInfo) -> i32;
    fn SetWindowPos(window: Hwnd, after: Hwnd, x: i32, y: i32, w: i32, h: i32,
                    flags: u32) -> i32;
    fn MapVirtualKeyW(code: u32, kind: u32) -> u32;
    fn GetKeyNameTextW(param: i32, text: *mut u16, size: i32) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> Handle;
    fn DeleteObject(object: Handle) -> i32;
    fn CreateFontW(height: i32, width: i32, escapement: i32, orientation: i32,
        weight: i32, italic: u32, underline: u32, strike: u32, charset: u32,
        output: u32, clip: u32, quality: u32, pitch: u32, face: *const u16) -> Handle;
    fn SelectObject(dc: Hdc, object: Handle) -> Handle;
    fn SetBkMode(dc: Hdc, mode: i32) -> i32;
    fn SetTextColor(dc: Hdc, color: u32) -> u32;
    fn CreateCompatibleDC(dc: Hdc) -> Hdc;
    fn CreateCompatibleBitmap(dc: Hdc, width: i32, height: i32) -> Handle;
    fn DeleteDC(dc: Hdc) -> i32;
    fn BitBlt(dst: Hdc, dx: i32, dy: i32, w: i32, h: i32,
              src: Hdc, sx: i32, sy: i32, operation: u32) -> i32;
    fn StretchBlt(dst: Hdc, dx: i32, dy: i32, w: i32, h: i32,
                  src: Hdc, sx: i32, sy: i32, sw: i32, sh: i32, operation: u32) -> i32;
    fn SetStretchBltMode(dc: Hdc, mode: i32) -> i32;
    fn SetBrushOrgEx(dc: Hdc, x: i32, y: i32, old: *mut Point) -> i32;
    fn GetDeviceCaps(dc: Hdc, index: i32) -> i32;
    fn AddFontResourceExW(path: *const u16, flags: u32, reserved: *const c_void) -> i32;
    fn RemoveFontResourceExW(path: *const u16, flags: u32, reserved: *const c_void) -> i32;
    fn SaveDC(dc: Hdc) -> i32;
    fn RestoreDC(dc: Hdc, saved: i32) -> i32;
    fn IntersectClipRect(dc: Hdc, left: i32, top: i32, right: i32, bottom: i32) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Handle;
    fn GetLastError() -> u32;
    fn GetLocalTime(time: *mut SystemTime);
}
const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_SIZE: u32 = 0x0005;
const WM_PAINT: u32 = 0x000f;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_SETCURSOR: u32 = 0x0020;
const WM_GETMINMAXINFO: u32 = 0x0024;
const WM_NCCREATE: u32 = 0x0081;
const WM_KEYDOWN: u32 = 0x0100;
const WM_KEYUP: u32 = 0x0101;
const WM_CHAR: u32 = 0x0102;
const WM_SYSKEYDOWN: u32 = 0x0104;
const WM_SYSKEYUP: u32 = 0x0105;
const WM_TIMER: u32 = 0x0113;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_MOUSEWHEEL: u32 = 0x020a;
const WM_MOUSELEAVE: u32 = 0x02a3;
const WM_CAPTURE: u32 = 0x800a;
const VK_F8: u32 = 0x77;
const VK_F11: usize = 0x7a;
const VK_ESCAPE: u32 = 0x1b;
const HEADER: i32 = 78;

const fn rgb(r: u32, g: u32, b: u32) -> u32 { r | (g << 8) | (b << 16) }
const BG: u32 = rgb(21, 11, 46);
const PANEL: u32 = rgb(31, 18, 69);
const FG: u32 = rgb(245, 233, 255);
const MUTED: u32 = rgb(165, 151, 214);
const PINK: u32 = rgb(255, 95, 210);
const YELLOW: u32 = rgb(255, 210, 63);
const CYAN: u32 = rgb(0, 229, 255);
const HOVER: u32 = rgb(60, 32, 92);

fn wide(text: &str) -> Vec<u16> { text.encode_utf16().chain(std::iter::once(0)).collect() }
fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { left: x, top: y, right: x + w, bottom: y + h }
}
fn scale(value: i32, dpi: f64) -> i32 { (value as f64 * dpi + 0.5) as i32 }
fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut result = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i != 0 && (digits.len() - i) % 3 == 0 { result.push(','); }
        result.push(ch);
    }
    result
}
fn timestamp() -> String {
    let mut time: SystemTime = unsafe { zeroed() };
    unsafe { GetLocalTime(&mut time) };
    format!("{:02}:{:02}:{:02}", time.hour, time.minute, time.second)
}
fn key_name(vk: u32) -> String {
    if (b'A' as u32..=b'Z' as u32).contains(&vk) ||
       (b'0' as u32..=b'9' as u32).contains(&vk) {
        return (vk as u8 as char).to_string();
    }
    if (0x70..=0x87).contains(&vk) { return format!("F{}", vk - 0x70 + 1); }
    match vk {
        0x20 => "Space".into(), 0x09 => "Tab".into(), 0x0d => "Enter".into(),
        0x10 | 0xa0 | 0xa1 => "Shift".into(),
        0x11 | 0xa2 | 0xa3 => "Ctrl".into(),
        0x12 | 0xa4 | 0xa5 => "Alt".into(),
        VK_ESCAPE => "Escape".into(),
        _ => {
            let mut buffer = [0u16; 64];
            let scan = unsafe { MapVirtualKeyW(vk, 0) };
            let count = unsafe { GetKeyNameTextW((scan << 16) as i32, buffer.as_mut_ptr(), 64) };
            if count > 0 { String::from_utf16_lossy(&buffer[..count as usize]) }
            else { format!("Key {vk}") }
        }
    }
}

#[derive(Clone)]
struct Event { time: String, message: String }
#[derive(Clone)]
struct State {
    active: bool, binding: bool, pause_over_ui: bool, double_click: bool,
    cps: i32, button: usize, delay: i32, limit: i32, hotkey: u32,
    clicks: u64, cycles: u64, ready_at: Instant, bind_started: Instant,
    error: String, events: VecDeque<Event>, closing: bool,
}
impl State {
    fn new() -> Self {
        let now = Instant::now();
        let mut state = Self { active: false, binding: false, pause_over_ui: true,
            double_click: false, cps: 20, button: 0, delay: 0, limit: 0,
            hotkey: VK_F8, clicks: 0, cycles: 0, ready_at: now, bind_started: now,
            error: String::new(), events: VecDeque::new(), closing: false };
        state.log("Ready. No clicks sent.");
        state
    }
    fn log(&mut self, message: &str) {
        self.events.push_back(Event { time: timestamp(), message: message.to_string() });
        if self.events.len() > 120 { self.events.pop_front(); }
    }
    fn start(&mut self) {
        if self.binding || self.closing { return; }
        self.error.clear();
        self.cycles = 0;
        self.ready_at = Instant::now() + Duration::from_secs(self.delay as u64);
        self.active = true;
        self.log(&format!("Started: {} cycles/s, {}, {} click.", self.cps,
            ["left", "right", "middle"][self.button],
            if self.double_click { "double" } else { "single" }));
    }
    fn stop(&mut self) {
        if self.active { self.active = false; self.log("Stopped."); }
    }
    fn toggle(&mut self) {
        if self.active { self.stop(); } else { self.start(); }
    }
}

struct Engine {
    data: Arc<(Mutex<State>, Condvar)>,
    worker: Option<JoinHandle<()>>,
}
impl Engine {
    fn new() -> Self { Self { data: Arc::new((Mutex::new(State::new()), Condvar::new())), worker: None } }
    fn snapshot(&self) -> State { self.data.0.lock().unwrap().clone() }
    fn mutate(&self, change: impl FnOnce(&mut State)) {
        let mut state = self.data.0.lock().unwrap();
        change(&mut state);
        self.data.1.notify_all();
    }
    fn run(&mut self, window: Hwnd) {
        let data = Arc::clone(&self.data);
        let window = window as usize;
        self.worker = Some(thread::spawn(move || worker(data, window as Hwnd)));
    }
    fn close(&mut self) {
        self.mutate(|s| { s.active = false; s.closing = true; });
        if let Some(thread) = self.worker.take() { let _ = thread.join(); }
    }
    fn capture(&self, vk: u32) {
        self.mutate(|s| {
            if s.binding {
                if s.bind_started.elapsed() < Duration::from_millis(300) { return; }
                s.binding = false;
                if vk == VK_ESCAPE { s.log("Key binding cancelled."); }
                else { s.hotkey = vk; s.log(&format!("Toggle key changed to {}.", key_name(vk))); }
            } else if s.hotkey == vk { s.toggle(); }
        });
    }
}

fn pointer_inside(window: Hwnd) -> bool {
    unsafe {
        if window.is_null() || IsWindowVisible(window) == 0 || IsIconic(window) != 0 { return false; }
        let mut cursor = Point::default();
        let mut bounds = Rect::default();
        GetCursorPos(&mut cursor) != 0 && GetWindowRect(window, &mut bounds) != 0 &&
            PtInRect(&bounds, cursor) != 0
    }
}
fn mouse_event(flags: u32) -> Input {
    Input { kind: 0, data: InputData { mouse: MouseInput {
        dx: 0, dy: 0, data: 0, flags, time: 0, extra: 0
    } } }
}
fn worker(data: Arc<(Mutex<State>, Condvar)>, window: Hwnd) {
    let (mutex, changed) = &*data;
    let mut deadline = Instant::now();
    let mut state = mutex.lock().unwrap();
    loop {
        if state.closing { break; }
        if !state.active {
            (state, _) = changed.wait_timeout(state, Duration::from_millis(20)).unwrap();
            deadline = Instant::now();
            continue;
        }
        let now = Instant::now();
        if now < state.ready_at || (state.pause_over_ui && pointer_inside(window)) {
            deadline = now;
            (state, _) = changed.wait_timeout(state, Duration::from_millis(5)).unwrap();
            continue;
        }
        if now < deadline {
            (state, _) = changed.wait_timeout(state, deadline - now).unwrap();
            continue;
        }
        let down = [0x0002, 0x0008, 0x0020];
        let up = [0x0004, 0x0010, 0x0040];
        let clicks = if state.double_click { 2 } else { 1 };
        let mut inputs = [mouse_event(0), mouse_event(0), mouse_event(0), mouse_event(0)];
        for i in 0..clicks {
            inputs[i * 2] = mouse_event(down[state.button]);
            inputs[i * 2 + 1] = mouse_event(up[state.button]);
        }
        let sent = unsafe { SendInput((clicks * 2) as u32, inputs.as_ptr(), size_of::<Input>() as i32) };
        if sent != (clicks * 2) as u32 {
            state.error = format!("SendInput failed (Windows error {})", unsafe { GetLastError() });
            state.active = false;
            let error = state.error.clone();
            state.log(&format!("Input error: {error}"));
        } else {
            state.clicks += clicks as u64;
            state.cycles += 1;
            if state.limit > 0 && state.cycles >= state.limit as u64 {
                state.active = false;
                let cycles = state.cycles;
                state.log(&format!("Cycle limit reached: {} cycles.", grouped(cycles)));
            }
        }
        deadline = std::cmp::max(deadline + Duration::from_secs_f64(1.0 / state.cps as f64), Instant::now());
    }
}

const NAV_OVERVIEW: i32 = 1;
const NAV_LOG: i32 = 4;
const NEXT_SETTINGS: i32 = 5;
const TOGGLE: i32 = 6;
const STOP: i32 = 7;
const RESET_COUNT: i32 = 8;
const OPEN_OVERVIEW: i32 = 9;
const SPEED_EDIT: i32 = 10;
const SPEED_MINUS: i32 = 11;
const SPEED_PLUS: i32 = 12;
const MOUSE_BUTTON: i32 = 13;
const CLICK_TYPE: i32 = 14;
const DELAY_EDIT: i32 = 15;
const DELAY_MINUS: i32 = 16;
const DELAY_PLUS: i32 = 17;
const LIMIT_EDIT: i32 = 18;
const LIMIT_MINUS: i32 = 19;
const LIMIT_PLUS: i32 = 20;
const BIND: i32 = 21;
const RESET_KEY: i32 = 22;
const GUARD: i32 = 23;
const LOG_OLDER: i32 = 24;
const LOG_NEWER: i32 = 25;

#[derive(Clone, Copy)]
struct Hit { area: Rect, action: i32, enabled: bool }

struct Painter<'a> {
    dc: Hdc, dpi: f64, hits: &'a mut Vec<Hit>, hover: i32,
    mono: Handle, small: Handle, heading: Handle, metric: Handle,
}
impl<'a> Painter<'a> {
    unsafe fn new(dc: Hdc, dpi: f64, hits: &'a mut Vec<Hit>, hover: i32) -> Self {
        let font = |px: i32, bold: bool, face: &str| {
            unsafe { CreateFontW(-scale(px, dpi), 0, 0, 0, if bold { 700 } else { 400 },
                0, 0, 0, 1, 0, 0, 5, 0, wide(face).as_ptr()) }
        };
        SetBkMode(dc, 1);
        Self { dc, dpi, hits, hover, mono: font(12, false, "DejaVu Sans Mono"),
            small: font(11, false, "DejaVu Sans Mono"), heading: font(30, true, "DejaVu Serif"),
            metric: font(34, true, "DejaVu Serif") }
    }
    fn px(&self, r: Rect) -> Rect {
        Rect { left: scale(r.left, self.dpi), top: scale(r.top, self.dpi),
               right: scale(r.right, self.dpi), bottom: scale(r.bottom, self.dpi) }
    }
    unsafe fn fill(&self, r: Rect, color: u32) {
        let brush = CreateSolidBrush(color);
        FillRect(self.dc, &self.px(r), brush);
        DeleteObject(brush);
    }
    unsafe fn border(&self, r: Rect, color: u32) {
        let brush = CreateSolidBrush(color);
        FrameRect(self.dc, &self.px(r), brush);
        DeleteObject(brush);
    }
    unsafe fn text(&self, r: Rect, value: &str, color: u32, font: Handle, flags: u32) {
        let old = SelectObject(self.dc, font);
        SetTextColor(self.dc, color);
        let mut physical = self.px(r);
        DrawTextW(self.dc, wide(value).as_ptr(), -1, &mut physical, flags | 0x0800);
        SelectObject(self.dc, old);
    }
    unsafe fn body(&self, r: Rect, value: &str) { self.text(r, value, FG, self.mono, 0x8024); }
    unsafe fn muted(&self, r: Rect, value: &str) { self.text(r, value, MUTED, self.small, 0x8024); }
    unsafe fn wrapped(&self, r: Rect, value: &str) { self.text(r, value, MUTED, self.small, 0x0800); }
    unsafe fn panel(&self, r: Rect, title: &str) {
        self.fill(Rect { left: r.left + 4, right: r.right + 4,
                         top: r.top + 4, bottom: r.bottom + 4 }, CYAN);
        self.fill(r, PANEL);
        self.border(r, PINK);
        self.text(rect(r.left + 12, r.top + 11, r.right - r.left - 24, 18),
                  title, YELLOW, self.small, 0x8024);
    }
    unsafe fn button(&mut self, r: Rect, title: &str, action: i32,
                     selected: bool, primary: bool, enabled: bool) {
        self.fill(r, if selected || primary { FG } else if self.hover == action && enabled { HOVER } else { BG });
        self.border(r, if enabled { PINK } else { MUTED });
        self.text(rect(r.left + 10, r.top, r.right - r.left - 20, r.bottom - r.top), title,
            if !enabled { MUTED } else if selected || primary { BG }
            else if self.hover == action { YELLOW } else { FG }, self.small, 0x8024);
        let area = self.px(r);
        self.hits.push(Hit { area, action, enabled });
    }
    unsafe fn field(&mut self, r: Rect, value: &str, edit: i32, minus: i32, plus: i32,
                    enabled: bool, focused: bool) {
        self.fill(r, BG);
        self.border(r, if !enabled { HOVER } else if focused { CYAN } else { MUTED });
        self.text(rect(r.left + 8, r.top, r.right - r.left - 68, r.bottom - r.top),
                  value, if enabled { FG } else { MUTED }, self.mono, 0x8024);
        self.text(rect(r.right - 54, r.top, 26, r.bottom - r.top), "-", PINK, self.mono, 0x8025);
        self.text(rect(r.right - 28, r.top, 26, r.bottom - r.top), "+", PINK, self.mono, 0x8025);
        for (area, action) in [(rect(r.left, r.top, r.right - r.left - 55, r.bottom - r.top), edit),
            (rect(r.right - 55, r.top, 27, r.bottom - r.top), minus),
            (rect(r.right - 28, r.top, 28, r.bottom - r.top), plus)] {
            let area = self.px(area);
            self.hits.push(Hit { area, action, enabled });
        }
    }
    unsafe fn combo(&mut self, r: Rect, value: &str, action: i32) {
        self.fill(r, if self.hover == action { HOVER } else { BG });
        self.border(r, MUTED);
        self.text(rect(r.left + 8, r.top, r.right - r.left - 34, r.bottom - r.top),
                  value, FG, self.mono, 0x8024);
        self.text(rect(r.right - 24, r.top, 16, r.bottom - r.top), "v", PINK, self.small, 0x8024);
        let area = self.px(r);
        self.hits.push(Hit { area, action, enabled: true });
    }
}
impl Drop for Painter<'_> {
    fn drop(&mut self) {
        unsafe {
            for font in [self.mono, self.small, self.heading, self.metric] { DeleteObject(font); }
        }
    }
}

struct App {
    engine: Engine, window: Hwnd, hook: Handle, pressed: [bool; 256],
    page: usize, scroll: i32, log_offset: usize, hover: i32,
    edit: i32, edit_fresh: bool, edit_text: String, hits: Vec<Hit>, dpi: f64,
    fullscreen: bool, saved_style: isize, saved_placement: WindowPlacement,
    logo: Handle, fonts: Vec<Vec<u16>>,
}
impl App {
    fn new(dpi: f64) -> Self {
        Self { engine: Engine::new(), window: null_mut(), hook: null_mut(),
            pressed: [false; 256], page: 0, scroll: 0, log_offset: 0, hover: 0,
            edit: 0, edit_fresh: false, edit_text: String::new(), hits: Vec::new(), dpi,
            fullscreen: false, saved_style: 0, saved_placement: unsafe { zeroed() },
            logo: null_mut(), fonts: Vec::new() }
    }
    unsafe fn initialize(&mut self) {
        for name in ["DejaVuSansMono.ttf", "DejaVuSerif.ttf", "DejaVuSerif-Bold.ttf"] {
            let exe = std::env::current_exe().ok()
                .and_then(|path| path.parent().map(|directory| directory.join(name)));
            let absolute = exe.as_ref().map(|path| wide(&path.to_string_lossy()));
            if let Some(path) = absolute {
                if AddFontResourceExW(path.as_ptr(), 0x10, null()) > 0 {
                    self.fonts.push(path);
                    continue;
                }
            }
            let relative = wide(name);
            if AddFontResourceExW(relative.as_ptr(), 0x10, null()) > 0 { self.fonts.push(relative); }
        }
        let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("logo.bmp")));
        if let Some(path) = exe {
            let text = path.to_string_lossy();
            self.logo = LoadImageW(null_mut(), wide(&text).as_ptr(), 0, 0, 0, 0x2010);
        }
        if self.logo.is_null() {
            self.logo = LoadImageW(null_mut(), wide("logo.bmp").as_ptr(), 0, 0, 0, 0x2010);
        }
        self.hook = SetWindowsHookExW(13, Some(keyboard_hook), GetModuleHandleW(null()), 0);
        if self.hook.is_null() {
            MessageBoxW(self.window,
                wide("The global keyboard hook could not start. Buttons still work.").as_ptr(),
                wide("Celestial Clicker").as_ptr(), 0x30);
        }
        SetTimer(self.window, 1, 50, null());
        self.engine.run(self.window);
    }
    fn repaint(&self) { unsafe { if !self.window.is_null() { InvalidateRect(self.window, null(), 0); } } }
    fn scroll_max(&self) -> i32 {
        let mut client = Rect::default();
        unsafe { GetClientRect(self.window, &mut client) };
        let visible = (client.bottom - client.top) as f64 / self.dpi - HEADER as f64;
        let content = [715, 545, 525, 570][self.page];
        (content - visible as i32).max(0)
    }
    unsafe fn fullscreen(&mut self) {
        if !self.fullscreen {
            self.saved_style = GetWindowLongPtrW(self.window, -16);
            self.saved_placement.size = size_of::<WindowPlacement>() as u32;
            GetWindowPlacement(self.window, &mut self.saved_placement);
            let mut info = MonitorInfo { size: size_of::<MonitorInfo>() as u32,
                monitor: Rect::default(), work: Rect::default(), flags: 0 };
            if GetMonitorInfoW(MonitorFromWindow(self.window, 2), &mut info) != 0 {
                SetWindowLongPtrW(self.window, -16, self.saved_style & !(0x00cf0000isize));
                SetWindowPos(self.window, null_mut(), info.monitor.left, info.monitor.top,
                    info.monitor.right - info.monitor.left, info.monitor.bottom - info.monitor.top, 0x0020);
                self.fullscreen = true;
            }
        } else {
            SetWindowLongPtrW(self.window, -16, self.saved_style);
            SetWindowPlacement(self.window, &self.saved_placement);
            SetWindowPos(self.window, null_mut(), 0, 0, 0, 0, 0x0020 | 0x0001 | 0x0002 | 0x0004);
            self.fullscreen = false;
        }
    }
    unsafe fn draw(&mut self, dc: Hdc) {
        let mut client = Rect::default();
        GetClientRect(self.window, &mut client);
        let w = (client.right as f64 / self.dpi) as i32;
        let h = (client.bottom as f64 / self.dpi) as i32;
        let page = self.page;
        let scroll = self.scroll;
        let max_scroll = self.scroll_max();
        let log_offset = self.log_offset;
        let edit = self.edit;
        let edit_text = self.edit_text.clone();
        let state = self.engine.snapshot();
        let inside = state.pause_over_ui && pointer_inside(self.window);
        self.hits.clear();
        let mut p = Painter::new(dc, self.dpi, &mut self.hits, self.hover);
        p.fill(rect(0, 0, w, h), BG);
        p.fill(rect(0, 0, w, HEADER), PANEL);
        p.fill(rect(0, 76, w, 2), PINK);
        if !self.logo.is_null() {
            let source = CreateCompatibleDC(dc);
            let previous = SelectObject(source, self.logo);
            SetStretchBltMode(dc, 4); // HALFTONE for scaled displays.
            SetBrushOrgEx(dc, 0, 0, null_mut());
            StretchBlt(dc, scale(18, self.dpi), scale(10, self.dpi),
                       scale(171, self.dpi), scale(57, self.dpi),
                       source, 0, 0, 171, 57, 0x00cc0020);
            SelectObject(source, previous);
            DeleteDC(source);
        } else {
            p.text(rect(18, 10, 205, 57), "CLICKER", FG, p.heading, 0x8024);
        }
        p.fill(rect(201, HEADER, 2, h - HEADER), PINK);
        p.text(rect(8, 90, 188, 20), "<< NAVIGATION", YELLOW, p.small, 0x8024);
        p.muted(rect(8, 134, 188, 20), "OPERATE");
        let nav = ["I    Overview", "II   Click settings", "III  Hotkey / safety", "IV   Session log"];
        for (i, title) in nav.iter().enumerate() {
            p.button(rect(8, 164 + i as i32 * 41, 185, 37), title, NAV_OVERVIEW + i as i32,
                     page == i, false, true);
        }
        let saved = SaveDC(dc);
        IntersectClipRect(dc, scale(203, self.dpi), scale(HEADER, self.dpi), client.right, client.bottom);
        let x = 221;
        let width = (w - 245).max(420);
        let top = HEADER - scroll;
        let titles = ["Overview", "Click settings", "Hotkey & safety", "Session log"];
        let subtitles = ["SESSION OVERVIEW",
            "RATE, DELAY & CYCLE LIMIT", "TOGGLE KEY & POINTER GUARD",
            "THIS SESSION / MEMORY ONLY"];
        p.text(rect(x, top + 14, width, 48), titles[page], FG, p.heading, 0x8024);
        p.muted(rect(x, top + 64, width, 20), subtitles[page]);
        match page {
            0 => {
                p.panel(rect(x, top + 105, width, 112), "QUICK START");
                p.body(rect(x + 12, top + 137, width - 24, 24),
                       "Choose a rate and mouse button, then start. Move the pointer to your target.");
                p.muted(rect(x + 12, top + 159, width - 24, 20),
                        "Press the toggle key to stop from any window. Closing Clicker stops clicking.");
                p.button(rect(x + 12, top + 184, 255, 27), "CLICK SETTINGS",
                         NEXT_SETTINGS, false, false, true);
                let card = (width - 32) / 3;
                let remaining = state.ready_at.saturating_duration_since(Instant::now());
                let status = if state.active {
                    if !remaining.is_zero() { "DELAY" } else if inside { "PAUSED" } else { "RUNNING" }
                } else { "IDLE" };
                let values = [status.to_string(), grouped(state.clicks), grouped(state.cycles)];
                let names = ["ENGINE STATE", "CLICKS SENT", "RUN CYCLES"];
                let notes = ["TOGGLE KEY CONTROL", "CURRENT SESSION", "SINGLE OR DOUBLE"];
                for i in 0..3 {
                    let left = x + i as i32 * (card + 16);
                    p.panel(rect(left, top + 233, card, 128), names[i]);
                    p.text(rect(left + 12, top + 264, card - 24, 48), &values[i], FG, p.metric, 0x8024);
                    p.muted(rect(left + 12, top + 320, card - 24, 18), notes[i]);
                }
                p.panel(rect(x, top + 377, width, 162), "CLICK PARAMETERS");
                let col = (width - 56) / 3;
                p.muted(rect(x + 12, top + 410, col, 19), "CYCLES / SEC");
                p.muted(rect(x + 28 + col, top + 410, col, 19), "MOUSE BUTTON");
                p.muted(rect(x + 44 + col * 2, top + 410, col, 19), "CLICK TYPE");
                let speed_text = if edit == SPEED_EDIT { edit_text.clone() } else { state.cps.to_string() };
                p.field(rect(x + 12, top + 435, col, 34), &speed_text,
                        SPEED_EDIT, SPEED_MINUS, SPEED_PLUS, true, edit == SPEED_EDIT);
                p.combo(rect(x + 28 + col, top + 435, col, 34),
                        ["Left", "Right", "Middle"][state.button], MOUSE_BUTTON);
                p.combo(rect(x + 44 + col * 2, top + 435, col, 34),
                        if state.double_click { "Double" } else { "Single" }, CLICK_TYPE);
                p.wrapped(rect(x + 12, top + 486, width - 24, 37),
                          "Double click sends two presses per cycle. Actual timing depends on your OS and target application.");
                p.panel(rect(x, top + 555, width, 83), "CURRENT STATUS");
                let guide = if !state.error.is_empty() { format!("Input error: {}", state.error) }
                    else if state.binding { "Press a new toggle key. Escape cancels.".into() }
                    else if state.active && !remaining.is_zero() {
                        format!("Starts in {:.1}s. Move to your target. {} cancels.",
                                remaining.as_secs_f64(), key_name(state.hotkey))
                    } else if state.active {
                        format!("{} stops clicking. {}", key_name(state.hotkey),
                            if inside { "Move outside this window to resume." } else { "Clicking at the pointer position." })
                    } else { format!("Press Start or {}, then move to your target.", key_name(state.hotkey)) };
                p.muted(rect(x + 12, top + 593, width - 24, 30), &guide);
                let action_w = (width - 32) / 3;
                p.button(rect(x, top + 655, action_w, 43),
                         if state.active { "STOP CLICKING" } else { "START CLICKING" },
                         TOGGLE, false, true, !state.binding);
                p.button(rect(x + action_w + 16, top + 655, action_w, 43),
                         "STOP", STOP, false, false, true);
                p.button(rect(x + 2 * (action_w + 16), top + 655, action_w, 43),
                         "RESET COUNTER", RESET_COUNT, false, false, true);
            }
            1 => {
                p.panel(rect(x, top + 105, width, 130), "RATE & TARGET");
                p.body(rect(x + 12, top + 143, width - 24, 34),
                    "Set the rate, button and click type in Overview. Input always follows the current pointer.");
                p.button(rect(x + 12, top + 190, 270, 32), "OPEN OVERVIEW CONTROLS",
                         OPEN_OVERVIEW, false, false, true);
                p.panel(rect(x, top + 251, width, 254), "START DELAY / CYCLE LIMIT");
                p.muted(rect(x + 12, top + 289, width - 24, 24),
                    "Start delay lets you position the pointer before clicking begins.");
                let delay = if edit == DELAY_EDIT { edit_text.clone() } else { format!("{} seconds", state.delay) };
                p.field(rect(x + 12, top + 320, 225, 36), &delay,
                        DELAY_EDIT, DELAY_MINUS, DELAY_PLUS, !state.active, edit == DELAY_EDIT);
                p.wrapped(rect(x + 12, top + 377, width - 24, 38),
                    "Cycle limit stops each run automatically. Zero means unlimited; a double-click cycle sends two clicks.");
                let limit = if edit == LIMIT_EDIT { edit_text.clone() } else if state.limit == 0 {
                    "Unlimited".into() } else { state.limit.to_string() };
                p.field(rect(x + 12, top + 429, 225, 36), &limit,
                        LIMIT_EDIT, LIMIT_MINUS, LIMIT_PLUS, !state.active, edit == LIMIT_EDIT);
            }
            2 => {
                p.panel(rect(x, top + 105, width, 153), "TOGGLE KEY");
                let title = if state.binding { "PRESS A KEY / ESC CANCELS".into() }
                    else { format!("CHANGE KEY / {}", key_name(state.hotkey)) };
                p.button(rect(x + 12, top + 142, 300, 35), &title, BIND, false, false, true);
                p.button(rect(x + 328, top + 142, 175, 35), "RESET TO F8", RESET_KEY, false, false, true);
                p.wrapped(rect(x + 12, top + 197, width - 24, 41),
                    "Choose Change Key, release it, then press your new key. Escape cancels. Binding stops clicking.");
                p.panel(rect(x, top + 274, width, 125), "POINTER GUARD");
                let checkbox = rect(x + 12, top + 312, 17, 17);
                p.fill(checkbox, if state.pause_over_ui { CYAN } else { BG });
                p.border(checkbox, PINK);
                p.body(rect(x + 40, top + 307, width - 55, 25),
                       "Pause while the pointer is over this window");
                let guard_area = p.px(rect(x + 12, top + 306, width - 24, 31));
                p.hits.push(Hit { area: guard_area, action: GUARD, enabled: true });
                p.wrapped(rect(x + 12, top + 347, width - 24, 38),
                    "Leave this enabled while adjusting controls. Use STOP or your global toggle key to finish a run.");
                p.panel(rect(x, top + 415, width, 103), "PLATFORM / INPUT ACCESS");
                p.wrapped(rect(x + 12, top + 454, width - 24, 52),
                    "Global input requires Windows desktop access. Elevated applications may reject input from a non-elevated clicker.");
            }
            _ => {
                p.panel(rect(x, top + 105, width, 435), "RECENT EVENTS / LAST 120");
                p.fill(rect(x + 12, top + 139, width - 24, 318), BG);
                let last = state.events.len().saturating_sub(log_offset);
                let first = last.saturating_sub(15);
                for (row, event) in state.events.iter().skip(first).take(last - first).enumerate() {
                    p.muted(rect(x + 22, top + 147 + row as i32 * 20, width - 44, 18),
                            &format!("{}  {}", event.time, event.message));
                }
                p.button(rect(x + 12, top + 478, 128, 36), "OLDER EVENTS", LOG_OLDER,
                         false, false, state.events.len() > 15 + log_offset);
                p.button(rect(x + 155, top + 478, 128, 36), "NEWER EVENTS", LOG_NEWER,
                         false, false, log_offset > 0);
                p.wrapped(rect(x, top + 555, width, 48),
                    "Records starts, stops, binding changes and input errors. Individual target clicks and keyboard text are not logged.");
            }
        }
        RestoreDC(dc, saved);
        if max_scroll > 0 {
            let bar_h = (h - HEADER) * (h - HEADER) / (h - HEADER + max_scroll);
            let bar_h = bar_h.max(32);
            let bar_y = HEADER + scroll * (h - HEADER - bar_h) / max_scroll;
            p.fill(rect(w - 8, HEADER, 8, h - HEADER), PANEL);
            p.fill(rect(w - 8, bar_y, 8, bar_h), PINK);
        }
    }

    fn commit_edit(&mut self) {
        if self.edit == 0 { return; }
        let id = self.edit;
        let input = self.edit_text.clone();
        self.engine.mutate(|s| {
            if s.active && id != SPEED_EDIT { return; }
            if let Ok(value) = input.parse::<i64>() {
                let (min, max) = if id == SPEED_EDIT { (1, 1000) }
                    else if id == DELAY_EDIT { (0, 60) } else { (0, 10_000_000) };
                let value = value.clamp(min, max) as i32;
                match id { SPEED_EDIT => s.cps = value, DELAY_EDIT => s.delay = value,
                           LIMIT_EDIT => s.limit = value, _ => {} }
            }
        });
        self.edit = 0;
        self.edit_fresh = false;
        self.edit_text.clear();
        self.repaint();
    }
    fn adjust(&mut self, id: i32, amount: i32) {
        self.commit_edit();
        self.engine.mutate(|s| {
            match id {
                SPEED_EDIT | SPEED_MINUS | SPEED_PLUS => s.cps = (s.cps + amount).clamp(1, 1000),
                DELAY_EDIT | DELAY_MINUS | DELAY_PLUS if !s.active => {
                    s.delay = (s.delay + amount).clamp(0, 60);
                }
                LIMIT_EDIT | LIMIT_MINUS | LIMIT_PLUS if !s.active => {
                    s.limit = (s.limit + amount).clamp(0, 10_000_000);
                }
                _ => {}
            }
        });
        self.repaint();
    }
    fn choose(&mut self, action: i32) {
        if ![SPEED_EDIT, DELAY_EDIT, LIMIT_EDIT].contains(&action) { self.commit_edit(); }
        match action {
            NAV_OVERVIEW..=NAV_LOG => {
                self.page = (action - NAV_OVERVIEW) as usize;
                self.scroll = 0;
                self.hover = 0;
            }
            NEXT_SETTINGS => { self.page = 1; self.scroll = 0; }
            OPEN_OVERVIEW => { self.page = 0; self.scroll = 0; }
            TOGGLE => self.engine.mutate(State::toggle),
            STOP => self.engine.mutate(State::stop),
            RESET_COUNT => self.engine.mutate(|s| { s.clicks = 0; s.log("Session counter reset."); }),
            BIND => self.engine.mutate(|s| {
                s.stop();
                s.binding = true;
                s.bind_started = Instant::now();
                s.log("Waiting for a new toggle key; Escape cancels.");
            }),
            RESET_KEY => self.engine.mutate(|s| {
                s.binding = false;
                s.hotkey = VK_F8;
                s.log("Toggle key reset to F8.");
            }),
            GUARD => self.engine.mutate(|s| s.pause_over_ui = !s.pause_over_ui),
            MOUSE_BUTTON => self.engine.mutate(|s| s.button = (s.button + 1) % 3),
            CLICK_TYPE => self.engine.mutate(|s| s.double_click = !s.double_click),
            SPEED_EDIT | DELAY_EDIT | LIMIT_EDIT => {
                let s = self.engine.snapshot();
                self.edit = action;
                self.edit_fresh = true;
                self.edit_text = match action { SPEED_EDIT => s.cps.to_string(),
                    DELAY_EDIT => s.delay.to_string(), _ => s.limit.to_string() };
                unsafe { SetFocus(self.window) };
            }
            SPEED_MINUS | DELAY_MINUS | LIMIT_MINUS => self.adjust(action, -1),
            SPEED_PLUS | DELAY_PLUS | LIMIT_PLUS => self.adjust(action, 1),
            LOG_OLDER => {
                let max = self.engine.snapshot().events.len().saturating_sub(15);
                self.log_offset = (self.log_offset + 15).min(max);
            }
            LOG_NEWER => self.log_offset = self.log_offset.saturating_sub(15),
            _ => {}
        }
        self.repaint();
    }
    fn hit(&self, point: Point) -> i32 {
        self.hits.iter().rev().find(|hit| {
            hit.enabled && unsafe { PtInRect(&hit.area, point) != 0 } &&
            (hit.action <= NAV_LOG || (point.x >= scale(203, self.dpi) &&
                                      point.y >= scale(HEADER, self.dpi)))
        }).map_or(0, |hit| hit.action)
    }
    unsafe fn shutdown(&mut self) {
        if !self.hook.is_null() { UnhookWindowsHookEx(self.hook); self.hook = null_mut(); }
        self.engine.close();
        if !self.logo.is_null() { DeleteObject(self.logo); self.logo = null_mut(); }
        for path in self.fonts.drain(..) { RemoveFontResourceExW(path.as_ptr(), 0x10, null()); }
    }
}

static mut INSTANCE: *mut App = null_mut();

unsafe extern "system" fn keyboard_hook(code: i32, message: usize, data: isize) -> isize {
    if code >= 0 && !INSTANCE.is_null() {
        let app = &mut *INSTANCE;
        let event = &*(data as *const KeyboardEvent);
        let vk = event.vk as usize;
        if vk < 256 && event.flags & 0x10 == 0 {
            if message as u32 == WM_KEYUP || message as u32 == WM_SYSKEYUP {
                app.pressed[vk] = false;
            } else if message as u32 == WM_KEYDOWN || message as u32 == WM_SYSKEYDOWN {
                if !app.pressed[vk] {
                    app.pressed[vk] = true;
                    let s = app.engine.data.0.lock().unwrap();
                    if s.binding || s.hotkey as usize == vk {
                        PostMessageW(app.window, WM_CAPTURE, vk, 0);
                    }
                }
            }
        }
    }
    CallNextHookEx(if INSTANCE.is_null() { null_mut() } else { (*INSTANCE).hook },
                   code, message, data)
}

#[link(name = "user32")]
extern "system" { fn SetFocus(window: Hwnd) -> Hwnd; }

unsafe extern "system" fn window_proc(window: Hwnd, message: u32, wp: usize, lp: isize) -> isize {
    if message == WM_NCCREATE {
        let create = &*(lp as *const CreateStruct);
        let app = &mut *(create.create_params as *mut App);
        app.window = window;
        SetWindowLongPtrW(window, -21, app as *mut App as isize);
    }
    let pointer = GetWindowLongPtrW(window, -21) as *mut App;
    if pointer.is_null() { return DefWindowProcW(window, message, wp, lp); }
    let app = &mut *pointer;
    match message {
        WM_CREATE => { app.initialize(); 0 }
        WM_GETMINMAXINFO => {
            let info = &mut *(lp as *mut MinMaxInfo);
            info.min_track = Point { x: scale(1000, app.dpi), y: scale(700, app.dpi) };
            0
        }
        WM_SIZE => { app.scroll = app.scroll.min(app.scroll_max()); app.repaint(); 0 }
        WM_ERASEBKGND => 1,
        WM_TIMER => { app.repaint(); 0 }
        WM_PAINT => {
            let mut ps: PaintStruct = zeroed();
            let dc = BeginPaint(window, &mut ps);
            let mut area = Rect::default();
            GetClientRect(window, &mut area);
            let buffer = CreateCompatibleDC(dc);
            let bitmap = CreateCompatibleBitmap(dc, area.right.max(1), area.bottom.max(1));
            let old = SelectObject(buffer, bitmap);
            app.draw(buffer);
            BitBlt(dc, 0, 0, area.right, area.bottom, buffer, 0, 0, 0x00cc0020);
            SelectObject(buffer, old);
            DeleteObject(bitmap);
            DeleteDC(buffer);
            EndPaint(window, &ps);
            0
        }
        WM_LBUTTONDOWN => {
            let point = Point { x: (lp as u16) as i16 as i32,
                                y: ((lp >> 16) as u16) as i16 as i32 };
            let action = app.hit(point);
            if action == 0 { app.commit_edit(); } else { app.choose(action); }
            0
        }
        WM_MOUSEMOVE => {
            let point = Point { x: (lp as u16) as i16 as i32,
                                y: ((lp >> 16) as u16) as i16 as i32 };
            let found = app.hit(point);
            if found != app.hover { app.hover = found; app.repaint(); }
            let event = TrackMouseEvent { size: size_of::<TrackMouseEvent>() as u32,
                flags: 2, window, hover_time: 0 };
            TrackMouseEvent(&event);
            0
        }
        WM_MOUSELEAVE => { app.hover = 0; app.repaint(); 0 }
        WM_SETCURSOR if lp as u16 == 1 && app.hover != 0 => {
            SetCursor(LoadCursorW(null_mut(), 32649usize as *const u16));
            1
        }
        WM_MOUSEWHEEL => {
            let delta = ((wp >> 16) as u16) as i16 as i32;
            if app.page == 3 && app.scroll_max() == 0 {
                let max = app.engine.snapshot().events.len().saturating_sub(15) as i32;
                app.log_offset = (app.log_offset as i32 + if delta > 0 { 3 } else { -3 })
                    .clamp(0, max) as usize;
            } else {
                app.scroll = (app.scroll - delta * 50 / 120).clamp(0, app.scroll_max());
            }
            app.repaint();
            0
        }
        WM_CHAR if app.edit != 0 => {
            match wp {
                13 => app.commit_edit(),
                27 => { app.edit = 0; app.edit_text.clear(); app.repaint(); }
                8 => {
                    if app.edit_fresh { app.edit_text.clear(); }
                    else { app.edit_text.pop(); }
                    app.edit_fresh = false;
                    app.repaint();
                }
                digit if (b'0' as usize..=b'9' as usize).contains(&digit) &&
                         (app.edit_fresh || app.edit_text.len() < 8) => {
                    if app.edit_fresh { app.edit_text.clear(); }
                    app.edit_fresh = false;
                    app.edit_text.push(wp as u8 as char); app.repaint();
                }
                _ => {}
            }
            0
        }
        WM_KEYDOWN if wp == VK_F11 => { app.fullscreen(); 0 }
        WM_KEYDOWN if app.edit != 0 && (wp == 0x26 || wp == 0x28) => {
            let edit = app.edit;
            app.adjust(edit, if wp == 0x26 { 1 } else { -1 });
            0
        }
        WM_CAPTURE => { app.engine.capture(wp as u32); app.repaint(); 0 }
        WM_DESTROY => {
            KillTimer(window, 1);
            app.shutdown();
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(window, message, wp, lp),
    }
}

pub fn run() {
    unsafe {
        SetProcessDPIAware();
        let screen = GetDC(null_mut());
        let dpi = GetDeviceCaps(screen, 88) as f64 / 96.0;
        ReleaseDC(null_mut(), screen);
        let module = GetModuleHandleW(null());
        let class_name = wide("CelestialClickerRustWindow");
        let brush = CreateSolidBrush(BG);
        let class = WndClass { style: 0, proc: Some(window_proc), class_extra: 0,
            window_extra: 0, instance: module, icon: null_mut(),
            cursor: LoadCursorW(null_mut(), 32512usize as *const u16),
            brush, menu_name: null(), class_name: class_name.as_ptr() };
        if RegisterClassW(&class) == 0 { DeleteObject(brush); return; }
        let app = Box::into_raw(Box::new(App::new(dpi)));
        INSTANCE = app;
        let window = CreateWindowExW(0, class_name.as_ptr(), wide("Celestial Clicker").as_ptr(),
            0x00cf0000, i32::MIN, i32::MIN, scale(1400, dpi), scale(900, dpi),
            null_mut(), null_mut(), module, app as *mut c_void);
        if !window.is_null() {
            ShowWindow(window, 1);
            UpdateWindow(window);
            let mut msg: Message = zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        (*app).shutdown();
        INSTANCE = null_mut();
        drop(Box::from_raw(app));
        DeleteObject(brush);
    }
}

} // windows

#[cfg(windows)]
fn main() { windows::run(); }
