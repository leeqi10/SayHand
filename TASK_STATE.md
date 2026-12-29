# TASK_STATE

## 当前里程碑
- **M3 小球 UI**（进行中：已完成代码实现、编译与单测，待实机 `m3_live_ui_acceptance` 验收与合并推送）

## 已完成项
1. `build.rs` 新增编译 `src/macos/ui_bridge.m`（ARC），链接 `CoreText` / `WebKit` / `QuartzCore`。
2. `src/macos/bridge.m` 新增线程安全截图排除窗口登记表（`g_excluded_windows` / `sh_register_excluded_window` / `sh_refresh_capture_filters`），动态更新活跃 `SCStream` 的 `SCContentFilter initWithDisplay:excludingWindows:`。
3. 新增 `src/macos/ui_bridge.m` 与 `src/macos/ui_bridge.rs`：
   - AppKit 生命周期与菜单（`NSApplicationActivationPolicyAccessory`、隐藏 Edit 菜单支持 Cmd+C/V/X/A/Z）、`sh_display_top_inset`、剪贴板/弹窗/打开链接。
   - CoreGraphics + CoreText 渲染器（top-down premultiplied BGRA、`PingFangSC-Medium`、圆头描边+阴影、圆角底板、8 向无底描边字、`Writing` 渐进显现）。
   - `ShLayerWindow`（`NSWindowSharingNone` + `SCContentFilter` 排除可选）、`ShTypeBox`（`hasMarkedText` 兼容中文输入法、宽度滞后、前台焦点恢复）、`ShTray`（`NSStatusItem` + 动态菜单）、`ShSettingsWin`（`WKWebView` + `WKUserScript` shim 零改动托管 `assets/settings.html`）。
4. 完成 `src/macos/{annotate_window,type_box,ball,tray,settings_window}.rs`，并在 `src/{main,ball,overlay}.rs` 做最小 `#[cfg(target_os = "macos")]` 接线。
5. `src/macos/tray.rs::refresh` 补齐 `Weak<App>` 状态联动 `set_pale(app.paused())`。
6. 验证基线：
   - `cargo build`：0 errors / 8 warnings（新增 M3 macOS 代码 0 警告）。
   - `sayhand annotate-demo --png`：27 帧全部生成并目检通过（箭头、圆圈、方框、波浪线、底板字、无底描边字、关闭叉 `×`）。
   - `cargo test --no-fail-fast`：**473 passed / 14 failed / 4 ignored**（较 M2 的 452 passed 新增 +21 通过，`sim::tests::marks_are_on_the_pictures_the_model_gets` 已通过；14 项失败为 12 项 M4 `wincrypt` + 1 项 M5 `ledger` + 1 项定时器抖动，零回归）。

## 修改文件列表
- `build.rs`, `TASK_STATE.md`
- `src/{ball,main,overlay}.rs`
- `src/macos/{annotate_window,ball,bridge,mod,settings_window,tray,type_box,ui_bridge}.rs`
- `src/macos/{bridge,ui_bridge}.m`

## 下一步待办
- 在 `src/app.rs` 增加 `#[cfg(test)]` 构造辅助，在 `src/macos/acceptance.rs` 新增并实跑 `m3_live_ui_acceptance`（菜单栏与小球、点击输入中文、ScreenCaptureKit 截图排除量化验证、`marks` 可采、WKWebView 设置窗口渲染与目检）。
- 更新 `TASK_STATE.md` 与 `~/Documents/SayHand-mac移植计划.md` 标记 M3 已完成。
- 提交 `m3-ball-ui`，`--no-ff` 合并回 `mac-port`，仅推送 `origin mac-port m3-ball-ui`（严禁推送 `upstream`）。
