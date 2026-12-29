//! M0 macOS stub for Direct2D annotation rendering and overlay windows (`src/annotate_window.rs`).
//! To be replaced in M3 with CoreGraphics / AppKit transparent overlay windows.
use crate::annotate::{Draw, Layer, Measure, Painter, Rf};
use crate::overlay::Bar;
use anyhow::{Result, bail};
use std::time::Duration;

pub struct D2;

impl D2 {
    pub fn new() -> Result<Self> {
        bail!("macOS 标注渲染尚未实现（计划于 M3）")
    }

    pub fn text(&self, _text: &str, _font: f32, _max_w: f32) -> (f32, f32) {
        (0.0, 0.0)
    }

    pub fn layer(&mut self, _draws: &[Draw], _area: Rf) -> Result<Layer> {
        bail!("macOS 标注图层尚未实现（计划于 M3）")
    }
}

impl Measure for D2 {
    fn text(&self, text: &str, font: f32, max_w: f32) -> (f32, f32) {
        self.text(text, font, max_w)
    }
}

pub struct Canvas;

impl Canvas {
    pub fn new() -> Result<Self> {
        bail!("macOS 屏幕标注窗口尚未实现（计划于 M3）")
    }
}

impl Measure for Canvas {
    fn text(&self, _text: &str, _font: f32, _max_w: f32) -> (f32, f32) {
        (0.0, 0.0)
    }
}

impl Painter for Canvas {
    fn show(&mut self, _draws: &[Draw], _area: Option<Rf>) -> Result<()> {
        bail!("macOS 屏幕标注窗口尚未实现（计划于 M3）")
    }
}

pub struct Pill;

impl Pill {
    pub fn new() -> Result<Self> {
        bail!("macOS 状态胶囊尚未实现（计划于 M3）")
    }

    pub fn put(&mut self, _bar: Option<&Bar>, _now: Duration) -> Option<[i32; 4]> {
        None
    }
}
