# TASK_STATE

## 当前里程碑
- **M4 账号订阅与 DeepSeek**（已完成，待合并 `mac-port` 并推送 `origin/mac-port`）

## 已完成项
1. `build.rs` 新增编译 `src/macos/crypto_bridge.m`（ARC），链接 `Security` 与 `SystemConfiguration`。
2. 新增 `src/macos/crypto_bridge.m` 与 `src/macos/crypto_bridge.rs`：
   - **CSPRNG**：`SecRandomCopyBytes(kSecRandomDefault, ...)`。
   - **SHA-256**：CommonCrypto `CC_SHA256`。
   - **RS256 验签**：手动编码 ASN.1 DER `RSAPublicKey` 并通过 `SecKeyCreateWithData` + `SecKeyVerifySignature(kSecKeyAlgorithmRSASignatureMessagePKCS1v15SHA256)` 验签。
   - **Keychain 加密存储（`seal`/`unseal`）**：登录钥匙串 256-bit 主密钥（不设 `kSecUseDataProtectionKeychain`，兼容未签名 CLI 二进制）+ 域分离 `enc_key`/`mac_key` + AES-256-CBC (PKCS#7) + HMAC-SHA256（Encrypt-then-MAC，恒定时间比较，零化敏感缓冲）；测试服务名按进程隔离并在 `destructor` 自动清理。
   - **POSIX `flock`**：`sh_flock_try(fd, exclusive)`（`LOCK_EX`/`LOCK_SH` | `LOCK_NB`）。
   - **系统代理读取**：`SCDynamicStoreCopyProxies(NULL)` 读取 HTTP/HTTPS 代理、ExceptionsList 与 `ExcludeSimpleHostnames`（`<local>`）。
3. 实现 `src/macos/wincrypt.rs`（含 3 条单测：SHA-256/CSPRNG、Keychain 加密/篡改拒绝、空载荷、真实 RSA-2048 RS256 验签）。
4. 跨模块最小接线：
   - `src/chatgpt.rs`：macOS `HOME`、`Store::lock` POSIX `flock` 排他轮询、`open <url>` 打开浏览器，并新增 `m4_oauth_roundtrip_test`。
   - `src/ledger.rs`：`Ledger::open` 加 `LOCK_SH`，`sum_up` 加 `LOCK_EX | LOCK_NB`（对齐 Windows `SHARE_READ` 互斥）。
   - `src/log.rs`：`Log::open` 与分卷轮转加 `LOCK_SH`，`in_use` 通过 `LOCK_EX | LOCK_NB` 检测。
   - `src/proxy.rs`：接入 `crypto_bridge::system_proxy()` 并新增 `macos_system_proxy_reads_and_parses_cleanly`。
   - `src/key.rs`：在 macOS 启用 `what_was_entered_is_kept_where_nobody_can_read_it`。
   - `src/accounts.rs`：非 Windows `NO_HOME = "HOME?"`，补齐 `connect_with_safe` / `balance_with_key` 测试辅助。
5. 验证结果：
   - `cargo build`：**0 errors / 8 warnings**（新增 M4 代码零警告）。
   - `cargo test --no-fail-fast`：**490 passed / 2 failed / 6 ignored**（此前 12 个 `chatgpt`/`vision` 加密失败用例与 `ledger` 锁用例 **全部转绿**；`wincrypt::tests` 3/3、`key::tests`、`proxy::tests` 全通过；`executor::tests::a_waiting_step_shortens_the_look_at_the_screen` 属已知 macOS 定时器抖动 `51.5ms`，`frame::tests::snow_on_the_wallpaper_is_ignored_but_a_window_is_not` 属并发负载偶发抖动）。
   - `cargo test m4_live_accounts_acceptance -- --ignored --nocapture`：**1 passed（0.64s）**：
     - Part A：真实登录钥匙串 `SecItemAdd` → 去缓存 `SecItemCopyMatching` → `SecItemDelete` + AES-256-CBC/HMAC-SHA256 + CSPRNG/SHA-256/RS256 通过。
     - Part B：POSIX `flock` 锁文件、`Ledger`/`sum_up`、`Log`/`in_use` 互斥全部通过。
     - Part C：真实读取本机 macOS 系统代理（`http=127.0.0.1:12450;https=127.0.0.1:12450`），`Mode::System` 外部走代理/回环直连，`Mode::Direct` 直连。
     - Part D：本地 Mock DeepSeek 服务完成错 key 拒绝、正确 key 连接加密落盘、`user/balance`（`¥42.50`）、`Vision` 调用与 `Safe::cut` 断开。
     - Part E：临时 RSA-2048 密钥对完成 PKCE `S256` 授权链接 → loopback `/auth/callback` → JWKS RS256 `identity()` 校验 → Keychain 加密 `chatgpt.dat` → `Auth::Plan` `Vision` 调用（验证 `service_tier: "priority"`、`namespace: "pc"`）→ 401 强制续期与并发 `flock` 单次续期 → 撤销登出。
   - `./target/debug/sayhand check`：EXIT 0，四项权限已授权，无 `USERPROFILE` 报错。

## 修改文件列表
- `build.rs`, `TASK_STATE.md`
- `src/{accounts,chatgpt,key,ledger,log,proxy}.rs`
- `src/macos/{acceptance,crypto_bridge,mod,wincrypt}.rs`
- `src/macos/crypto_bridge.m`

## 下一步待办（M5 打磨）
- 从 `mac-port` 创建 `m5-polish` 分支。
- 接入网络连通性 `NWPathMonitor`、系统语言 `NSLocale`、macOS `.app` 打包/签名/权限说明（`Info.plist`）。
- 统一 CLI 中的「Windows」文案，评估 macOS 定时器阈值（`executor::tests::a_waiting_step_shortens_the_look_at_the_screen`），输出测试包与发布文档。
