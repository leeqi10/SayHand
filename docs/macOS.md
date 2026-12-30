# SayHand macOS 使用与发布说明

SayHand macOS 版为 **Apple Silicon (`arm64`) / macOS 14.0+** 原生移植版本，集成 ScreenCaptureKit 截图、CoreGraphics/CoreText 屏幕标注、AppKit 悬浮小球与状态胶囊、`NSStatusItem` 菜单栏图标、`WKWebView` 设置窗口、macOS Keychain 静态加密、POSIX `flock` 文件锁、`SCDynamicStoreCopyProxies` 系统代理读取、`NWPathMonitor` 网络连通性检测与 `NSLocale` 系统语言识别。

---

## 1. 运行环境

- **系统要求**：macOS 14.0 (Sonoma) 或更高版本（已在 macOS 27.3.1 / Apple Silicon `arm64` 实测通过）。
- **硬件架构**：Apple Silicon (`arm64`)。
- **权限要求（首次启动或点击「重试」时会自动弹出系统授权窗）**：
  1. **辅助功能（无障碍）**（Accessibility）：`AXIsProcessTrustedWithOptions(prompt: true)` 主动触发系统弹窗并写入列表；供 `CGEventTap` 监听全局热键及 `CGEvent` 执行点击、输入、快捷键与窗口切换。
  2. **输入监控**（Input Monitoring）：`CGRequestListenEventAccess()` 主动请求；供全局按键说话热键与用户动键鼠即时接管中断。
  3. **屏幕录制**（Screen Recording）：`CGRequestScreenCaptureAccess()` 主动请求；供 ScreenCaptureKit 采集当前屏幕供模型理解。
  4. **麦克风**（Microphone）：`AVCaptureDevice requestAccessForMediaType:` 异步请求（不阻塞界面）；供 `cpal` CoreAudio 采集语音指令。
- **若升级旧版 ad-hoc 包后系统未重新弹窗或开关失效**：
  ```bash
  tccutil reset Accessibility com.sayhand.app
  ```
  然后重新启动 `SayHand.app` 即可再次触发系统授权窗。

---

## 2. 安装与首次启动（DMG / ZIP）

测试包默认使用 **ad-hoc 签名**（未经过 Apple 公证 Notarization）：

- **DMG 安装**：打开 `SayHand-0.3.0-macos-arm64.dmg`，将 `SayHand.app` 拖入 `Applications`。
- **ZIP 安装**：解压 `SayHand-0.3.0-macos-arm64.zip`，将 `SayHand.app` 移至 `/Applications`。
- **解除隔离属性**（若 macOS 提示“无法打开 / 已损坏”）：
  ```bash
  xattr -cr /Applications/SayHand.app
  ```
- **启动**：双击 `/Applications/SayHand.app`。应用为菜单栏驻留应用（`LSUIElement = true`），无 Dock 图标，启动后常驻右上角菜单栏与屏幕顶部悬浮小球。

---

## 3. 配置与凭据目录

| 运行方式 | 配置文件 / 提示词 / 日志目录 | 加密凭据目录 |
| :--- | :--- | :--- |
| **`.app` 应用包** | `~/Library/Application Support/SayHand/` | `~/.sayhand/`（主密钥存于登录钥匙串 `com.sayhand.master-key`） |
| **命令行 CLI** | 可执行文件所在目录（可用 `--config <路径>` 覆盖） | `~/.sayhand/`（主密钥存于登录钥匙串 `com.sayhand.master-key`） |

> 安全说明：API Key 与 ChatGPT OAuth 凭据均通过登录钥匙串 256-bit 主密钥 + AES-256-CBC/HMAC-SHA256（Encrypt-then-MAC）加密落盘，不会写入 `settings.toml` 或日志。

---

## 4. 账号和模型配置

### 自定义 API

1. 在菜单栏打开「设置 → 操作模型 → 自定义」。首次引导时可选择「自定义 API」。
2. 填写可信的服务地址（通常以 `/v1` 结尾）、API Key 和模型名。操作模型必须支持图片和工具调用。服务若不要求密钥，可留空。
3. 点「测试」。程序用内置图片探测 OpenAI Responses、Chat Completions 或 Anthropic Messages 协议，可能产生少量费用。测试成功后点「使用」才会切换。
4. 可在「听写模型」里单独选择语音服务，包括继续使用 DeepSeek。自定义听写测试用系统合成的示例音频。自定义指令可在设置里编辑。

执行任务时，所选操作服务会收到截图和任务内容。请先用“打开计算器”等无外发操作验证。保留发送前确认，避免误发。

### 可选的本机中文听写（MLX Whisper Small + New API）

在 Apple Silicon 上，`tools/whisper_server.py` 可以为 SayHand 处理 16 kHz 单声道 PCM16 WAV。服务预热后监听 `127.0.0.1:18765`，在内存中处理录音，不记录转写内容。操作模型仍会收到指令文字和执行所需的截图。

1. 在仓库根目录执行以下命令。需要 `uv` 和 Python 3.12。密钥只在首次安装时生成。
   ```bash
   umask 077
   dir="$HOME/Library/Application Support/SayHand/WhisperSmall"
   mkdir -p "$dir/model"
   cp tools/whisper_server.py "$dir/"
   uv venv --no-project --python 3.12 "$dir/venv"
   uv pip install --python "$dir/venv/bin/python" mlx-whisper==0.4.3
   test -f "$dir/backend.key" || openssl rand -hex 32 > "$dir/backend.key"
   ```
2. 将 [Whisper Small MLX](https://huggingface.co/mlx-community/whisper-small-mlx) 的 `config.json` 和 `weights.npz` 放到 `$dir/model/`。启动后另开终端用 `curl http://127.0.0.1:18765/health` 确认状态为 `ready`。如需登录时启动，可将相同命令的绝对路径和参数配置到用户 LaunchAgent。
   ```bash
   "$dir/venv/bin/python" -I "$dir/whisper_server.py"
   ```
3. 在 New API 新增 OpenAI 类型渠道，模型填 `whisper-1`，选择令牌可用的分组，渠道密钥取自 `backend.key`。OrbStack 容器可用 `http://host.docker.internal:18765` 作为渠道地址，原生部署用 `http://127.0.0.1:18765`。不要追加 `/v1`。先从网关所在环境测试 `/health`。同分组内其他有权限的令牌也能使用此渠道，网关按其计费设置记录用量。
4. 在 SayHand 的「听写模型」中**新建独立服务**，例如 Whisper Small。地址填 `http://localhost:3000/v1/audio/transcriptions`，使用 New API 客户端令牌，模型填 `whisper-1`。点「测试」并在成功后点「使用」。同一个服务的操作和听写共用地址，直接编辑原操作服务会连带修改聊天接口。
5. 若提示“没有这个模型”，检查网关分组、渠道启用状态和令牌可用模型。请通过听写测试验证音频，聊天接口测试无法验证转写。停用前先在 SayHand 切回原听写服务，再禁用该渠道并停止本机服务。

### 单实例和权限

请从 `/Applications/SayHand.app` 启动。使用同一配置目录的新版图形应用通过文件锁保证只运行一份。升级前先退出旧版。重新签名后，系统可能要求重新授权。若提示缺少录屏权限，在「系统设置 → 隐私与安全性 → 录屏与系统录音」中允许这份应用，再点「重试」或重启。缺少权限时，图形界面会暂停启动执行引擎，避免指令无限等待。

### 内置服务

1. **DeepSeek API**：打开菜单栏 →「设置」，粘贴 DeepSeek API Key 即可验证并加密保存（也可通过环境变量 `DEEPSEEK_API_KEY` 或配置目录 `.env` 提供）。
2. **ChatGPT 订阅（OAuth + PKCE）**：在设置窗口点击登录，或在终端运行：
   ```bash
   /Applications/SayHand.app/Contents/MacOS/sayhand login
   ```
   按浏览器提示完成授权后自动回调本机回环地址，退出登录可运行 `sayhand logout`。
3. **系统代理**：默认跟随 macOS 系统设置（`SCDynamicStoreCopyProxies`）中的 HTTP/HTTPS 代理与例外列表（`127.0.0.1` / `localhost` / `*.local` / `<local>` 自动直连）；如需覆盖，可在 `settings.toml` 的 `[app]` 中设置 `proxy = "http://127.0.0.1:7890"` 或 `proxy = "none"`。

---

## 5. 从源码构建与打包

### 依赖
- Rust stable toolchain（edition 2024）
- Xcode Command Line Tools（`clang` / `codesign` / `iconutil` / `sips` / `hdiutil`）
- Homebrew `cmake`（供 `opusic-sys` 编译）

### 常用命令
```bash
# 构建与单元测试
cargo build
cargo test

# 检查权限、麦克风、显示器与配置
./target/debug/sayhand check

# 测麦
./target/debug/sayhand mic

# 打包发布 SayHand.app + ZIP + DMG（位于 dist/）
./scripts/package-macos.sh
# 使用指定开发者证书签名：
SIGN_IDENTITY="Developer ID Application: Your Name (TEAMID)" ./scripts/package-macos.sh
```

---

## 6. 已知限制与说明

- 未公证的 ad-hoc 包首次跨设备分发需执行 `xattr -cr /Applications/SayHand.app`。
- `.app` 首次启动或更新后若重新构建，macOS TCC 可能需要重新勾选对应权限。
- 物理外接多屏热插拔跟随建议在日常双屏环境继续观察。
- 实机开发测试期间仅使用本地 Mock 验收 DeepSeek / ChatGPT OAuth 协议链路；真实账号联网调用需使用者本人完成登录或填入 Key。
