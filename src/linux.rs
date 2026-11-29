use std::collections::VecDeque;
use std::ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void, CStr, CString};
use std::mem::zeroed;
use std::ptr::{null, null_mut};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

type Display = c_void;
type Visual = c_void;
type Cairo = c_void;
type Surface = c_void;
type Window = c_ulong;
type Atom = c_ulong;

#[repr(C)]
struct XEvent { slots: [c_long; 24] }
#[repr(C)]
struct XButtonEvent {
    kind: c_int, serial: c_ulong, send_event: c_int, display: *mut Display,
    window: Window, root: Window, subwindow: Window, time: c_ulong,
    x: c_int, y: c_int, root_x: c_int, root_y: c_int,
    state: c_uint, button: c_uint, same_screen: c_int,
}
#[repr(C)]
struct XKeyEvent {
    kind: c_int, serial: c_ulong, send_event: c_int, display: *mut Display,
    window: Window, root: Window, subwindow: Window, time: c_ulong,
    x: c_int, y: c_int, root_x: c_int, root_y: c_int,
    state: c_uint, keycode: c_uint, same_screen: c_int,
}
#[repr(C)]
struct XConfigureEvent {
    kind: c_int, serial: c_ulong, send_event: c_int, display: *mut Display,
    event: Window, window: Window, x: c_int, y: c_int,
    width: c_int, height: c_int, border_width: c_int,
    above: Window, override_redirect: c_int,
}
#[repr(C)]
#[derive(Clone, Copy)]
union ClientData { bytes: [i8; 20], shorts: [i16; 10], longs: [c_long; 5] }
#[repr(C)]
#[derive(Clone, Copy)]
struct XClientMessage {
    kind: c_int, serial: c_ulong, send_event: c_int, display: *mut Display,
    window: Window, message_type: Atom, format: c_int, data: ClientData,
}
#[repr(C)]
struct XSizeHints {
    flags: c_long, x: c_int, y: c_int, width: c_int, height: c_int,
    min_width: c_int, min_height: c_int, max_width: c_int, max_height: c_int,
    width_inc: c_int, height_inc: c_int, min_aspect: [c_int; 2],
    max_aspect: [c_int; 2], base_width: c_int, base_height: c_int, gravity: c_int,
}
#[repr(C)]
struct LocalTime {
    sec: i32, min: i32, hour: i32, day: i32, month: i32, year: i32,
    weekday: i32, yearday: i32, daylight: i32,
    offset: i64, zone: *const c_char,
}

#[link(name = "X11")]
extern "C" {
    fn XOpenDisplay(name: *const c_char) -> *mut Display;
    fn XCloseDisplay(display: *mut Display) -> c_int;
    fn XDefaultScreen(display: *mut Display) -> c_int;
    fn XRootWindow(display: *mut Display, screen: c_int) -> Window;
    fn XDefaultVisual(display: *mut Display, screen: c_int) -> *mut Visual;
    fn XCreateSimpleWindow(display: *mut Display, parent: Window, x: c_int, y: c_int,
        width: c_uint, height: c_uint, border_width: c_uint, border: c_ulong,
        background: c_ulong) -> Window;
    fn XSelectInput(display: *mut Display, window: Window, mask: c_long) -> c_int;
    fn XMapWindow(display: *mut Display, window: Window) -> c_int;
    fn XStoreName(display: *mut Display, window: Window, title: *const c_char) -> c_int;
    fn XPending(display: *mut Display) -> c_int;
    fn XNextEvent(display: *mut Display, event: *mut XEvent) -> c_int;
    fn XFlush(display: *mut Display) -> c_int;
    fn XDestroyWindow(display: *mut Display, window: Window) -> c_int;
    fn XQueryKeymap(display: *mut Display, keys: *mut c_char) -> c_int;
    fn XKeysymToKeycode(display: *mut Display, sym: c_ulong) -> u8;
    fn XKeycodeToKeysym(display: *mut Display, code: c_uint, index: c_int) -> c_ulong;
    fn XKeysymToString(sym: c_ulong) -> *const c_char;
    fn XQueryPointer(display: *mut Display, window: Window, root: *mut Window,
        child: *mut Window, root_x: *mut c_int, root_y: *mut c_int,
        x: *mut c_int, y: *mut c_int, mask: *mut c_uint) -> c_int;
    fn XInternAtom(display: *mut Display, name: *const c_char, only_if_exists: c_int) -> Atom;
    fn XSetWMProtocols(display: *mut Display, window: Window, atoms: *mut Atom, count: c_int) -> c_int;
    fn XSetWMNormalHints(display: *mut Display, window: Window, hints: *mut XSizeHints);
    fn XSendEvent(display: *mut Display, window: Window, propagate: c_int,
                  mask: c_long, event: *mut XEvent) -> c_int;
}
#[link(name = "Xtst")]
extern "C" {
    fn XTestFakeButtonEvent(display: *mut Display, button: c_uint, press: c_int,
                            delay: c_ulong) -> c_int;
    fn XTestQueryExtension(display: *mut Display, event: *mut c_int, error: *mut c_int,
                           major: *mut c_int, minor: *mut c_int) -> c_int;
}
#[link(name = "cairo")]
extern "C" {
    fn cairo_xlib_surface_create(display: *mut Display, window: Window,
        visual: *mut Visual, width: c_int, height: c_int) -> *mut Surface;
    fn cairo_xlib_surface_set_size(surface: *mut Surface, width: c_int, height: c_int);
    fn cairo_image_surface_create_from_png(path: *const c_char) -> *mut Surface;
    fn cairo_surface_status(surface: *mut Surface) -> c_int;
    fn cairo_surface_destroy(surface: *mut Surface);
    fn cairo_surface_flush(surface: *mut Surface);
    fn cairo_create(surface: *mut Surface) -> *mut Cairo;
    fn cairo_destroy(context: *mut Cairo);
    fn cairo_set_source_rgb(context: *mut Cairo, red: f64, green: f64, blue: f64);
    fn cairo_rectangle(context: *mut Cairo, x: f64, y: f64, w: f64, h: f64);
    fn cairo_fill(context: *mut Cairo);
    fn cairo_set_line_width(context: *mut Cairo, width: f64);
    fn cairo_stroke(context: *mut Cairo);
    fn cairo_select_font_face(context: *mut Cairo, family: *const c_char,
                              slant: c_int, weight: c_int);
    fn cairo_set_font_size(context: *mut Cairo, size: f64);
    fn cairo_move_to(context: *mut Cairo, x: f64, y: f64);
    fn cairo_show_text(context: *mut Cairo, text: *const c_char);
    fn cairo_save(context: *mut Cairo);
    fn cairo_restore(context: *mut Cairo);
    fn cairo_clip(context: *mut Cairo);
    fn cairo_translate(context: *mut Cairo, x: f64, y: f64);
    fn cairo_scale(context: *mut Cairo, x: f64, y: f64);
    fn cairo_set_source_surface(context: *mut Cairo, surface: *mut Surface, x: f64, y: f64);
    fn cairo_paint(context: *mut Cairo);
}
extern "C" { fn localtime_r(time: *const i64, output: *mut LocalTime) -> *mut LocalTime; }

#[derive(Clone, Copy)]
struct Color(f64, f64, f64);
const BG: Color = Color(21. / 255., 11. / 255., 46. / 255.);
const PANEL: Color = Color(31. / 255., 18. / 255., 69. / 255.);
const FG: Color = Color(245. / 255., 233. / 255., 1.);
const MUTED: Color = Color(165. / 255., 151. / 255., 214. / 255.);
const PINK: Color = Color(1., 95. / 255., 210. / 255.);
const YELLOW: Color = Color(1., 210. / 255., 63. / 255.);
const CYAN: Color = Color(0., 229. / 255., 1.);
const HOVER: Color = Color(60. / 255., 32. / 255., 92. / 255.);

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
struct Rect { x: i32, y: i32, w: i32, h: i32 }
impl Rect {
    fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}
fn r(x: i32, y: i32, w: i32, h: i32) -> Rect { Rect { x, y, w, h } }
#[derive(Clone, Copy)]
struct Hit { area: Rect, action: i32, enabled: bool }

fn timestamp() -> String {
    let seconds = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
    let mut tm: LocalTime = unsafe { zeroed() };
    unsafe { localtime_r(&seconds, &mut tm); }
    format!("{:02}:{:02}:{:02}", tm.hour, tm.min, tm.sec)
}
fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 { out.push(','); }
        out.push(digit);
    }
    out
}
#[derive(Clone)]
struct Event { time: String, text: String }
#[derive(Clone)]
struct State {
    active: bool, binding: bool, guard: bool, double_click: bool,
    cps: i32, button: usize, delay: i32, limit: i32, hotkey: usize,
    clicks: u64, cycles: u64, ready: Instant, bind_started: Instant,
    error: String, events: VecDeque<Event>,
}
impl State {
    fn new() -> Self {
        let now = Instant::now();
        Self { active: false, binding: false, guard: true, double_click: false,
            cps: 20, button: 0, delay: 0, limit: 0, hotkey: 0,
            clicks: 0, cycles: 0, ready: now, bind_started: now,
            error: String::new(), events: VecDeque::new() }
    }
    fn log(&mut self, message: &str) {
        self.events.push_back(Event { time: timestamp(), text: message.into() });
        if self.events.len() > 120 { self.events.pop_front(); }
    }
    fn stop(&mut self) {
        if self.active { self.active = false; self.log("Stopped."); }
    }
}

struct Painter<'a> { context: *mut Cairo, hits: &'a mut Vec<Hit>, hover: i32 }
impl Painter<'_> {
    unsafe fn color(&self, c: Color) { cairo_set_source_rgb(self.context, c.0, c.1, c.2); }
    unsafe fn fill(&self, area: Rect, color: Color) {
        self.color(color);
        cairo_rectangle(self.context, area.x as f64, area.y as f64, area.w as f64, area.h as f64);
        cairo_fill(self.context);
    }
    unsafe fn border(&self, area: Rect, color: Color) {
        self.color(color);
        cairo_set_line_width(self.context, 1.);
        cairo_rectangle(self.context, area.x as f64 + 0.5, area.y as f64 + 0.5,
                        area.w as f64 - 1., area.h as f64 - 1.);
        cairo_stroke(self.context);
    }
    unsafe fn text(&self, area: Rect, value: &str, color: Color, size: i32,
                   serif: bool, bold: bool) {
        cairo_save(self.context);
        cairo_rectangle(self.context, area.x as f64, area.y as f64,
                        area.w as f64, area.h as f64);
        cairo_clip(self.context);
        cairo_select_font_face(self.context,
            if serif { c"DejaVu Serif".as_ptr() } else { c"DejaVu Sans Mono".as_ptr() },
            0, if bold { 1 } else { 0 });
        cairo_set_font_size(self.context, size as f64);
        self.color(color);
        cairo_move_to(self.context, area.x as f64,
                      area.y as f64 + (area.h + size) as f64 * 0.5 - 2.);
        let text = CString::new(value).expect("a UI label cannot contain NUL");
        cairo_show_text(self.context, text.as_ptr());
        cairo_restore(self.context);
    }
    unsafe fn body(&self, area: Rect, value: &str) { self.text(area, value, FG, 12, false, false); }
    unsafe fn muted(&self, area: Rect, value: &str) { self.text(area, value, MUTED, 11, false, false); }
    unsafe fn panel(&self, area: Rect, title: &str) {
        self.fill(r(area.x + 4, area.y + 4, area.w, area.h), CYAN);
        self.fill(area, PANEL);
        self.border(area, PINK);
        self.text(r(area.x + 12, area.y + 11, area.w - 24, 18), title, YELLOW, 11, false, false);
    }
    unsafe fn button(&mut self, area: Rect, title: &str, action: i32,
                     selected: bool, primary: bool, enabled: bool) {
        self.fill(area, if selected || primary { FG }
                        else if enabled && self.hover == action { HOVER } else { BG });
        self.border(area, if enabled { PINK } else { MUTED });
        self.text(r(area.x + 10, area.y, area.w - 20, area.h), title,
            if !enabled { MUTED } else if selected || primary { BG }
            else if self.hover == action { YELLOW } else { FG }, 11, false, false);
        self.hits.push(Hit { area, action, enabled });
    }
    unsafe fn field(&mut self, area: Rect, value: &str,
                    edit: i32, minus: i32, plus: i32, enabled: bool, focused: bool) {
        self.fill(area, BG);
        self.border(area, if !enabled { HOVER } else if focused { CYAN } else { MUTED });
        self.body(r(area.x + 8, area.y, area.w - 68, area.h), value);
        self.text(r(area.x + area.w - 54, area.y, 26, area.h), "-", PINK, 12, false, false);
        self.text(r(area.x + area.w - 28, area.y, 26, area.h), "+", PINK, 12, false, false);
        for (area, action) in [
            (r(area.x, area.y, area.w - 55, area.h), edit),
            (r(area.x + area.w - 55, area.y, 27, area.h), minus),
            (r(area.x + area.w - 28, area.y, 28, area.h), plus),
        ] { self.hits.push(Hit { area, action, enabled }); }
    }
    unsafe fn combo(&mut self, area: Rect, value: &str, action: i32) {
        self.fill(area, if self.hover == action { HOVER } else { BG });
        self.border(area, MUTED);
        self.body(r(area.x + 8, area.y, area.w - 34, area.h), value);
        self.text(r(area.x + area.w - 24, area.y, 16, area.h), "v", PINK, 11, false, false);
        self.hits.push(Hit { area, action, enabled: true });
    }
}

struct App {
    display: *mut Display, window: Window, root: Window,
    delete_atom: Atom, net_state: Atom, fullscreen_atom: Atom,
    surface: *mut Surface, logo: *mut Surface,
    state: State, width: i32, height: i32, page: usize, scroll: i32,
    log_offset: usize, hover: i32, edit: i32, edit_fresh: bool,
    edit_text: String, hits: Vec<Hit>, pressed: [bool; 256],
    fullscreen: bool, running: bool, input_available: bool,
    next_click: Instant, next_draw: Instant, next_hotkey: Instant,
}
impl App {
    fn new() -> Self {
        Self { display: null_mut(), window: 0, root: 0,
            delete_atom: 0, net_state: 0, fullscreen_atom: 0,
            surface: null_mut(), logo: null_mut(), state: State::new(),
            width: 1400, height: 900, page: 0, scroll: 0, log_offset: 0,
            hover: 0, edit: 0, edit_fresh: false, edit_text: String::new(),
            hits: Vec::new(), pressed: [false; 256], fullscreen: false,
            running: true, input_available: true,
            next_click: Instant::now(), next_draw: Instant::now(), next_hotkey: Instant::now() }
    }
    unsafe fn open(&mut self) -> bool {
        self.display = XOpenDisplay(null());
        if self.display.is_null() {
            eprintln!("Celestial Clicker needs an X11 session.");
            return false;
        }
        let screen = XDefaultScreen(self.display);
        self.root = XRootWindow(self.display, screen);
        self.window = XCreateSimpleWindow(self.display, self.root, 60, 60,
            self.width as u32, self.height as u32, 0, 0, 0);
        XSelectInput(self.display, self.window,
            (1 << 15) | (1 << 17) | (1 << 2) | (1 << 3) | (1 << 6) | 1);
        XStoreName(self.display, self.window, c"Celestial Clicker".as_ptr());
        let mut size: XSizeHints = zeroed();
        size.flags = 1 << 4;
        size.min_width = 1000;
        size.min_height = 700;
        XSetWMNormalHints(self.display, self.window, &mut size);
        self.delete_atom = XInternAtom(self.display, c"WM_DELETE_WINDOW".as_ptr(), 0);
        XSetWMProtocols(self.display, self.window, &mut self.delete_atom, 1);
        self.net_state = XInternAtom(self.display, c"_NET_WM_STATE".as_ptr(), 0);
        self.fullscreen_atom = XInternAtom(self.display, c"_NET_WM_STATE_FULLSCREEN".as_ptr(), 0);
        self.surface = cairo_xlib_surface_create(self.display, self.window,
            XDefaultVisual(self.display, screen), self.width, self.height);
        let image = std::env::current_exe().ok()
            .and_then(|path| path.parent().map(|parent| parent.join("logo.png")));
        if let Some(path) = image {
            let name = CString::new(path.to_string_lossy().as_bytes()).unwrap();
            self.logo = cairo_image_surface_create_from_png(name.as_ptr());
        }
        if self.logo.is_null() || cairo_surface_status(self.logo) != 0 {
            if !self.logo.is_null() { cairo_surface_destroy(self.logo); }
            self.logo = cairo_image_surface_create_from_png(c"logo.png".as_ptr());
        }
        let (mut event, mut error, mut major, mut minor) = (0, 0, 0, 0);
        self.input_available = XTestQueryExtension(self.display,
            &mut event, &mut error, &mut major, &mut minor) != 0;
        if !self.input_available {
            self.state.error = "XTest extension unavailable".into();
            self.state.log("Input error: XTest extension unavailable");
        }
        self.state.hotkey = XKeysymToKeycode(self.display, 0xffc5) as usize;
        self.state.log("Ready. No clicks sent.");
        XMapWindow(self.display, self.window);
        XFlush(self.display);
        true
    }
    fn key_name(&self, keycode: usize) -> String {
        unsafe {
            let symbol = XKeycodeToKeysym(self.display, keycode as u32, 0);
            let name = XKeysymToString(symbol);
            if name.is_null() { return format!("Key {keycode}"); }
            let mut text = CStr::from_ptr(name).to_string_lossy().replace('_', " ");
            if text.len() == 1 { text.make_ascii_uppercase(); }
            text
        }
    }
    fn over_window(&self) -> bool {
        let (mut root, mut child, mut rx, mut ry, mut x, mut y, mut mask) =
            (0, 0, 0, 0, 0, 0, 0);
        unsafe {
            XQueryPointer(self.display, self.window, &mut root, &mut child, &mut rx,
                &mut ry, &mut x, &mut y, &mut mask) != 0 &&
                x >= 0 && y >= 0 && x < self.width && y < self.height
        }
    }
    fn toggle(&mut self) {
        if self.state.active { self.state.stop(); }
        else if !self.state.binding && self.input_available {
            let s = &mut self.state;
            s.error.clear(); s.cycles = 0;
            s.ready = Instant::now() + Duration::from_secs(s.delay as u64);
            s.active = true;
            self.next_click = Instant::now();
            s.log(&format!("Started: {} cycles/s, {}, {} click.", s.cps,
                ["left", "right", "middle"][s.button],
                if s.double_click { "double" } else { "single" }));
        }
    }
    fn hotkeys(&mut self) {
        let mut keys = [0 as c_char; 32];
        unsafe { XQueryKeymap(self.display, keys.as_mut_ptr()); }
        for code in 8..256usize {
            let down = (keys[code / 8] as u8 & (1 << (code % 8))) != 0;
            if down && !self.pressed[code] {
                self.pressed[code] = true;
                if self.state.binding {
                    if self.state.bind_started.elapsed() < Duration::from_millis(300) { continue; }
                    self.state.binding = false;
                    if unsafe { XKeycodeToKeysym(self.display, code as u32, 0) } == 0xff1b {
                        self.state.log("Key binding cancelled.");
                    } else {
                        let label = self.key_name(code);
                        self.state.hotkey = code;
                        self.state.log(&format!("Toggle key changed to {label}."));
                    }
                } else if code == self.state.hotkey { self.toggle(); }
            }
            if !down { self.pressed[code] = false; }
        }
    }
    fn click_tick(&mut self) {
        if !self.state.active { self.next_click = Instant::now(); return; }
        let now = Instant::now();
        if now < self.state.ready || (self.state.guard && self.over_window()) {
            self.next_click = now;
            return;
        }
        if now < self.next_click { return; }
        let button = [1, 3, 2][self.state.button];
        let count = if self.state.double_click { 2 } else { 1 };
        let mut sent = true;
        for _ in 0..count {
            unsafe {
                sent &= XTestFakeButtonEvent(self.display, button, 1, 0) != 0;
                sent &= XTestFakeButtonEvent(self.display, button, 0, 0) != 0;
            }
        }
        unsafe { XFlush(self.display); }
        if !sent {
            self.state.error = "XTest refused input".into();
            self.state.active = false;
            self.state.log("Input error: XTest refused input");
            return;
        }
        self.state.clicks += if self.state.double_click { 2 } else { 1 };
        self.state.cycles += 1;
        if self.state.limit > 0 && self.state.cycles >= self.state.limit as u64 {
            self.state.active = false;
            self.state.log(&format!("Cycle limit reached: {} cycles.", grouped(self.state.cycles)));
        }
        self.next_click = std::cmp::max(self.next_click +
            Duration::from_secs_f64(1. / self.state.cps as f64), Instant::now());
    }
    fn scroll_max(&self) -> i32 {
        ([715, 545, 525, 570][self.page] - (self.height - 78)).max(0)
    }
    fn edit_commit(&mut self) {
        if self.edit == 0 { return; }
        if !self.state.active || self.edit == SPEED_EDIT {
            if let Ok(value) = self.edit_text.parse::<i64>() {
                let value = match self.edit {
                    SPEED_EDIT => value.clamp(1, 1000),
                    DELAY_EDIT => value.clamp(0, 60),
                    _ => value.clamp(0, 10_000_000),
                } as i32;
                match self.edit {
                    SPEED_EDIT => self.state.cps = value,
                    DELAY_EDIT => self.state.delay = value,
                    LIMIT_EDIT => self.state.limit = value,
                    _ => {}
                }
            }
        }
        self.edit = 0; self.edit_fresh = false; self.edit_text.clear();
    }
    fn adjust(&mut self, action: i32, amount: i32) {
        self.edit_commit();
        match action {
            SPEED_EDIT | SPEED_MINUS | SPEED_PLUS => self.state.cps = (self.state.cps + amount).clamp(1, 1000),
            DELAY_EDIT | DELAY_MINUS | DELAY_PLUS if !self.state.active =>
                self.state.delay = (self.state.delay + amount).clamp(0, 60),
            LIMIT_EDIT | LIMIT_MINUS | LIMIT_PLUS if !self.state.active =>
                self.state.limit = (self.state.limit + amount).clamp(0, 10_000_000),
            _ => {}
        }
    }
    fn choose(&mut self, action: i32) {
        if ![SPEED_EDIT, DELAY_EDIT, LIMIT_EDIT].contains(&action) { self.edit_commit(); }
        match action {
            NAV_OVERVIEW..=NAV_LOG => { self.page = (action - NAV_OVERVIEW) as usize; self.scroll = 0; self.hover = 0; }
            NEXT_SETTINGS => { self.page = 1; self.scroll = 0; }
            OPEN_OVERVIEW => { self.page = 0; self.scroll = 0; }
            TOGGLE => self.toggle(),
            STOP => self.state.stop(),
            RESET_COUNT => { self.state.clicks = 0; self.state.log("Session counter reset."); }
            BIND => {
                self.state.stop(); self.state.binding = true;
                self.state.bind_started = Instant::now();
                self.state.log("Waiting for a new toggle key; Escape cancels.");
            }
            RESET_KEY => {
                self.state.binding = false;
                self.state.hotkey = unsafe { XKeysymToKeycode(self.display, 0xffc5) as usize };
                self.state.log("Toggle key reset to F8.");
            }
            GUARD => self.state.guard = !self.state.guard,
            MOUSE_BUTTON => self.state.button = (self.state.button + 1) % 3,
            CLICK_TYPE => self.state.double_click = !self.state.double_click,
            SPEED_EDIT | DELAY_EDIT | LIMIT_EDIT => {
                self.edit = action; self.edit_fresh = true;
                self.edit_text = match action { SPEED_EDIT => self.state.cps,
                    DELAY_EDIT => self.state.delay, _ => self.state.limit }.to_string();
            }
            SPEED_MINUS | DELAY_MINUS | LIMIT_MINUS => self.adjust(action, -1),
            SPEED_PLUS | DELAY_PLUS | LIMIT_PLUS => self.adjust(action, 1),
            LOG_OLDER => self.log_offset = (self.log_offset + 15)
                .min(self.state.events.len().saturating_sub(15)),
            LOG_NEWER => self.log_offset = self.log_offset.saturating_sub(15),
            _ => {}
        }
    }
    fn fullscreen(&mut self) {
        let mut message: XClientMessage = unsafe { zeroed() };
        message.kind = 33; message.display = self.display;
        message.window = self.window; message.message_type = self.net_state;
        message.format = 32;
        message.data = ClientData { longs: [if self.fullscreen { 0 } else { 1 },
            self.fullscreen_atom as c_long, 0, 1, 0] };
        let mut event: XEvent = unsafe { zeroed() };
        unsafe {
            std::ptr::copy_nonoverlapping(&message as *const _ as *const u8,
                &mut event as *mut _ as *mut u8, std::mem::size_of::<XClientMessage>());
            XSendEvent(self.display, self.root, 0, (1 << 20) | (1 << 19), &mut event);
            XFlush(self.display);
        }
        self.fullscreen = !self.fullscreen;
    }

    unsafe fn event(&mut self, event: &XEvent) {
        match event.slots[0] as i32 {
            33 => {
                let client = &*(event as *const _ as *const XClientMessage);
                if client.data.longs[0] as Atom == self.delete_atom { self.running = false; }
            }
            22 => {
                let configure = &*(event as *const _ as *const XConfigureEvent);
                self.width = configure.width; self.height = configure.height;
                cairo_xlib_surface_set_size(self.surface, self.width, self.height);
                self.scroll = self.scroll.min(self.scroll_max());
            }
            4 => {
                let button = &*(event as *const _ as *const XButtonEvent);
                if button.button == 4 || button.button == 5 {
                    let delta = if button.button == 4 { 1 } else { -1 };
                    if self.page == 3 && self.scroll_max() == 0 {
                        self.log_offset = (self.log_offset as i32 + delta * 3)
                            .clamp(0, self.state.events.len().saturating_sub(15) as i32) as usize;
                    } else { self.scroll = (self.scroll - delta * 50).clamp(0, self.scroll_max()); }
                } else if button.button == 1 {
                    let action = self.hit(button.x, button.y);
                    if action == 0 { self.edit_commit(); } else { self.choose(action); }
                }
            }
            6 => {
                let motion = &*(event as *const _ as *const XButtonEvent);
                self.hover = self.hit(motion.x, motion.y);
            }
            2 => {
                let key = &*(event as *const _ as *const XKeyEvent);
                let symbol = XKeycodeToKeysym(self.display, key.keycode, 0);
                if symbol == 0xffc8 { self.fullscreen(); } // F11
                if self.edit != 0 {
                    match symbol {
                        0xff0d | 0xff8d => self.edit_commit(),
                        0xff1b => { self.edit = 0; self.edit_text.clear(); }
                        0xff08 => {
                            if self.edit_fresh { self.edit_text.clear(); }
                            else { self.edit_text.pop(); }
                            self.edit_fresh = false;
                        }
                        digit if ((b'0' as u64..=b'9' as u64).contains(&digit) ||
                            (0xffb0..=0xffb9).contains(&digit)) &&
                            (self.edit_fresh || self.edit_text.len() < 8) => {
                            if self.edit_fresh { self.edit_text.clear(); }
                            self.edit_fresh = false;
                            let ascii = if digit <= b'9' as u64 { digit as u8 }
                                        else { b'0' + (digit - 0xffb0) as u8 };
                            self.edit_text.push(ascii as char);
                        }
                        0xff52 | 0xff54 => self.adjust(self.edit, if symbol == 0xff52 { 1 } else { -1 }),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    fn hit(&self, x: i32, y: i32) -> i32 {
        self.hits.iter().rev().find(|hit| hit.enabled && hit.area.contains(x, y) &&
            (hit.action <= NAV_LOG || (x >= 203 && y >= 78)))
            .map_or(0, |hit| hit.action)
    }
    unsafe fn draw(&mut self) {
        let width = self.width;
        let height = self.height;
        let page = self.page;
        let scroll = self.scroll;
        let offset = self.log_offset;
        let edit = self.edit;
        let input = self.edit_text.clone();
        let state = self.state.clone();
        let over = state.guard && self.over_window();
        let key_label = self.key_name(state.hotkey);
        let max_scroll = self.scroll_max();
        self.hits.clear();
        let context = cairo_create(self.surface);
        let mut p = Painter { context, hits: &mut self.hits, hover: self.hover };
        p.fill(r(0, 0, width, height), BG);
        p.fill(r(0, 0, width, 78), PANEL);
        p.fill(r(0, 76, width, 2), PINK);
        if !self.logo.is_null() && cairo_surface_status(self.logo) == 0 {
            cairo_save(context); cairo_translate(context, 18., 10.);
            cairo_scale(context, 171. / 2170., 57. / 725.);
            cairo_set_source_surface(context, self.logo, 0., 0.);
            cairo_paint(context); cairo_restore(context);
        } else { p.text(r(18, 10, 205, 57), "CLICKER", FG, 30, true, true); }
        p.fill(r(201, 78, 2, height - 78), PINK);
        p.text(r(8, 90, 188, 20), "<< NAVIGATION", YELLOW, 11, false, false);
        p.muted(r(8, 134, 188, 20), "OPERATE");
        for (index, name) in ["I    Overview", "II   Click settings",
            "III  Hotkey / safety", "IV   Session log"].iter().enumerate() {
            p.button(r(8, 164 + index as i32 * 41, 185, 37), name,
                     NAV_OVERVIEW + index as i32, page == index, false, true);
        }
        cairo_save(context);
        cairo_rectangle(context, 203., 78., (width - 203) as f64, (height - 78) as f64);
        cairo_clip(context);
        let x = 221;
        let w = (width - 245).max(420);
        let top = 78 - scroll;
        let titles = ["Overview", "Click settings", "Hotkey & safety", "Session log"];
        let subtitles = ["SESSION OVERVIEW", "RATE, DELAY & CYCLE LIMIT",
            "TOGGLE KEY & POINTER GUARD", "THIS SESSION / MEMORY ONLY"];
        p.text(r(x, top + 14, w, 48), titles[page], FG, 30, true, true);
        p.muted(r(x, top + 64, w, 20), subtitles[page]);
        match page {
            0 => {
                p.panel(r(x, top + 105, w, 112), "QUICK START");
                p.body(r(x + 12, top + 137, w - 24, 24),
                    "Choose a rate and mouse button, then start. Move the pointer to your target.");
                p.muted(r(x + 12, top + 159, w - 24, 20),
                    "Press the toggle key to stop from any window. Closing Clicker stops clicking.");
                p.button(r(x + 12, top + 184, 255, 27), "CLICK SETTINGS",
                         NEXT_SETTINGS, false, false, true);
                let card = (w - 32) / 3;
                let remaining = state.ready.saturating_duration_since(Instant::now());
                let status = if !state.active { "IDLE" } else if !remaining.is_zero() { "DELAY" }
                    else if over { "PAUSED" } else { "RUNNING" };
                let metrics = [status.to_string(), grouped(state.clicks), grouped(state.cycles)];
                let labels = ["ENGINE STATE", "CLICKS SENT", "RUN CYCLES"];
                let notes = ["TOGGLE KEY CONTROL", "CURRENT SESSION", "SINGLE OR DOUBLE"];
                for i in 0..3 {
                    let left = x + i as i32 * (card + 16);
                    p.panel(r(left, top + 233, card, 128), labels[i]);
                    p.text(r(left + 12, top + 264, card - 24, 48), &metrics[i], FG, 34, true, true);
                    p.muted(r(left + 12, top + 320, card - 24, 18), notes[i]);
                }
                p.panel(r(x, top + 377, w, 162), "CLICK PARAMETERS");
                let col = (w - 56) / 3;
                p.muted(r(x + 12, top + 410, col, 19), "CYCLES / SEC");
                p.muted(r(x + 28 + col, top + 410, col, 19), "MOUSE BUTTON");
                p.muted(r(x + 44 + col * 2, top + 410, col, 19), "CLICK TYPE");
                let speed_text = if edit == SPEED_EDIT { input.clone() } else { state.cps.to_string() };
                p.field(r(x + 12, top + 435, col, 34), &speed_text,
                        SPEED_EDIT, SPEED_MINUS, SPEED_PLUS, true, edit == SPEED_EDIT);
                p.combo(r(x + 28 + col, top + 435, col, 34),
                        ["Left", "Right", "Middle"][state.button], MOUSE_BUTTON);
                p.combo(r(x + 44 + col * 2, top + 435, col, 34),
                        if state.double_click { "Double" } else { "Single" }, CLICK_TYPE);
                p.muted(r(x + 12, top + 486, w - 24, 37),
                    "Double click sends two presses per cycle. Actual timing depends on your OS and target application.");
                p.panel(r(x, top + 555, w, 83), "CURRENT STATUS");
                let guide = if !state.error.is_empty() { format!("Input error: {}", state.error) }
                    else if state.binding { "Press a new toggle key. Escape cancels.".into() }
                    else if state.active && !remaining.is_zero() {
                        format!("Starts in {:.1}s. Move to your target. {} cancels.",
                                remaining.as_secs_f64(), key_label)
                    } else if state.active {
                        format!("{} stops clicking. {}", key_label,
                            if over { "Move outside this window to resume." } else { "Clicking at the pointer position." })
                    } else { format!("Press Start or {}, then move to your target.", key_label) };
                p.muted(r(x + 12, top + 593, w - 24, 30), &guide);
                let action_w = (w - 32) / 3;
                p.button(r(x, top + 655, action_w, 43),
                    if state.active { "STOP CLICKING" } else { "START CLICKING" },
                    TOGGLE, false, true, !state.binding && self.input_available);
                p.button(r(x + action_w + 16, top + 655, action_w, 43),
                         "STOP", STOP, false, false, true);
                p.button(r(x + 2 * (action_w + 16), top + 655, action_w, 43),
                         "RESET COUNTER", RESET_COUNT, false, false, true);
            }
            1 => {
                p.panel(r(x, top + 105, w, 130), "RATE & TARGET");
                p.body(r(x + 12, top + 143, w - 24, 34),
                    "Set the rate, button and click type in Overview. Input always follows the current pointer.");
                p.button(r(x + 12, top + 190, 270, 32), "OPEN OVERVIEW CONTROLS",
                         OPEN_OVERVIEW, false, false, true);
                p.panel(r(x, top + 251, w, 254), "START DELAY / CYCLE LIMIT");
                p.muted(r(x + 12, top + 289, w - 24, 24),
                    "Start delay lets you position the pointer before clicking begins.");
                let delay = if edit == DELAY_EDIT { input.clone() }
                    else { format!("{} seconds", state.delay) };
                p.field(r(x + 12, top + 320, 225, 36), &delay,
                        DELAY_EDIT, DELAY_MINUS, DELAY_PLUS, !state.active, edit == DELAY_EDIT);
                p.muted(r(x + 12, top + 377, w - 24, 38),
                    "Cycle limit stops each run automatically. Zero means unlimited; a double-click cycle sends two clicks.");
                let limit = if edit == LIMIT_EDIT { input.clone() } else if state.limit == 0 {
                    "Unlimited".into() } else { state.limit.to_string() };
                p.field(r(x + 12, top + 429, 225, 36), &limit,
                        LIMIT_EDIT, LIMIT_MINUS, LIMIT_PLUS, !state.active, edit == LIMIT_EDIT);
            }
            2 => {
                p.panel(r(x, top + 105, w, 153), "TOGGLE KEY");
                let label = if state.binding { "PRESS A KEY / ESC CANCELS".into() }
                    else { format!("CHANGE KEY / {}", key_label) };
                p.button(r(x + 12, top + 142, 300, 35), &label, BIND, false, false, true);
                p.button(r(x + 328, top + 142, 175, 35), "RESET TO F8", RESET_KEY, false, false, true);
                p.muted(r(x + 12, top + 197, w - 24, 41),
                    "Choose Change Key, release it, then press your new key. Escape cancels. Binding stops clicking.");
                p.panel(r(x, top + 274, w, 125), "POINTER GUARD");
                p.fill(r(x + 12, top + 312, 17, 17), if state.guard { CYAN } else { BG });
                p.border(r(x + 12, top + 312, 17, 17), PINK);
                p.body(r(x + 40, top + 307, w - 55, 25),
                    "Pause while the pointer is over this window");
                p.hits.push(Hit { area: r(x + 12, top + 306, w - 24, 31),
                                  action: GUARD, enabled: true });
                p.muted(r(x + 12, top + 347, w - 24, 38),
                    "Leave this enabled while adjusting controls. Use STOP or your global toggle key to finish a run.");
                p.panel(r(x, top + 415, w, 103), "PLATFORM / INPUT ACCESS");
                p.muted(r(x + 12, top + 454, w - 24, 52),
                    "Linux global input requires an X11 session and the XTest extension. Wayland restricts desktop-wide control.");
            }
            _ => {
                p.panel(r(x, top + 105, w, 435), "RECENT EVENTS / LAST 120");
                p.fill(r(x + 12, top + 139, w - 24, 318), BG);
                let last = state.events.len().saturating_sub(offset);
                let first = last.saturating_sub(15);
                for (row, event) in state.events.iter().skip(first).take(last - first).enumerate() {
                    p.muted(r(x + 22, top + 147 + row as i32 * 20, w - 44, 18),
                            &format!("{}  {}", event.time, event.text));
                }
                p.button(r(x + 12, top + 478, 128, 36), "OLDER EVENTS", LOG_OLDER,
                         false, false, state.events.len() > 15 + offset);
                p.button(r(x + 155, top + 478, 128, 36), "NEWER EVENTS", LOG_NEWER,
                         false, false, offset > 0);
                p.muted(r(x, top + 555, w, 48),
                    "Records starts, stops, binding changes and input errors. Individual target clicks and keyboard text are not logged.");
            }
        }
        cairo_restore(context);
        if max_scroll > 0 {
            let bar = ((height - 78) * (height - 78) / (height - 78 + max_scroll)).max(32);
            p.fill(r(width - 8, 78, 8, height - 78), PANEL);
            p.fill(r(width - 8, 78 + scroll * (height - 78 - bar) / max_scroll, 8, bar), PINK);
        }
        cairo_surface_flush(self.surface);
        cairo_destroy(context);
        XFlush(self.display);
    }
    fn loop_events(&mut self) {
        while self.running {
            unsafe {
                while XPending(self.display) != 0 {
                    let mut event: XEvent = zeroed();
                    XNextEvent(self.display, &mut event);
                    self.event(&event);
                }
            }
            if Instant::now() >= self.next_hotkey {
                self.hotkeys();
                self.next_hotkey = Instant::now() + Duration::from_millis(5);
            }
            self.click_tick();
            if Instant::now() >= self.next_draw {
                unsafe { self.draw(); }
                self.next_draw = Instant::now() + Duration::from_millis(50);
            }
            thread::sleep(Duration::from_millis(1));
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        unsafe {
            if !self.logo.is_null() { cairo_surface_destroy(self.logo); }
            if !self.surface.is_null() { cairo_surface_destroy(self.surface); }
            if !self.display.is_null() {
                if self.window != 0 { XDestroyWindow(self.display, self.window); }
                XCloseDisplay(self.display);
            }
        }
    }
}

pub fn run() {
    let mut app = App::new();
    if unsafe { app.open() } { app.loop_events(); }
}
}
