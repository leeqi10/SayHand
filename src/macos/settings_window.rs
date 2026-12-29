//! M0 macOS stub for the WebView2 settings window (`src/settings_window.rs`).
//! To be replaced in M3/M4 with a WKWebView settings window.
use crate::app::App;
use std::sync::Arc;

pub fn is_open() -> bool {
    false
}

pub fn open(_app: Arc<App>, _page: &'static str) {
    eprintln!("macOS 设置窗口尚未实现（计划于 M3）");
}

pub fn close() {}

pub fn complain(what: &str) {
    eprintln!("SayHand: {what}");
}

pub fn show(_what: &str) {
    eprintln!("macOS 打开外部链接尚未实现（计划于 M3）");
}
