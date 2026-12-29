# TASK_STATE

## 当前里程碑
- **M1 手脚**（分支 `m1-hands-and-feet`，代码已编译通过，正在做单测与实机验收）

## 已完成项
1. 从 `mac-port` 拉出 `m1-hands-and-feet` 分支。
2. `Cargo.toml` / `build.rs` 接入 `cc` 编译 `src/macos/bridge.m`（ARC + 8 个 macOS 系统框架链接）。
3. 统一坐标系为 CoreGraphics 逻辑点（`Display.scale = 100`），避免混合 DPI（Retina 2x + 副屏 1x）重叠与 2x 点击偏移；物理像素信息保留于 `DisplayMeta`。
4. 完成 `src/macos/{bridge,permissions,keys,displays,capture,input,input_hook,start_menu,mod}.rs`。
5. 最小化接入共享文件：`src/{main,displays,input,input_hook,start_menu,executor}.rs`（`InputSink::open_app` 默认 `None`，Windows 路径零破坏）。
6. `cargo build` 通过：0 errors / 58 warnings（新增 macOS 代码 0 warnings）。

## 下一步待办
- 运行 `cargo test --no-fail-fast` 验证基线无回退且新增 M1 单测通过。
- 运行 `sayhand check` 与 `sayhand run --execute --start --once 3` 冒烟。
- 执行实机验收测试（ScreenCaptureKit 截图 + `--execute` 打开文本编辑输入中文/英文 + 未打标事件即时接管急停），并直接查看截图确认渲染效果。
- 更新 `TASK_STATE.md` 与 `~/Documents/SayHand-mac移植计划.md`，合并回 `mac-port` 并仅推送 `origin`。
