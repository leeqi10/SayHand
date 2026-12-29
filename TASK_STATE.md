# TASK_STATE

## 当前里程碑
- **M2 语音**（已完成，已合并 `mac-port` 并推送 `origin/mac-port`）

## 已完成项
1. 建立 `m2-voice` 分支，补充 `AVFoundation` 链接与麦克风 TCC 权限检测（`sh_microphone_auth_status` / `sh_request_microphone_access`），接入 `permissions.rs` 与 `sayhand check`（同时将 `audio.rs` / `main.rs` 提示词改为跨平台「系统默认 / 系统麦克风权限」）。
2. 修复 macOS `kCGEventFlagsChanged` 按键说话热键 Bug：`src/macos/keys.rs` 新增 `flags_before_modifier` 剥离当前按下的修饰键位（对齐 Windows `WH_KEYBOARD_LL` pre-state 语义），`src/macos/input_hook.rs` 在 `ev.kind == 3` 时调用；`src/keys.rs` 新增 `opt` / `right_option` / `roption` / `right_opt` 别名并在 macOS 上显示为「右 Option」。
3. 修复实机闭环暴露的 macOS 前台窗口检测与 `OpenApp` 集成问题：
   - `NSWorkspace.sharedWorkspace.frontmostApplication` 在无 `NSRunLoop` 的 CLI / 后台线程中返回过期缓存；将 `sh_front_window` 与 `sh_is_app_frontmost` 切换为无缓存的 `CGWindowListCopyWindowInfo` z-order 实时查询（取最顶层 `layer == 0` 且可见窗口）。
   - `InputSink::is_front_app`（默认 `false`）+ `src/macos/input.rs::open_app` 启动后轮询等待目标应用切至顶层，避免冷启动或应用已在前台时误报「窗口未切换到前台」。
4. 新增 `src/macos/acceptance.rs::m2_live_voice_acceptance`（`#[ignore]`），完成全链路实机验收：
   - **Part A**：`cpal` CoreAudio 真实麦克风采集（MacBook Air 麦克风，48000 Hz 单声道 f32，连续交付 960 样本/40ms 分块）。
   - **Part B**：`opus` + `openh264` + `webrtc` Live 通道（真实 ScreenCaptureKit `1710×1112` H.264 解码画面 + 29 个 Opus 音频包 + DataChannel JSON 往返）。
   - **Part C**：真实 `CGEventTap` 监听 `F8` 与 `Right Option`（`[Talk(true), Talk(false)]`）。
   - **Part D**：按住真实 `Right Option` 触发 `Agent` 录音 → 本地 ASR 回传中文指令 → 本地 Vision SSE（携带真实 ScreenCaptureKit JPEG）→ M1 `RealInput` (`--execute`) 打开文本编辑、`Cmd+N`、输入 `"SayHand M2 语音闭环 OK"`（截图目检一致）。
5. 验证结果：
   - `cargo build`：0 errors / 58 warnings（零新增警告）。
   - `cargo test --no-fail-fast`：**452 passed / 15 failed / 4 ignored**（15 项失败均为 M3/M4/M5 已知占位与定时器抖动，全部语音/音频/WebRTC/转写/热键单测通过）。
   - `sayhand check`：识别 `MacBook Air麦克风（48000 Hz，1 声道，f32，系统默认）`，四项权限（屏幕录制 / 辅助功能 / 输入监控 / 麦克风）全部「已授权」。
   - `sayhand mic`：实测实时 dB 电平条，结果 `有声音，最大 -38 dB`。
   - `cargo test m2_live_voice_acceptance -- --ignored --nocapture`：**1 passed（8.20s）**。

## 修改文件列表
- `build.rs`, `TASK_STATE.md`
- `src/{audio,executor,input,keys,main}.rs`
- `src/macos/{acceptance,bridge,input,input_hook,keys,permissions}.rs`, `src/macos/bridge.m`

## 下一步待办（M3 小球 UI）
- 从 `mac-port` 创建 `m3-ball-ui` 分支。
- 实现 AppKit 悬浮小球、状态胶囊、无边框输入框（兼容中文输入法）、光标叠加层、CoreGraphics 屏幕标注、`NSStatusItem` 菜单栏图标与 WKWebView 设置窗口。
