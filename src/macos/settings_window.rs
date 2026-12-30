//! macOS `WKWebView` settings window hosting `assets/settings.html` verbatim.

use crate::accounts::{Side, Who};
use crate::auth::Auth;
use crate::{hearing, offers, probe};
use crate::app::App;
use crate::audio::{self, AudioEv, Source};
use crate::macos::{bridge, keys as mac_keys, ui_bridge};
use crate::ui::t;
use crate::{chatgpt, keys, level_meter, prompts};
use base64::Engine;
use serde_json::{Value, json};
use std::ffi::{CStr, CString, c_char, c_void};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const SIZE: (f32, f32) = (440.0, 672.0);
const BALL: ((f32, f32), f32) = ((220.0, 226.0), 264.0);
const HTML: &str = include_str!("../../assets/settings.html");

static OPEN_PTR: AtomicUsize = AtomicUsize::new(0);
static WANTED: Mutex<&'static str> = Mutex::new("");

pub fn is_open() -> bool {
    OPEN_PTR.load(Ordering::SeqCst) != 0
}

pub fn complain(what: &str) {
    let c = CString::new(what.replace('\0', "")).unwrap_or_default();
    unsafe { ui_bridge::sh_ui_alert(c.as_ptr()) };
}

pub fn show(what: &str) {
    let url = match what {
        "privacy" => t(
            concat!("https://github.com/Lenfaa/sayhand", "/blob/main/README.zh-CN.md#%E9%9A%90%E7%A7%81"),
            concat!("https://github.com/Lenfaa/sayhand", "/blob/main/README.md#privacy"),
        ),
        "key-deepseek" => "https://platform.deepseek.com/api_keys",
        "key-api" => "https://platform.openai.com/api-keys",
        "pay-deepseek" => "https://platform.deepseek.com/top_up",
        "pay-api" => "https://platform.openai.com/settings/organization/billing/overview",
        "usage" => chatgpt::USAGE,
        "webview2" => "https://developer.apple.com/safari/",
        _ => return,
    };
    ui_bridge::open_url(url);
}

fn with_pictures(html: &str) -> String {
    let uri = |png: &[u8]| format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png));
    html.replace("{{ball}}", &uri(include_bytes!("../../assets/ball.png")))
        .replace("{{pen}}", &uri(include_bytes!("../../assets/pen.png")))
        .replace("{{light}}", &uri(include_bytes!("../../assets/light.png")))
}

fn for_an_agent(folder: &std::path::Path) -> String {
    let (guide, settings) = (folder.join(t(prompts::GUIDES[0].0, prompts::GUIDES[1].0)), folder.join(prompts::SETTINGS));
    let (guide, settings) = (guide.display(), settings.display());
    t(
        format!("请帮我调整 SayHand 的设置。\n先读设置说明：{guide}\n再改设置文件：{settings}\n先问我想要什么效果，只改需要改的行，改完告诉我改了什么。保存后 SayHand 会自己重新读取。"),
        format!("Please help me adjust the settings of SayHand.\nRead the guide first: {guide}\nThen edit the settings file: {settings}\nAsk me what I want to achieve, change only the lines that need it, and tell me what you changed. SayHand reads the file again by itself once it is saved."),
    )
}

#[derive(Clone, Copy, Default)]
struct Grab {
    held: u8,
    most: u8,
    last: u16,
}

impl Grab {
    fn on(&mut self, vk: u16, down: bool) -> Option<(u16, u8)> {
        let m = keys::modifier(vk);
        if m == 0 {
            self.most = 0;
            return down.then_some((vk, self.held));
        }
        if down {
            (self.held, self.most, self.last) = (self.held | m, self.most | m, vk);
            return None;
        }
        self.held &= !m;
        Some((self.last, std::mem::take(&mut self.most))).filter(|x| x.1 != 0)
    }
}

struct GrabHook {
    run_loop: usize,
    thread: Option<std::thread::JoinHandle<()>>,
}

struct GrabState {
    grab: Grab,
    on: Box<dyn Fn(u16, u8) + Send>,
}

extern "C" fn grab_event(ctx: *mut c_void, ev: *const bridge::ShEventData) -> bool {
    if ctx.is_null() || ev.is_null() {
        return false;
    }
    let st = unsafe { &mut *(ctx as *mut GrabState) };
    let ev = unsafe { *ev };
    match ev.kind {
        1 | 2 | 3 => {
            let Some(vk) = mac_keys::macos_to_vk(ev.keycode) else {
                return false;
            };
            let down = match ev.kind {
                1 => true,
                2 => false,
                _ => mac_keys::modifier_is_down(vk, ev.flags),
            };
            if let Some((k, m)) = st.grab.on(vk, down) {
                (st.on)(k, m);
            }
            true
        }
        _ => false,
    }
}

extern "C" fn grab_ready(ctx: *mut c_void, ok: bool, rl: usize, _err: *const c_char) {
    let tx = unsafe { &*(ctx as *const std::sync::mpsc::Sender<usize>) };
    let _ = tx.send(if ok { rl } else { 0 });
}

impl GrabHook {
    fn start(on: impl Fn(u16, u8) + Send + 'static) -> Option<Self> {
        let (tx, rx) = std::sync::mpsc::channel();
        let thread = std::thread::spawn(move || {
            let mut st = GrabState { grab: Grab::default(), on: Box::new(on) };
            unsafe {
                bridge::sh_tap_run_on_current_thread(
                    grab_event,
                    (&raw mut st).cast(),
                    grab_ready,
                    (&raw const tx as *mut std::sync::mpsc::Sender<usize>).cast(),
                );
            }
        });
        match rx.recv().ok()? {
            0 => {
                let _ = thread.join();
                None
            }
            rl => Some(Self { run_loop: rl, thread: Some(thread) }),
        }
    }
}

impl Drop for GrabHook {
    fn drop(&mut self) {
        if self.run_loop != 0 {
            unsafe { bridge::sh_tap_stop(self.run_loop) };
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

struct Ear(Arc<AtomicBool>);
impl Drop for Ear {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

fn loud(peak: f32) -> f32 {
    ((level_meter::db(peak) as f32 + 55.0) / 45.0).clamp(0.0, 1.0)
}

include!("../settings_services.rs");

static CURRENT: Mutex<std::sync::Weak<WinState>> = Mutex::new(std::sync::Weak::new());

pub fn refresh() {
    let current = CURRENT.lock().unwrap().upgrade();
    if let Some(st) = current {
        st.send_state();
    }
}

struct WinState {
    app: Arc<App>,
    ptr: AtomicUsize,
    mics: Mutex<Option<Vec<String>>>,
    ready: AtomicBool,
    ear: Mutex<Option<Ear>>,
    grab: Mutex<Option<GrabHook>>,
    doing: Mutex<Option<tokio::task::AbortHandle>>,
    asking: Mutex<Option<tokio::task::AbortHandle>>,
}

impl WinState {
    fn say(&self, v: &Value) {
        let p = self.ptr.load(Ordering::SeqCst);
        if p == 0 {
            return;
        }
        if let Ok(c) = CString::new(v.to_string()) {
            unsafe { ui_bridge::sh_settings_post_json(p as *mut c_void, c.as_ptr()) };
        }
    }

    fn send_state(&self) {
        if !self.ready.load(Ordering::Relaxed) {
            return;
        }
        let mics = self.mics.lock().unwrap().clone();
        let mut state = state_of(&self.app, mics.as_deref().unwrap_or_default());
        state["talk"]["looking"] = json!(mics.is_none());
        self.say(&json!({"say": "state", "state": state}));
    }

    fn look_for_mics(self: &Arc<Self>) {
        let st = self.clone();
        std::thread::spawn(move || {
            let found = names(audio::mics().into_iter().map(|m| m.1.name));
            let changed = {
                let mut cur = st.mics.lock().unwrap();
                if cur.as_ref() == Some(&found) {
                    false
                } else {
                    *cur = Some(found);
                    true
                }
            };
            if changed {
                st.send_state();
            }
        });
    }

    fn hear(self: &Arc<Self>) {
        let over = Arc::new(AtomicBool::new(false));
        *self.ear.lock().unwrap() = Some(Ear(over.clone()));
        let mic = self.app.accounts().microphone();
        let st = self.clone();
        std::thread::spawn(move || {
            let (tx, mut sound) = tokio::sync::mpsc::unbounded_channel();
            let st2 = st.clone();
            let level = move |e| {
                if let AudioEv::Level(l) = e {
                    st2.say(&json!({"say": "level", "v": loud(l)}));
                }
            };
            let _open = audio::start(&Source::Mic(mic), tx, level);
            while !over.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(40));
                while sound.try_recv().is_ok() {}
            }
        });
    }

    fn on_grab(self: &Arc<Self>, vk: u16, mods: u8) {
        let name = keys::name_of(vk, mods);
        if name.is_some() || vk == keys::ESC {
            *self.grab.lock().unwrap() = None;
        }
        self.say(&match name {
            Some(key) => json!({"say": "key", "name": keys::pretty(&key), "key": key}),
            None if vk == keys::ESC => json!({"say": "key", "stop": true}),
            None => json!({"say": "key"}),
        });
    }

    fn later(self: &Arc<Self>, f: impl std::future::Future<Output = Value> + Send + 'static) -> tokio::task::AbortHandle {
        let st = self.clone();
        self.app.runtime.spawn(async move { st.say(&f.await) }).abort_handle()
    }

    fn finish(&self) {
        let p = self.ptr.load(Ordering::SeqCst);
        let (mut bx, mut by, mut bs) = (0.0f32, 0.0f32, 0.0f32);
        let from = (p != 0
            && unsafe {
                ui_bridge::sh_settings_ball_origin(p as *mut c_void, BALL.0.0, BALL.0.1, BALL.1, &mut bx, &mut by, &mut bs)
            })
        .then_some(((bx, by), bs));
        self.app.guided(from);
    }

    fn give_up(&self) {
        if let Some(d) = self.doing.lock().unwrap().take() {
            d.abort();
        }
    }

    fn on(self: &Arc<Self>, m: &Value) {
        let s = |k: &str| m[k].as_str().unwrap_or("");
        let (who, side) = (Who::named(s("who")), Side::named(s("side")));
        match s("do") {
            "ready" => {
                self.ready.store(true, Ordering::Relaxed);
                self.send_state();
                let st = self.clone();
                self.app.runtime.spawn(async move {
                    if called_anew(&st.app).await {
                        st.say(&json!({"say": "full", "services": services(&st.app)}));
                    }
                });
                // WKWebView uses logical points even on Retina displays.
                let p = self.ptr.load(Ordering::SeqCst);
                if p != 0 {
                    unsafe {
                        ui_bridge::sh_settings_fit(p as *mut c_void, SIZE.0, SIZE.1);
                        ui_bridge::sh_settings_focus(p as *mut c_void);
                    }
                }
            }
            "drawn" => {} // AppKit shows the window when it is created.
            "set" => {
                match self.app.accounts().set(s("id"), s("value")) {
                    Ok(()) => {
                        self.app.speak();
                        self.app.changed(false);
                    }
                    Err(e) => complain(&format!("{e:#}")),
                }
                if s("id") == "mic" && self.ear.lock().unwrap().is_some() {
                    self.hear();
                }
                self.send_state();
            }
            "reset" => {
                match self.app.accounts().reset() {
                    Ok(()) => self.app.changed(false),
                    Err(e) => complain(&format!("{e:#}")),
                }
                self.send_state();
            }
            "connect" => {
                let (Some(who), Some(side), app, key) = (who, side, self.app.clone(), s("key").to_string()) else { return };
                let mics = self.mics.lock().unwrap().clone().unwrap_or_default();
                self.later(async move {
                    let (all, first) = (app.accounts(), !app.accounts().ready());
                    match all.connect(side, who, &key).await {
                        Ok(()) => connected(&app, &mics, side, who, first),
                        Err(why) => json!({"say": "failed", "why": why}),
                    }
                });
            }
            "login" => {
                self.give_up();
                let fresh = m["fresh"].as_bool().unwrap_or(false);
                let (app, mics) = (self.app.clone(), self.mics.lock().unwrap().clone().unwrap_or_default());
                *self.doing.lock().unwrap() = Some(self.later(async move {
                    let first = !app.accounts().ready();
                    let done = async {
                        let plan = chatgpt::login(fresh).await?;
                        if let Err(e) = plan.allowed().await {
                            // of no use here, so it does not stand there as if it were connected
                            let _ = chatgpt::logout().await;
                            return Err(e);
                        }
                        app.accounts().signed_in()
                    };
                    match done.await {
                        Ok(()) => connected(&app, &mics, Side::Work, Who::Plan, first),
                        Err(e) => {
                            let why = format!("{e:#}");
                            crate::say!("登录失败：{why}");
                            json!({"say": "failed", "why": why_not(&why), "cure": if other_account(&why) { "other" } else { "again" }})
                        }
                    }
                }));
            }
            "cancel" => self.give_up(),
            "test" => {
                self.give_up();
                let (Some(side), app, [id, url, key, model]) = (side, self.app.clone(), ["id", "url", "key", "model"].map(|k| s(k).to_string())) else { return };
                *self.doing.lock().unwrap() = Some(self.later(async move { tried(&app, side, &id, &url, &key, &model).await }));
            }
            "models" => {
                if let Some(a) = self.asking.lock().unwrap().take() {
                    a.abort();
                }
                let (Some(side), n, app, [id, url, key]) = (side, m["n"].clone(), self.app.clone(), ["id", "url", "key"].map(|k| s(k).to_string())) else { return };
                *self.asking.lock().unwrap() = Some(self.later(async move { json!({"say": "models", "n": n, "names": offered(&app, side, &id, &url, &key).await.into_iter().map(|o| [o.id, o.full]).collect::<Vec<_>>()}) }));
            }
            "use" => {
                let Some(side) = side else { return };
                let first = !self.app.accounts().ready();
                match self.app.accounts().enter(side, s("id"), s("name"), s("url"), s("key"), s("model")) {
                    Ok(id) => {
                        // only to be shown: it works without
                        if let Some(full) = m["full"].as_str() {
                            let _ = offers::keep(s("url"), s("model"), full);
                        }
                        let mut done = connected(&self.app, self.mics.lock().unwrap().as_deref().unwrap_or_default(), side, Who::Custom, first);
                        done["id"] = id.into();
                        self.say(&done);
                    }
                    Err(e) => self.say(&tested(false, &format!("{e:#}"), "")),
                }
            }
            // whoever is at work finishes with the one from before
            "pick" => {
                let Some(side) = side else { return };
                match self.app.accounts().pick(side, s("id")) {
                    Ok(()) => self.app.changed(false),
                    Err(e) => complain(&format!("{e:#}")),
                }
                self.send_state();
            }
            "rename" => {
                if let Err(e) = self.app.accounts().rename(s("id"), s("name")) {
                    complain(&format!("{e:#}"));
                }
                self.send_state();
            }
            // without its key nobody can go on with it, so if it is in use, it stops now
            "drop" => {
                match self.app.accounts().drop_service(s("id")) {
                    Ok(used) => self.app.changed(used),
                    Err(e) => complain(&format!("{e:#}")),
                }
                self.send_state();
            }
            "cut" => {
                let (Some(who), app, mics) = (who, self.app.clone(), self.mics.lock().unwrap().clone().unwrap_or_default()) else { return };
                self.later(async move {
                    let _ = app.accounts().cut(who).await;
                    app.changed(true);
                    json!({"say": "state", "state": state_of(&app, &mics)})
                });
            }
            "paste" => {
                if let Some(text) = ui_bridge::clipboard_read() {
                    self.say(&json!({"say": "pasted", "text": text}));
                }
            }
            "open" => show(s("what")),
            "agent" => {
                let _ = ui_bridge::clipboard_write(&for_an_agent(&self.app.accounts().0.0));
            }
            "prefs" => {
                let all = |k: &str| Some(m[k].as_array()?.iter().filter_map(|l| l.as_str().map(String::from)).collect::<Vec<_>>());
                let done = self.app.accounts().set_preferences(all("was").as_deref(), &all("now").unwrap_or_default());
                if let Err(e) = &done {
                    complain(&format!("{e:#}"));
                }
                self.send_state();
                if done.is_err() {
                    self.say(&json!({"say": "unsaved"}));
                }
            }
            "forget" => {
                if let Err(e) = self.app.accounts().clear_history() {
                    complain(&format!("{e:#}"));
                }
                self.send_state();
            }
            "hear" => {
                *self.ear.lock().unwrap() = None;
                if m["on"] == true {
                    self.hear();
                    self.look_for_mics();
                }
            }
            "grab" => {
                *self.grab.lock().unwrap() = None;
                if m["on"] == true {
                    let st = self.clone();
                    match GrabHook::start(move |k, mods| st.on_grab(k, mods)) {
                        Some(h) => *self.grab.lock().unwrap() = Some(h),
                        None => self.say(&json!({"say": "key", "stop": true})),
                    }
                }
            }
            "finish" => {
                self.finish();
                close();
            }
            "close" => close(),
            _ => {}
        }
    }
}

extern "C" fn on_web_msg(ctx: *mut c_void, json_utf8: *const c_char) {
    if ctx.is_null() || json_utf8.is_null() {
        return;
    }
    let st = unsafe { Arc::from_raw(ctx as *const WinState) };
    let st_clone = st.clone();
    let _ = Arc::into_raw(st);
    let raw = unsafe { CStr::from_ptr(json_utf8).to_string_lossy().into_owned() };
    if let Ok(v) = serde_json::from_str::<Value>(&raw) {
        st_clone.on(&v);
    }
}

extern "C" fn on_web_closed(ctx: *mut c_void) {
    if ctx.is_null() {
        return;
    }
    let st = unsafe { Arc::from_raw(ctx as *const WinState) };
    *st.ear.lock().unwrap() = None;
    *st.grab.lock().unwrap() = None;
    st.ptr.store(0, Ordering::SeqCst);
    st.give_up();
    if let Some(l) = st.asking.lock().unwrap().take() {
        l.abort();
    }
    OPEN_PTR.store(0, Ordering::SeqCst);
    st.app.guided(None);
    st.app.greet();
    drop(st);
}

pub fn open(app: Arc<App>, page: &'static str) {
    *WANTED.lock().unwrap() = page;
    let existing = OPEN_PTR.load(Ordering::SeqCst);
    if existing != 0 {
        unsafe { ui_bridge::sh_settings_focus(existing as *mut c_void) };
        if !page.is_empty() {
            let msg = json!({"say": "go", "page": page});
            if let Ok(c) = CString::new(msg.to_string()) {
                unsafe { ui_bridge::sh_settings_post_json(existing as *mut c_void, c.as_ptr()) };
            }
        }
        return;
    }

    let st = Arc::new(WinState {
        app,
        ptr: AtomicUsize::new(0),
        mics: Mutex::new(None),
        ready: AtomicBool::new(false),
        ear: Mutex::new(None),
        grab: Mutex::new(None),
        doing: Mutex::new(None),
        asking: Mutex::new(None),
    });
    let ctx_ptr = Arc::into_raw(st.clone()) as *mut c_void;
    let html = CString::new(with_pictures(HTML)).unwrap_or_default();
    let ptr = unsafe {
        ui_bridge::sh_settings_open(html.as_ptr(), SIZE.0, SIZE.1, on_web_msg, on_web_closed, ctx_ptr)
    };
    if ptr.is_null() {
        unsafe { drop(Arc::from_raw(ctx_ptr as *const WinState)) };
        complain(t("无法打开设置窗口", "The settings window can’t be opened"));
        return;
    }
    st.ptr.store(ptr as usize, Ordering::SeqCst);
    OPEN_PTR.store(ptr as usize, Ordering::SeqCst);
    *CURRENT.lock().unwrap() = Arc::downgrade(&st);
    st.look_for_mics();
}

pub fn close() {
    let p = OPEN_PTR.swap(0, Ordering::SeqCst);
    if p != 0 {
        unsafe { ui_bridge::sh_settings_close(p as *mut c_void) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_needs_nothing_from_outside() {
        let page = with_pictures(HTML).replace("placeholder: \"https://\"", "");
        assert!(!page.contains("{{") && page.contains("default-src 'none'"));
        for outside in ["http://", "https://", "src=\"", "@import"] {
            assert!(!page.contains(outside), "{outside}");
        }
        assert!(page.len() < 2_000_000);
    }

    #[test]
    fn modifiers_count_when_they_are_let_go() {
        let press = |all: &[(u16, bool)]| {
            let mut g = Grab::default();
            all.iter().filter_map(|(k, down)| g.on(*k, *down)).map(|(k, m)| keys::name_of(k, m)).collect::<Vec<_>>()
        };
        let (ctrl, alt, right) = (0xA2, 0xA4, keys::RIGHT_CTRL);
        let name = |s: &str| vec![Some(s.to_string())];
        assert_eq!(press(&[(0x77, true), (0x77, false)]), name("f8"));
        assert_eq!(press(&[(ctrl, true), (ctrl, true), (alt, true), (ctrl, false), (alt, false)]), name("ctrl+alt"));
        assert_eq!(press(&[(right, true), (right, false)]), name("right_ctrl"));
        assert_eq!(press(&[(ctrl, true), (ctrl, false)]), [None]);
        assert_eq!(press(&[(ctrl, true), (b'C' as u16, true), (b'C' as u16, false), (ctrl, false)]), [None]);
    }

    #[test]
    fn the_same_microphone_is_there_once() {
        assert_eq!(names(["a", "b", "a"].map(String::from).into_iter()), ["a", "b"]);
        assert!(loud(0.0) == 0.0 && loud(0.0005) == 0.0 && loud(0.05) > 0.5 && loud(1.0) == 1.0);
    }

    #[test]
    fn the_page_and_the_window_agree_where_the_ball_is() {
        assert!(HTML.contains(&format!("ready: [{}, {}]", BALL.1, BALL.0.1)) && BALL.0.0 * 2.0 == SIZE.0);
    }

    #[test]
    fn everything_the_page_asks_for_is_understood() {
        let source = include_str!("settings_window.rs");
        for part in HTML.split("tell(\"").skip(1) {
            let name = part.split('"').next().unwrap();
            assert!(source.contains(&format!("\"{name}\" =>")), "{name}");
        }
    }
}
