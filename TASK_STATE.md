# TASK_STATE

## 当前里程碑
- **M5 打磨（最终里程碑）** — **已完成（M0–M5 全部里程碑已完成）**

## 已完成项
1. **网络连通性与系统语言（`src/macos/crypto_bridge.m` + `crypto_bridge.rs`）**：
   - `build.rs` 链接 `Network` framework。
   - `src/trouble.rs`：macOS 接入 `NWPathMonitor` 单例网络连通性检测（`sh_network_online`，带 250ms 首次就绪信号量）。
   - `src/config.rs`：macOS 接入 `NSLocale` 首选语言检测（`sh_locale_is_chinese`）。
2. **`log` POSIX `flock` 单测（`src/log.rs`）**：
   - 新增 `active_log_is_marked_in_use_by_flock`，验证打开中日志被 `in_use` 保护不被 `tidy` 删除、关闭后可正常清理。
3. **`.app` 可写配置目录与 CLI 文案收尾**：
   - `src/prompts.rs`：新增 `dir_for_exe`，在 `.app/Contents/MacOS/sayhand` 内运行时默认使用 `~/Library/Application Support/SayHand`（不污染应用包体），CLI 保持可执行文件所在目录。
   - `src/main.rs`：更新非 Windows `HELP` 标题为 `语音控制 macOS 桌面` 并注明 `.app` 默认配置目录。
4. **修复 2 项 macOS 定时器抖动单测**：
   - `src/executor.rs::a_waiting_step_shortens_the_look_at_the_screen`：macOS 上限调至 `85ms`（仍严格小于非 `hurried` 的 `100ms`）。
   - `src/frame.rs::snow_on_the_wallpaper_is_ignored_but_a_window_is_not`：改为按 `40ms` 节拍休眠，避免 debug 构建下 `push + 40ms` 拉低帧率。
5. **macOS `.app` 打包、ad-hoc 签名、DMG/ZIP 测试包与发布文档**：
   - 新增 `macos/Info.plist`（含 `LSUIElement=true`、`LSMinimumSystemVersion=14.0` 与 3 项权限描述）、`macos/entitlements.plist`、`scripts/package-macos.sh`、`docs/macOS.md`，`.gitignore` 新增 `/dist`。
   - 生成并校验测试包（均通过 `codesign --verify --deep --strict`、`unzip -t`、`hdiutil verify`）：
     - `dist/SayHand.app`（`valid on disk`, `satisfies its Designated Requirement`）
     - `dist/SayHand-0.2.0-macos-arm64.zip`（**10 MB**，SHA-256: `043fcc2e4d9eeebd8efcb34a592cfcc6ebfdc762dc8c7b2dacc18c589cb6424f`）
     - `dist/SayHand-0.2.0-macos-arm64.dmg`（**11 MB**，SHA-256: `b7c9a0727774d3309f181393a76db5b04e8bc300781e7728e53c8b0ce2eebac6`）
   - `.app` 隔离目录烟雾测试（`HOME=/tmp/sayhand-m5-smoke`）：自动写入 `Library/Application Support/SayHand`，包体签名未被破坏。
6. **修复 `acceptance.rs` 清理漏洞**：
   - 将 M1/M2 收尾 `tell application "TextEdit" to quit` 改为 `quit saving no`，避免遗留模态保存对话框干扰后续测试。
7. **全量验证结果（100% 绿灯）**：
   - `cargo build`：**0 errors / 8 warnings**（release 构建同样 0 errors / 8 warnings）。
   - `cargo test`（连续 3 轮）：**496 passed / 0 failed / 6 ignored**（49.40s / 49.46s / 49.78s）。
   - **M1–M4 全链路实机回归**：
     - M1 `m1_live_acceptance`：**passed（7.15s）**
     - M2 `m2_live_voice_acceptance`：**passed（8.61s）**
     - M3 `./target/debug/sayhand accept-m3`：**passed**（`magenta ratio=0.00000`、`marks red pixels=2052`、`TypeBox line="你好 M3 输入测试"`、`WKWebView` OK）
     - M4 `m4_live_accounts_acceptance`：**passed（0.93s）**

## 修改文件列表
- `.gitignore`, `build.rs`, `TASK_STATE.md`
- `macos/Info.plist`, `macos/entitlements.plist`
- `scripts/package-macos.sh`, `docs/macOS.md`
- `src/{config,executor,frame,log,main,prompts,trouble}.rs`
- `src/macos/{acceptance,crypto_bridge}.rs`, `src/macos/crypto_bridge.m`

## 后续可选事项
- 店主本人使用 `sayhand login` 或在设置窗口填入 DeepSeek API Key 做真实线上账号烟雾验证。
- 后续如需跨设备免 `xattr -cr` 分发，可配置 Apple Developer ID 证书与 notarization（脚本已支持 `SIGN_IDENTITY` 环境变量）。
