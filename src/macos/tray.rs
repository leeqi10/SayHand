//! M0 macOS stub for the Windows taskbar tray icon (`src/tray.rs`).
//! To be replaced in M3 with an NSStatusItem menu bar icon.
use crate::app::App;
use anyhow::{Result, bail};
use std::sync::Arc;

pub fn refresh(_h: isize) {}

pub fn menu_of_the_ball(_h: isize) {}

pub fn leave(_h: isize) {}

pub fn serve(_app: Arc<App>) -> Result<()> {
    bail!("macOS 菜单栏托盘尚未实现（计划于 M3）")
}
