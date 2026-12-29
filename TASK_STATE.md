# TASK_STATE

## 当前里程碑
- **M3 小球 UI**（已完成，待合并 `mac-port` 并推送 `origin/mac-port`）

## 已完成项
1. `build.rs` 新增编译 `src/macos/ui_bridge.m`（ARC），链接 `CoreText` / `WebKit` / `QuartzCore`。
2. `src/macos/bridge.m` 新增线程安全截图排除窗口登记表（`g_excluded_windows` / `g_active_streams` / `sh_register_excluded_window` / `sh_refresh_capture_filters`），动态更新活跃 `SCStream` 的 `SCContentFilter initWithDisplay:excludingWindows:`。
3. 新增 `src/macos/ui_bridge.m` 与 `src/macos/ui_bridge.rs`：
   - AppKit 生命周期与菜单（`NSApplicationActivationPolicyAccessory`、隐藏 Edit 菜单支持 Cmd+C/V/X/A/Z）、`sh_display_top_inset`、剪贴板/弹窗/打开链接。
   - CoreGraphics + CoreText 渲染器（top-down premultiplied BGRA、`PingFangSC-Medium`、圆头描边+阴影、圆角底板、8 向无底描边字、`Writing` 渐进显现）。
   - `ShLayerWindow`（`NSWindowSharingNone` + `SCContentFilter` 排除可选；`handle->_window_id` 对排除/非排除窗口均记录）、`ShTypeBox`（`hasMarkedText` 兼容中文输入法、宽度滞后、前台焦点恢复）、`ShTray`（`NSStatusItem` + 动态菜单）、`ShSettingsWin`（`WKWebView` + `WKUserScript` shim 零改动托管 `assets/settings.html`）。
4. 完成 `src/macos/{annotate_window,type_box,ball,tray,settings_window}.rs`，在 `src/macos/tray.rs::refresh` 补齐 `Weak<App>` 状态联动 `set_pale(app.paused())`，并在 `src/{main,ball,overlay,app}.rs` 做最小 `#[cfg(target_os = "macos")]` 接线。
5. 新增主线程实机验收入口 `src/macos/m3_accept.rs`（`sayhand accept-m3`，并在 `src/macos/acceptance.rs::m3_live_ui_acceptance` 提供 `#[ignore]` 包装），解决 `libtest` 工作线程无法排水 `dispatch_get_main_queue()` 的问题。
6. 验证结果：
   - `cargo build`：**0 errors / 8 warnings**（新增 M3 macOS 代码零警告，较 M0 79 条 / M1-M2 58 条大幅下降）。
   - `sayhand annotate-demo --png`：27 帧全部生成并目检通过（箭头、圆圈、方框、波浪线、底板字、无底描边字、关闭叉 `×`）。
   - `cargo test --no-fail-fast`：**473 passed / 14 failed / 5 ignored**（较 M2 的 452 passed 新增 +21 通过，`sim::tests::marks_are_on_the_pictures_the_model_gets` 已通过；14 项失败为 12 项 M4 `wincrypt` + 1 项 M5 `ledger` + 1 项定时器抖动 `48.5ms`，零回归）。
   - `./target/debug/sayhand accept-m3`（`pthread_main_np=true`，**EXIT 0**）：
     - Check 1：`NSStatusItem` 与右键菜单（`["设置", "暂停", "隐藏", "退出"]` / `["设置", "隐藏"]`），`top_inset=38pt`，`ball=[780, 50, 930, 94]`、`stop=[885, 50, 930, 94]`，`Press::Menu` 投递成功，`Press::Stop` 清除停止热区。
     - Check 2：`Ball::pressed(Press::Ball)` 打开 `TypeBox`，注入 `"你好 M3 输入测试"` + Return 收到 `Wish::Line("你好 M3 输入测试")` 且自动关闭。
     - Check 3：ScreenCaptureKit 截图排除量化验证（`wid=10443`，品红像素泄漏率 `0.00000`，`0/48400`），`Canvas` 窗口 ID 独立非零（`marks=10444`, `button=10445`），可采 `marks` 红圈捕获 `2034` 像素。
     - Check 4：`WKWebView` 设置窗口打开、渲染、截图与关闭均通过。
   - 3 张实机截图目检通过：
     - `m3-sck-excluded.png`（无品红方块、无关闭叉、无顶部悬浮球）
     - `m3-sck-marks.png`（红色圆圈清晰被采入）
     - `m3-settings-webview.png`（透明标题栏 + `WKWebView` 完整渲染 `Connect an account` 界面与小球插图）

## 修改文件列表
- `build.rs`, `TASK_STATE.md`
- `src/{app,ball,main,overlay}.rs`
- `src/macos/{acceptance,annotate_window,ball,bridge,m3_accept,mod,settings_window,tray,type_box,ui_bridge}.rs`
- `src/macos/{bridge,ui_bridge}.m`

## 下一步待办（M4 账号订阅与 DeepSeek）
- 从 `mac-port` 创建 `m4-accounts-deepseek` 分支。
- 实现 `src/macos/wincrypt.rs`（macOS Keychain / `Security.framework` + CSPRNG + SHA-256 + RS256）。
- 补齐 `chatgpt.rs` POSIX `flock` 文件锁与系统代理读取。
- 打通 DeepSeek API 与 ChatGPT 订阅 OAuth，使 12 个加密相关单测转绿。
