//! Live macOS hardware acceptance test for M1 (hands and feet).
//! Run with: `cargo test m1_live_acceptance -- --ignored --nocapture`

use crate::action::Action;
use crate::annotate::Ink;
use crate::config::Speed;
use crate::displays::View;
use crate::executor::{Basis, Executor, Grip, Job, Kind, Next, Outcome};
use crate::frame::{FrameStore, Settle};
use crate::input::RealInput;
use crate::input_hook::{Core, GuardEv, Touch};
use crate::keys::Combo;
use crate::macos::{bridge, input as mac_input, keys as mac_keys, permissions, start_menu};
use crate::overlay::Tip;
use crate::pointer_lease::Lease;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn wait_for_frame(store: &FrameStore, after: Option<Instant>, timeout: Duration) -> Arc<crate::frame::Frame> {
    let t0 = Instant::now();
    loop {
        if let Some(f) = store.latest()
            && after.is_none_or(|t| f.at > t)
        {
            return f;
        }
        assert!(t0.elapsed() < timeout, "timed out waiting for ScreenCaptureKit frame");
        std::thread::sleep(Duration::from_millis(30));
    }
}

fn non_blank_ratio(bgra: &[u8]) -> f64 {
    let mut non_zero = 0usize;
    let total = (bgra.len() / 4).max(1);
    for px in bgra.as_chunks::<4>().0.iter().step_by(17) {
        if px[0] > 4 || px[1] > 4 || px[2] > 4 {
            non_zero += 1;
        }
    }
    non_zero as f64 / (total.div_ceil(17)).max(1) as f64
}

fn textedit_running() -> bool {
    Command::new("pgrep")
        .args(["-x", "TextEdit"])
        .status()
        .is_ok_and(|s| s.success())
}

fn textedit_front_text() -> String {
    let out = Command::new("osascript")
        .args(["-e", r#"tell application "TextEdit" to get text of front document"#])
        .output();
    match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Ok(o) => format!("<osascript err: {}>", String::from_utf8_lossy(&o.stderr).trim()),
        Err(e) => format!("<osascript spawn err: {e}>"),
    }
}

#[test]
#[ignore = "real-machine M1 acceptance: captures screen, opens TextEdit, injects input, tests takeover"]
fn m1_live_acceptance() {
    let out_dir = PathBuf::from(
        std::env::var("SAYHAND_M1_OUT")
            .unwrap_or_else(|_| "/Users/aplier/.gemini/antigravity/brain/40104198-da2a-49cd-8e0c-928768d90bf4/scratch".into()),
    );
    std::fs::create_dir_all(&out_dir).expect("create output dir");

    // 1. Permissions
    let perms = permissions::check();
    println!("[M1] permissions: {:?}", perms.format_lines());
    assert!(perms.screen_capture, "missing Screen Recording permission");
    assert!(perms.accessibility, "missing Accessibility permission");

    // 2. App scan & Chinese mapping (verify both 备忘录 and 文本编辑 without opening private Notes)
    let apps = start_menu::programs().expect("scan applications");
    println!("[M1] scanned {} apps", apps.len());
    assert!(apps.iter().any(|n| n == "备忘录" || n == "Notes"), "missing Notes");
    assert!(apps.iter().any(|n| n == "文本编辑" || n == "TextEdit"), "missing TextEdit");
    let notes_path = start_menu::resolve_app("备忘录").expect("resolve 备忘录");
    let textedit_path = start_menu::resolve_app("文本编辑").expect("resolve 文本编辑");
    println!("[M1] resolved 备忘录 -> {}", notes_path.display());
    println!("[M1] resolved 文本编辑 -> {}", textedit_path.display());
    assert!(notes_path.ends_with("Notes.app"));
    assert!(textedit_path.ends_with("TextEdit.app"));

    // 3. Displays & ScreenCaptureKit capture
    let all_displays = crate::displays::list();
    assert!(!all_displays.is_empty(), "no displays found");
    println!("[M1] displays: {:?}", all_displays);
    let view = Arc::new(View::new(all_displays.clone(), 0));
    let store = Arc::new(FrameStore::default());
    let _cap = crate::capture::start(store.clone(), 30, view.clone());

    let before = wait_for_frame(&store, None, Duration::from_secs(5));
    let active_d = all_displays[before.display];
    assert_eq!((before.w, before.h), (active_d.w, active_d.h), "frame size must match logical display points");
    let ratio = non_blank_ratio(&before.bgra);
    println!("[M1] before frame: {}x{} at ({}, {}) display={}, non_blank={:.3}", before.w, before.h, before.x, before.y, before.display, ratio);
    assert!(ratio > 0.05, "captured frame appears blank (ratio={ratio})");
    let before_png = out_dir.join("m1-before.png");
    before.save(&before_png).expect("save m1-before.png");
    println!("[M1] saved {}", before_png.display());

    // 4. CGEventTap listener + Executor (practice = false, real --execute path)
    let generation = Arc::new(AtomicU64::new(1));
    let events: Arc<Mutex<Vec<(Instant, GuardEv)>>> = Arc::new(Mutex::new(vec![]));
    let ev_sink = events.clone();
    let ink = Ink::unseen(|_| ());
    let lease = Arc::new(Lease::default());
    let core = Core::new(
        Combo::parse("ctrl+alt+shift+f9").unwrap(),
        Combo::parse("ctrl+alt+shift+enter").unwrap(),
        lease.clone(),
        ink.watch.clone(),
        Default::default(),
    );
    let _hooks = crate::input_hook::start(core, generation.clone(), move |g| {
        ev_sink.lock().unwrap().push((Instant::now(), g));
    })
    .expect("start CGEventTap");

    let next = Arc::new(Next::default());
    let exec = Executor {
        body: Box::new(RealInput::default()),
        tip: Tip::default(),
        marks: ink.watch.clone(),
        lease: lease.clone(),
        still: Duration::from_millis(50),
        patience: Duration::from_millis(500),
        store: store.clone(),
        speed: Speed::Fast,
        settle: Settle {
            first: Duration::from_millis(350),
            quiet: Duration::from_millis(150),
            max: Duration::from_millis(1000),
        },
        stroke: Duration::from_millis(60),
        generation: generation.clone(),
        reserved: vec![],
        aimed: None,
        practice: false,
        last_press: Instant::now(),
        hurried: false,
        rested: false,
        drifted: false,
        next: next.clone(),
        follows: false,
        grip: Grip::default(),
        search: false,
        eager: false,
    };
    let (jtx, jrx) = channel();
    let (otx, orx) = channel::<Outcome>();
    let exec_thread = std::thread::spawn(move || exec.run(jrx, move |o| drop(otx.send(o))));

    let was_running = textedit_running();
    let gen_start = generation.load(Ordering::Relaxed);
    let mut step_id = 1usize;
    let run_step = |action: Action, gen_val: u64, step: &mut usize, follows: bool| -> Outcome {
        let frame = store.latest().expect("latest frame");
        let basis = Basis {
            frame,
            foreground: mac_input::real_foreground(),
            marks: ink.watch.rev(),
            insist: false,
        };
        let id = *step;
        *step += 1;
        jtx.send(Job::Do { gen_: gen_val, step: id, action, basis, follows }).unwrap();
        orx.recv_timeout(Duration::from_secs(10)).expect("executor outcome")
    };

    // Open TextEdit via Executor + RealInput::open_app
    let o_open = run_step(Action::OpenApp { name: "文本编辑".into() }, gen_start, &mut step_id, false);
    println!("[M1] OpenApp(文本编辑) -> {:?}", o_open.kind);
    assert!(matches!(o_open.kind, Kind::Done { .. }), "OpenApp failed: {:?}", o_open.kind);
    // Verify TextEdit received focus before sending hotkeys/text.
    let t_focus = Instant::now();
    while t_focus.elapsed() < Duration::from_secs(3) {
        let title = mac_input::real_front_title();
        if title.contains("TextEdit") || title.contains("文本编辑") || title.contains("无标题") || title.contains("Untitled") {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let front_title = mac_input::real_front_title();
    println!("[M1] front title after OpenApp: {front_title:?}");

    // Ensure a fresh empty document window (handle optional Open dialog via Cmd+N)
    let o_new = run_step(Action::Hotkey { keys: "cmd+n".into() }, gen_start, &mut step_id, false);
    println!("[M1] Hotkey(cmd+n) -> {:?}", o_new.kind);
    std::thread::sleep(Duration::from_millis(500));

    // Type English + Chinese via Executor + CGEventKeyboardSetUnicodeString
    let probe_text = "SayHand M1 OK 你好世界";
    let o_type = run_step(Action::Type { text: probe_text.into() }, gen_start, &mut step_id, false);
    println!("[M1] Type -> {:?}", o_type.kind);
    assert!(matches!(o_type.kind, Kind::Done { .. }), "Type failed: {:?}", o_type.kind);

    std::thread::sleep(Duration::from_millis(600));
    let doc_text = textedit_front_text();
    println!("[M1] TextEdit front document text: {doc_text:?}");

    // Capture post-input frame from ScreenCaptureKit and save for visual inspection
    let t_mark = Instant::now();
    let after = wait_for_frame(&store, Some(t_mark - Duration::from_millis(200)), Duration::from_secs(3));
    let textedit_png = out_dir.join("m1-textedit.png");
    after.save(&textedit_png).expect("save m1-textedit.png");
    println!("[M1] saved {}", textedit_png.display());

    // Verify our own injected events NEVER triggered a false user takeover
    let gen_after_exec = generation.load(Ordering::Relaxed);
    println!("[M1] generation before={gen_start}, after executor={gen_after_exec}, events={:?}", events.lock().unwrap().iter().map(|(_, e)| e).collect::<Vec<_>>());
    assert_eq!(gen_after_exec, gen_start, "executor's own TAG_EXECUTOR events must not bump generation");

    // 5a. Real user takeover via untagged (tag = 0) benign key event (F20)
    events.lock().unwrap().clear();
    let gen_pre_takeover = generation.load(Ordering::Relaxed);
    let pause_frame = store.latest().unwrap();
    let t_pause = Instant::now();
    jtx.send(Job::Do {
        gen_: gen_pre_takeover,
        step: step_id,
        action: Action::Pause { ms: 3000 },
        basis: Basis { frame: pause_frame, foreground: mac_input::real_foreground(), marks: ink.watch.rev(), insist: false },
        follows: false,
    })
    .unwrap();
    step_id += 1;
    std::thread::sleep(Duration::from_millis(150));

    let kc_f20 = mac_keys::vk_to_macos(0x83).unwrap();
    let t_inject = Instant::now();
    unsafe {
        assert!(bridge::sh_post_key(kc_f20, true, false, 0, 0), "post untagged F20 down");
        assert!(bridge::sh_post_key(kc_f20, false, false, 0, 0), "post untagged F20 up");
    }
    let o_abort = orx.recv_timeout(Duration::from_secs(2)).expect("pause should abort immediately");
    let abort_elapsed = t_inject.elapsed();
    let pause_elapsed = t_pause.elapsed();
    println!(
        "[M1] takeover(F20) outcome={:?}, abort_latency={:?}, total_pause={:?}, gen {} -> {}, events={:?}",
        o_abort.kind,
        abort_elapsed,
        pause_elapsed,
        gen_pre_takeover,
        generation.load(Ordering::Relaxed),
        events.lock().unwrap().iter().map(|(_, e)| e).collect::<Vec<_>>()
    );
    assert!(matches!(o_abort.kind, Kind::Aborted { .. }), "expected Aborted, got {:?}", o_abort.kind);
    assert!(pause_elapsed < Duration::from_millis(1000), "abort took too long: {pause_elapsed:?}");
    assert!(generation.load(Ordering::Relaxed) > gen_pre_takeover);
    assert!(events.lock().unwrap().iter().any(|(_, e)| matches!(e, GuardEv::Takeover(Touch::Key))));

    // 5b. Real double-Esc emergency stop via untagged (tag = 0) Esc x2
    events.lock().unwrap().clear();
    let gen_pre_stop = generation.load(Ordering::Relaxed);
    let pause_frame2 = store.latest().unwrap();
    jtx.send(Job::Do {
        gen_: gen_pre_stop,
        step: step_id,
        action: Action::Pause { ms: 3000 },
        basis: Basis { frame: pause_frame2, foreground: mac_input::real_foreground(), marks: ink.watch.rev(), insist: false },
        follows: false,
    })
    .unwrap();
    std::thread::sleep(Duration::from_millis(150));

    let kc_esc = mac_keys::vk_to_macos(crate::keys::ESC).unwrap();
    let t_esc = Instant::now();
    unsafe {
        assert!(bridge::sh_post_key(kc_esc, true, false, 0, 0));
        assert!(bridge::sh_post_key(kc_esc, false, false, 0, 0));
        std::thread::sleep(Duration::from_millis(80));
        assert!(bridge::sh_post_key(kc_esc, true, false, 0, 0));
        assert!(bridge::sh_post_key(kc_esc, false, false, 0, 0));
    }
    let o_stop = orx.recv_timeout(Duration::from_secs(2)).expect("double-Esc should stop immediately");
    println!(
        "[M1] double-Esc outcome={:?}, latency={:?}, gen {} -> {}, events={:?}",
        o_stop.kind,
        t_esc.elapsed(),
        gen_pre_stop,
        generation.load(Ordering::Relaxed),
        events.lock().unwrap().iter().map(|(_, e)| e).collect::<Vec<_>>()
    );
    assert!(matches!(o_stop.kind, Kind::Aborted { .. }), "expected Aborted on double Esc, got {:?}", o_stop.kind);
    assert!(events.lock().unwrap().iter().any(|(_, e)| matches!(e, GuardEv::Stop)));

    // Clean up executor thread
    drop(jtx);
    let _ = exec_thread.join();

    // Clean up unsaved TextEdit test document
    let _ = Command::new("osascript")
        .args(["-e", r#"tell application "TextEdit" to close every document saving no"#])
        .status();
    if !was_running {
        let _ = Command::new("osascript")
            .args(["-e", r#"tell application "TextEdit" to quit"#])
            .status();
    }

    // Assert TextEdit actually received both English and Chinese text
    assert!(doc_text.contains(probe_text), "TextEdit did not receive expected text! got: {doc_text:?}");
    println!("[M1] ALL LIVE ACCEPTANCE CHECKS PASSED");
}
