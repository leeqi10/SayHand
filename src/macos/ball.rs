//! M0 macOS stub for the floating ball UI (`src/ball.rs`).
//! To be replaced in M3 with an AppKit floating ball window.
use crate::overlay::{Bar, Pointer, Press, StopButton};
use crate::trouble::Trouble;
use crate::ui::Front;
use anyhow::{Result, bail};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub enum Engine {
    Off,
    Starting,
    On,
    Trouble { text: String, button: String, why: String },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Wish {
    Press(Press),
    Mend(Trouble),
    Line(String),
}

#[derive(Clone)]
pub struct Ball;

impl Pointer for Ball {
    fn at(&self, _x: i32, _y: i32) {}
    fn press(&self) {}
    fn stay(&self) {}
    fn leave(&self) {}
    fn bar(&self, _: Option<Bar>) {}
}

impl Ball {
    pub fn start(_buttons: StopButton, _wish: impl Fn(Wish) + Send + 'static) -> Result<Self> {
        bail!("macOS 小球 UI 尚未实现（计划于 M3）")
    }

    pub fn told(&self, _f: Front) {}

    pub fn engine(&self, _e: Engine) {}

    pub fn pointer(&self, _size: u32, _rest: Duration) {}

    pub fn hint(&self, _text: &str) {}

    pub fn pressed(&self, _p: Press) {}

    pub fn hide(&self, _yes: bool) {}

    pub fn from(&self, _mid: (f32, f32), _side: f32) {}

    pub fn quit(&self) {}
}
