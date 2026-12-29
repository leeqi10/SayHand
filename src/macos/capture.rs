//! M0 macOS stub for DXGI screen capture (`src/capture.rs`).
//! To be replaced in M1 with ScreenCaptureKit continuous frame capture.
use crate::displays::View;
use crate::frame::FrameStore;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub struct Capture(Arc<AtomicBool>);

impl Drop for Capture {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

pub fn start(_store: Arc<FrameStore>, _fps: u32, _view: Arc<View>) -> Capture {
    crate::say!("macOS 屏幕捕获尚未实现（M1: ScreenCaptureKit）");
    Capture(Arc::new(AtomicBool::new(false)))
}
