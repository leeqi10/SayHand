# TASK_STATE

## 当前里程碑
- **M0 骨架**（已完成，待沐沐审核）

## 已完成项
1. 建立 `upstream`（`Lenfaa/SayHand`，`pushurl = no_push`）与 `mac-port` / `m0-skeleton` 分支。
2. 本机安装 Rust 1.101.0（`stable-aarch64-apple-darwin`）与 Homebrew `cmake` 4.5.2（供 `opusic-sys` 编译）。
3. 隔离 `Cargo.toml` 与 `build.rs` 的 Windows 专属依赖和资源编译。
4. 7 个纯 Windows 模块通过 `#[cfg_attr(not(windows), path = "macos/...")]` 重定向到 `src/macos/` 占位存根（原文件 0 改动，方便每周同步上游）。
5. 14 个含跨平台逻辑的文件 + `config.rs`/`trouble.rs` 两处裸 `#[link]` FFI 完成最小 `#[cfg(windows)]` / `#[cfg(not(windows))]` 隔离。
6. 验证通过：`cargo build` 0 errors，`./target/debug/sayhand --help` 正常，`cargo test --no-fail-fast` 基线 444 passed / 15 failed / 2 ignored（均已归因到 M3/M4 存根、POSIX `flock` 与 macOS 定时抖动）。
7. 写入完整计划文档：`~/Documents/SayHand-mac移植计划.md`。

## 修改文件列表
- `Cargo.toml`, `build.rs`
- `src/macos/{annotate_window,ball,capture,settings_window,tray,type_box,wincrypt}.rs`
- `src/{agent,app,chatgpt,config,console_input,displays,input,input_hook,key,ledger,log,main,overlay,proxy,start_menu,trouble}.rs`

## 下一步待办（沐沐审完后）
- 从 `mac-port` 创建 `m1-hands-and-feet` 分支。
- 实现 M1 手脚：ScreenCaptureKit 截图、`CGGetActiveDisplayList` 多屏、`CGEvent` 键鼠、`CGEventTap` 监听、AX 权限检查、`/Applications` 列表扫描。
- 验收打开记事本/备忘录或文本编辑。
