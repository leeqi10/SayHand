# TASK_STATE

## 当前里程碑
- **M1 手脚**（已完成，已合并 `mac-port` 并推送 `origin/mac-port`）

## 已完成项
1. 建立 `m1-hands-and-feet` 分支，接入 `Cargo.toml` (`cc = "1"`) 与 `build.rs` 编译 `src/macos/bridge.m`（ARC + 8 个 macOS 系统框架：ScreenCaptureKit、CoreMedia、CoreVideo、CoreGraphics、CoreFoundation、ApplicationServices、Foundation、AppKit）。
2. 统一桌面坐标系为 **CoreGraphics 逻辑点**（`Display.scale = 100`），避免 Retina 2x 主屏与 1x 副屏混用时的重叠与 2x 点击偏移；物理像素及缩放倍率保存在 `DisplayMeta` 供 `sayhand check` 展示。
3. 完成 `src/macos/{bridge,permissions,keys,displays,capture,input,input_hook,start_menu,mod,acceptance}.rs`：
   - ScreenCaptureKit 连续单屏截帧（BGRA、`showsCursor = NO`、逐行按 `bytesPerRow` 拷贝防对齐花屏、流中断自动重连）。
   - `CGGetActiveDisplayList` 多屏枚举与 `CGWindowListCopyWindowInfo` 前台窗口归属/Spotlight 检测。
   - `CGEvent` 键鼠注入（支持双击/三击 `clickState`、拖拽事件、UTF-16 代理对与中英文 Unicode 输入、`TAG_EXECUTOR` / `TAG_USERS` 区分自发与人工事件）。
   - `CGEventTap` 全局监听（超时自动重新启用、自发事件放行、未打标人工键鼠即时接管并置增 `generation`、双按 `Esc` 急停）。
   - TCC 权限检测与中文引导（屏幕录制 / 辅助功能 / 输入监控）。
   - 应用列表扫描（`/System/Applications`、`Utilities`、`Finder.app`、`/Applications`、`~/Applications` 及 `InfoPlist.loctable` 中文名解析；扫描 124 个应用，`备忘录`→`Notes.app`、`文本编辑`→`TextEdit.app`）。
4. 最小化接入共享文件：`src/{main,displays,input,input_hook,start_menu,executor}.rs`（`InputSink::open_app` 默认返回 `None`，Windows 路径零破坏）。
5. 验证通过：
   - `cargo build`：0 errors / 58 warnings（M0 为 79 warnings，新增 `src/macos/*` 零警告）。
   - `cargo test --no-fail-fast`：**452 passed / 14 failed / 2 ignored**（较 M0 444 passed 新增 8 项通过；14 项失败仍全为 M3 标注、M4 `wincrypt`、M5 `ledger` 文件锁占位，零回退）。
   - `sayhand check`：准确输出逻辑点分辨率、Retina 200% 物理像素及三项权限「已授权」。
   - `sayhand run --execute --start --once 3`：实机启动 `RealInput` + `CGEventTap` + `ScreenCaptureKit` 零报错并在 3 秒后正常退出。
   - `cargo test m1_live_acceptance -- --ignored --nocapture`：**1 passed**（截屏 1710x1112 非空、`OpenApp("文本编辑")` + `Cmd+N` + 输入 `"SayHand M1 OK 你好世界"` 已在 TextEdit 文档读回且经截图目检确认、自发事件零误触发、未打标 `F20` 即时接管中断、未打标双按 `Esc` 急停中断）。

## 修改文件列表
- `Cargo.toml`, `Cargo.lock`, `build.rs`, `TASK_STATE.md`
- `src/macos/{mod,bridge,permissions,keys,displays,capture,input,input_hook,start_menu,acceptance}.rs`, `src/macos/bridge.m`
- `src/{displays,executor,input,input_hook,main,start_menu}.rs`

## 下一步待办（M2 语音）
- 从 `mac-port` 创建 `m2-voice` 分支。
- 验证 `cpal` 麦克风采集、`opus`/`webrtc` 链路、按键说话（macOS 热键映射）与 Live / 转写通路。
