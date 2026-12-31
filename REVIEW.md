# 證據式覆核報告 (Review)

## 2026-12-31 P11 輕量模式的 WebView2 重建測試

`595f0227c8` 的[隔離 Windows 實跑](https://github.com/SanHsien/Antigravity-Manager/actions/runs/52945627012/job/163922384613)已通過。初次載入 `http://tauri.localhost/` 後銷毀主視窗，再由正式程式重建。停用前端顯示路徑時，2,500 毫秒仍隱藏，首次顯示為 3,051 毫秒，確認未最小化。測試實際執行 1 項、通過 1 項、略過 0 項。下一步只需核對真正托盤喚回的第一幀及焦點。

`src-tauri/tests/windows_lightweight.rs` 直接載入正式的 `src/modules/lightweight.rs`。以獨立的應用識別碼和空白 HTML 建立隱藏視窗，不執行產品啟動程序，不讀取帳號或代理設定。測試要求初始網址已載入本地頁面，關閉最後一扇視窗後保留事件迴圈，再等到原視窗確實銷毀才重建。

重建後前端不呼叫 `show`。測試檢查前 2.5 秒仍隱藏，並要求後端在 7 秒內顯示視窗、解除最小化。計時從重建返回開始，不把建立 WebView2 的時間算入後端的 3 秒延遲。

在 `SanHsien/Antigravity-Manager` 的 `main` 上手動執行 CI，勾選 `run_windows_lightweight`。測試預設略過，僅在 GitHub 提供的 Windows 主機上選用獨立的 WebView2 資料夾。先列出測試，確認唯一名稱符合預期，執行後還要核對通過數、隱藏與顯示時間。這項測試不涵蓋實體托盤操作、首幀畫質及焦點。

## 2026-12-22 帳號探測與誤鎖恢復（修復 d1138dbf）

比對 upstream/main `0d7ccaf6`，選移 `03c83b10`、`82a5507e` 的四種判定、冷卻與寫回保護，`caee1cc9` 的背景模型排序及 `1d8eba27` 的消費帳號標頭。取代 rc.4 寫死探測模型的做法。

- 探測限帳號快取中的有效模型，缺清單或無交集就記 Unknown。排除即將下架、已退役、停用和內部模型。日誌僅記固定回應類型，避免寫入憑證。
- 僅 Healthy 能解除舊系統鎖，保留手動停用與更新的鎖。驗證挑戰與違規封禁分開記錄。Unknown 不消耗新冷卻。
- 測試涵蓋 FREE 帳號清單、ÜberProxy 誤鎖、並行更新、冷卻與日誌。未連線測試真實帳號。
- 驗證結果：前端建置、Rust 格式與 Clippy 通過。單執行緒函式庫測試 1087 項通過，僅 `test_scenario_performance_impact`、`signature_cache::tests::test_clear_all_caches` 失敗。維護者已放行這兩項與 dev_check 的上游待分診清單，未調整巡檢水位。

## 2026-12-21 作用中帳號與 403 恢復（25c53abd）

比對 upstream/main `0d7ccaf6`，限本次選移，未調高上游分診水位。

- **作用中帳號**　選移 `0ffd1f94`、`e933f63d`、`e74b8769`、`c35d187d`。Classic 2.x 依系統憑證比對 refresh token，Windows 先讀 `gemini:antigravity-unified`，缺少時讀舊目標。舊 Classic 與 IDE 讀各自的 SQLite，CLI 讀專用檔。Classic 找不到對應帳號時用 `current_account_id`。清單、儀表板、問候語共用解析，保留 `dashboard.hello_named`。未帶 ACP、auto_switch 或自動切換帳號。
- **恢復**　取代先前 P4 永久略過一般 forbidden 的行為。依 `a079bdf9`、`b71d046a`、`e454cd80`、`82a5507e` 選移帳號鎖分類、手動停用保護及探測成功條件。批次重試舊標記，仍在驗證冷卻的 forbidden 帳號除外。配額 200 不足以解鎖。只對有鎖的帳號在配額成功後發送上游短推理請求，須收到非 HTML 的 2xx 且含 `"candidates"`，並確認鎖未變更。保留手動停用、其他停用原因、模型級限制。fork 沒有上游完整模型目錄，採 `4067e1bf` 的探測模型及配額回傳的替代映射。探測會使用模型額度。
- **端點**　依 `6a4806ec`、`508c86a6`、`1420d573`，代理、模型配額及摘要僅 Daily → Sandbox。移植 HTML、ÜberProxy 與地區錯誤辨識，最後一站也不可寫成帳號封鎖。保留 `b4803fbd` 的一般配額 403 跨端點續試及混合失敗保護，因本機曾有單站拒絕正常帳號。保留 `525c4de7` 的傳輸層續試位置以配合 fork 的代理實作，改用上游分類。專案查詢與解鎖探測各有獨立端點。
- **驗證範圍**　前端建置與 dashboardGreeting 斷言通過，未直接讀取使用者登入憑證或操作真實帳號。Windows 一鍵門禁的前端、工具、連結及翻譯檢查通過，strict 巡檢因 v5.0.8 的 198 筆提交、8 筆 PR、7 筆 issue 待分診而回傳 1。
- **Rust**　`cargo fmt -- --check`、`cargo clippy --all-targets --all-features` 通過（有警告）。`cargo test --locked --lib -- --test-threads=1` 共 1,060 通過、2 失敗、0 忽略。僅 `proxy::signature_cache::tests::test_clear_all_caches` 與 `proxy::tests::security_integration_tests::integration_tests::test_scenario_performance_impact` 失敗，分別單跑也失敗。


## 00. 2026-10-26 Antigravity-Manager 上游 commit 分診（v4.9.8 之後 -> v5.0.0，`0067fe04`）

- 範圍：`git log 9f8e4f24d61b33fa80b8078d104c942752a5fa0b..upstream/main --no-merges`，共 67 筆（最新 `fd6fab80`）。
- fork 基準：`C:/GitHub/Antigravity-Manager` HEAD `df98b51a`，工作樹乾淨；全程唯讀（`git show`、grep、讀檔），未改 repo、未 push、未對上游做任何寫入。
- 判準：移植「做法」不是 diff；每筆先在 fork 對應檔 grep 確認缺陷是否存在。判定詞沿用 REVIEW.md：採用候選／延後／拒絕／監看（另加「已存在」）。
- 本機實況佐證（唯讀）：`~/.antigravity_tools/accounts/*.json` 共 4 個帳號（3 FREE、1 PRO）；`proxy_logs.db` 僅 5 筆（全為 200，皆為 `/internal/warmup`）。本機實際流量極低，下方「價值」排序以「缺陷在 fork 程式碼中確實存在」加「影響面」判斷，不以本機症狀為準。
- 本機驗證能力：本機 `cargo` 無 MSVC `link.exe`（bash PATH 上的 `link.exe` 是 Git 的 coreutils，不是 MSVC），所有 Rust 單元測試只能靠 CI；`rustfmt` 在本 bash 找不到。純前端改動可用 `npm run build`（`tsc && vite build`）本機驗。

### 00.1 Release、PR、issue 判讀（水位：release v5.0.0／PR 3751／issue 3750）

| 項目 | 判定 | 證據與重新開案條件 |
|---|---|---|
| `0067fe04`（v5.0.0 release bump）與 11 筆 beta bump | 拒絕 | 版本號與 changelog metadata，只由獨立 release packet 評估。 |
| PR #3751（QoS 巡檢 DashMap 自死鎖、Headless Argon 熔斷；合併於上游 `beta`，在 v5.0.0 之後，另有 `v5.0.0-beta.3` 同在 beta 軌） | 拒絕 | 5 檔 +183/-71 全在 `qos_guardian.rs`／QoS 版 `token_manager`；本 fork 無 QoS 排程（`grep -ri qos_guardian src-tauri/src` 無命中，唯一 `qos` 字樣是 `lib.rs:47` 的 Windows EcoQoS）。fork 採用 QoS 系列時重開。 |
| PR #3747（已關閉；Argon 虛假配額、macOS 懸浮窗） | 拒絕 | 動到 fork 沒有的 Argon／Mini 窗；`quota.rs` 的無 `quotaInfo` 問題另見 00 的 `7fcb1a2a`。 |
| PR #3746（open；入站 Gzip 解壓） | 監看 | 功能新增（Ref #425／#146），非缺陷；fork 無 `RequestDecompression`。上游合併且有明確使用者需求時再評估。 |
| Issue #3749／#3750／#3744／#3745／#3743／#3748 | 拒絕 | 全部指向 QoS、Argon、Mini 窗或託盤互動；fork 無對應程式碼。 |


### 00.2 採用項修復紀錄（2026-10-26，皆已進 main，CI 實跑新增測試通過）

| 項目 | 上游 | fork commit | 與上游差異 |
|---|---|---|---|
| P1 429 延遲取 max、`resets in`、掃全部 details | `7ed0f10e` 第 1 段 | `49204cba` | 不把 `QuotaFailure` 映射成配額耗盡（會把每分鐘限流誤鎖長時間）；未加 `handlers/common.rs` 的 individual quota |
| P4 驗證封鎖到期不再永久自鎖 | `d6974bc3` | `c6d53b62` | 只在驗證封鎖到期時重探；一般 403／proxy 停用帳號不重探（上游會全部重探） |
| P3 Gemini `?key=` 含日誌去敏 | `505deb09` | `d1611b8e` | 管理端點不接受 query key；監控日誌、IP 日誌一律去敏（含 percent-encoded 參數名） |
| P5 會話指紋穩定 | `f86c2485` | `2a6c8ee2`、`b75f4075` | 文字錨點優先，既有文字會話 id 不變；簽名 URL 去 query；`[System` 後任何空白皆視為標籤 |
| P10 Claude 429 外洩 | `16d31898` 僅 Claude handler | `ae762fb1` | 另修 200 header 後 peek 失敗仍回 200 的洩漏；未取 `common.rs` 多日配額快速轉移 |
| P2 密文護欄（`ag_enc_` 解密失敗且 URL 無帳密不送 basic auth） | `47a0f182` 部分 | `7b725dd2`（2026-11-05；CI run 41864445385 實跑兩個 `proxy_pool` 新舊測試通過） | 只取護欄，故障轉移改法不採用 |
| P11 輕量模式重建主視窗黑屏 | `e18d31fc` | `7b725dd2`（2026-11-05；CI 編譯與前端回歸 3/3 通過） | 另加 3 秒後端保底；Windows 實機視覺驗收仍待維護者（ROADMAP 近期列） |
| P7 Web 模式儲存設定熱更新 | `d206e57e` | `5065411f` | 另補 `circuit_breaker`；未做 hub 指紋 |
| P9 強制 tool_choice 移除 Claude thinkingConfig | `cae8fb9b` 第 3 項 | `2fa371d7` | 不做「400 後剝除重試」 |
| P13 thought 片段簽名查詢 | `aa6cd5b1` 小項 | `78d7cce2` | 改為掃最近 50 筆解壓後 `contains`（區分大小寫） |

**已決（2026-10-26，維護者授權代決）**：P2 故障轉移改法不採用（維持現行行為，密文護欄另行修復，見 P2）；P6 採保守版（僅在已收到 usageMetadata 時補 finish_reason，見 P6「決定」）。**延後**：P8（無 quotaInfo 模型，需真實 API 資料）、P12（warmup 路由，現況不觸發）延後。P11 已實作延後顯示與 3 秒保底；視覺驗收仍需 Windows 實機。

**限流測試已解決（2026-10-28）**：上游 `101e2d68`／`b2b9e06e` 已將顯式長配額期限與樂觀重置保護擴大到文字模型。base 實跑為 19 過、1 失敗，唯一錯誤是舊測試仍要求文字模型的 72h 壓成 300 秒。現已修正並更名為 `task_preserves_explicit_long_quota_deadline_for_all_models`，補 Gemini／Claude 保留期限與樂觀重置斷言，移除 CI `--skip`，並將 11 個原 `test_` 改為 `task_`；相同 CI selector 本機實跑 20 過、0 失敗。`task_server_error_does_not_accumulate_failure_count` 在 base 與修正版均通過，不能再列為既有失敗。


### 00.3 2026-10-26 新增 PR #3755 與 Issue #3752–#3754、#3756、#3757（水位：PR 3751 -> 3755／issue 3750 -> 3757）

- 來源：全程唯讀（`gh pr/issue view`、`gh pr diff`、`git show upstream/beta`）。commit 軸 `0067fe04` 之後 behind 0，release 軸 v5.0.0 之後無新 release。
- PR #3755 依 PLAYBOOK 判準八取**目前** head `752705c370cd6e7083e608882dd508cac0b07031`（單一 commit、與審查時一致、無 force-push），diff 86 行／6359 bytes；`grep -nE '\S\s{40,}\S'` 只命中縮排的 `-` 刪除行（非藏碼）、無超過 400 字元的行、無 `eval`／`new Function(`／`global.`／`require(`／長 base64／hex。

| 項目 | 判定 | 實際差異、fork 對照與重新開案條件 |
|---|---|---|
| PR #3755（已關閉未合併；CyberCockpitView 零用量假柱、hitRate 地板；同 PR 夾帶表盤指針與測速） | 不採用 | 1 檔 `src/components/token_stats/CyberCockpitView.tsx` +33/-21。fork 沒有該檔：`grep -ril "CyberCockpit\|HourlyTrendBar" src src-tauri/src` 無命中，`src/components/` 下也沒有 `token_stats/` 目錄，缺陷所在的元件不存在。上游審查者自己指出該 PR 夾帶的 `get_one_minute_load`／`get_latest_real_speed`／`run_speed_probe` 後端命令與 SVG id 皆不存在。重新開案：fork 引入 token_stats cockpit 元件時，改採零用量不補地板（`hasValue ? Math.max(8, pct) : 0`）的做法，不取 PR 的表盤與測速。 |
| Issue #3752（已關閉；Ubuntu xrdp 斷線後程式整個消失，上游 5.0.1-beta.0 修） | 不採用 | 上游修法是新增 `linux_display_guard.rs`，覆寫行程層級的 `_exit`／掛 `XSetIOErrorHandler`。fork `grep -rli "display_guard\|XSetIOErrorHandler\|pthread_exit" src-tauri/src src-tauri/Cargo.toml` 無命中，沒有這個機制，也沒有該崩潰的程式面；本 fork 是 Windows 11 原生優先，release 不出 Linux AppImage。#3757 已證明該守衛第一版只防主執行緒，覆寫 `_exit` 這種做法本身不穩。重新開案：fork 開始出 Linux 桌面包且有人回報 XIO 崩潰；屆時採 WebKitGTK 層（關合成、`XSetIOErrorHandler` 只記錄）而不是照抄 `_exit` 覆寫。 |
| Issue #3753（open；`gemini-4-argon` 思考約 90 秒後上游斷線） | 不採用 | 現象在 `stream_lifecycle.rs` 的 `error reading a body from connection`，是上游連線被切；維護者留言指出 Antigravity 官方客戶端也會，非閘道問題。fork 無 Argon：`grep -rli argon src-tauri/src src` 無命中。重新開案：fork 加入 `gemini-4-argon` 模型，或上游確認是閘道端 idle/keepalive 造成。 |
| Issue #3754（open；Web/Headless 儲存更新設定回 400）；上游修復 `1f8b6082`（beta） | **採用（已移植，fork commit `2a5a73fa`，2026-10-26）** | 缺陷在 fork 存在：`src/pages/Settings.tsx:640,671` 以 `invoke('save_update_settings', { settings: {...} })` 呼叫，`src/utils/request.ts` 的 Web 分支把 args 整包 `JSON.stringify` 成 `{"settings":{...}}` 送到 `/api/system/updates/save`，而 `proxy/server.rs` 的 `admin_save_update_settings` 把整個 body 直接反序列化成 `UpdateSettings`，缺頂層 `auto_check` 必然回 400；並且落盤用 `let _ =` 吞錯。fork 修法：body 改為 untagged `Wrapped { settings } / Flat`，兩種形狀都收；落盤失敗回 500。**沒照抄的部分**：上游把 `UpdateSettings` 改成局部補丁（`UpdateSettingsPatch`）並新增 `update_channel`，fork 沒有更新通道欄位，不引入；前端 `last_check_time: 0` 的硬編碼（每次儲存都重置檢查時間）屬另一個行為，Tauri 命令同樣如此，本輪不動，重新開案條件是有人回報儲存設定後立即重新檢查更新。測試 `proxy::server::save_update_settings_payload_tests::task_*` 4 筆，CI 新增對應步驟。本機 MSVC 可用但整包 `cargo test` 卡在 `boring-sys2` 缺 NASM，所以 4 筆測試以逐字複製 `UpdateSettings` 與 payload enum 的獨立 crate 跑過（4 passed），`cargo fmt -- --check` 通過；整包編譯與 clippy 仍待 CI。 |
| Issue #3756（open；5.0.0 生圖 15 秒端點超時，上游 200 後仍回 502 `No images generated`） | 不採用（監看） | 前半（短 header 看門狗）fork 不存在：`grep -rn "calculate_endpoint_watchdog_secs\|calculate_total_upstream_budget_secs" src-tauri/src` 無命中，`upstream/client.rs` 只有 `connect_timeout(20s)`／整體 `timeout(600s)`。後半（200 但取不到圖時只回通用 502、缺 finishReason／promptFeedback 診斷）fork 同樣存在（`handlers/openai.rs:5599`、`6068`），但這是診斷增強需求，上游尚無修復也無維護者回覆，且提報者自述未做 4.9.8/5.0.0 對照。重新開案：上游合併無圖診斷，或本機實測重現 200 無圖。 |
| Issue #3757（open；#3752 修復後數小時再度退出，指 `linux_display_guard.rs` 只擋主執行緒） | 不採用 | 依附於 #3752 的 Linux 守衛，fork 無該檔（同上 grep）。重新開案條件同 #3752。 |

> 水位推進：`reviewed_pr_through` 3751 -> 3755、`reviewed_issue_through` 3750 -> 3757。除 #3754 外皆為已讀治理結論，**不表示 Argon 串流斷線、無圖診斷或 Linux 守衛已在 fork 處理**。

### 00.4 2026-10-27 新增 Issue #3758 與 PR #3759（水位：PR 3755 -> 3759／issue 3757 -> 3758）

- 來源：全程唯讀（`gh api`、`gh pr diff`），commit 軸 `0067fe04` 之後 behind 0，release 軸 v5.0.0 之後無新 release。檢查器修好後實跑（`--output` 指到暫存檔）只列出這兩項。
- PR #3759 依 PLAYBOOK 判準八取**目前** head `c4763cb11474acb2c5616f8d90c8a4eeca928bc3`（open、未合併、base 為 `beta`、單一 commit、`updated_at` 2026-10-26T15:09:23Z，審查前後兩次取得同一 SHA，無 force-push）。diff 510 行、5 檔 +373/-1。藏碼掃描：`grep -nE '\S\s{40,}\S'` 無命中；最長一行 169 字元；無 Unicode 格式／控制字元；無 `eval`／`new Function(`／`globalThis`；唯一的長字串是測試用 2x2 PNG base64（88 字元）。判定：內容無害，可參考。

| 項目 | 判定 | 實際差異、fork 對照與重新開案條件 |
|---|---|---|
| Issue #3758（open；上游回 400 `Unable to process input image` 後，客戶端每輪重送含壞圖的完整歷史，整個會話永久卡死）與 PR #3759（open，Fixes #3758，基於 `beta` `v5.0.1-beta.1`） | **採用（已移植設計，fork commit `704e9fd9`，2026-10-27）** | **缺陷在 fork 存在**：`grep -rni "process input image\|ImageProcessing\|corrupted_image" src-tauri/src` 修前無命中；`handlers/common.rs` 的 `determine_retry_strategy_adaptive` 對 400 只在 thinking 簽名失效時重試，其餘落到 `_ => RetryStrategy::NoRetry`，所以這個 400 原樣回給客戶端。**fork 結構與 PR 不同，不能套 diff**：fork 沒有 `abandons_sticky_account`、`is_server_overloaded`、`degraded_gemini_body`、`retried_with_budget_degraded`（`grep` 皆無命中），handler 每輪都從 `request_for_body`／`body`／`openai_req` 重建 Gemini body；但 `proxy/upstream/client.rs:380,397` 的 `call_v1_internal_with_headers` 已是所有協議共用的出口，每次送出前都跑 `sanitize_gemini_payload_inline_data`。fork 修法（移植做法不是 diff）：(1) `pipeline/policy.rs` 新增 `ImageProcessingError`，用單一謂詞 `is_image_processing_error_str`（僅 status 400）判定，不鎖帳號；(2) 新模組 `mappers/corrupted_image_guard.rs`：壞圖 SHA-256 指紋集合（上限 2000、滿了淘汰最舊的）與 `record_corrupted_images_in_gemini_payload`（wrapped／bare body 皆可、只算 `image/*` 或缺 mime 的 inline data），集合為空時 `is_corrupted_image` 不計算雜湊；(3) `validate_and_sanitize_inline_data` 遇到指紋命中的圖回 `None`，於是同一出口讓重試與之後每次重送都改成 `[Image/Data: invalid or corrupted inline payload omitted]`，四種客戶端協議一次涵蓋；(4) Claude／Gemini／OpenAI chat／completions(Responses) 四個 handler 在第一次遇到該 400 且 payload 確有圖片時記指紋並於同帳號重試一次（不鎖、不換號、保留 prefix cache）；payload 沒有圖片就不重試。**沒照抄的部分與理由**：不加 `abandons_sticky_account`／`degraded_*` 管線（beta 才有）；不重複兩份線索清單（上游 `classify` 與 `is_image_processing_error_str` 各抄一份，fork 只留一份）；上游 `purge_corrupted_images_from_gemini_payload` 就地改寫 payload 並對**所有** `inlineData`（含 pdf／音訊）記指紋，fork 不改寫（出口已處理）且只怪罪圖片；上游黑名單滿 2000 就整個 `clear()`，fork 改為淘汰最舊的；上游 Claude handler 另外改寫 `request_for_body` 的 `ContentBlock::Image`，fork 不需要（指紋 + 出口淨化已涵蓋重建）。Claude handler 的 `gemini_body` 改傳 `.clone()` 以便出錯時取指紋（OpenAI 路徑本來就是 clone）。**已知風險（未解，刻意保留）**：上游不說是哪一張圖壞，所以失敗 payload 內**所有**圖片都被記指紋，好圖會連帶被省略直到行程重啟或被淘汰；若該 400 其實是暫時性（訊息寫 `Please retry`），圖片也會被誤省略。重新開案：有人回報好圖被省略，或上游提供可指認單張壞圖的欄位——屆時改成「省略後重試成功才記指紋」或二分。未涵蓋：`/v1/images/generations`、`/v1/images/edits` 兩個迴圈（輸入圖為使用者上傳的編輯素材，行為不變）。測試 `proxy::pipeline::policy::tests::task_*` 4 筆、`proxy::mappers::corrupted_image_guard::tests::task_*` 10 筆、`proxy::mappers::common_utils::tests::task_image_rejected_by_upstream_is_omitted_when_client_replays_history` 1 筆，CI 新增對應步驟。本機 cargo 全包建置仍被缺 NASM／cmake 擋住（`boring-sys2` 需 cmake），所以 policy.rs 與 corrupted_image_guard.rs **原檔不改**（`#[path]`）放進只提供 `parse_retry_delay` 樁的獨立 crate 跑過（14 passed）；`cargo fmt -- --check` 通過；handler 接線、`common_utils` 的整合測試、clippy 與整包編譯仍待 CI，沒有端對端打真實上游。 |

> 同輪工具修正（fork commit `234a4c00`，2026-10-27）：`tools/check_upstream_updates.py` 的 (1) cp950 主控台印出非 ASCII 會 `UnicodeEncodeError`——輸出改走 `emit()`，無法編碼的字元以跳脫呈現，報告檔仍是精確 UTF-8；(2) `gh ... --limit 50` 在上游一個週期內超過 50 筆時會**丟掉最舊的未審項目**（實測 120 筆缺口只列最新 50 筆）——改為 100 -> 1000 逐步放大直到涵蓋水位，仍到頂就標「INCOMPLETE」並以 exit 2 結束，不再當成沒有新項目。測試 `tools/check_upstream_updates_test.py` 15 筆（檔名刻意不叫 `test_*.py`，`.gitignore` 第 45 行會忽略），已接進 `dev_check.ps1` 與 upstream-check workflow。
>
> 水位推進：`reviewed_pr_through` 3755 -> 3759、`reviewed_issue_through` 3757 -> 3758。**不表示 #3759 已在上游合併**；它仍是 open PR，若上游之後 force-push 換內容，這裡的審查結論只對 head `c4763cb1` 有效。


### 00.5 2026-10-28 新增 PR #3761、#3765–#3767、#3769、#3771 與 Issue #3760、#3762–#3764、#3768、#3770、#3772（水位：PR 3759 -> 3771／issue 3758 -> 3772）

- 來源：全程唯讀（`gh pr view`／`gh pr diff`／`gh issue view`）。release 軸 v5.0.0 之後無新 release；`upstream/main` 仍是 `0067fe04`。下列已合併的 PR 都合進上游 `beta`（`7947ca6`、`6202c7a`、`d22d2ed` 皆不是 v5.0.0 的祖先），本 fork 追 release，beta 的內容等 v5.0.1 發版再整批審。
- PR #3771 依判準八取目前 head `ea379ca0ef2e5e9e81c4bb0d52d6ccb7881db8a7`（單一 commit，`updated_at` 2026-10-28T03:35:11Z）。藏碼掃描：`\S\s{40,}\S` 無命中、無超長行、無 `eval`／base64。其他 PR 只讀標題、檔案清單與相關 diff 段落。
- 本機 `cargo` 全包建置仍被 `boring-sys2` 缺 NASM／cmake 擋住，Rust 改動只能靠 CI 驗證；本輪不移植任何 beta 程式碼。

| 項目 | 判定 | 實際差異、fork 對照與重新開案條件 |
|---|---|---|
| PR #3771（Antigravity IDE 2.6.0 凭证結構與 `agy` 行程；base `main`，之後以 `26f34ede` 併入上游 `beta`）＋ Issue #3762、#3770（IDE 2.6.0 切換帳號後仍是未登入、對話區黑屏） | 不採用（等 release） | `integration.rs` 的 `KeyringPayload` 與檔案凭证都加 `id_token_email` 與固定 `expires_in: 3599`；`process.rs` 的 `is_language_server_process` 與 `sweep_orphan_language_servers` 把 `agy`／`agy.exe` 當成語言服務。**fork 這兩檔與 v5.0.0 相同**（`git diff --stat v5.0.0 HEAD` 無差異），所以若 IDE 2.6.0 真的強制要這兩個欄位，fork 一樣受影響。不提前移植的理由：(1) 欄位需求只有提交者單方實測，無法在本機驗證；(2) 新的 `is_language_server_process` 只看名稱就命中 `agy`／`agy.exe`。熱切換的 `kill_language_server_subprocesses` 只檢查目標 Antigravity 非 helper 主行程的子孫（`language_server_subprocess_pids`，`process.rs:566-628`），孤兒清理還要求路徑含 `antigravity` 或 `gemini`，所以維護者另裝在 `AppData\Local\agy\bin` 的 `agy` CLI 平常不會被砍；會被誤殺的是從目標 IDE 行程樹裡啟動的 `agy`（例如 IDE 內建終端機裡跑的 CLI），以及安裝路徑剛好含 `antigravity`／`gemini` 的 `agy`；(3) `expires_in` 寫死 3599 不反映實際到期時間。重新開案：上游發佈含此修正的 release；或維護者回報 IDE 2.6.0 切號失效——屆時移植欄位補齊，並把 `agy` 判定收窄到 `.gemini\bin` 或 Antigravity 安裝目錄底下。 |
| Issue #3768、#3772（新版之後頻繁 503 rate limit／「小黑屋」，冷卻後仍失敗） | 不採用（等 release，**維護者須知**） | #3772 沒有維護者回覆，錯誤是 `gemini-4-argon-medium` 多輪工具呼叫後 503，與 #3768 **推定**同因。上游維護者在 #3768 回覆：內部遺留的 `gemini-2.5-pro` 硬寫，Google 近日關閉該模型，導致整個號池 429／503；修正在 beta `e2c89ff8`（入站模型門禁與懲罰鏈豁免，15 檔 +1262／−264，`token_manager.rs` +412）與 `8ce78b2f`（同一修正的借用錯誤）。`e2c89ff8` 說明的機制是：閘道不檢查入站模型，請求已下線模型拿到 429 後帳號進 7200 秒冷卻，sticky session 再擴散成全池 503。v5.0.0 沒有 `model_gate.rs`，fork 寫給客戶端的模型目錄仍列 `gemini-2.5-pro`（`proxy/cli_sync.rs:1353`、`proxy/opencode_sync.rs:267`；對應表 `proxy/common/model_mapping.rs:57`），所以觸發路徑**很可能存在於 fork**，但 429 後的帳號標記（`rate_limit.rs`／`token_manager.rs`）未逐一追完；修正量大且依賴 beta 的懲罰鏈結構，無法在本機編譯，不盲目移植。重新開案：上游發佈 v5.0.1；或維護者遇到整個號池同時 429／503——那時優先移植 `e2c89ff8`／`8ce78b2f` 的做法。 |
| PR #3769（closed 未合併；提示詞多軌分治＋IDE 2.6.0 切號）＋ Issue #3764（closed；提示詞清洗把使用者正文裡的 Anthropic／DeepSeek 等字換掉） | 不採用 | #3769 被關閉，內容拆進 beta 的 `fix/3764-prompt-sanitizer-scope`（`96729b4d`）與 `fix/3762-ide-process-identity`（`21f25efe`）。fork 的 `proxy/mappers/prompt_sanitizer.rs` 有 `sanitize_parts_core(parts, system_scope)`（第 309 行），回報者在 5.0.1 beta3 遇到、beta5 確認修好，屬 beta 才有的範圍擴張是否存在於 v5.0.0 未驗證。重新開案：v5.0.1 發佈，或維護者回報正文被改寫。 |
| PR #3761（已併入 beta；DeepSeek Harness 一鍵設定） | 不採用（等 release） | 新功能，+1046／−178，含版本號與 `Cargo.lock`。隨 release 審。 |
| PR #3765（已併入 beta；工具簽名快取的 SQLite 同步寫入放大） | 不採用（等 release） | 效能修正，`proxy_db.rs`、`signature_cache.rs`、`thinking_store.rs` +1228／−135。fork 未見對應回報。隨 release 審。 |
| PR #3767（已併入 beta；大檔上傳分階段逾時，Fixes #3763）＋ Issue #3763 | 不採用（等 release） | 35 檔 +3060／−1029。根因是上傳與等待回應標頭共用短看門狗；fork 沒有那個短看門狗（00.3 #3756 已查：`upstream/client.rs` 只有 `connect_timeout(20s)` 與整體 `timeout(600s)`）。隨 release 審。 |
| PR #3766（open，base `beta`；介面與字體縮放） | 不採用 | 新功能，未合併。 |
| Issue #3760（批量 403 風控） | 不採用 | 沒有可重現資訊，留言只是分類建議。 |

> 水位推進：`reviewed_pr_through` 3759 -> 3771、`reviewed_issue_through` 3758 -> 3772。**不表示 IDE 2.6.0 切號或號池 429／503 已在 fork 處理**；兩者都等上游 release 或維護者回報。

---

### 00.6 2026-10-28 交付檢查新增 PR #3773–#3775（水位：PR 3771 -> 3775）

本輪讀取三份 PR 原文、狀態、head SHA 與檔案清單，只做候選分診；尚未逐行審查其程式 diff，也沒有採用程式碼。沿用 #3765 等上游 release 的既有判定。

| 項目 | 判定 | 依據與重新開案條件 |
| --- | --- | --- |
| [PR #3773](https://github.com/lbjlaq/Antigravity-Manager/pull/3773)，head `38ece3deec409a72918f857e301f5a91de601ff5` | defer／追蹤替代案 #3774 | GitHub 顯示 merged；#3774 原文說明 base 回滾後以替代案重新提交。內容涵蓋簽名批次查詢、SQLite 讀池、Delete 優先級與退出 flush，依賴尚未採用的 #3765；待 release 一起審查。未另行驗證其提交是否仍在 beta。 |
| [PR #3774](https://github.com/lbjlaq/Antigravity-Manager/pull/3774)，head `af26e989d1d243c9199e1f23918b3fdad67f8693` | defer／等 release | 開啟中；延續 #3773 的快取、並行與統計 UI 變更。重開時須逐行比對 fork 的簽名驗證、刪除一致性、讀池生命週期、容量／TTL 與退出持久化，並補並行、佇列滿及重啟測試。 |
| [PR #3775](https://github.com/lbjlaq/Antigravity-Manager/pull/3775)，head `c27149f7495fcd339631055c2c8e0d2c5550e133` | defer／draft、DO NOT MERGE | 草稿跨四協定的請求期限、重送預算、QoS、遙測與 12 語系 UI；作者列出 Rust 測試／Clippy 未執行，且大圖片最多兩次呼叫可能影響 429 換號。待解除 draft 並發佈 release，再驗證取消、逾時、重送上限與圖片換號；不直接覆蓋本 fork 的配額／錯誤處理。 |

PR 水位推至 `#3775` 只代表已分診並記錄 defer；release／commit 基線仍為 `v5.0.0`／`0067fe0`，issue 水位仍為 `#3772`。

### 00.7 2026-10-29 交付檢查新增 PR #3776、#3777（水位：PR 3775 -> 3777）

本輪讀取兩份 PR 原文、狀態、head SHA 與檔案清單，只做候選分診，未逐行審查其程式 diff，也未採用測試、註解或 ignore 標記。release／commit 基線仍為 `v5.0.0`／`0067fe0`，issue 水位仍為 `#3772`。

| 項目 | 判定 | 依據與重新開案條件 |
| --- | --- | --- |
| [PR #3776](https://github.com/lbjlaq/Antigravity-Manager/pull/3776)，head `523b172c8e3287dbfed7247de54c30b5456bf167` | defer／追蹤承接案 #3777 | 已關閉的 draft；原文以 #3775 分支為基線，#3777 說明前案因基線分支刪除而關閉。涉及簽名哨兵、並行簽名及測試鎖中毒，等待承接案隨 release 一起評估。 |
| [PR #3777](https://github.com/lbjlaq/Antigravity-Manager/pull/3777)，head `fb3cb6c0c7d68582c5a87e61893f45f71aeb7d9a` | defer／等 release | 已合併；原文以 beta 行為為準改寫 13 檔的思考簽名、預算、圖片與模型表斷言，並新增環境／效能測試 ignore。這些行為與 fork 的歷史快照及選擇性移植不同，不能直接把其預期套入 fork。作者宣稱的 1307 過／3 ignored 未在 fork 重現；待 release 後逐項核對 API 語意與 fork 決策，再判斷哪些測試可採。 |

### 00.8 2026-10-29 檢查期間新增 PR #3780 與 Issue #3778、#3779、#3781

依 API 原文、留言需求摘要、狀態與 PR 檔案清單分診；本輪未逐行審 PR diff，沒有移植程式或提示詞清理規則。

| 項目 | 判定 | 依據與重新開案條件 |
| --- | --- | --- |
| [PR #3780](https://github.com/lbjlaq/Antigravity-Manager/pull/3780)，head `6cf9a6bc6b865a2c91117827ac4f5db94b3f0697` | defer／等 release | 開啟中；原文以 beta 為基線，修改 `integration.rs`、`process.rs` 的 Keyring／檔案憑證雙寫與 agy 行程判定。延續 #3771 的候選追蹤，待 release 後另審憑證一致性、失敗回退與行程路徑邊界，並做 Windows IDE 2.6.0+ 驗收。 |
| [Issue #3778](https://github.com/lbjlaq/Antigravity-Manager/issues/3778) | defer／追蹤 #3780 | 回報更新後仍使用舊帳號，只有文字與截圖；本 fork 未做實機重現，不將上游回報當作已確認的 fork 缺陷。 |
| [Issue #3779](https://github.com/lbjlaq/Antigravity-Manager/issues/3779) | defer／上游行為觀察 | 原文聲稱官方只下發思考等級、覆蓋預算；沒有可供本 fork 重現的完整請求／回應證據。待 release 與實際欄位契約確認後再評估，不據單一回報改寫預算。 |
| [Issue #3781](https://github.com/lbjlaq/Antigravity-Manager/issues/3781) | defer／獨立產品需求 | 要求清除 system 中的特定安全／CTF 提示詞，留言提供正則建議。這會改變使用者訊息語意，尚無維護者需求或保留邊界；需另訂適用訊息、保留內容及誤刪測試，本輪不實作。 |

PR／issue 水位推至 `#3780`／`#3781`，僅表示已分診；release／commit 基線維持 `v5.0.0`／`0067fe0`。

### 結論先行：建議採用清單（依價值排序）

| 序 | SHA | 做法（一句話） | 價值 | 本機可測 |
|---|---|---|---|---|
| 1 | `7ed0f10e`（僅第 1 段 429 解析） | `Retry-After` 標頭與回應本文延遲取 max、補 `resets in` 文字樣式、掃描全部 `details`；fork 的 `retry.rs`／`rate_limit.rs` 與上游修前一模一樣 | 高：標頭 8s 蓋過本文數小時的配額重置，帳號早退解鎖後 429 連環 | 否（CI） |
| 2 | `47a0f182`（僅防 Direct 洩漏與密文護欄） | 綁定專屬代理的帳號，代理不健康時不回退直連，改為先試公用池、再不行仍走綁定代理；`ag_enc_` 解密失敗且無 URL 憑證時不送密文 | 高：專屬 IP 帳號會洩漏來源 IP（`upstream/client.rs:253-292` 對 `Ok(None)` 回預設 client） | 否（CI） |
| 3 | `505deb09` | 新增 `extract_api_key()`，支援 `?key=`、`x-goog-api-key`、小寫 `bearer`；另加 fork 專屬要求：query key 不得進監控日誌，管理端點不接受 query key | 中高：Gemini 官方 REST 客戶端用 `?key=` 會被誤 401；但需補日誌去敏，否則會把金鑰寫進 `proxy_logs.db` | 否（CI） |
| 4 | `d6974bc3`（REVIEW 已列採用候選） | 驗證封鎖到期後放行批次刷新、到期清除時一併清 `quota.is_forbidden` | 中高：帳號永久自鎖，只能手改 JSON | 否（CI） |
| 5 | `f86c2485` | 會話指紋改為「摘要化多模態」「單字元也算有效輸入」「`[System` 未閉合不截斷」；fork 的 Gemini 路徑兜底是 `request.to_string()` 整包雜湊，每輪必漂移 | 中：影響 thinking_store／prompt cache 連續性 | 否（CI） |
| 6 | `073d6a97`（僅 OpenAI Chat 串流收尾，且需改良） | EOF 時若無 finishReason 但已有內容／工具呼叫，補發 `finish_reason`（建議只在已收到 usageMetadata 時補，避免掩蓋中斷） | 中：下游客戶端判 `finish=unknown`；fork 的 Responses 串流刻意標 `upstream_interrupted`，需保留語意 | 否（CI） |
| 7 | `d206e57e`（僅 Web 模式熱更新缺口，hub 指紋略） | `admin_save_config` 補 `only_raw_quota_models`、`debug_logging`、UA、`capture_health_logs`、代理池綁定同步、預設 client 重建；另補 `circuit_breaker`（上游也漏） | 中：Web／Docker 儲存設定後部分欄位不生效 | 否（CI） |
| 8 | `7fcb1a2a`（僅「無 quotaInfo 的模型被丟棄」，Argon／i18n 略；需先實測確認） | `fetch_quota_with_cache` 取消「必須有 quotaInfo」門檻，改用 quota_groups 補額度；**本機 PRO 帳號有 Gemini 群組（5h 74%），卻無任何 gemini-3.1-pro 模型**，與此缺陷吻合但未證實 | 中（待驗證）：Pro 模型從清單消失，會讓調度器 503 | 否（CI） |
| 9 | `cae8fb9b`（僅第 3 項：強制 tool_choice 與 Claude thinking 衝突） | 目標為 Claude 且 `toolConfig.mode == ANY` 時移除 `generationConfig.thinkingConfig` | 中低：Anthropic 規則「forced tool_choice 不可開 thinking」；fork 的 OpenAI mapper 會把 `required`／物件形式映射成 ANY | 否（CI） |
| 10 | `16d31898`（僅 Claude handler 的 429 外洩） | `claude.rs` 補 `FailureStatusTracker`（`common.rs:120` 已有，gemini／openai handler 已用，Claude 沒用） | 中低：混合 429 與逾時時，Claude 客戶端收到 429 而進入 1 分鐘退避 | 否（CI） |
| 11 | `e18d31fc` | 輕量模式重建主視窗時不立即 `show()`，由前端首幀後顯示；`ThemeManager` 補 `unminimize`／`setFocus` | 低中：Windows WebView2 黑底閃現；fork 為 Windows 原生，直接相關 | TSX 部分可 `npm run build`；Rust 部分 CI；視覺需手動實機 |
| 12 | `bec5c554` | warmup 先經 `resolve_model_route` 再送上游 | 低：本機 quota 清單的模型名都是具名／有 `-tiered` 後綴，現況不會 404；只在上游回傳裸名時才觸發 | 否（CI） |
| 13 | `aa6cd5b1`（僅 `lookup_signature_by_thought_snippet` 一小項） | 對 GZIP 壓縮的 thought 不可用 SQL `LIKE`，改取近 50 筆解包後比對 | 低：只影響 UI 簽名顯示兜底（`monitor.rs:389`） | 否（CI） |

其餘（QoS／Argon／Mini 窗／簡中／CLI／Linux 專用／stream_lifecycle 家族）fork 無對應程式碼，全部拒絕或延後，見下方全表。

最需要決策者注意的三點：
1. `505deb09` 單獨照搬會讓 `?key=` 進 `proxy_logs.db`（`monitor.rs:736/912` 把完整 URI 存成 `url`）與 `ip_filter.rs:111`，必須同批去敏。
2. `073d6a97` 的合成 `finish_reason` 與 fork 既有「Responses 串流無 finishReason 即標 incomplete／upstream_interrupted」的設計取向相反，建議只在 clean EOF（已有 usage）時合成。
3. `7fcb1a2a`／`bba1e3d6` 是同一個 Issue（#3737）的兩半；本機證據顯示 Pro 模型沒進清單，先實測再動手，單做模型改名（bba1e3d6）無效。

---

### 完整分診表（依 git log 由新到舊，67 筆）

欄位：`SHA | 判定 | 證據（上游動了哪些檔／行數；fork 對應檔實況） | 觸發條件／採用要點`

| SHA | 判定 | 證據 | 觸發條件／採用要點 |
|---|---|---|---|
| `fd6fab80` `6279e5e1` `fe2ace7d` `4b9c983e` `f356c3e9` `61ddc8ef` `01a60a28` `8a998cb3` `b04fea67` `74bb2324` `6b75dcb4`（共 11 筆 chore(release)） | 拒絕 | 各為版本號／changelog／lockfile／tauri.conf 變更（9–15 檔，+21~+89 行） | 僅由 fork 獨立 release packet 評估 |
| `e18d31fc` | 採用候選 | 上游：`modules/lightweight.rs`(13)、`ThemeManager.tsx`(2)。fork：`lightweight.rs:67-72` `exit_lightweight_mode` 對剛重建的視窗立即 `show()/unminimize()/set_focus()`；`tauri.conf.json:23` 主視窗 `visible:false`；`ThemeManager.tsx:13-19` 已於 100ms 後 `show()`。同缺陷存在 | 見實作方案 P11 |
| `bc7f5e59` | 拒絕 | 上游 5 檔：`commands/mod.rs`(45)、`capabilities/default.json`、`lib.rs`、`MiniView.tsx`、`main.tsx`；修 Mini 窗喚醒主控台的跨執行緒死鎖。fork 無獨立 `mini` 窗（`tauri.conf.json` 無 mini；`MiniView.tsx` 是主窗內 `isMiniView` 版面，`Layout.tsx:13`）；`exit_lightweight_mode` 的呼叫點只有 `tray.rs:92,237`、`lib.rs:305`（事件迴圈執行緒），沒有 tokio 非同步指令呼叫 | 重開條件：fork 新增從 async command 呼叫 `exit_lightweight_mode` 的入口時，改用 `run_on_main_thread` |
| `d1f41575` | 拒絕 | `openai.rs`(6)、`inbound.rs`(4)：修 `c819efa5` 的可變性綁定與格式；母 commit 未採 | 隨 `c819efa5` |
| `c819efa5` | 延後 | 上游 4 檔（+283）：Responses API `text.format` 結構化輸出映射、`reasoning.effort=low` 時 thinkingBudget<=1024、tools 與 responseSchema 互斥、Responses 回應整包圍欄解殼。fork：`openai/request.rs:1198-1206` 只處理 Chat 的 `response_format`；`openai/models.rs:36` 有 `response_format`，無 `text` 欄位 | 重開條件：Codex（Responses API）打 fork 時出現結構化輸出 JSON 解析失敗或對話命名逾時；需 Responses 結構化輸出、圍欄解殼零誤殺的對抗測試 |
| `91c342c6` | 拒絕 | `model_specs.rs`(11)：把 Claude 預算 `<0` 的 `Some(-1)` 分支砍成 `None`，是上游對自己先前語意的回改。fork `model_specs.rs:355-430` 的 `resolve_custom_budget` 無 `tb_config.effort` 回退鏈，Claude 分支結構不同，無對應回歸 | 無 repro，不動 |
| `b0fa557c` | 拒絕 | `App.tsx`(24)：修 Mini 窗載入 `index.html` 觸發 React Router 404；fork 無獨立 mini 窗 | 同 `bc7f5e59` |
| `447490f9` | 拒絕 | `pipeline/stream_lifecycle.rs`(61)；fork `proxy/pipeline/` 只有 `inbound.rs mod.rs policy.rs usage.rs`，無 `stream_lifecycle.rs` | REVIEW 既有「stream lifecycle 家族」延後條件 |
| `bba1e3d6` | 延後 | 上游 4 檔（+96/-44）：`variant_mapping.rs` 3.1 Pro Medium/High 由 `gemini-pro-agent` 改 `gemini-3.1-pro-high`；`claude.rs` 補 `resolve_dynamic_model_for_account`。fork：`variant_mapping.rs:323,612,618` 與 `model_mapping.rs:50,105` 仍用 `gemini-pro-agent`；`claude.rs` 無 `resolve_dynamic_model_for_account`（`gemini.rs:304`、`openai.rs:2243,4132,5354,5860` 有）。**本機 4 個帳號的 quota 清單既無 `gemini-pro-agent` 也無 `gemini-3.1-pro-*`**（僅 `gemini-2.5-pro`），改名對現有帳號無影響；日誌無 `No accounts available ... gemini-pro-agent` | 重開條件：帳號清單出現 `gemini-3.1-pro-high/low` 但無 `gemini-pro-agent`，或日誌出現該 503。先做 `7fcb1a2a` 的實測。若觸發，見 P8b |
| `7fcb1a2a` | 採用候選（待實測；僅 quota 解析部分） | 上游 16 檔（+207/-121）：`modules/quota.rs`(263) 重構、`GroupQuotaCard` 與 12 語系 key。fork `quota.rs:388` `if let Some(quota_info) = info.quota_info` 沒有 quotaInfo 就整個模型丟棄；`quota.rs:439` 已有 `fetch_quota_summary`。本機 PRO 帳號 `80c5da24`：群組 `Gemini Models` 有 `gemini-5h 0.74`／`gemini-weekly 0.82`，models 共 19 筆卻無 3.1 Pro | 見 P8a；先以 debug 日誌確認 `fetchAvailableModels` 是否回傳無 `quotaInfo` 的 Pro 模型。i18n 與 Argon 群組部分拒絕（fork 無 Argon、無 zh.json） |
| `33c6ab4a` | 拒絕 | 13 檔 locale＋`ApiProxy.tsx`；含 `zh.json`（fork 已刪），導覽順序純 UI 偏好 | 無 |
| `3ed27de4` | 拒絕 | `GroupQuotaCard.tsx`(33)、`zh.json`(4)；fork 無 `zh.json`，且為 Argon 外觀 | 無 |
| `304f445b` | 拒絕 | 32 檔 +1904：Mini 獨立視窗、`tray.rs`(293)、`lib.rs`(73)、`inbound.rs`(158) 含 Claude 拓撲防禦。fork 無獨立 mini 窗；`inbound.rs` 部分與 fork 的 `align_google_request_prefix_topology`（`inbound.rs:673`）簽名不同、無 `_with_model` | 拆出 `inbound.rs` 子項另案評估才可重開 |
| `08fc86e7` | 拒絕 | `quota.rs`(20)、`token_manager.rs`(68)、`AccountTable.tsx`：Argon 獨立配額組調度；fork 無 argon | 同 Argon 家族 |
| `e9c7ecd4` | 拒絕 | 15 檔：QoS 小黑屋剩餘時長／手動移除，依賴 `qos_guardian.rs`（fork 不存在，已 `ls` 確認） | 無 |
| `ec2272a7` | 拒絕 | `quota.rs`(52)、`token_manager.rs`(150)、`model_mapping.rs`(10)、3 個 UI：配額分組能力繼承（Argon 為主） | 無 |
| `5fcab3e5` | 拒絕 | 24 檔 +1310/-909：`model_specs.json`、`official_models.json`、`model_mapping.rs`(512)、QoS 排程、Argon 隔離、`cli_sync.rs`(251)。fork 無 QoS／Argon，路由表分歧大 | 重開條件：owner 明確要求跟進上游模型元資料整體架構；需分拆為獨立 packet |
| `fc75d8c1` | 拒絕 | `inbound.rs`(28)：修 `42523542` 的 borrow checker | 隨 `42523542` |
| `ee7b0484` | 拒絕 | rustfmt（`inbound.rs`、`thinking_store.rs`） | 無 |
| `42523542` | 延後 | `inbound.rs`(186)、`thinking_store.rs`(125)、`proxy_db.rs`(11)：Claude 全鏈 0 哨兵、跨模型切換簽名處理、哨兵升級 Base64 且不落庫、廢除 `<think>` 包裝。fork `thinking_store.rs:23` 仍為 `skip_thought_signature_validator` 字串常數，簽名生命週期自訂（REVIEW 既有多筆延後） | 重開條件：Claude 並行工具呼叫或 Gemini<->Claude 切換出現簽名 400；需跨模型切換簽名 fixture，且哨兵不落庫的回歸測試 |
| `d206e57e` | 採用候選 | 上游 `server.rs`(+37)。fork `admin_save_config`（`server.rs:1779-1861`）只熱更新 custom_mapping／upstream_proxy／security／experimental／proxy_pool 與全域 config；缺 `only_raw_quota_models`、`debug_logging`、UA、`capture_health_logs`、預設 client 重建、`sync_bindings_from_config`；桌面端 `commands/mod.rs:430-520` 已全做 | 見 P7 |
| `505deb09` | 採用候選 | 上游 `auth.rs`(+232/-35)。fork `auth.rs:120-137` 只取 header（`Authorization`、`x-api-key`、`x-goog-api-key`），無 query；`url = "2.5.7"` 已在 `Cargo.toml:39`；`monitor.rs:736/912` 以完整 URI 為 `url` 入庫、`ip_filter.rs:111` 亦記完整 URI | 見 P3 |
| `20df8616` | 拒絕 | `integration.rs`(131)、`version.rs`(240)、`account.rs`(21)：Linux 憑證與 CLI 版本探測；fork 為 Windows 原生 | 無 |
| `af8e9112` | 延後 | `useAccountStore.ts`(+41)：冷啟動快照水合避免空狀態閃現。fork `src/stores/useAccountStore.ts` 存在，本機僅 4 帳號，閃現不明顯 | 重開條件：帳號數量大、冷啟動可見空清單閃現；純前端，可 `npm run build` 本機驗 |
| `a58bd81d` | 延後 | `commands/mod.rs`(21)、`account.rs`(70)；依賴 `e933f63d` 的 `batch_import_accounts_logic`，另含 `list_accounts` 改 `try_read` | 隨 `e933f63d` |
| `c9f84b6c` | 拒絕 | `models/mod.rs`(3)：re-export 批次匯入結構，隨 `e933f63d` | 隨 `e933f63d` |
| `e933f63d` | 延後 | 上游 12 檔 +1037/-170：`batch_import_accounts_logic`（6 路並發＋抖動＋429 退避）、Axum `/accounts/batch-import`、CLI `import/export`、`refresh_all_quotas_logic` 改 `buffer_unordered`、`detect_active_clients_status` 降頻。fork：`refresh_all_quotas_logic`（`account.rs:2429`）用 `join_all`＋Semaphore(5)，無 `cli_handler.rs`；匯入路徑限制在 `server.rs:3295`（`ANTIGRAVITY_DB_IMPORT_DIR`）只針對 DB 路徑匯入，`batch-import` 接 JSON entries 不碰檔案路徑，本身不衝突；**CLI `import <file>` 會讀任意路徑並寫 `<file>-backup`，若移植須保持僅限本機 CLI、不得掛成遠端路由** | 重開條件：帳號數破百且實測記憶體暴增／匯入逾時；僅取 `refresh_all_quotas_logic` 單次寫索引一項較安全（獨立 packet）；本機僅 4 帳號，無症狀 |
| `30cae0d8` | 拒絕 | `handlers/common.rs`(16) rustfmt | 無 |
| `b917ff01` | 拒絕 | 28 檔 +1386：QoS 自適應排程、`qos_guardian.rs`(723)；fork 無 | 無 |
| `16d31898` | 採用候選（僅 Claude 429 外洩；多日配額快換延後） | 上游 `claude.rs`(9)、`common.rs`(85)。fork：`FailureStatusTracker` 在 `common.rs:120-142`，`gemini.rs:183,271,412,535,834,1085`、`openai.rs:2131,...,3054` 已使用；`claude.rs` 無 `failure_statuses`，最終狀態取 `last_status`（`claude.rs:2039-2052,2086-2099`）。多日 quotaResetDelay 硬配額（`common.rs:223`）fork 仍要求 `parsed_delay.is_none()`，但 pool>1 的第一輪本來就 50ms 換號，差異只在第二輪與 2 帳號池，本機 4 帳號影響小 | 見 P10；多日配額項重開條件：2 帳號池或單帳號出現長延遲仍等待 12s／30s |
| `c8ae4224` | 拒絕 | `release.yml`(+1)：preview 的 `removeArtifacts: true`。fork `release.yml:289-291` 為統一發版 job，且 preview 極少 | 重開條件：prerelease 資產數逼近 GitHub 上限 |
| `2560efcd` | 拒絕 | tray 的 import 路徑修正與全面 fmt（`monitor.rs`(80)、`openai.rs`(36) 等）；母 commit `6d4f1013` 未採 | 隨 `6d4f1013` |
| `6d4f1013` | 拒絕 | 25 檔：跨平台托盤配額感知（`tray.rs`(202)、`MiniView.tsx`），含 Homebrew Cask 與版本 bump；fork `tray.rs:281-292` 已有自己的托盤配額邏輯，且不要 Cask | 無 |
| `cae8fb9b` | 採用候選（僅第 3 項）；其餘拒絕 | 上游 8 檔：①Linux 行程自識別（`process.rs`(122)）②Linux Wayland 顯示守護（`linux_display_guard.rs`(196)，fork 無）③`inbound.rs`(160)＋`policy.rs`(20)＋`claude.rs`／`openai.rs` 強制 tool_choice 與 thinking 衝突自癒。fork：`openai/request.rs:1383-1394` 將 `required` 與物件形式映射為 `ANY`；`inbound.rs:763` 保留 `ANY`；全專案 grep 無任何「ANY 時移除 thinkingConfig」；`claude/request.rs` 完全未處理 `tool_choice` | 見 P9。①②Linux 專用拒絕 |
| `f693015a` | 延後 | `monitor.rs`(+441)、`config.rs`(4)：第三方閘道（NewAPI/OneAPI）探活請求在 `capture_health_logs` 關閉時過濾。fork `monitor.rs:63,854` 已有 `capture_health_logs` 開關（只處理 `GET /health`） | 重開條件：fork 被 NewAPI 類閘道探測並造成監控面板刷屏；需成功探活被過濾、失敗仍記錄的 fixture |
| `a1d7a655` | 拒絕 | `prompt_sanitizer.rs`(6)：把不支援的 regex lookahead `(?=\d)` 改為 `\d+\.\d+`。fork `prompt_sanitizer.rs` grep 無 `(?=`／`(?!`，且身份歸一正規式為舊版，未引入該 lookahead | 無缺陷，無需處理 |
| `aff0a9ef` | 拒絕 | `IDENTITY_FAST_MARKERS` 型別修正，母 commit `63cbbb42` 未採 | 隨 `63cbbb42` |
| `63cbbb42` | 延後 | `prompt_sanitizer.rs`(+288)＋版本 bump：多客戶端身份歸一、掃描窗擴至 8 句／1500 字元、框架白名單（JeikCode）。fork 的 sanitizer 有自己的防誤殺註解與測試（`prompt_sanitizer.rs:94-110`），白名單針對上游專屬名稱 | 重開條件：fork 需支援 OpenCode／Cursor 等身份歸一；需保留現有「`… agent, and the config was created by X` 不得整段誤刪」回歸，並加 33k 級提示詞的效能測試 |
| `54fd90b0` | 拒絕 | 全專案 `cargo fmt`（13 檔 +190/-101）；fork 有自己的 `dev_check.ps1` 與格式門禁，批量 fmt 會與 fork 分歧處產生衝突 | 無 |
| `03dab1bc` `a739ca07` | 拒絕 | 上游 CHANGELOG 文字 | 無 |
| `073d6a97` | 採用候選（僅 OpenAI Chat 串流收尾）；`common_utils` 半部分監看 | 上游：`openai/streaming.rs`(+118)、`common_utils.rs`(+218/-57)。fork：`create_openai_sse_stream_with_anchor`（`streaming.rs:73-376`）收尾（`:354-372`）只補 usage 與 `[DONE]`，無 `has_emitted_finish_reason`，上游若沒下發 finishReason 就沒有終態 chunk。`common_utils.rs:1628` `ensure_gemini_payload_ends_with_user` 是上游「暫時廢棄」之前的舊版（末尾 model 一律補 `.` user），已能避免 400，上游新增的「空尾輪剔除」「functionResponse 例外」非必要 | 見 P6。`common_utils` 半部分重開條件：客戶端送空 model 尾輪造成對話污染 |
| `37fc65d6` | 拒絕 | `lib.rs`(21)、Cask：CLI symlink；fork 無 CLI | 無 |
| `dc9e9c97` | 拒絕 | 17 檔 +1023：`cli_handler.rs`(293)、`agy` 帳號切換；fork `modules/` 無 `cli_handler.rs`（已確認） | 無 |
| `bec5c554` | 採用候選（低優先） | 上游 `warmup.rs`(+73/-23)。fork `warmup.rs:81-82,92,147,158,170,178` 全用 `req.model` 原名；`model_mapping.rs:42` 有 `gemini-3.8-flash -> gemini-3.8-flash-tiered` 映射，但 warmup 未經過 `resolve_model_route`。本機 quota 模型名為具名或 `-tiered`，現況不 404 | 見 P12 |
| `8a496c6c` | 延後 | `upstream/client.rs`(99)、`token_manager.rs`(54)：看門狗標頭逾時收斂 30s、慢端點降級、終態失敗 30s 冷卻。fork 逾時契約不同（REVIEW 批次 0.1 已延後同類） | 重開條件：實測出現 85s~140s 壅塞掛起；需 fake-clock 端點降級 fixture |
| `ef5a8751` | 延後 | `client.rs`(+183)：動態看門狗預算與容量耗盡快探；同上 | 同 `8a496c6c` |
| `c8c80083` | 延後 | `openai.rs`(+136)、`auth.rs`(10)、`server.rs`(6)：新增 `/props`、`/version`（llama.cpp／vLLM 探測，Hermes 類客戶端用），`/v1/models` 補 context_length 欄位並把探測路徑視為免鑑權。fork `server.rs` 無 `/props`／`/version`，也無 `OfficialModelCatalog`，`handle_list_models`（`openai.rs:5004-5027`）不帶長度欄位 | 重開條件：有客戶端（如 Hermes）指向 fork 且因 404 退化；移植時需用 fork 的 model_specs 自行解析 n_ctx，免鑑權路徑只回靜態版本字串 |
| `47a0f182` | 採用候選（防 Direct 洩漏與密文護欄）；其餘監看 | 上游 `proxy_pool.rs`(+180/-20)。fork：`proxy_pool.rs:248-250` `get_bound_proxy` 在 `auto_failover && !is_healthy` 回 `Ok(None)`；`get_proxy_for_account:206-235` 接著走公用池（已排除綁定代理，`:268-284`），池空則 `Ok(None)`；`upstream/client.rs:253-292` 對 `Ok(None)`／`Err` 都回預設 client＝直連。`build_proxy_config:382-393` 僅在 `parsed_auth.is_some()` 時攔 `ag_enc_`，否則 `basic_auth(&auth.username, &auth.password)` 把密文送給代理。`set_username`／`set_password` 順序（`:362-363`）：url 2.5 兩種順序輸出應相同，上游宣稱的缺陷未證實；health check 逾時放寬（`:594` 只有 `.timeout(10s)`）屬調參 | 見 P2 |
| `a5ddccd3` | 拒絕 | `pipeline/estimator.rs`(+42)；fork 無 `estimator.rs`（已確認） | 無 |
| `76327e93` | 拒絕 | `session_manager.rs` 純 fmt，隨 `f86c2485` | 隨 `f86c2485` |
| `61c81822` | 已存在（countTokens 信封）；預算繼承拒絕 | 上游：`inbound.rs` 新 `align_count_tokens_envelope`、`client.rs` countTokens 分支、`model_specs.rs` 的 `.or(tb_config.effort)`。fork：`gemini.rs:1230-1241` `execute_count_tokens` 已只送 `{"request": ...}` 並移除 `safetySettings`（註解「已驗證」），且 fork 無 `align_official_envelope`，無信封污染路徑。`ThinkingBudgetConfig.effort`（`config.rs:572`）在 fork 是舊版相容欄位，前端 `ThinkingBudget.tsx` 無 UI 可設，`model_specs.rs` 無 4 處 `tb_config.effort` 回退 | 提交說明自述為 AI 靜態審計、未經生產驗證。預算部分重開條件：前端新增全域 effort 設定入口 |
| `74f3a9fd` | 延後 | `claude/request.rs`(73)、`client.rs`(59)：孤兒 tool_result 函式名由 `tool_use_id` 改 `"unknown"`。fork `claude/request.rs:1456-1460` 仍 `unwrap_or_else(\|\| tool_use_id.clone())`，但上游改法依賴其 pipeline 的「unknown 降級為文字」，fork 無該降級，貿然改名可能同樣 400；提交說明自述未經生產驗證 | 重開條件：實際捕獲 Vertex 400 且根因為孤兒 tool_result；需 fork 自有降級邏輯與測試 |
| `f86c2485` | 採用候選 | 上游 `session_manager.rs`(+351/-64)。fork 三項缺陷皆在：①`clean_text.len() >= 2` 於 `session_manager.rs:83,182,286`；②兜底用 `format!("{:?}", msg.content)`（`:94,107,193,205`）與 `request.to_string()`（`:297`），多模態 base64 整包序列化；③`sanitize_user_text_for_fingerprint` `[System` 無閉合時 `s.truncate(start)`（`:34-41`）。Gemini 路徑尤其嚴重：首則 user 為單字元或純圖片時，兜底雜湊整個 body，每輪指紋都變 | 見 P5 |
| `158e8e9b` | 拒絕 | `openai.rs`(32)：補 `acquire_in_flight`（P2C 負載計數）與 `is_responses_api_path` 路徑別名。fork 無 `acquire_in_flight`、`is_responses_api_path`（grep 無） | 無 |
| `7ed0f10e` | 採用候選（第 1 段）；其餘延後 | 上游 9 檔：①`retry.rs`／`rate_limit.rs` 429 延遲解析 ②`token_manager.rs` 即時標記配額 0% ③`thinking_store.rs` 效能與 TTL ④`collector.rs` 思考合併、`gemini.rs` 輪次索引。fork：①`retry.rs:107-149` 標頭回傳優先，結構化次之，文字最後；`RE_TEXT_DELAY_PATTERNS`（`retry.rs:13`）無 `resets in`；`rate_limit.rs:484-486` Baseline 為 `header.or_else(body)`；`rate_limit.rs:745-` `details.first()`；`token_manager.rs:27-39` `classify_rate_limit_reason` 無 `individual quota`／`resets in`。③`thinking_store.rs:645` 內層迴圈仍每次 `normalize_ws(&rec.thought)`，`:130-135` 水位 TTL 被 `sessions.len() <= MAX_SESSIONS` 短路 | 見 P1；③效能與 TTL 解耦為可選小項（重開條件：長會話思考水合耗時可量測）；②④延後 |
| `aa6cd5b1` | 延後（一小項採用） | 上游 7 檔（+433/-74）：`auto_heal.rs`、`stream_lifecycle.rs`、`inbound.rs` 角色交替合併、工具宣告保序、`has_available_account`、`auto_switch.rs`、`proxy_db.rs`。fork：`proxy/pipeline/` 無 `auto_heal.rs`、`stream_lifecycle.rs`，無 `normalize_function_response_roles`，無 `auto_switch.rs`；`inbound.rs:700-736` 工具宣告是刻意「按 name 字典序排序」做前綴穩定（保序與其設計相反）；`has_available_account`（`token_manager.rs:2952`）在 fork 無任何呼叫端（grep），修了也無效；唯一對應缺陷是 `proxy_db.rs:956-970` `lookup_signature_by_thought_snippet` 用 `thought LIKE` 比對可能已 GZIP 的 BLOB（`proxy_db.rs:16,34-54` `MIN_GZIP_THOUGHT=384`），呼叫端 `monitor.rs:389` | 小項見 P13；其餘重開條件：fork 引入 auto-heal 或 stream lifecycle 時一併評估 |

---

### 實作方案（只規劃，未實作）

共通：所有 Rust 測試只能走 CI；本機只能做靜態檢查與前端 `npm run build`。提交前走 fork 規則 `powershell -File tools\dev_check.ps1`（本機若缺 MSVC 則該步驟由 CI 代跑）。每項為獨立 commit，並回註 REVIEW.md（採用 commit hash 與日期）。

#### P1  `7ed0f10e` 第 1 段：429 延遲解析（最高價值）

- 檔案與函式：
  - `src-tauri/src/proxy/upstream/retry.rs`
    - `RE_TEXT_DELAY_PATTERNS`（`:13` 附近）新增 `(?i)resets in ([^.,;\]\n]+)`。
    - `parse_retry_delay_with_source`（`:107-149`）：不要在標頭有值時提早 return。分別算 `header_delay`、`body_structured`（`extract_structured_delay_recursive`）、`body_text`（結構化為 None 才試文字），最後 `match (header, body)`：兩者皆有取 `raw_ms` 較大者；其餘取有值者。`source` 沿用勝出者。
  - `src-tauri/src/proxy/rate_limit.rs`
    - `Baseline` 分支（`:484-486`）：`header_sec` 與 `parse_retry_time_from_body_baseline` 取 max。
    - `parse_retry_time_from_body_baseline`（`:745-`）：`details.first()` 改為迭代全部 `details`，取第一個含 `metadata.quotaResetDelay` 的；文字備援補 `resets in`，正規式改用 `once_cell::Lazy<Regex>`（上游每次呼叫 `Regex::new`）。
    - `classify_reason` 內 `details` 迴圈（上游約 `:693`）：補 `@type` 含 `QuotaFailure` 判 `QuotaExhausted`（先確認 fork 對應位置）。
  - `src-tauri/src/proxy/token_manager.rs:27-39` `classify_rate_limit_reason`：`explicit_quota_exhausted` 加 `individual quota`、`resets in`。
  - 可選：`proxy/handlers/common.rs:223` 的硬配額判定加 `individual quota`（上游同改）。
- 測試（Rust，CI）：
  - `retry.rs`：本文 `"Individual quota reached. Resets in 1h19m6s."` 單獨解析為 4_746_000ms；加 `Some("8")` 標頭仍為 4_746_000；JSON `quotaResetDelay: "4746s"` 加標頭 8 亦同。
  - 保護既有行為：`retry.rs` 現有測試 `parse_retry_delay_with_source("", Some("3"))` 仍為 3200ms 實等待；標頭大於本文時取標頭。
  - `rate_limit.rs`：多 `details`（ErrorInfo 在 index 0，quotaResetDelay 在 index 1）與標頭 `8` 時 Baseline 回 3600。
  - 檢查 `rate_limit.rs:1085-1110` 既有 `current`／`baseline` 斷言（標頭 `None`），預期不受影響。
- 本機可測：否。
- 風險備註：「標頭 8s 為 Google 前門反 DDoS」是上游單方說法，作者在提交說明中自述未於生產驗證。取 max 的行為保守（只會延長鎖定），風險為帳號鎖定時間變長，可接受。

#### P2  `47a0f182`：專屬代理不洩漏直連、密文不外送

- 檔案與函式：`src-tauri/src/proxy/proxy_pool.rs`
  - `get_bound_proxy`（`:240-257`）：改為
    1. `entry.enabled && entry.is_healthy` -> 回綁定代理。
    2. 不健康且 `config.auto_failover` -> 先 `select_proxy_from_pool(config)`，成功則 `warn!` 後回該代理。
    3. 其餘一律仍回綁定代理（`warn!` 說明為防直連洩漏），不再回 `Ok(None)`。
  - `build_proxy_config`（`:348-410`）：`ag_enc_` 分支改為 `starts_with("ag_enc_")` 單獨判斷；有 `parsed_auth` 用 URL 憑證，否則 `warn!` 並不呼叫 `basic_auth`（不送密文）。
  - 可選：把 URL 解析抽成 `pub fn parse_and_clean_proxy_url(raw) -> (String, Option<(String,String)>)` 以利單測；`set_password`／`set_username` 的順序先不動，需在 CI 用測試證明差異才改。
  - 另注意：`upstream/client.rs:253-292` 對 `Err` 與 `build_client_with_proxy` 失敗仍回預設 client；若要真正封閉洩漏，專屬綁定帳號在這兩種情況應回錯誤而非直連。這是上游也沒處理的延伸缺口，建議另開 packet。
  - 決策點：不健康時改走公用池會讓專屬帳號換出口 IP；若希望「專屬帳號絕不換 IP」，則步驟 2 應省略，直接用綁定代理（較嚴格，但無容錯）。
- **決定（2026-10-26）：不採用，維持現行行為，不改程式。** 現行 `get_bound_proxy` 對「啟用中的綁定代理」不會靜默換 IP：`auto_failover` 關閉時，不論健康與否一律用綁定代理；`auto_failover` 開啟時，使用者已明示接受容錯，不健康才改走公用池（`select_proxy_from_pool` 已排除所有被綁定的代理，不會借用別帳號的專屬 IP）。上游改法會讓「關閉故障轉移」的帳號也換 IP，與設定語意相反。已知殘留缺口（皆會直連，上游也未處理）：①綁定代理本身被停用（`enabled == false`）或綁定指向已刪除的代理條目時 `get_bound_proxy` 回 `Ok(None)`，改走公用池，池空則直連；②`build_proxy_config` 回 `Err` 時，`upstream/client.rs` `get_client` 回預設 client（直連）；③`build_client_with_proxy` 失敗同樣回預設 client；④`auto_failover` 開啟、綁定代理不健康且公用池為空。觸發重開：維護者要求「專屬帳號絕不直連」，屆時於 `upstream/client.rs` 對綁定帳號的 `Ok(None)`／`Err` 回錯誤而非直連，並移植上游 4 個測試。
- 測試（CI）：上游 4 個測試可直接移植（`bound_account_prevents_direct_leak_when_unhealthy`、`bound_account_fails_over_to_healthy_pool_proxy`、`build_proxy_config_blocks_ciphertext_when_no_url_auth`、URL 清洗兩個）；fork 現有 `test_build_proxy_config_fallback_to_url_auth_on_decrypt_failure`（`proxy_pool.rs:~705`）要保持綠燈。
- **密文護欄修復**（`7b725dd2`，2026-11-05）：上述不採用決定僅適用於故障轉移；`build_proxy_config` 對 `ag_enc_` 獨立判斷，有 URL 憑證就回退，沒有就略過 `basic_auth`，不外送密文。修復定位：`proxy_pool.rs` 的 `task_build_proxy_config_blocks_ciphertext_when_no_url_auth`；以回送位址假代理檢查實際 `Proxy-Authorization` 缺席，既有 `test_build_proxy_config_fallback_to_url_auth_on_decrypt_failure` 同樣檢查實際 URL 認證標頭。CI 的 `proxy::proxy_pool::tests::` 步驟涵蓋兩者與原有建構測試。
- 本機可測：Rust 測試需要 NASM 與原生編譯工具鏈。

#### P3  `505deb09`：Gemini `?key=`（含日誌去敏）

- 檔案與函式：
  - `src-tauri/src/proxy/middleware/auth.rs`
    - 新增 `pub fn extract_api_key<B>(request: &Request<B>) -> Option<Cow<'_, str>>`：順序 Authorization（`Bearer`／`bearer`／裸 token）、`x-api-key`、`x-goog-api-key`、query `key`（`url::form_urlencoded::parse`）。fork 專屬：函式加參數 `allow_query: bool`，管理端點（`force_strict == true`）傳 `false`，避免 admin 密碼進 URL。
    - 取代 `auth.rs:71-81`（`ProxyAuthMode::Off` 的 UserToken 辨識）與 `:120-137` 兩段重複的 header 取值；`:155-170` 之後的 `api_key.map(...)` 改 `api_key.as_deref()`，`api_key.unwrap()` 改 `as_deref().unwrap()`。
  - `src-tauri/src/proxy/middleware/monitor.rs:736,912` 與 `ip_filter.rs:111`：記錄 `url`／`path` 前先去敏，新增小函式 `redact_query_secret(uri: &str) -> String`，把 `key=`、`api_key=` 的值換成 `***`（可放 `proxy/middleware/mod.rs`）。注意 `monitor.rs:773-775` 依 URI 解析模型名（`/v1beta/models/xxx:...`），去敏後的字串只用於入庫，解析仍用原字串。
- 測試（CI）：
  - `auth.rs` 目前無 `mod tests`，新增：移植上游 `test_extract_api_key_sources`（9 種來源與優先序）；`allow_query=false` 時 `?key=` 回 None；`test_auth_middleware_with_gemini_query_key`（正確 key 200、錯 key 403、無 key 401，用 `tower::ServiceExt::oneshot`，fork 已有 `tower = 0.4 util`）。
  - 新增 `redact_query_secret` 單測：`/v1beta/models/x:streamGenerateContent?alt=sse&key=abc` -> `...&key=***`。
- 本機可測：否。
- 備註：本機 `proxy_logs.db` 目前 `url LIKE '%key=%'` 為 0 筆，修前無歷史洩漏。

#### P5  `f86c2485`：會話指紋

- 檔案：`src-tauri/src/proxy/session_manager.rs`
- 改法：
  1. 新增三個摘要函式（Claude／OpenAI／Gemini parts）：文字原樣；`image`／`document`／`inlineData` 只取 `[type:mime:長度]`；`tool_result` 取 `[tool_result:id:is_error]`。fork 的 `ContentBlock::{Text, Image{source}, Document{source}, ToolResult{..}}` 與 `OpenAIContentBlock::{Text, ImageUrl, AudioUrl, InputAudio, VideoUrl}` 皆存在（`claude/models.rs:96-136`、`openai/models.rs:143-156`），欄位名需對齊（`ImageSource.media_type`／`data` 先讀 `claude/models.rs:162` 確認）。
  2. `:83,182,286` 的 `clean_text.len() >= 2` 改 `!clean_text.trim().is_empty()`。
  3. 兜底：Claude／OpenAI 的 `format!("{:?}", ...)`（`:94,107,193,205`）改用摘要；Gemini 的 `request.to_string()`（`:297`）改為「首個 user 的 parts 摘要 -> 最後一個 content 的 parts 摘要」兩段兜底。
  4. `sanitize_user_text_for_fingerprint`（`:34-41`）：只在 `[System` 後緊接 `:`／空白／`]` 時才視為標籤；找不到 `]` 時不截斷，僅推進搜尋起點。
  5. 注意指紋改變會讓單字元／純圖片會話的既有 session_id 變動一次（thinking_store 命中重置一次），可接受。
- 測試（CI）：移植 `test_unclosed_system_tag_and_code_preserved`（`[System.out.println(...)]` 不被刪）、`test_single_char_input_multi_turn_stability_all_protocols`（三協定第 1 輪與第 2 輪同 session_id）；另加「同一張大圖 base64 + 不同後續文字，指紋一致且不序列化整包」。fork 既有 `test_sanitize_user_text_for_fingerprint`（`session_manager.rs:347`）要確認仍綠。
- 本機可測：否。

#### P6  `073d6a97`：OpenAI Chat 串流終態 finish_reason

- **決定（2026-10-26）：採保守版，已實作。** 串流收尾時若未曾送出 finish_reason 且已收到 usageMetadata（啟發式：最後一個資料幀帶 usageMetadata，Gemini 在回應完成時才附上；repo 內沒有實錄串流可證明中間幀絕不帶 usage，故以「最後一幀」為準），補一個 finish_reason chunk：有工具呼叫為 `tool_calls`，否則 `stop`。最後一幀沒有 usage 則不補，維持未完成，不把中斷偽裝成正常結束（僅此情形與 Responses 串流一致；Responses 串流不看 usage，缺 finishReason 一律標 `upstream_interrupted`）。只處理單一 choice（補發的 index 固定為 0）。未採用上游的「一律補」與 `has_content` 條件。測試：`streaming.rs` 的 `task_*` 六個，CI 步驟「Test OpenAI stream EOF finish_reason」。

- 檔案：`src-tauri/src/proxy/mappers/openai/streaming.rs`，函式 `create_openai_sse_stream_with_anchor`（`:73-376`）。
- 改法：
  1. 迴圈外新增 `let mut has_emitted_finish_reason = false; let mut has_content = false;`（`:94` 附近與 `emitted_tool_calls` 並列）。
  2. 解析 `finishReason`（`:246`）補 `.or_else(|| candidate.get("finish_reason"))`。
  3. `:281-299` 發出內容 chunk 時：`!content_out.is_empty()` 設 `has_content = true`；`finish_reason.is_some()` 設 `has_emitted_finish_reason = true`。
  4. `:354` `thinking_acc.commit` 之後、`if include_usage` 之前，`if !error_occurred && !has_emitted_finish_reason && (has_content || !emitted_tool_calls.is_empty())` 補發 `{"delta":{},"finish_reason": tool_calls|stop}`；`!include_usage` 時把 `final_usage.take()` 附在該 chunk（與 `:292-297` 一致）。
  5. 決策點（建議）：fork 的 Responses 串流刻意把「無 finishReason」標成 `incomplete`＋`upstream_interrupted`（`streaming.rs:1046-1090`）。為避免 Chat 這邊把中斷偽裝成 `stop`，建議加條件 `final_usage.is_some()`（收到 usageMetadata 才視為正常 EOF）；無 usage 時維持現狀不補。這與上游行為不完全一致，需決策者定奪。
- 測試（CI）：移植 `test_openai_stream_emits_fallback_finish_reason_when_upstream_omits_it`（文字 chunk＋usage-only chunk，斷言 `["stop"]` 與 `[DONE]`）；補工具呼叫案例斷言 `tool_calls`；補「純文字無 usage、無 finishReason 時不補」（若採決策點 5）；既有測試 `streaming.rs:~1920`（`test-malformed-session`，斷言 `final_finish_reason == "stop"`）要仍綠。
- 本機可測：否。`legacy` completions 串流（`create_legacy_sse_stream`，`:378`）上游也沒處理，不在本案。

#### P7  `d206e57e`：Web 模式儲存設定熱更新

- 檔案：`src-tauri/src/proxy/server.rs`，函式 `admin_save_config`（`:1779-1861`）。
- 在現有各段之後補（`AppState` 欄位皆已存在：`only_raw_quota_models`、`debug_logging`、`upstream`、`monitor`、`proxy_pool_manager`、`token_manager`，見 `server.rs:89-111`）：
  1. `*state.only_raw_quota_models.write().await = new_config.proxy.only_raw_quota_models;`
  2. `*state.debug_logging.write().await = new_config.proxy.debug_logging.clone();`
  3. `upstream_proxy` 段後：`state.upstream.rebuild_default_client(Some(new_config.proxy.upstream_proxy.clone())).await; state.upstream.clear_client_cache();`（`client.rs:133,164` 已有；上游多呼叫的 `utils::http::invalidate_shared_clients` 在 fork 不存在，略過）。
  4. `proxy_pool` 段後：`state.proxy_pool_manager.sync_bindings_from_config().await; state.upstream.clear_client_cache();`
  5. `state.upstream.set_user_agent_override(new_config.proxy.user_agent_override.clone()).await;`
  6. `state.monitor.set_capture_health_logs(new_config.proxy.capture_health_logs);`
  7. fork 額外（上游也漏）：`state.token_manager.update_circuit_breaker_config(new_config.circuit_breaker.clone()).await;`（桌面端 `commands/mod.rs:~505` 有做）。
  8. 上游還同步 `hub_version` 指紋（`update_hub_fingerprint`）；fork 無 `hub_version` 模組，略過。
- 測試：`admin_save_config` 依賴 `AppState` 全量建構，不易單測。建議抽成 `async fn apply_hot_reload(state: &AppState, cfg: &AppConfig)` 讓桌面端與 Web 端共用，並以最小 AppState（若現有測試輔助可用）斷言 `only_raw_quota_models` 等欄位被更新；否則以 CI 編譯＋手動 Web 模式驗證。
- 本機可測：否。

#### P8  `7fcb1a2a`／`bba1e3d6`（Issue #3737 兩半，需先實測）

- P8a（`quota.rs`）：
  - 先驗證：在 `fetch_quota_with_cache`（`quota.rs:~381`）臨時以 debug 日誌印出被丟棄的 `(name, has_quota_info)`，對本機 PRO 帳號跑一次配額刷新，確認 `gemini-3.1-pro-*` 是否以「無 quotaInfo」形式出現。若上游本來就沒回傳，則本案不成立。
  - 改法（確認後）：把 `fetch_quota_summary`（`:439`）移到模型迴圈前；迴圈對符合前綴篩選（`gemini`／`claude`／`gpt`／`image`／`imagen`，`:398-402`）的模型一律保留：`model_pct`（有 quotaInfo 才有）與 `group_pct`（用現有 `:444-510` 的群組比對邏輯抽成 `fn pick_group_bucket(name, groups) -> Option<(i32, String)>`）取較嚴者，模型級明確 0% 不被正數群組覆蓋；兩者皆無時記 100%、reset 空字串。
  - 風險：上游靠 `is_model_compliant_with_baseline`＋官方模型清單避免內部遺留項（如 `gemini-3-flash-agent`、`chat_*`）混入；fork 無此過濾，放寬 quotaInfo 門檻後這些條目可能出現在 UI／調度器。因此必須同步加白名單（沿用現有名稱前綴再加官方清單），不能只拿掉 `if let Some(quota_info)`。
  - 測試：抽出純函式 `build_model_quotas(models, groups, filter)`，覆蓋「有 quotaInfo／無 quotaInfo 取群組／兩者皆無／內部條目被濾掉／模型級 0% 不被覆蓋」。CI。
- P8b（`bba1e3d6`，P8a 確認 3.1 Pro 在清單中後才做）：`variant_mapping.rs` 新增 `SPEC_31_PRO_HIGH{id:"gemini-3.1-pro-high", thinking_budget:10001, max_output_tokens:65535}`，3.1 Pro 的 Medium／High 改用之；`SPEC_PRO_AGENT` 保留並 `#[allow(dead_code)]`；同步更新 `variant_mapping.rs:656-662,846-901,1000,1019-1086` 的期望值（共十餘處 `gemini-pro-agent`）；`claude.rs` 在選號後補 `token_manager.resolve_dynamic_model_for_account(&account_id, &mapped_model).await`（選號處約 `claude.rs:1125-1180`，與 `gemini.rs:304` 對稱）。另外 `model_mapping.rs:50,105` 的 `gemini-3.1-pro-high -> gemini-pro-agent` 映射上游未動，需另行決定。CI。
- 本機證據：`resolve_dynamic_model_for_account`（`token_manager.rs:1123`）本來就會在帳號可用模型含 `gemini-3.1-pro-high` 時改寫，故補 Claude 對稱呼叫比改名更安全，可單獨先做。

#### P9  `cae8fb9b` 第 3 項：強制 tool_choice 與 Claude thinking 衝突

- 檔案：`src-tauri/src/proxy/mappers/openai/request.rs`（`:1383-1394` 決定 mode，`:1483` 呼叫 pipeline）。
- 改法（最小範圍）：在 `align_google_request_prefix_topology(&mut inner_request)` 之前，若目標模型字串含 `claude` 且 `inner_request["toolConfig"]["functionCallingConfig"]["mode"] == "ANY"`，則移除 `inner_request["generationConfig"]["thinkingConfig"]`（`tracing::warn!` 一行）。fork 的 pipeline 函式沒有 `target_model` 參數，所以放在 mapper 內比改 pipeline 簽名小。Claude 原生協定路徑（`claude/request.rs`）fork 根本未處理 `tool_choice`，不受影響，不需動。
- 測試（CI）：Claude 模型＋`tool_choice:"required"`＋thinking 開啟 -> 結果無 `thinkingConfig`、`toolConfig` 仍為 ANY；Gemini 模型同樣輸入 -> 保留 `thinkingConfig`；`tool_choice:"auto"` -> 不動。
- 備註：此為 Anthropic 公開規則，但 Antigravity 上游的 Claude 端點是否嚴格套用未驗證；上游另有「遇衝突 400 就地移除重試」的自癒，fork 先不做。
- 本機可測：否。

#### P10  `16d31898`：Claude handler 429 外洩

- 檔案：`src-tauri/src/proxy/handlers/claude.rs`
- 改法：`handle_messages` 在 `last_status`（`:903`）旁新增 `let mut failure_statuses = FailureStatusTracker::default();`（`gemini.rs:16` 的 import 寫法可參照）。在所有設定 `last_status = status` 處（`:1383`、`:1722`）補 `failure_statuses.record(status)`；上游呼叫 `Err` 分支與全域預算逾時處補 `record(StatusCode::GATEWAY_TIMEOUT)`（fork 對應位置需讀 `claude.rs:1700-1760` 確認哪些路徑有逾時／網路錯誤）。收尾兩處（`:2039-2052`、`:2086-2099`）把 `last_status` 換成 `failure_statuses.final_status()`，保留原 403 -> 503 的特例。
- 測試（CI）：`common.rs:375-390` 已有 tracker 單測；Claude handler 為整合邏輯，建議把「最終狀態選擇」抽成純函式後測：`[429, 504] -> 504`、`[429, 429] -> 429`、`[403] -> 503`。
- 本機可測：否。

#### P11  `e18d31fc`：輕量模式重建主視窗黑屏

- 檔案：`src-tauri/src/modules/lightweight.rs`、`src/components/common/ThemeManager.tsx`
- 改法：
  1. `exit_lightweight_mode`（`lightweight.rs:67`）在 `ensure_main_window` 前記 `let already_running = app.get_webview_window("main").is_some();`，只有 `already_running` 時才 `show()/unminimize()/set_focus()`；新建視窗保持 `visible:false`，由前端在首幀後顯示。
  2. `ThemeManager.tsx:17`（`await getCurrentWindow().show()` 之後）補 `await win.unminimize().catch(()=>{}); await win.setFocus().catch(()=>{});`（fork 無 `mini` 標籤，不需要上游的 `win.label !== 'mini'` 判斷）。
  3. 風險：若前端載入失敗，新建視窗永遠不顯示。加保底：Rust 端對新建視窗啟動 `tokio::time::sleep(3s)` 後仍未 visible 則強制 `show()`。
- **實作**（`7b725dd2`，2026-11-05）：`exit_lightweight_mode` 僅立即顯示既有視窗；新建視窗由前端延後顯示並解除最小化／聚焦，後端以 3 秒計時器對仍隱藏的同一視窗保底恢復。銷毀或已顯示的視窗不由計時器再次顯示。`tools/check_lightweight_window.test.mjs` 執行實際元件初始化流程，驗證顯示順序、解除最小化失敗後仍聚焦，以及 Web 模式隔離；接入本機門禁與前端 CI。
- 驗證：TSX 部分 `npm run build` 可本機；視覺需實機（切到輕量模式再從托盤叫出，Windows 11）。Rust 部分 CI。

#### P12  `bec5c554`：warmup 先解析路由

- 檔案：`src-tauri/src/proxy/handlers/warmup.rs`（`handle_warmup`，`:81-178`）
- 改法：函式開頭 `let mapped_model = crate::proxy::common::model_mapping::resolve_model_route(&req.model, &*state.custom_mapping.read().await);`（fork 的簽名是兩參數，`model_mapping.rs:269`；上游用的 `resolve_model_route_with_effort` 在 fork 不存在）；之後 `is_claude`／`is_image` 同時判 `mapped_model` 與 `req.model`，請求體 `model` 與 `wrap_request` 第三參數、`prefer_non_stream` 判斷、日誌 `mapped_model`、`X-Mapped-Model` 皆改用 `mapped_model`。`state.custom_mapping` 為 `AppState` 欄位（`gemini.rs:189` 同樣用法）。
- 測試（CI）：`resolve_model_route("gemini-3.8-flash", {})` 回 `gemini-3.8-flash-tiered`（`model_mapping.rs:42` 的映射），具名模型不變，自訂映射優先。
- 本機可測：否。

#### P13  `aa6cd5b1` 小項：思考簽名片段查詢（GZIP）

- 檔案：`src-tauri/src/modules/proxy_db.rs`，`lookup_signature_by_thought_snippet`（`:956-970`）。
- 改法：改為 `SELECT id, thought, signature FROM thinking_records WHERE signature IS NOT NULL ORDER BY id DESC LIMIT 50`，逐筆 `unpack_thought(&bytes)`（`:54`）後 `contains(clean)`，命中即回傳；`thought` 欄位以 `Vec<u8>` 讀取。fork 的版本沒有 `normalize_and_heal_signature` 的回寫，直接回 `signature`。
- 測試（CI）：移植 `test_lookup_signature_by_thought_snippet_gzip_compressed`（`>= MIN_GZIP_THOUGHT` 的長思考，片段命中回簽名、不存在回 None）。fork 測試輔助名稱（`TestDataDir`、`save_thinking_record` 簽名）需先讀 `proxy_db.rs` 的 `thinking_sqlite_tests`。
- 本機可測：否。價值低，可併入下一個 proxy_db 相關 commit。

#### 補充：`d6974bc3`（REVIEW 已列採用候選）的精確修法（P4）

- 檔案與函式：
  1. `src-tauri/src/modules/account.rs`，`refresh_all_quotas_logic` 的 `.filter`（`:2449-2463`）：只在「`q.is_forbidden && account.validation_blocked && now < account.validation_blocked_until.unwrap_or(0)`」時跳過；`is_forbidden` 但封鎖已到期（或 `validation_blocked == false`）一律放行刷新並 `log_info("Retrying ... 重新探測")`。注意 fork 的 `validation_blocked_until` 是 `Option<i64>`（`models/account.rs:59`）。
  2. `src-tauri/src/proxy/token_manager.rs`，`load_single_account` 的「Block expired」分支（`:557-575`）：在記憶體 JSON 與 `update_account_json` 閉包兩處都加 `quota.is_forbidden = false`（`account.get_mut("quota").and_then(|v| v.as_object_mut())`）。
  3. 現況成因確認：fork 的 `is_forbidden` 寫入點有兩處——配額抓取遇 403（`account.rs:2367`，直接存回）與 `mark_account_forbidden`（`account.rs:2096-2125`，同時 `proxy_disabled = true`）；`token_manager.rs:465-476` 把 `is_forbidden` 視為停用。因此清除 `is_forbidden` 只解除「刷新被跳過」，不會自動恢復 `proxy_disabled`；是否一併清除需另行決定（建議不清，由成功刷新後使用者／既有恢復邏輯處理）。
- 測試（CI）：把 filter 抽成 `fn should_skip_forbidden_in_batch_refresh(account: &Account, now: i64) -> bool` 後單測：封鎖中跳過、已到期放行、`validation_blocked=false` 但 `is_forbidden=true` 放行。擴充 `token_manager.rs:~4560` 既有「expired 清除」測試，斷言 `updated["quota"]["is_forbidden"] == false`。
- 本機可測：否。本機目前無任何帳號處於封鎖狀態（4 個帳號 `is_forbidden=0`、`validation_blocked=0`），無法重現，修前先靠 fake clock 單測。

---

### 附：未採用但可能被問到的點

- `e933f63d`／`a58bd81d` 與匯入路徑限制：`ANTIGRAVITY_DB_IMPORT_DIR` 只約束 `admin_import_custom_db`（`server.rs:3295-3301`）。批次匯入 API 收 JSON 的 `{email, refresh_token}`，不碰路徑，所以在 API 層面不衝突；真正的衝突點是 CLI `import <file>` 會讀取任意路徑並在旁邊寫 `-backup`，以及批次匯入把大量 refresh token 透過管理端點寫入（需維持現有管理端鑑權）。若日後採用，CLI 與遠端路由必須分開，遠端不得接受路徑參數。
- `61c81822` 與 `74f3a9fd`、`158e8e9b` 三筆的提交說明皆自述為「AI 靜態審計發現、未經生產驗證」；`aa6cd5b1`、`f86c2485` 同為 AI 協作產物。採用時請保留這項風險註記，先寫能重現缺陷的失敗測試再改碼。
- 本機證據的限制：4 個帳號、5 筆日誌，只能證明「程式碼缺陷存在」與「某些症狀吻合」（P8），不能證明「已發生」。

---

## 0. 2026-10-21 `v4.9.8` release 逐批覆核

- **範圍與界線**：仍只覆核 `b601f5e7375343343922ccab5e50653bc3450c3b..9f8e4f24d61b33fa80b8078d104c942752a5fa0b` 的 release commit；首個歷史批次閱讀 12 個實際 patch（merge 一律以第一父差異計），其後批次已完成全部 162 筆覆核；沒有移植任何產品碼。完整 SHA、檔案清單、第一父基底與可重現 patch blob SHA-1 保存於 `checkpoint-tailwind4-braces/upstream-v498-release-review/coverage.json`。
- **coverage 校正**：舊 ledger 的 15 個 exact 映射有兩筆誤算：`443a162…` 是含 rate-limit ceil／token manager／P2C spillover 的 combined merge，不是 PR #3662 head；`1ef91e8…` 是 beta.7 release metadata，不是 PR #3687。兩者改為本批實讀。PR #3687 正確映射為 `4f3e1f90168f57179c30a9e9dd0e272ecd093161`（saved patch-id `9fbba6d4e52dd8869a3f23e6b27549e4cdf9b2d5`），判定仍為延後，僅表示已審閱，不表示採用。
- **目前 coverage（本輪候選）**：148 筆實讀、14 筆既有 exact-patch 映射，合計 **162/162**；`v4.9.8` 的每一筆 release commit 均已有實讀判讀或精準同 patch 映射。下方逐批舊計數是歷史停點，保留其可重現證據，不能取代此總結。
- **目前 tickets（本輪候選）**：PR #3708／#3714 與 Issue #3709／#3710／#3711／#3713／#3715–#3720 共 12 項均已逐項判讀。此處的「reviewed」只代表治理覆核，**不表示產品採用、合併或已修復**；未實作候選、延後與既有缺口仍明列於各表。

| SHA | 判定 | 實際 patch／fork 差異與重新開案條件 |
|---|---|---|
| `443a1627623b6c5138e1162f02c2f2e09c7d7757` | 延後 | 第一父 patch 跨 Claude/Gemini/OpenAI handler、rate limit、token manager 與設定；加入毫秒 ceil、P2C spillover。fork 沒有對等多帳號排程契約。需 fake-clock、in-flight spillover、帳號隔離／不重試 fixture。 |
| `1ef91e8240963e05ccec1ea03ece8452ecfd50c0` | 拒絕 | beta.7 release/version、lockfile、Tauri 設定與 UI metadata；非 fork release packet。僅在 owner 獨立 release packet 重開。 |
| `60311656b99bfdfcaf0ecd155a40090907eed888` | 延後 | Claude compaction 的 signature clear 與 thinking sentinel；fork 的 session/thinking lifecycle 自訂。需 Claude/Gemini compaction continuation、cache-clear、signature-isolation fixture。 |
| `0936a9b1979079f57c7d91a6bfce26d614a79b06` | 延後 | 實驗性 global compaction/signature strip、server/config/UI 串接；不能以靜態相似採用。需多協定 compaction、false-positive fold marker、signature race 與設定持久化驗收。 |
| `06f280c73b1c38255ed63fd6221c6ccd4c84085e` | 延後 | #3615 merge 第一父 patch 涵蓋 Cowork estimator、DB、session/signature lifecycle 及 compaction；需完整 client-visible lifecycle state-machine acceptance。 |
| `4a8b5589025f5a58cd9fccb4d5c4ce3c4df9555e` | 拒絕 | beta.1 release/version metadata；只由獨立 owner release packet 評估。 |
| `86faa82a68c4adf8484c75aa6bd6587cde75e580` | 延後 | fork 實際支援 en、zh-TW 與同一批非 zh locale；但上游 `AgentSettings` 路徑不存在，且 fork 必須維持所有 `zh-* → zh-TW`。需先映射 AgentSettings/Dashboard keys，排除簡中又不產生 fallback regression，並跑 locale build／渲染 warning 驗收。 |
| `d5f5dc47d3d28e436c38103ee80a36ac834e1161` | 延後 | #3618 merge 第一父差異即前列 `86faa…` 的具體 AgentSettings/Dashboard localization patch；fork 的非 zh locale 本來就存在，不能以「多語不適用」拒絕。條件同前列 key/path、zh-TW migration 與渲染驗收。 |
| `635f7b37798e215e2d897d8a6f3be8f9aae97812` | 拒絕 | beta.2 release/version metadata；只由獨立 owner release packet 評估。 |
| `5dd6958ac06d1fd53fe97ef8047f2140d05dc4d6` | 延後 | i18n rapid-toggle 的 persistence queue／rollback，與 fork config store 的多語意義耦合。需 rapid toggle、failure/retry、waiter-order UI fixture。 |
| `12e74b95e871c614ea5f17728d1a7313b3e7bcfa` | 延後 | queue waiter／BCP47 normalization follow-up；依賴未採用的 rapid-toggle 改動。條件同前列 fixture。 |
| `6621a9490f2a6f9365d56f1504c6903bb8ceb1bd` | 監看 | #3620 merge 第一父差異即前列 rapid-switch patch；無獨立可採用內容。條件同前列 fixture。 |

### 0.1 第三批：stream lifecycle／model catalog 12 commits

| SHA | 判定 | 實際 patch／fork 差異與重新開案條件 |
|---|---|---|
| `2312b9119c60d437e16111199622772692c144ab` | 拒絕 | beta.3 release/version metadata；只由獨立 owner release packet 評估。 |
| `9645ef9119a6aeb3be6227ff7d3061311ebdc284` | 延後 | Claude SSE 改為 3s heartbeat／45s idle，並改 error/retry/frame 收尾；fork 仍有 20s／100s 契約。需 no-content、thinking-only、content-emitted interruption fixture。 |
| `885c68b2cffe53d96221cf3c3574f376cb39b19a` | 延後 | Claude/OpenAI first-chunk peek、請求預算與輪替變更；fork 有不同 120/300s 路徑。需 fake heartbeat、timeout、rotation、cross-protocol retry-budget fixture。 |
| `0ba72459e1248826429b10479c1e52e418713a19` | 延後 | 以新 shared stream lifecycle 重寫兩個 streaming adapter；fork 無此 state machine。需 SSE frame ordering、尾端 buffer、first error、thinking interruption 與 session isolation acceptance。 |
| `2427cd13ecbb94e442609ac053c57452cdcad0c2` | 延後 | trailing-signature block/index 修補依賴未採 lifecycle；需 signature-only、signature→tool/text、normal-stop frame-order fixture。 |
| `58e145ef61ea2ff06a223a3741403cbc9f19072d` | 延後 | 180/180/45 三階段 timeout state machine 依賴未採 lifecycle，與 fork timeout 不同。需 fake-clock TTFT／thinking-transition／steady-stream／heartbeat fixture。 |
| `134cb0d3d5fc833ca65d587d923e1349658d6668` | 延後 | OpenAI transition timeout/probe 依賴同一 state machine。需 thinking→tool/content transition 的 idle 與 terminal-frame fixture。 |
| `9bdcb06abc817d90aa8da2d54462b9bdf6f95db6` | 延後 | timeout config/UI 暴露未採 lifecycle，且 patch 含簡中；fork 必須維持 `zh-* → zh-TW`。需 config migration/default/env/UI persistence 與 fake-clock acceptance。 |
| `f0248cd06cce4c9b083a7fa9f78b69e170a14656` | 延後 | 是未採 timeout settings 的九語文案 follow-up；fork 支援這些 locale，但需先決定 source keys。採用 `9bd…` 後才以 locale-key completeness build 重開。 |
| `c278086a88ae881d1501b2bc7c7f7272a8653f35` | 監看 | #3622 merge 第一父差異彙整本批已分別覆核的 lifecycle patches；merge 標題不當採用證明。 |
| `0412bbf91be29a93f3e1289e7a01180e4459b5c8` | 延後 | 動態 model catalog／alias 移除跨 model specs、CLI/OpenCode sync；靜態名稱不能證明 429 根因。需 offline discovery、alias canonicalization、stale-model suppression 與相容性 fixture。 |
| `35e127539c5f9b41c54c86f373fc7edb8213bd33` | 拒絕 | beta.4 release/version metadata；只由獨立 owner release packet 評估。 |

### 0.2 第四批：stream 透明錯誤／token stats／403 重新探測 12 commits

| SHA | 判定 | 實際 patch／fork 差異與重新開案條件 |
|---|---|---|
| `9901c3979f418540cae6a6505161edeff46661ef` | 延後 | 改為透明傳遞中途 stream error、取消假收尾；fork error/frame 契約不同且依賴未採 lifecycle。需 Claude/OpenAI no-content、thinking-only、content interruption 的 SDK retry/frame fixture。 |
| `a6135ddcf1da81406b10c55d8deaaedb05c607d8` | 延後 | 將 steady-stream timeout 改 120s，假設上游 lifecycle phase；需 fake-clock large-output、heartbeat、cancel 驗收。 |
| `eeb64f01d6f508eaeec71c74fb824c6c99b73594` | 延後 | 將未採 lifecycle timeout 暴露至 OpenAI/UI/locale，且含簡中。需先有 lifecycle、config migration/env/UI persistence 與 zh-TW mapping acceptance。 |
| `8d2c4ae58bf3325fbbb1571b9c4d3156f859dba3` | 監看 | #3625 merge 第一父差異匯集已分別覆核的 lifecycle/config patches；merge 非採用證明。 |
| `d99198be01fec82264ce8add1f3a12010969c1d8` | 延後 | 改帳號輪替、outer timeout、error mapping 與 test dependency；fork selection safety 自訂。需 multi-account fake-clock、sticky escape、504/overloaded、無重複 request fixture。 |
| `7baff3d198e817efd452ab9d96e30ed9551b4d70` | 監看 | #3628 merge 第一父差異即前列 `d991…`；無獨立採用。 |
| `d8b6e3f90ee8cbd4700c75c876c6998b9f8537f8` | 拒絕 | 上游移除 model-turn inert user padding；fork 已保留並驗證 `.` 防禦。除非真 provider 契約證明無效且有替代 security regression，否則不移除。 |
| `1e4c8adfa899a4eebb08e0ff505b45a8fc9d75fa` | 拒絕 | beta.5 release/version metadata；只由獨立 owner release packet 評估。 |
| `eeb477542cbe7d4711b8bf983746911fbd3f717e` | 延後 | token stats 新增 all-time aggregation、91-day heatmap、pricing storage/UI；fork 有既有統計頁但無此 DB／隱私／價格契約。需 bounded SQLite、pricing persistence、responsive UI acceptance。 |
| `a7fbdb6c107194ec8089a38638f900e13e7e6b5d` | 延後 | token stats review follow-up，仍依賴未採 dashboard，並帶簡中。先有 source dashboard contract 才重開。 |
| `2d706ad412952976c5e76fe891929766f9786d69` | 監看 | #3616 merge 第一父差異匯集上述 token stats patch；無獨立採用。 |
| `d6974bc3b9a37477c9d1d4aa9906c24cefffc288` | 採用候選 | fork 有相同 `validation_blocked` 到期與 `is_forbidden` 路徑，可能讓過期 403 永久自鎖。另立帳號狀態批次，以 fake clock 證明到期只重探一次／清除 forbidden，且手動／proxy disable 不被放行。 |

### 0.3 第五批：validation URL／UI motion／stream retry 12 commits

| SHA | 判定 | 實際 patch／fork 差異與重新開案條件 |
|---|---|---|
| `6e562cdb6b8b32c9978d8588cd33a18bc439dff3` | 採用候選 | fork 已持久化 `validation_url`，但 proxy `AccountResponse` 三個構造點未輸出，前端只能解析 reason fallback。需獨立 local-API/UI 批次，驗證 active URL、expiry 清除與無 stale URL。 |
| `35bbbe0744a94f05cb7e9c79ba5bf19d931e3455` | 拒絕 | beta.6 release/version metadata；只由獨立 owner release packet 評估。 |
| `9a4dbacea31db92ad91f7b17aed9d071e44f7cee` | 延後 | Dashboard/account card 加 motion hover/tap；需 reduced-motion、keyboard、touch 與 desktop render acceptance。 |
| `593adec49c1a64d3f2453d9770d5c3ca0f5dc04a` | 延後 | 七個 stateful pages 加入場動效；需 reduced-motion、focus navigation、route transition、低階桌面效能驗收。 |
| `1a2a5cb8281c5856c1cbd3ccc03f0be207af5759` | 延後 | Dashboard GPU/container follow-up 依賴未採 animation design；條件同前列 route/performance acceptance。 |
| `890fa062592be6bf02b92776029a58417532f6e4` | 監看 | #3636 merge 第一父差異彙集已分別覆核 UI patches；merge 非採用證明。 |
| `73f5512bd05879b9d870ceaae59fee36597871ec` | 拒絕 | 上游 stream 診斷文檔假設未採 lifecycle，且不符合 fork 證據治理格式；僅在 fork 委託同類調查時重開。 |
| `ca9a523d3e677698df1321cc7da07450cb51a818` | 延後 | stream propagation/error-code 改寫經 absent lifecycle；需各協定中途錯誤、retry、無 synthetic terminal frame fixture。 |
| `5dff7b5f459ecc6605b873a8189fc55c42882df7` | 延後 | adaptive peek/retry/header 與 function-response reminder folding 改帳號選擇、Gemini tool-turn；需 fake transport／tool-sequence fixture。 |
| `31495efa88fcfd228a4f791bac75482116fd97d5` | 監看 | #3634 merge 第一父差異彙集本批 stream/docs patches；待獨立協定設計採用後才重開。 |
| `0eb3337c41d60685f31f833d22a5ad903d2699f0` | 延後 | token-stats persistence/ranges/cost UI 依賴未採 dashboard，且含簡中；需 bounded storage/aggregation 與 zh-TW UI acceptance。 |
| `224040fa23f9f9101510477bfe91d7b027dcb29c` | 延後（第十四批完成 component 覆核） | 除 beta.7 metadata 外，`integration.rs` 將熱切換從 `is_ide && running` 反轉為 `!is_ide && running`：IDE 改為完整關閉→寫 SQLite→重啟，Standalone 改為先寫 Keyring→殺 language_server→best-effort 補寫。fork 仍以 IDE 熱切換、Classic 完整重啟；未驗證其 target resolution、Keyring/SQLite source、supervisor 與 credential-write/restart order 契約，故不採碼。 |

### 0.4 第六批：model quota／retry／compaction／padding 12 commits

| SHA | 判定 | 實際 patch／fork 差異與重新開案條件 |
|---|---|---|
| `61fc48558816c740cb1662690b5683040c27ea4d` | 延後 | `token_manager.rs` 將 reset lock 綁定至指定模型且僅接受該模型 0% quota；fork 仍採帳號級 `get_quota_reset_time`。需 fake-clock 證明多模型 429 不會誤鎖、真 0% 會精確鎖定，且無跨帳號污染。 |
| `29e65fd36a68df165a4f3dd8e056dd0c2f59013a` | 延後 | `handlers/common.rs` 在多帳號第一輪以 <=2.5s GraceRetry 取代 50ms 輪替，`token_manager.rs` 為 image scheduler 加冷卻等待重選；fork 已有不同 GraceRetry／image selection 路徑。需 fake-clock、deadline、池耗盡與一次 grace 消耗 fixture。 |
| `5c7998c8bde25924d74511f023c09530748aea61` | 延後 | 以 per-model quota 改 P2C、preferred/sticky/60 秒 session fallback；fork已有 capability filter／session binding，但 selection 順序與相容契約不同。需 sticky escape、preferred override、0% metadata 缺失與無重複 request acceptance。 |
| `1fea3bd799f20d212b5a67225b2c418b6ff59868` | 拒絕目前 patch | 上游 Claude Cowork deep-compact 延長 lease／掃描五訊息／擴充命令；fork使用不同的 Layer-3 XML summary compression，沒有對等 lease/continuation state。僅在 owner 要求統一 compaction lifecycle 並有 continuation／cache／signature fixture 時重開。 |
| `9d652296a3dd9881676c92b6eb8b991c76c3ea8b` | 延後 | 將 `weekly_reset_time` 與 EDF 加入 token selection；patch 寫入 `bucket_id`／`reset_time`，測試 payload 卻為 `bucketId`／`resetTime`，provider 資料契約未證實。需真實遮罩 quota fixture、fake clock、週/5h bucket 區分與 fairness acceptance。 |
| `8cddf33eaf5d14b161f7701ad718cd9825938a06` | 已存在 | 上游把 fallback `ok go on` 改為 `.`；fork `mappers/common_utils.rs:1619` 已是惰性 `.`，並有 `test_transit_defense_fallback_text_is_inert_protocol_padding`。保留既有 security regression，不重複移植。 |
| `f7f784e30ff7e642117ec98faa75ad39875c0492` | 監看 | #3640 merge 的第一父差異與 `61fc…` 相同；不因 merge 再次採用，條件同模型級 reset fake-clock fixture。 |
| `21a1cca7b2ed598bbde98149e47a394952bdcf90` | 監看 | #3641 merge 納入 micro-gap GraceRetry/image cooldown；fork retry policy 不同，條件同 `29e65…` 的 deadline／pool fixture。 |
| `336d31163d4a19a88e55b493b65db3d4579f7c9c` | 監看 | #3642 merge 納入 per-model quota session switch；條件同 `5c799…` 的 session/selection acceptance。 |
| `0973ad98762ad6655727e2f2d0f2b975b28d16c1` | 拒絕目前 patch | 僅修正未採 #3639 測試將 model quota key 正規化；不在未採產品行為上移植測試。採用父功能時一併重開。 |
| `befe6225800823d8b28e45338213597fbb47db50` | 監看 | #3644 merge 納入未採 Cowork compact patch；無獨立可採用內容，條件同 `1fea…` 的 lifecycle 重新設計。 |
| `55f774e84d249893b55f8e3fb3eec675e8f190ff` | 監看 | #3645 merge 納入 weekly EDF；無獨立可採用內容，條件同 `9d652…` 的 provider quota schema 與 fairness fixture。 |

### 0.5 第七批：quota compatibility／model route／HTTP API／transport 12 commits

| SHA | 判定 | 實際 patch／fork 差異與重新開案條件 |
|---|---|---|
| `b0fd10c15848bf19726cb560f21c7e22971c4ca8` | 拒絕目前 patch | 只修未採 weekly EDF／Cowork compact 的 camelCase quota 欄位與測試編譯；不在未採 scheduler/compaction 行為上移植相容修補。若採用父設計，連同 provider-shaped quota fixture 一併重開。 |
| `aa84203026fa5e7b059c3ed9a3e9a438653c4b3d` | 已存在 | #3649 merge 第一父 patch SHA-1 `65312707…` 與第六批 `8cddf…` 精確相同；fork 已有 inert `.` padding 與 focused regression，引用既有證據，不重複採用。 |
| `f719d242779d73d817c70ac8426e123614381741` | 延後 | 讓 route-with-effort 將 public tier alias 再映射為 physical upstream ID（如 `gemini-pro-agent`）；fork model mapping 路由不同，需 custom mapping 優先、effort alias、實際 upstream 400/capability fixture。 |
| `31cc4f4306351571f8efc49ff794506b84b5495f` | 延後 | Claude Code 偵測後關閉 usage scaling，改 client 95% auto-compact 的可見 token 壓力；fork仍有自身 scaling/Layer-3 壓縮路徑。需 Code/Cowork/一般 chat classifier 與 compaction-threshold acceptance。 |
| `169f144a0d3b11d2cfb4fa5ce111d1e32afcf1b0` | 拒絕目前 patch | 將未採 Cowork immunity lease 60 秒延長至 90 秒，並推薦固定 Claude Code 版本；fork無同一 lease state machine，且版本建議不能取代 transport 驗證。 |
| `658cfa825b4d8424d4c8cd60449008b414d2deff` | 拒絕 | 新 Windows build/release workflow 要求 `contents: write`、動態改 Tauri config、以浮動 Action ref／`npm install` 發布 prerelease；不符合 fork 的 immutable pin/release 治理。 |
| `23b571cf6f8df979b4683575332cffbf6199bf17` | 延後 | 混合 HTTP AccountResponse validation URL、storage auto-create、CLI sync、靜默啟動與 admin hot-sync 七模組；fork確實缺 API validation fields，但必須拆出最小 local API/UI／expiry／storage migration 批次，不能整包採用。 |
| `15f4bc938ecfa0286097ec6246a3d1583bc683a7` | 延後（第十五批完成 component 覆核） | 39 檔 beta.8 已逐類覆核：release metadata 拒絕；commands/device/http/token-manager 僅格式跟隨；其餘 reasoning-token 資料鏈、`thinkingBudget=0`、dashboard/pricing 與 1,452 locale key 均因 fork 契約不符而延後。詳見第十五批；不採產品碼。 |
| `cb6366d8f717ace2f52b069eaef6b9f5150f7047` | 拒絕 | beta.9 release/version metadata；僅由獨立 owner release packet 評估。 |
| `cfea6e8d974635a93b78b07e63b196566dbba11d` | 延後 | AccountCard/Table 於 weekly view 同時堆疊 5H 與週 quota pills；fork UI/layout、可及性與小螢幕契約需獨立 visual/responsive acceptance。 |
| `b08b17276b63aeb54ef3de19b13882ec3445861b` | 拒絕目前 patch | changelog 僅敘述未採 weekly stacked UI；待來源 UI 設計採用後才更新 fork release notes。 |
| `7de745127c6e3bddff2bac3356a1d3dd1868998c` | 延後 | endpoint health cooldown、5 秒 connect timeout 與 fallback reorder 改變 internal endpoint retry 行為；fork仍有其 endpoint chain。需 fake transport 驗證 4xx/429/5xx、cooldown expiry、全端點失敗與無跨帳號污染。 |

### 0.6 第八批：physical model／internal warmup／endpoint health／model catalog 12 commits

| SHA | 判定 | 實際 patch／fork 差異與重新開案條件 |
|---|---|---|
| `f97fae822439623ab8af8bfd760e3d4538fdd217` | 拒絕目前 patch | changelog 僅敘述未採用的 endpoint-health tracker；待來源實作有獨立 acceptance 才更新 release notes。 |
| `8db23c3ef110359678820cbd8c83ac911a1c1ea4` | 延後 | 跨三協定／warmup 增加 `X-Upstream-Model`、SSE/JSON `modelVersion` 擷取、`request_logs` migration 與 Monitor UI。fork缺同一資料保存／header 信任／隱私契約；需 migration/rollback、stream/non-stream/header 衝突、redaction 與 DB failure fixture。 |
| `1600640a5d746ec8c293a8be128db647afaa4c66` | 拒絕目前 patch | changelog 僅記錄前列 physical-model visibility；來源未採用前不帶入 fork release notes。 |
| `278d4273173e49c21ed1abcc29f026c48bb5865d` | 已存在（較強替代） | 上游僅以 TCP loopback 保護 internal warmup；fork現有 capability middleware 另要求 process-local secret、拒絕 duplicate/missing header，且在 CORS／authOff／stopped 前執行。保留 fork 較強的 tunnel-safe 契約。 |
| `1b1a96ebae589870b1e4d475f5e437a1aec3a61b` | 已存在（較強替代） | 只格式化前列 loopback guard；fork已不採其 TCP-only 設計，維持 credentialed loopback guard 的既有 regression。 |
| `f83c1f06ff17517b1976da5b2c2b4b4b2828c762` | 已存在（較強替代） | 上游在 authOff 前拒絕非 loopback，但仍把 loopback 當身分；fork已覆蓋外部／forged header／OPTIONS／stopped，並加不可猜 process-local credential。 |
| `95b7300a52a094bc7d45efaa2dbd61eaa20d4975` | 延後 | 將所有 host 的 endpoint-health 全域共享，並把 quota/project resolve 壓至 3/5 秒；會改變 fork 的 quota、project 與 retry timeout/冷卻選擇。需 fake transport 覆核 host normalization、4xx/429/5xx、跨帳號隔離、timeout 與 recovery。 |
| `1ecfa28d36c53aa90e335e75ae60a232c962e47c` | 延後（第十六批完成 component 覆核） | beta.10 的 39 檔已分為 metadata、response-header log/export、quota authority/account surfaces、dashboard/a11y 與 locale；無任一類可隨 release 採用。詳見第十六批；不採產品碼。 |
| `f57d48c0528a872d48820d96b535c7c9c9c02ee1` | 拒絕 | 實際僅 10 個 version/changelog/lock/Tauri/UI metadata 檔；只由獨立 owner release packet 評估。 |
| `c44d96b02bb794ce012dfde97d21100a564609fe` | 延後 | 動態 deprecated-model rules、Gemini 4 Argon、token selection 與 UI catalog 同時移除／重映舊模型。需遮罩 provider catalog snapshot、custom alias precedence、capability/400、cold-start 與 stale-model suppression fixture。 |
| `1b419043a3d67784e5e4adb046cab3c212a575bb` | 延後 | 三協定、endpoint client 與 Monitor UI 增加多端點 TTFT/fallback timeline，會暴露 endpoint URL／重定義 timing。需 fake transport 的 fallback ordering、timeout/error redaction、stream/non-stream timeline 與 responsive/a11y fixture。 |
| `e57e5fae2cc07704dbeb1582ac868c0f05c9b8d1` | 拒絕 | 實際僅 10 個 version/changelog/lock/Tauri/UI metadata 檔；只由獨立 owner release packet 評估。 |

### 0.7 第九批：release isolation／monitor UI／quota scheduler／fallback telemetry 12 commits

| SHA | 判定 | 實際 patch／fork 差異與重新開案條件 |
|---|---|---|
| `3e186e91e74aebf787a1d037ba4c95928526bb74` | 拒絕 | build workflow 改 tag trigger/release-action 條件，但 fork 的 owner release 以 immutable pin、獨立 workflow 與已驗證簽章治理為準；不能移植浮動 `@v1` release-action 的競態修補。 |
| `3a9919da370c39e57a9571c83a8f1259871e8291` | 延後 | Dashboard 卡片 theme、Monitor endpoint timeline 與 locale 同時變動；需 dark/light、endpoint timeline、keyboard/reduced-motion 與小螢幕 visual acceptance。 |
| `5a373b1b80bdf27fd4cec274bf453113d1da0c45` | 延後 | 重寫 ProxyMonitor 欄位拖曳／寬度 state；fork UI layout 契約不同。需 mouse/touch drag、keyboard resize、long-text truncation 與 persistence fixture。 |
| `21863d5a3c3c5200d4491195130ce41e349d1046` | 拒絕 | 實際僅 10 個 beta.1 version/changelog/lock/Tauri/UI metadata 檔；只由 owner release packet 評估。 |
| `b00898720e88ed1f21810e15bbc99509ddf8f739` | 拒絕 | release workflow 僅手動發布並複製空格檔名為點號；仍依 upstream 浮動 release action／asset 命名假設，不符合 fork immutable release 治理。 |
| `1ead6ff609790d3e31843a7406b2b9582f09afe0` | 延後（既有 #3666 來源） | 第一父 patch 為已審 PR #3666 scheduler/account atomicity 與 stream terminal triad；沿用既有 deferred 結論，需低 quota EDF/P2C、account/index atomicity、content/tool-after-error 與 idle-timeout fixtures。 |
| `3565de5be8c9fbdc220925deda3790279c0c5ac6` | 延後 | beta.2 除 metadata 外，改 `available_models`、tier stripping、dynamic forwarding、model specs 與 token selection；需遮罩 provider model catalog、cold-start、alias/tier mapping、quota capability 與 no-false-429 acceptance。 |
| `411f1a75183f5cb636103fdd8a0b1ead02c8b723` | 延後 | 三協定 non-stream TTFT、upstream error body 與 Monitor timeline 同步改動；需 fake transport 覆核 header/body timing、fallback、error redaction、stream/non-stream UI semantics。 |
| `5509f006c557a947ea05fafc474625d14998a054` | 拒絕 | 實際僅 10 個 beta.3 version/changelog/lock/Tauri/UI metadata 檔；只由 owner release packet 評估。 |
| `80676eafa286c19c5801591f01ecf9fa6565df8b` | 拒絕目前 patch | 修補的是未採 fallback-attempt telemetry 路徑的 Rust ownership/placeholder；fork現有 client/handler 與 error redaction 契約不同，不單獨移植。 |
| `e4924573f1f7338aafbb0a813f2271ff85d91e52` | 延後 | realtime monitor summary 開始保留完整 response headers；須先決定 response-header storage/redaction，並以 SSE live update、敏感 header 不外洩、TTFT 同步 fixture 驗收。 |
| `51b63fb4c920d7315c1f16e5b0ce47b88d658030` | 拒絕 | 實際僅 10 個 beta.4 version/changelog/lock/Tauri/UI metadata 檔；只由 owner release packet 評估。 |

### 0.8 第十批：Responses 相容、endpoint/retry、warmup 與 token stats 12 commits

| SHA | 判定 | 實際 patch／fork 差異與重新開案條件 |
|---|---|---|
| `b81f08d6cc175a70b3a8032e3847a03b74f7a5f9` | 採用候選（限縮） | 修正 Responses `input` array 角色與 string input；fork 完整 converter 可保留結構化 array，但 chat-completions Responses 相容路徑仍手動將 array 壓成單一 user string，converter 又丟棄 string。另立最小 patch 使相容路徑重用完整 converter 並補 string 支援；raw schema gate 必須在轉換前，其他 `Value` 不放行。需 multi-turn role、instructions-only、string、tool output 與 Gemini role mapping fixture。 |
| `2f7641a68e90a2a45e5507903d127bac2d698d53` | 監看（相同 patch） | #3672 merge 的第一父 patch blob 與前列 `b81f08d…` 同為 `3d02ee…`；不重複採用，沿用「相容路徑重用完整 converter 加 string 支援、schema gate 前置且不放行其他 Value」的限縮候選與 multi-turn/instructions/string/tool-output/Gemini fixture。 |
| `c7293de1d1c348bc7e877d6ce2e08626731c07e4` | 延後 | beta.5 除版本檔外，改 Hub UA、Argon model catalog 與 `thinkingBudget` floor；fork 的 endpoint identity 與 inbound thinking policy 已不同，沒有可公開的 provider capability／400 契約可證明偽裝 UA 或 1024 clamp 正確。需遮罩 catalog、UA request、0/32/1024 budget 與 400 fallback fixture。 |
| `8459833238869d58d5f0ecc1ff9de6beabd354d1` | 延後 | 將 quota/project endpoints 改 Daily→Prod→Sandbox、request-level 429 擴為全池輪替，並改 index/entity state；fork維持 Sandbox-first、二輪 grace retry 與 on-disk disabled safety checks。需 fake transport 的地域 400、429 pool exhaustion、cooldown、index/entity drift 與跨帳號隔離 fixture。 |
| `56f14ba0f0ec30de4dab3a76699fbcf83f5bbfa8` | 延後 | 再把同一 endpoint 順序與 client retry 改為 Prod-first；與 fork Sandbox-first 健康／fallback 契約相衝，不能以標題或上游測試取代實際 provider timing 證據。需同前列 endpoint ordering、timeout、region 與 recovery fixture。 |
| `f397b2cedeab1dd650666f2e5dd53b6c9b4f4070` | 延後 | 移除 Claude 模型 `[1m]` suffix、重寫 Fable alias，並合併 client `anthropic-beta` headers；fork mapper/Claude header policy 含自訂 alias 與 provider identity。需 alias matrix、malformed bracket、allowlisted beta header、1M context request fixture，才可拆件採用。 |
| `d66bb273db9e101a4dfc68e1a5a9a1c4117e7f20` | 延後（需設計） | patch 不只同步 UI index，還移除 `summary.disabled/proxy_disabled` 的強制停用、以 entity 覆寫 index，並吞掉 `save_index` 錯誤；fork不能照抄，否則 entity/index 矛盾或寫入失敗可能放行手動停用帳號。需先定義 fail-closed entity/index 權威與原子寫入契約，再以 disabled/proxy-disabled、reload、並行 manual disable、讀寫失敗 fixture 驗收。 |
| `00eb21f462731901be4c066d320ad42f2da9fb41` | 延後 | 將 endpoints 改回 Daily→Sandbox→Prod，並在首輪全池 429 後 fail-fast；fork目前保留 second-round grace retry，這是不同 client latency／公平性取捨。需 pool-size 1/N、explicit Retry-After、request-level 429、取消與 user-visible error fixture。 |
| `1a4cb5ddfae382052690707bfc21d5473b70fcd2` | 監看（合併彙整） | #3680 merge 的第一父 patch 彙整本批 endpoint、429、account-state 與 Claude changes；上述每個實際來源均已逐筆判讀，merge 不產生獨立採用結論。 |
| `386fa87e54323a9ff6b33b79ce3b9b0df4494b3c` | 拒絕 | 實際僅 10 個 beta.6 version/changelog/lock/Tauri/UI metadata 檔；只由獨立 owner release packet 評估。 |
| `ad3b25c23f6e51ccf618a57839b611e9e5d17851` | 延後（安全邊界） | 新增 Tauri command 以 loopback POST 將 access token 送入 `/internal/warmup`，並把結果／帳號資訊寫入 Monitor/UI。fork的既定 internal warmup 方向要求 capability credential、header stripping 與 CORS/authOff/stopped 拒絕；不能引入只信任 `127.0.0.1` 的直接 token path。需 credentialed local client、wrong/missing secret、redirect/header non-leak、retired-model 與 log-redaction fixture。 |
| `51b4069fb9b18e86ab38cf1c6c53731385928d0c` | 延後 | 新增 user-token usage SQL aggregation、IP exposure、ranking command 與 dashboard/modal；fork沒有相同 token analytics 的資料保留、授權與 migration 契約。需 scoped authorization、retention/redaction、SQLite migration/rollback、time-range/empty data 與 a11y UI fixture。 |

### 0.9 第十一批：Hub、schema、tool 名稱、模型、配額、sanitizer、monitor、CLI 與帳號 12 commits

| SHA | 判定 | 實際 patch／fork 差異與重新開案條件 |
|---|---|---|
| `250559d94e97af51840da5d92ffd3a40be24a625` | 拒絕目前 patch | 將 Hub 指紋版本／client label 改為可由設定或遠端 YAML 動態覆寫；fork 既有 UA floor，但沒有簽章來源、allowlist 或隱私 egress 契約。不得以任意 custom version／CL 偽裝 provider fingerprint。僅在固定 trust origin、簽章／版本與 label 綁定、opt-in、失敗不出網與快取 fixture 的獨立設計重開。 |
| `a01fc35f51c39aa4edaf1cbe7fc19c20f1d5fcf3` | 拒絕目前 patch | 將 schema recursion 10 提至 64，並在超限時改成 string／以無界 heap walk 補裸 array；這會靜默改工具語意，且與 fork strict schema 候選的 typed depth/cycle/resource error 相衝。需 fail-closed、depth-32/ref-cycle/source-unchanged fixture 才可另案。 |
| `96edbf5ab6af228b7504b06ffca23ec4685de7cc` | 拒絕目前 patch | 跨三協定將 unknown tool 名稱以單一宣告工具或十輪歷史「自癒」，並把 orphan response 降成文字；fork tool turn／signature store 以 name/id 關聯，不能合成 invocation 或掩蓋 receipt 錯誤。僅有可驗證 call-id mapping 的 typed local error 設計，及 unknown/duplicate/collision/truncated-history fixture 才重開。 |
| `ec5f7cb843bbbfd9993285dadd9fc99d4488ef21` | 延後 | `/v1/models` 擴出 quota、tier 派生裸模型與 custom mapping metadata；會改 API 相容、路由與帳號能力曝露。fork已有 model specs／server route，但沒有 merge precedence 或 metadata privacy 契約。需 catalog snapshot、alias/tier conflict、multi-account、legacy `/v1/models` fixture。 |
| `95d84869b036ae2f63d9bfac5bd8157f0f16e346` | 延後 | 將 Gemini 4 Argon 獨立 quota、selection/warmup 熔斷與多處 UI/locales 一起變更；fork沒有已證實的 Argon capability／quota group 契約。需遮罩 catalog、Argon/normal 混合 quota、400/429 不誤鎖、帳號隔離與 UI/locales acceptance。 |
| `d223bc46f329cdf2ad0ed9abb210b88285d38045` | 拒絕目前 patch | prompt sanitizer 將 known/custom identity 直接改成官方 Antigravity 並重寫第三方工具敘述；fork既有 sanitizer 不能證明 provider 要求 impersonation，這會改 user/system/tool semantic context。僅以最小、經核准的 redaction（不替換 identity）及 user/system/tool-preservation fixture 重開。 |
| `3a48a6ffd6a8712b13ec3854188a89b82adad1be` | 拒絕目前 patch | monitor 重構新增 request/upstream headers/body、response body、endpoint URL 的雙 HAR 匯出；fork沒有敏感資料保存、export consent、redaction/retention 契約。需 secret/header/query/body redaction、權限與加密／保留期、large/stream payload fixture 才可另案。 |
| `81d1d2f7f11f25ebeca9627eb59ce26ee3cc0400` | 延後 | CLI sync 擴大 agy discovery/config 同步、telemetry 設定與動態模型選擇；fork已有 CLI sync，但 native config 寫入與跨平台掃描契約不同。需 allowlisted filesystem/no-shell-exec、TOML/JSON migration backup、telemetry opt-in 與 model config fixture。 |
| `eccedfcb357ad453c2d73b536c88f9cc11905024` | 拒絕 | 實際僅 beta.8 version/changelog/lock/Tauri/UI metadata 10 檔；只由獨立 owner release packet 評估。 |
| `ceb2555698775b7e1fba1bb69ff71b7f7c3fcf32` | 延後（整併既有候選） | beta.9 除 metadata 外，加入 validation URL／403 分類、10 分鐘 block 與 quota 成功時 auto-enable proxy；與既有 `6e562…` validation-URL、`d697…` expiry/403 候選重疊，但不能直接採用會覆寫手動停用的整包行為。需 fake-clock load/reload/refresh/selection、malformed URL、403/validation 差異與 manual-disable invariant。 |
| `8037d80fd8a754c6237bd2ea5cc0895c0e6d3105` | 拒絕目前 patch | 重寫 Classic/IDE/CLI 本機 credential scanner 並移除 V1 backup/import；fork有既有 account/migration 路徑，不能以 release 標題刪除備份或改 credential precedence。僅在 owner migration 批次具 source precedence、fake filesystem/keyring、備份保留與失敗 rollback fixture 時重開。 |
| `0ffd1f942e5807ee7461f915ebfca032c9ea1ee3` | 延後 | 多 client active-account tracking 讀 IDE DB/keyring/CLI credentials、對 refresh token 匹配並改 UI/index；fork帳號 state/selection 契約不同且涉及 credential privacy。需 missing/corrupt keyring/DB、client collision、refresh-token collision、無 secret UI/log fixture。 |

> 本批沒有採用上游產品 patch；`b81f`／`2f764` 的 Responses 限縮候選也仍未實作。release 基線保持 `v4.9.6`／`b601f5e…`。

### 0.10 第十二批：auto-switch 翻譯與 endpoint/watchdog 註解 4 commits

| SHA | 判定 | 實際 patch／fork 差異與重新開案條件 |
|---|---|---|
| `76c55d75471dd4b6aebe9e304c1f229d43aa49e5` | 拒絕目前 patch | 僅在韓文加入 Classic-only badge 與 IDE/CLI 不支援說明，依賴尚未採用的 classic auto-switch 功能；fork無對應設定／行為，不能先加入會誤導使用者的 UI copy。父功能有 owner 設計與跨 client acceptance 後才一併重開。 |
| `007e65babfb7b4523f4f35db7ed431347c4777a7` | 拒絕目前 patch | 與前列相同的日文 Classic-only 說明，沒有獨立產品行為或 locale key 對應；條件同 `76c55…`。 |
| `5c239f536d87a30dcb8675e6abb686a1dfaf3062` | 拒絕目前 patch | 與前列相同的俄文 Classic-only 說明，沒有獨立產品行為或 locale key 對應；條件同 `76c55…`。 |
| `685778fa4964af440d30550a5a45dd637bcead39` | 拒絕目前 patch | 表面為註解，但實際斷言 Prod endpoint「全流量必報 429」且把 stream watchdog 改寫為 120 秒契約；fork仍保留 `Daily → Sandbox → Prod` fallback。沒有受控 endpoint/TTFT 證據，不能將未驗證 provider 行為寫成維護依據。需 fake transport 覆蓋 Daily/Sandbox/Prod、400/429/5xx、first-byte timeout 與 cancellation 後才可採用任何行為或文件變更。 |

> 本批四筆都不構成獨立產品採用；沒有改動 release 水位。

### 0.11 第十三批：帳號來源、dashboard、Responses、endpoint、auto-switch 與 release 12 commits

| SHA | 判定 | 實際 patch／fork 差異與重新開案條件 |
|---|---|---|
| `959402fd5d6c9b5772f832fc4c2e88b44e9ee975` | 延後 | protobuf 改為掃描多個 Topic/Row、優先 oauth sentinel，並加入 5 秒 active-client polling；fork帳號/credential 來源與 UI polling 契約不同。需 malformed/多 entry protobuf、舊格式 migration、focus/unmount polling、無 secret UI/log fixture。 |
| `8c8354c62f27a2e3620714bfc39231ffb0772018` | 延後 | 改 Classic DB 與 CLI keyring 的偵測先後；實際會改 OS credential source precedence。需 Classic/IDE/CLI 同時存在、keyring 缺失/錯誤、refresh-token collision 與 source-isolation fixture。 |
| `e74b8769a2167e4e765d4f852946c5173ea0f34c` | 延後 | 依 Classic version 選 keyring 或 SQLite，並以 target/index 選 CLI credential；fork沒有已驗證 version/path/keyring precedence 契約。需 v1/v2、CLI target、缺失/損毀來源、交錯帳號與無 secret log fixture。 |
| `f8fe887dd19902c9ca80d3f1a183835e5ab78d10` | 延後 | Dashboard 加 Classic/IDE/agy target tabs 並可切換最佳帳號；依 active-client/account index，會改帳號切換與 UI 可及性行為。需 no-active-client、各 target disabled/proxy-disabled、切換原子性、keyboard/responsive fixture。 |
| `6d45a5057c381f063ac16acd1a0698aebb8d88cb` | 延後 | 為前列 target tabs 補 12 語系 key 與 title；fork尚未採 target-switch UI，不能獨立導入 locale。前列 dashboard 行為與 zh-TW mapping/locale key-parity 驗收後才重開。 |
| `6a4806ecf0b368b908eb7a7b51cf75186f23890f` | 延後 | 實際移除 Prod fallback 並把 stream first-byte watchdog 拉至 120 秒；fork保留 Daily→Sandbox→Prod，且無受控 provider timing 證據。需 Daily/Sandbox/Prod 的 400/429/5xx、TTFT、timeout/cancellation fake transport fixture。 |
| `aa9f103df9d6ec5914375627dd475fcc8fab35ee` | 拒絕目前 patch | chat compatibility 改用完整 Responses converter 並補 string input，但 converter 仍將任意其他 `Value` 包成 user content，且最早 raw schema gate 要求尚未保證。沿用 `b81f/2f764` 的限縮候選：僅 array/string、轉換前 raw schema gate、multi-turn/instructions/tool-output/Gemini fixture。 |
| `4d1e1d1e4166bd146731f9bc1bba71343268e12e` | 監看（合併彙整） | #3691 merge 的第一父 patch 彙整移除 Prod fallback 與 120 秒 watchdog；無獨立可採結論，條件同 `6a4806…`。 |
| `50686b58baf74836fa62c41784b881294a24c713` | 延後 | 25 檔新增 Classic quota auto-switch：選帳號、終止 language server、寫 keyring、重啟、120 秒冷卻、設定/UI/locales。fork無對等 process/keyring safety 契約；需 fake process/keyring、quota threshold/tier/LRU、manual-disable、write/restart failure、跨 client/帳號 isolation fixture。 |
| `06e8eda775cb1f333927afadae2e986cb56dff4f` | 拒絕（拆分） | 十個 version/changelog/lock/Tauri/UI release metadata 檔僅可由獨立 owner release packet 重開；`ar/es/my/pt/tr/vi` 六個 locale 則新增 Classic-only badge／宣稱 IDE、CLI 不支援的 auto-switch 文案，依賴未採用的 `50686b…` auto-switch，須先有其 client/process/keyring 安全設計及 locale key-parity acceptance，不能以 release metadata 視之。 |
| `23956b00bf245837907c385eb303c9f20e4e48da` | 監看（beta merge aggregate） | 第一父對第二父 beta aggregate 為 161 檔、52961/+26541；實際涵蓋 schema、endpoint、Responses、帳號、auto-switch、HAR、CLI、quota、UI 等已在本 ledger 逐筆拆開。merge 對第二父另有 `AGENTS.md` toolchain-skip 指引與 `README.md`／`README_ZH.md` v4.9.4→v4.9.6 release claims（3 檔 +11/-7），同樣不建立產品採用。所有 constituent decision 完成前僅保留 aggregate／resolution 追溯。 |
| `9f8e4f24d61b33fa80b8078d104c942752a5fa0b` | 拒絕 | v4.9.8 final release 實際為 version/changelog/README/lock/Tauri/UI metadata；release notes 含尚未採用的 auto-switch、schema、endpoint、monitor 等宣稱。只由 owner release packet 評估。 |

> 第十三批不採用產品 patch；第十四至第十六批完成三筆 component 判讀，162 筆 release commits 都已有實際決定；release 基線仍為 `v4.9.6`／`b601f5e…`。

### 0.12 第十四批：beta.7 integration component 補覆核

| SHA | 判定 | 實際 patch／fork 差異與重新開案條件 |
|---|---|---|
| `224040fa23f9f9101510477bfe91d7b027dcb29c` | 延後 | `integration.rs` 將僅 IDE 的熱切換倒轉為僅 Standalone：上游熱切寫 Keyring→終止 language_server→補寫，IDE 一律 full restart；fork 為 IDE 寫 SQLite→終止子程序→補寫，Classic/full restart 為 close→write→start。採用前需 fake process/keyring/SQLite matrix：IDE／Standalone 各 running／not-running、language_server absent／kill failure、pre-write failure（不得中斷既有 process）、post-kill reassert failure、target 衝突與 active args snapshot；另驗證 full-restart close→write→launch 順序、supervisor respawn 與無 secret log。此 commit 的 metadata 不構成 release 採用。 |

> 第十四批只完成 `224040fa` 的 component 判讀；未採產品 patch，也未變更 release 水位。

### 0.13 第十五批：beta.8 reasoning／thinking／TokenStats components

| SHA／元件 | 判定 | 實際 patch／fork 差異與重新開案條件 |
|---|---|---|
| `15f4bc938ecfa0286097ec6246a3d1583bc683a7` release metadata（10 檔） | 拒絕 | changelog、Cask、npm/Cargo/Tauri version 與 MiniView／Settings 僅將 beta.7 升 beta.8，且 release notes 宣稱未採用的 quota、compaction、HTTP API、reasoning 與 UI 工作；僅能由獨立 owner release packet 重開。 |
| `15f4bc…` commands/device/http/token-manager（4 檔） | 監看 | 本 commit 對這四檔只有 rustfmt／換行層級重寫；token-manager 的 quota/EDF 邏輯來自已另行判讀而未採用的來源，不能由格式 hunk 建立採用結論。若未來採用來源 patch，重用其既有 quota、deadline、account-isolation acceptance。 |
| `15f4bc…` reasoning 資料鏈：`proxy_db`、`token_stats`、monitor middleware／warmup（5 檔） | 延後 | 新增 `reasoning_tokens` migration、位置式 row mapping、raw/hourly aggregation 與 SSE／non-SSE usage 擷取；fork 現有 TokenStats API 沒有該欄位。需舊 DB 升級與既有 row backfill/NULL、insert/query ordinal、流式 cumulative-vs-delta、缺 usage、計數失敗不影響 request、帳號/模型隔離及無敏感 log fixture。 |
| `15f4bc…` `thinkingBudget=0`：model specs／inbound／alignment test／設定提示（4 檔） | 延後 | `>0` 改為 `>=0`，並在 generation config 注入 `includeThoughts:false`；改變 0 從 fallback/default 為 hard disable。fork 沒有已驗證的 provider thinking 契約，須以實際協定 fixture 確認 0、-1、default、low/medium/high、stream/non-stream 的輸出與 thought 欄位行為後才可採。 |
| `15f4bc…` AppleBento／CyberCockpit／PricingModal／TokenStats（4 檔） | 延後 | upstream 新增兩個 1,900+ 行 dashboard 元件、localStorage mode/pricing persistence、硬編碼模型價表與模型名稱 fallback；fork沒有三個對等元件，既有 TokenStats API 亦未帶 reasoning 欄位。需價格來源/更新責任、model match、儲存失敗/upgrade、a11y/鍵盤、小螢幕、空/大量資料與帳號資料隔離 acceptance。 |
| `15f4bc…` 12 locale（1,452 僅新增 key） | 延後 | `en/zh` 各 86、其餘十語各 128 新 key，集中於 TokenStats dashboard/pricing 與 thinking soft-budget copy；不是「非繁中」即拒絕，而是依賴未採的 UI／provider 契約。待上述元件設計確定後，做全 locale key-parity、zh-TW 文案與 fallback fixture。 |

> 第十五批只完成 `15f4bc` 的逐元件判讀；沒有採用產品 patch，也未變更 release 水位。

### 0.14 第十六批：beta.10 quota／monitor／account-dashboard components

| SHA／元件 | 判定 | 實際 patch／fork 差異與重新開案條件 |
|---|---|---|
| `1ecfa28d36c53aa90e335e75ae60a232c962e47c` release metadata（9 檔） | 拒絕 | changelog、Cask、npm/Cargo/Tauri 與 MiniView 僅從 beta.9 升 beta.10，release notes 又宣稱未採用的帳號、quota、monitor 與 dashboard 行為；只能由獨立 owner release packet 重開。 |
| `1ecfa…` `proxy_db`＋`ProxyMonitor`（2 檔） | 延後 | summary/filter query 由 `NULL as response_headers` 改為回傳原始 response headers，並用 `x-timing-ttft*` 顯示首字延遲、保留欄寬至 localStorage，export 亦帶出 headers。fork 需先定義 header redaction/retention、UI/匯出權限、malformed header 與 TTFT 缺失/偽造值、跨帳號/使用者資料隔離 acceptance，才可採。 |
| `1ecfa…` quota authority／帳號 surfaces（10 檔） | 延後 | `quotaDisplay` 以 bucket-id/window regex 和 models fallback 導出 5H／weekly、把 exhausted weekly 壓過 5H，並讓 AccountCard/Table、CurrentAccount、Details、Accounts、Settings 同時移除 5H/weekly toggle、show-all 與 pinned-model 控制。fork 尚無可驗證的 quota_groups 權威、fallback precedence、manual/proxy disable 與重置時間契約；需遮罩實際 quota payload、missing/dual/衝突 bucket、timezone/reset、disabled/protected account、鍵盤/螢幕閱讀器/小螢幕與 control-state persistence fixture。 |
| `1ecfa…` dashboard／樣式（6 檔） | 延後 | 新增 Donut/MultiRing，重構 Dashboard/CurrentAccount/BestAccounts，並改 App/Tailwind；其可用帳號、proxy-pool、abnormal 與 weekly average 聚合會直接受上述 authority 影響。先決條件是同一原始 quota snapshot 的加總一致、空/大量資料、非同步 refresh、顏色對比/焦點順序與 responsive acceptance。 |
| `1ecfa…` 12 locale（新增 39/46 key、各 1 個變更） | 延後 | keys 具體覆蓋 accounts quota、dashboard 健康/資產和 monitor TTFT，不是因非繁中拒絕；待各 UI／privacy 契約採用後，驗證所有 locale 的 key parity、zh-TW 文字、fallback 與 placeholder interpolation。 |

> 第十六批只完成 `1ecfa` 的逐元件判讀；沒有採用產品 patch，也未變更 release 水位。

### 0.15 2026-10-21 新增 tickets：PR #3708／#3714、Issue #3709–#3718（固定 10 項）

- **來源與身份**：上游只讀。PR #3708：base `6b75dcb…`、head `c8c800831ef062ce7974eca88c51517fb0651d70`、完整 diff blob `b6cb44616e315d0a18630407712862e3d3243105`；PR #3714：同一 base、head `8a496c6c8531c1d3ca9e57e3d4fc628f6b21c7c4`、完整 diff blob `92724d3d02b227c6cfae8f77c3e7d953fecf37b2`。Issue 本文與必要留言均於本輪實讀；#3713 的 maintainer 留言只稱 Google 故障，不能建立本地產品根因。
- **不變水位**：這些是「已審、未採用」的候選記錄；`reviewed_pr_through`、`reviewed_issue_through`、release 與 commit baseline 均不在此批上調，待治理完整 diff review 後才另行決定。
- **精準建議（未寫入 baseline）**：若 root 驗收此固定清單且 strict checker 沒有未審插入項，再獨立批准 `reviewed_pr_through` 至 `3714`、`reviewed_issue_through` 至 `3718`；本節本身不構成水位更新。

| 項目 | 判定 | 實際差異、fork 對照與可驗證後續條件 |
|---|---|---|
| PR #3708 | 採用候選（限縮，未實作） | 3 檔新增 `/props`、`/v1/props`、`/version`、`/v1/version` 與 OpenAI model context/max-token 欄位；fork `server.rs`／`openai.rs` 尚無這些 probe handlers。上游以未知 model 預設 1M/64K，且僅把路徑列為 log health-check，不足以證明每個欄位或 auth/log 契約。另立只讀 probe batch，需 known/unknown/alias model、URL query、無帳號選擇／無上游 HTTP、auth/log privacy、`/v1/models` 與 retrieve parity fixture。 |
| PR #3714 | 延後 | 5 檔把任意 handler error 都標為 30 秒 transient account cooldown／解除 sticky session，將 stream response-header watchdog 收斂至 30/45 秒、全鏈路 55–70 秒，並以 20 秒成功延遲降級 endpoint。fork endpoint fallback、帳號 lockout 與 session 語意不同；#3713 沒有可驗證因果，PR 留言也無完成證據。需 fake transport 區分 header/首字/完整 stream、Daily/Sandbox/Prod 400/429/503/timeout、body-size budget、slow-success recovery、不可因本地/4xx 錯誤誤冷卻、sticky migration/account isolation fixture。 |
| Issue #3709 | 拒絕 | 本文僅為貢獻者致意，無行為、程式路徑或可驗證故障；不建立產品工作。 |
| Issue #3710 | 採用候選（限縮，未實作） | 實讀 `/v1/responses` handler 只以 `instructions`／`input` 轉換，mapper 僅處理既有 `response_format`；issue 指出的 `text.format` 沒有現成映射。既有 strict tool-schema 候選不等同 Responses Structured Outputs 修復。另立 protocol batch：`text.format=json_schema` mapping、tools 共存的上游契約、裸 JSON／錯誤回傳及 `reasoning.effort` 尊重需各自以安全 payload fixture 證明；不得用提示詞注入或不加條件地剝除 code fence 假裝相容。 |
| Issue #3711 | 延後 | 本文為空，只要求新增 AI Studio channel；沒有 upstream protocol、帳號/credential 來源、授權條件或錯誤樣本。需先有 provider onboarding、credential storage/redaction、rate-limit／fallback、Windows/headless parity 與 ToS/使用者同意設計，才可建立採用批次。 |
| Issue #3713 | 監看 | 僅報 beta 後 503 截圖；唯一 maintainer 留言稱 Google 故障，沒有 request ID、sanitized response、endpoint 或時間線，不能套用 PR #3714 的 watchdog/冷卻。待有去敏 transport trace 能分出上游 503、網路 timeout 與本地 retry 後才重開。 |
| Issue #3715 | 延後 | 回報 `gemini-3.8-flash-high` 404，但留言同時出現 bare/tiered/high 不同 model；fork已有 `variant_mapping.rs` 的 high 解析測試、`model_mapping.rs` 的 bare→tiered 路由，且 `constants.rs` 記錄舊 UA 對 segmented model 的 404 gate。需去敏 model、實際 URL/404 body、UA/version、warmup 與正常 request 的矩陣，才能判斷 catalog/UA/route 修正，不能依 screenshot 改 mapping。 |
| Issue #3716 | 延後 | 回報 Gemini stream 缺 `finish_reason` 後 client 續步導致 400；fork `openai/streaming.rs` 已在無 `finishReason` 時輸出 `upstream_interrupted`，而非偽造 `stop`。須保存最小 SSE sequence，驗證 text/tool/empty 結尾在 Chat 與 Responses 的 terminal event、client continuation 與不重複上游 request；不得因 issue 直接把未知結尾標為成功。 |
| Issue #3717 | 監看 | 多帳號、官方 desktop 與不同模型的觀察指向上游容量或帳號路由，但沒有可安全取得的 provider 契約；不把「換帳號」或「切出口」寫成產品修復。若採 #3714 類 timeout 工作，仍須先通過獨立 fake-transport 與帳號隔離 acceptance。 |
| Issue #3718 | 監看（既有較強防護） | Claude 第二輪的 `thinking` signature 400 未附完整去敏 payload；fork已在 Claude handler 前置 `filter_invalid_thinking_blocks_with_family`，並針對 signature error 清除／重試，另有 retry-strategy fixture。需針對目標 provider family 的去敏雙輪 thinking/tool transcript，驗證保留有效 signature、移除 foreign/corrupt signature、無跨 session leakage 與 bounded retry，才判斷是否仍有缺口。 |

> 本節沒有採用產品 patch；#3708／#3710 僅是明確限縮的未實作候選。清單外新項目（目前 PR #3708/#3714 與 Issue #3709/#3710/#3711/#3713/#3715/#3716/#3717/#3718 以外）留給下一個授權批次，不在此追逐。

### 0.16 2026-10-21 新增 Issue #3719／#3720（本輪候選）

- **來源與界線**：上游僅讀。#3719 本文請求 system tray 顯示剩餘 quota percentage，無留言；#3720 為 rate-limiting investigation，主張直接 provider 測量、短暫 cooldown、prompt identity 字樣與 client backoff，無留言。這些觀察不是已驗證的 provider 契約，未作 live provider 測試，亦未採用任何產品 patch。
- **fork 對照**：`src-tauri/src/modules/tray.rs` 已以 active account 的既有 quota 資料顯示 `Gemini High`、`Gemini Image`、`Claude 4.5` 三個具名百分比；尚無「所有 quota」的單一權威定義。`prompt_sanitizer.rs` 只以泛用 identity marker 正規化、保護 code block；`token_manager.rs` 已有 account/model rate-limit circuit breaker、retry reason 與 zero-quota 同步，沒有可證實採用上游 1M–1.5M／2–3 分鐘門檻的 provider 契約。

| 項目 | 判定 | 實際差異、風險與重新開案條件 |
|---|---|---|
| Issue #3719 | 已存在（限縮）／監看 | 現有 tray 已顯示三個具名模型的 active-account 百分比，故本文沒有證明新的通用功能缺口；也不能把不同模型／5h／weekly bucket 假定為同一「remaining quota」。若回報者指定目標 bucket、active-account 權威、Windows tray refresh／文字可及性與 reset 顯示，並補 stale／missing／forbidden quota fixture 與不洩漏帳號資料的驗收，再獨立評估 UI batch。 |
| Issue #3720 | 延後（拆分） | report 的 endpoint、TTFT、identity 分數與 cooldown 是未驗證的外部觀察，不足以設定自動輪替或 provider backoff。沒有證據就不建立 identity 重寫工作；若未來有獨立需求，僅能評估不冒充 provider、也不繞限速的 redaction／語意保持設計，且須保留 user／system／tool 內容與 code block。token sliding window、auto-rotation 與 backoff 則需 fake-clock、429/503/timeout、manual/proxy-disabled、cross-account/session isolation、quota reset、persisted retry 與 no-secret-log fixture；不得以報告中的門檻或「換帳號」直接改行為。 |

> 這兩項完成後，候選水位僅表示上述 release 與 12 tickets 已審；它**不採用** #3708／#3710／#3720 的產品工作，也不消除 #3703／#3706、403 expiry、validation URL、Responses 雙入口或其他已列未實作缺口。

### 0.17 2026-10-21 新增 Issue #3721／#3722（本輪候選）

- **來源與界線**：上游僅讀。已保存兩份 issue 本文與各一則留言於 `checkpoint-tailwind4-braces/upstream-3722-review/issue-{3721,3722}.json`、`issue-{3721,3722}-comments.json`。本輪沒有採用上游 beta 程式碼、執行 provider 請求或變更產品。
- **fork 對照**：#3721 是三個互不等價的主張，不能以同一個「已修」結論覆蓋：fork `modules/process.rs` 只以 `current_exe().canonicalize()` 排除完全相同路徑，AppImage mount path／Linux `comm` 截斷沒有對等驗收；fork 有 `--headless` 啟動路徑，但 Desktop GUI 與 proxy 仍同一 process；`pipeline/inbound.rs` 會保留 `toolConfig.functionCallingConfig.mode=ANY`，現無 Claude forced-tool 與 `thinkingConfig` 的明確相容性證據。

| 項目 | 判定 | 實際差異、風險與重新開案條件 |
|---|---|---|
| Issue #3721 | 分拆延後：Linux process identity、Wayland lifecycle、Claude tool-choice/thinking 各自獨立 | **自身誤識別**：AppImage 報告的 `/tmp/.mount_*` 與使用者安裝路徑可使 fork 現行 canonical-path 排除失效；上游 beta `cae8fb9b` 的集中 name blacklist／Linux 15-byte `comm` 規則有關聯，但不能未驗證地套到 Windows／macOS process discovery。需可注入的 Linux process snapshot，覆蓋 manager 名稱、多版本 AppImage path、截斷 `comm`、真正 IDE 與 restart path，並證明不 kill/spawn 自身。**Wayland**：fork 既有 `--headless` 可作明確替代啟動模式；上游以 GDK log hook 攔截 `_exit`／`pthread_exit` 讓 GUI 主執行緒退出，涉及 Linux signal/thread lifecycle，不能聲稱保住既有 stream 或直接移植。若 owner 要求 Linux desktop resilience，應先評估可監督的 proxy/GUI process isolation、display-loss／SIGTERM／stream-drain fixture，而非攔截 process termination。**forced tool + thinking**：fork 正規化 `ANY` 但目前沒有剝除 `thinkingConfig`；此為有限採用候選，僅在有 Claude 目標模型、OpenAI required/specific tool-choice→Google `ANY`、thinking on/off、一般 tool mode、上游 400 分類與 bounded no-duplicate-retry fixture 時，於獨立 pipeline batch 評估。 |
| Issue #3722 | 監看／拒絕自動化恢復 | 本文明確是單一使用者觀察、未確認因果；留言更稱節點／IP 無關並猜測 Google 機房。沒有帳號、provider、rate-limit 或 identity 契約可支持反覆短 prompt、換身份、切出口、自動 warmup／rotation 或繞限速。fork 既有 account/model circuit breaker、manual/proxy-disabled 與 quota 保護不得因個例放寬。只有取得授權且去敏的 transport timeline（DNS/connect/TTFT/response/429/503）、帳號狀態與 fake-clock no-extra-request／fail-closed fixture 後，才可評估診斷，不建立 recovery 自動化產品工作。 |

> 兩項均為已讀治理結論，**不表示上游 beta 修復已採用或 fork 已修復**。在 strict 重跑未顯示額外未審項目後，候選 issue watermark 才由 `#3720` 推進至 `#3722`；release／commit／PR 水位不變。

### 0.18 2026-10-23 新增 PR #3723／#3725 與 Issue #3724、#3726–#3733（本輪候選）

- **來源與完整範圍**：上游僅讀。PR #3723：base `2560efcd7a1bdf8a132bfd6c8a7b7def4dc4b561`、head `4599e67fe6e03cbf0c93b2e59a7104f2617205ad`、3 檔完整 diff `+263/-9`（SHA-256 `1528149483EBDDAB6986DE948CE9615D3CDE7F09BB96E14F7B20EC81B735E2BC`）。PR #3725：同一 base、head `b917ff01261a517ac1edceedd1b138c7a988feb7`、29 檔完整 diff `+1387/-13`（SHA-256 `C224C1BD511FAB0CC483EA0DF6ADF5B228757D1CE65226DDBC4018377A19F76E`）。九份 issue 原文與必要留言已實讀；來源 URL、metadata 與 fork 對照／命令記錄見 `checkpoint-tailwind4-braces/upstream-3733-20261023/evidence.json`。
- **水位語意**：以下的「採用候選」只排入獨立、可驗證產品批次，**不是**產品已採用、合併或已修復；release／commit 基線仍為 `v4.9.8`／`9f8e4f24…`。

| 項目 | 判定 | 實際差異、fork 對照與重新開案條件 |
|---|---|---|
| PR #3723 | 延後／整併既有 #3710 Responses 候選 | 3 檔新增 `text.format`→`response_format`、Gemini `responseSchema` 時直接移除 tools，並對任何可解析 JSON 的 Markdown fence 改寫輸出。fork `mappers/openai/models.rs` 尚無 `text`，`request.rs:1198` 只處理既有 `response_format`；但無條件刪 tools 與改寫文字都會改客戶端語意，不能直接採。需獨立驗證 `text.format` json_schema/json_object、tools 共存時的實際 provider 契約、raw schema gate、stream/non-stream 與僅在確定 Structured Output 合約下的 fence 行為。 |
| PR #3725 | 延後／不採本 patch | 29 檔加入 QoSGuardian、TTFT 同儕基線、2–30 分鐘階梯、synthetic「你好」探針、session 強制解綁、排程過濾及 UI／12 locale；其中探針會真實出站，且選擇／sticky／cooldown 契約均與 fork 不同。#3720 的調查沒有可驗證 provider 因果，不能以慢回應自動換帳號、重試或繞過限速。若 owner 要求 QoS 診斷，先以 fake clock／transport 證明 TTFT、全域慢、thinking、429/5xx、手動停用、session isolation、無額外 provider 請求與明確 opt-in。 |
| Issue #3724 | 監看／拒絕自動化規避 | 僅多位使用者的封號／申訴經驗，沒有去敏 provider response、帳號狀態或可重現因果。不得因而加換身份、切出口、重試、暖機或申訴流程；僅在有遮罩 403 契約與 fail-closed fixture 時評估帳號狀態分類。 |
| Issue #3726 | 採用候選（限縮效能批次，未實作） | fork `modules/account.rs:2429-2492` 仍以 semaphore 包住但 `join_all(tasks)` 全量建 future，`BackgroundTaskRunner.tsx:21-31` 仍在 auto-refresh 啟用時立即刷新；這支持檢查受控並發／寫入放大，但不證明回報的 7.2GB。需獨立以假 storage／IPC 量測有界 in-flight、index coalescing、取消／失敗與既有帳號讀寫，禁止藉此增加 provider 重試或改身份。 |
| Issue #3727 | 拒絕（產品範圍外） | RFC 是跨 Claude/Pi/Codex 的前置意圖重寫／動態 skills router；上游 maintainer 也明示不在本 gateway 實作。fork 維持協定代理界線，不注入或重寫使用者意圖／權限。 |
| Issue #3728 | 延後／需 Linux 重現 | Ubuntu 22 回報 GUI 被置前／自行啟動及 App/CLI 帳號互相影響，沒有 target、process tree、Wayland/X11 或 config。fork `integration.rs:257-392` 對 Windows Classic/IDE 有明確 target、hot-switch fallback 與 restart 順序；不可用 Linux 個案改其 process lifecycle。需 Linux process/display trace 與 Classic/IDE/CLI target matrix 後才獨立評估。 |
| Issue #3729 | 採用候選（安全限縮，未實作） | fork `middleware/auth.rs:120-137` 僅讀 Authorization／x-api-key／x-goog-api-key，故 Gemini `?key=` 相容性缺口存在。query secret 會擴大 URI、monitor、redirect 與 duplicate-key 風險；需 header 優先序、嚴格 percent decoding／重複 key 拒絕、全路徑 redaction、auth-off UserToken 不誤記錄與 Gemini 成功／錯誤 fixture，才可加入最小 extractor。 |
| Issue #3730 | 採用候選（最小熱更新，未實作） | `server.rs:1779-1860` 的 `admin_save_config` 更新多個 state 卻未寫 `only_raw_quota_models`；同檔 `AxumServer::update_only_raw_quota_models` 已存在（:427-432）。獨立小批需驗證 Web save false→true→false 立即影響所有 model-list 路徑、失敗不留下 disk/memory 分歧，且不重啟或改動帳號選擇。 |
| Issue #3731 | 監看 | 只有未證實模型／帳號可用性與圖片，沒有 model ID、API response 或 provider capability。不得硬編 catalog、UA 或路由；有授權的遮罩 discovery payload、tier／quota／404 矩陣後才重開。 |
| Issue #3732 | 拒絕／已澄清 | 需求在留言中已澄清為 Gemini 本來支援多帳號、不同 Client ID 要另設 refresh token，issue 已關閉。沒有可採的 fork 行為差異；不把跨 client credentials 合併或自動同步。 |
| Issue #3733 | 監看／fork 已有 Claude 隔離 | 回報主張 Claude parallel tool call 被注入 Gemini sentinel；fork `pipeline/inbound.rs:240-304` 僅對 Gemini 填／替換 functionCall signature，Claude 分支反而移除它，`thinking_store.rs:886-931` 也明定 Claude tool call 不帶 sentinel。沒有去敏雙工具 transcript 證明繞過該路徑；需最小 Claude parallel function-call/retry transcript，驗證首簽名、無 sentinel、session isolation 與 bounded retry 後才考慮修補。 |

> 本輪 11 項均已逐項讀取；在 strict 重跑僅顯示這些固定項目後，候選 PR／issue watermark 才分別由 `#3714`／`#3722` 推進至 `#3725`／`#3733`。此水位只表示覆核完成，絕不表示上述採用候選或上游 beta patch 已進入 fork。

### 0.19 2026-10-23 新增 Issue #3734／#3735（本輪候選）

- **來源與界線**：上游僅讀；兩份完整 issue API 原文與留言快照保存於 `checkpoint-tailwind4-braces/upstream-3735-20261023/issue-{3734,3735}.json`、`issue-{3734,3735}-comments.json`。本輪未呼叫 provider、未寫入模型目錄，也未採用上游 development branch 的未定版修復。

| 項目 | 判定 | 實際差異、風險與重新開案條件 |
|---|---|---|
| Issue #3734 | 監看／不硬編模型淘汰 | 上游 maintainer 公告未來會淘汰 `<3.8` 舊模型、`gemini-3.1-pro` 與部分 Gemini/GPT 型號，但沒有 release SHA、正式 catalog、截止日期或 provider response。fork `modules/quota.rs:431-434` 已明定 `fetchAvailableModels` 對 free/Pro 都回傳同一全量目錄，不能把它當帳號 capability；`model_specs.rs` 仍有 3.x alias／tier 規則。未經授權的名稱刪除會破壞 custom alias、既有設定及 provider 實際仍可用的模型。只有取得版本化、去敏的官方 catalog／404 contract，以及 custom alias precedence、冷啟動／stale entry、model-list 與未知模型 fallback fixture 後，才以獨立 catalog 批次評估。 |
| Issue #3735 | 延後／需可驗證的 Argon provider 契約 | issue 原文把可見 thought 輸出歸因於 `thinkingBudget`／`thinkingLevel` 組合；留言稱 upstream development branch 已改為 level-only，但沒有可採的 commit SHA 或可公開 provider 契約。fork 現行 `pipeline/inbound.rs:467-534` 在 Client mode 已互斥輸出正數 budget 或 level、`551-583` 在 Gateway mode 依既有 specs 注入；對 `src-tauri/src` 與 `src-tauri/resources` 的 `argon` 搜尋無命中，故不能宣稱已支援其模型或把 `-1`／`HIGH`／`10001` 硬編成通用規則。須先取得授權且遮罩的 Argon capability snapshot（model ID、tier、允許欄位與 400 contract），再以三協定的 high/medium/low/base、budget/level mutual exclusion、stream/non-stream visible-thought 與未支援模型 fallback fixture 評估；LOW/MEDIUM 靜默行為不可被擅自升級為 HIGH。 |

> 兩項均為已讀治理結論，**不表示模型淘汰、Gemini 4 Argon 支援或 thinking 修復已進入 fork**。strict 重跑只確認這兩項且未出現額外未審項目後，候選 issue watermark 才由 `#3733` 推進至 `#3735`；release／commit／PR 水位不變。

### 0.20 2026-10-23 新增 Issue #3736（本輪候選）

- **來源與界線**：上游僅讀；完整 issue API 原文與空留言陣列保存於 `checkpoint-tailwind4-braces/upstream-3736-20261023/issue-3736.json`、`issue-3736-comments.json`。本文只有截圖與「Only Ultra will appear」，沒有版本、平台、入口、帳號／quota payload、預期清單或復現步驟；本輪未猜測圖片中的頁面或修改 model／tier 邏輯。

| 項目 | 判定 | 實際差異、風險與重新開案條件 |
|---|---|---|
| Issue #3736 | 監看／資料不足 | fork 至少有兩個不等價的相關層：`pages/Accounts.tsx:36,258-263,888-906` 是帳號 tier（all/pro/ultra/free）篩選；`components/accounts/AccountCard.tsx:102-131` 則依 `showAllQuotas`、pinned selection、預設模型與過期模型 filter 決定卡片 quota 顯示。單張截圖無法辨識是 tier filter、quota refresh、`only_raw_quota_models`、pinned selector、帳號狀態或前端 stale state，直接調整其中任一路徑可能使正常 Pro/Free／模型顯示倒退。需提供 fork/upstream 版本、OS、具體頁面／filter、至少兩個不同 tier 的遮罩 account quota payload、refresh 前後 state、預期與實際 model/tier list；之後以該最小 fixture 驗證 all/pro/ultra/free、pinned／raw quota toggles 與 reload，才可拆出產品批次。 |

> 本項為已讀治理結論，**不表示「Only Ultra」已重現、已定位或已修復**。strict 重跑只確認 #3736 且未出現額外未審項目後，候選 issue watermark 才由 `#3735` 推進至 `#3736`；release／commit／PR 水位不變。

### 0.21 2026-10-23 新增 PR #3738／#3740 與 Issue #3737／#3739（本輪候選）

- **來源與完整範圍**：上游僅讀。PR #3738：base `08fc86e71c28fbac0acb8b8f1a2a7b73973ee5ff`、head `304f445b1f09dac359e29d2d4156da3263c8ff56`、32 檔完整 diff `+1904/-563`；PR #3740：base `fe2ace7dc1d02332785a3d612cec2aa020be7136`、head `447490f930841f27b0b04cffa98a07ac99064aa3`、1 檔 `+51/-10`。兩份 PR metadata／固定-head diff、兩份 issue 與全部留言 API 快照已保存於 `checkpoint-tailwind4-braces/upstream-3736-20261023/`；本輪不執行 provider、Tauri UI 或 Rust runtime。

| 項目 | 判定 | 實際差異、fork 對照與重新開案條件 |
|---|---|---|
| PR #3738 | 逐元件延後／不採 bundle | **Mini/macOS/tray**：`Cargo.toml` 開啟 `macos-private-api`，另改 `tauri.conf`、capability、`lib.rs`、tray、commands、MiniView、stores 與跨窗 theme/language event；其中 `exit_app` 會停止 cloudflared/admin/proxy 後 `process::exit(0)`，tray focus/blur/pin 又改所有平台點擊行為，不能以 UI 功能名採用。需 macOS/Windows tray click、focus/blur、pin、main/mini restore、child shutdown/credential-write ordering、theme/language persisted sync 與 permission acceptance。**Claude pipeline**：上游清 sentinel、丟無簽名 thought、clamp budget；fork `thinking_store.rs:891-895,984-986,1569-1688` 已按 Claude signature 隔離，不能以新 clamp 覆寫既有模型／provider budget 契約。需跨 Gemini→Claude、valid/invalid signature、512/1024/disabled thinking、400 與無重複 retry fixture。**Quota/UI/locales**：GroupQuotaCard 細線、847 行 MiniView 與 12 locale 是完整 UI 設計變更；fork僅保留 `zh-TW`，上游同時改 `zh.json` 不可直接併入。各元件均待獨立 visual/a11y/localization acceptance，未採任何產品碼。 |
| Issue #3737 | 採用候選（限縮 quota fallback，未實作） | fork `modules/quota.rs:387-413` 只有 `quotaInfo` 存在時才加入 `quota.models`，後續 `443-511` 的 group bucket 融合只迭代既有模型，故「模型存在但缺模型級 quotaInfo」確有被丟棄的路徑。可獨立修為：保留公開可用模型、僅在缺模型級資料時依已驗證 group bucket 產生未知／受限 quota；**明確 0 的模型額度必須優先**，兩種資料都缺時不得虛構正額度或繞過 disabled/forbidden。需遮罩 `fetchAvailableModels` fixture 覆蓋 Gemini/3P、5h/weekly 最嚴格 bucket、模型不存在、explicit zero、group 缺失、落盤/reload、selection 503→真 upstream 429 與 UI raw-model list。 |
| Issue #3739／PR #3740 | 延後／stream lifecycle 獨立批次 | #3740 唯一改動把 `stream_lifecycle.rs` 的一次 Transition 寬限從「Thinking 且無 content」擴成任何 Thinking/Streaming 靜默；可避免 preamble 後巨型 tool JSON 被 120s 截斷，但也讓所有已輸出正文的協定多等一個 transition window，可能延後真斷線、取消或錯誤回報。不可只以 synthetic 文字 chunk 採用。需 fake-clock/transport 覆蓋 Claude/OpenAI/Gemini 的 thinking、preamble+巨型 function call、普通正文 idle、upstream 4xx/5xx、client cancel、heartbeat、單次 finalize、無 synthetic `end_turn` 與 bounded overall deadline。 |

> 四項均為已讀治理結論，**不表示 quota fallback、mini 視窗、Claude budget/sentinel 或 streaming 寬限已採用或已修復**。strict 重跑僅在固定項目無新增時，候選 PR／issue watermark 才分別由 `#3725`／`#3736` 推進至 `#3740`／`#3739`；release／commit 水位不變。

### 0.22 2026-10-24 新增 PR #3741（本輪候選）

- **來源與完整範圍**：上游僅讀。PR #3741：base `fe2ace7dc1d02332785a3d612cec2aa020be7136`（`beta`）、head `b0fa557c0c1a2e4a0876eabc852dc599b68721d8`，1 檔 `src/App.tsx`、`+22/-2`；PR API 原文、空 comments API 與固定-head diff 已保存於 `checkpoint-tailwind4-braces/upstream-3736-20261023/pr-3741-api.json`、`pr-3741-comments.json`、`pr-3741.diff`。

| 項目 | 判定 | 實際差異、fork 對照與重新開案條件 |
|---|---|---|
| PR #3741 | 延後／依賴未採用的 Mini 視窗架構 | 上游在 `App.tsx` 為 `index.html?mini=1` 與 `__TAURI_INTERNALS__` 加入首幀 Mini 判定，並將 router error、`index.html` 和所有 `*` path redirect 至 `/`。fork 的 `src/App.tsx:25-169` 僅有主 application router，搜尋不到 `isMini`、`MiniView`、`__TAURI_INTERNALS__` 或 `getCurrentWindow`；`src-tauri/tauri.conf.json` 也沒有對應 Mini 視窗入口。因此不能只搬 redirect：它會把既有未知路徑與 route error 隱藏為 Dashboard，且沒有修復不存在的 multi-window 載入鏈。若日後獨立採 Mini 視窗，先定義 `index.html?mini=1`／window label 的 Tauri contract，再以初次載入、重載、主／Mini 視窗切換、未知 path、真 route error 與非 Tauri browser fallback 測試決定是否採用同步判定或 error boundary；本輪不採產品碼。 |

> 本項為已讀治理結論，**不表示 Mini 404 已在 fork 重現、已採用或已修復**。strict 重跑只在固定 PR 且無新增項目時，候選 PR watermark 才由 `#3740` 推進至 `#3741`；issue／release／commit 水位不變。

### 0.23 2026-10-24 新增 PR #3742（本輪候選）

- **來源與完整範圍**：上游僅讀。PR #3742：base `95ba737d097f1ef0080c86aa17ba38584f0b8546`（`beta`）、head `91c342c68f147968182fd7e80a2b6af0bd015b1c`，1 檔 `src-tauri/src/proxy/model_specs.rs`、`+1/-10`；完整 PR API、空 comments API 與固定-head diff 已保存於 `checkpoint-tailwind4-braces/upstream-3742-20261024/pr-3742.json`、`pr-3742-comments.json`、`pr-3742.diff`。

| 項目 | 判定 | 實際差異、fork 對照與重新開案條件 |
|---|---|---|
| PR #3742 | 延後／不採用 beta `-1` 語意 | 上游把 Claude low/medium/high 與未分級模型的**負數**設定由 `Some(-1)` 改為 `None`，讓其 beta pipeline 從官方 model struct 取預設（宣稱如 1024）；0 本來已回 `None`，不由此 hunk 改寫。fork 的 `model_specs.rs:421-470` 已有不同的 `claude_mode`、effort／suffix 分級與未分級 `claude_budget`／`claude_high` precedence；`config.rs:557-564,611-621` 的本地預設又是 budget 16384、low 1024、medium 4096、high 16384，與上游聲稱的單一 fallback 不同。fork 的 `pipeline/inbound.rs:543-583` 只有 resolver 回 `None` 時才依 tiered 規則不注入數值，因此整合負數 fallback 前仍須連同未分級 Claude 與 client/gateway authority 驗證 request body；0 與正數則是 config migration 的不回歸邊界，不是本 patch 的直接改動。#3735 也仍缺 Gemini 4 Argon／provider 400 capability contract，不能以 beta 單測把未公開的官方模型預設當跨協定事實。需遮罩 model-spec snapshot 與 config migration fixture 覆蓋 low/medium/high/未分級、`-1`/0/正數、client/gateway、三協定、maxOutputTokens guard、unsupported model 400/no-retry；確認本 fork 應否保留 16384 等既有值後，才以獨立產品批次評估。 |

> 本項為已讀治理結論，**不表示 Claude／Argon default budget 已在 fork 採用、回退、重現或修復**。strict 重跑只在固定 PR 且無新增項目時，候選 PR watermark 才由 `#3741` 推進至 `#3742`；issue／release／commit 水位不變。

### 附錄 A. 2026-10-19 歷史停點：coverage 與第一批 12 commits（保留歷史證據，計數已過期）

- **範圍**：`b601f5e7375343343922ccab5e50653bc3450c3b..9f8e4f24d61b33fa80b8078d104c942752a5fa0b`；162 commits、161 files、53,124 additions／26,597 deletions。完整 SHA coverage、每筆檔案／patch 的可重現 Git 指令、既有 exact-patch 證據映射，保存於 `checkpoint-tailwind4-braces/upstream-v498-release-review/coverage.json`。
- **誠實水位**：只建立 release coverage；`reviewed_release` 仍為 `v4.9.6`、`reviewed_through` 仍為 `b601f5e7375343343922ccab5e50653bc3450c3b`。本節不表示 `v4.9.8` 已完整覆核，更不表示產品採用。
- **覆蓋計數**：12 筆本批實讀、15 筆由既存保存完整 PR diff 精確映射、135 筆待覆核（合計 162）。三個 merge commit 亦列入 coverage；不以 merge 標題取代實際父 patch 審查。

| SHA | 判定 | 實際 diff／fork 差異與重啟條件 |
|---|---|---|
| `5ec12dbc70fab00347a7dc4d0d715d23994644bd` | 延後 | Claude SSE 斷流統一為 `overloaded_error`；fork 有輸出型別但無 malformed-SSE／自動重試 parity。需該 transport fixture。 |
| `7838fc07a1c802fe412bb792411b1b2394ae1398` | 監看 | #3613 merge metadata；實際內容由前一 SHA 覆核，不能以 merge 標題當採用證明。 |
| `29694adc1f96f227b072aa24171e775aa587b758` | 延後 | Linux 透明視窗／DMABUF 調整；fork 仍保留 Linux override 與 transparent 設定。需 Linux/Wayland 圖形驗收。 |
| `4638fe20df9fc95bc5346857a9af1abe92a2e2e4` | 拒絕 | 上游 beta release/version metadata，不適用 fork release channel；僅另行 release packet 才評估。 |
| `f73c290b1f5869d70063cb585b2bd3109a1f6ec2` | 延後 | Cowork estimator／180 秒 first-byte 與 compaction；需遮罩 50-turn、tool schema、thought signature、timeout/rotation fixture。 |
| `365be17fb660c8162b2678af6c55ac026a36dfb2` | 延後 | Cowork/Code header、system blocks、model tier；需 desktop host＋multi-block routing fixture。 |
| `e779db902c70eb885dbfb4a7817c5d8f074be1c0` | 延後 | Cowork/Code 與 continuation state 分離；需 compaction continuation state-machine fixture。 |
| `c8dc07cdd0523acba6929db1dd88c9a476c672b1` | 延後 | generic CLI header classifier；需 sanitized desktop/wrapper header fixture。 |
| `d1fb5839fb3c53420ef9a91ad09796a9b775afe8` | 拒絕 | 僅為未採 Cowork patch 的 format follow-up；若父功能採用才重開。 |
| `9206be9e53b05ed71d87aa4b7fc58304ac3b65f2` | 延後 | quota-400 bisection trimming 耦合 compaction；需可重現 upstream 400＋trim/rotation fixture。 |
| `7da339e6acf7343dbf2576fbfba4dadebaf70d42` | 延後 | signature/cache invalidation；fork 的 session/cache 隔離尚未驗證。需 tenant/session deletion、continuation、400 fixture。 |
| `e6c09fc54f3f5496b6e71b1201dc6bed1ad34aba` | 延後 | Claude Desktop 3p header 調整；需 sanitized 3p header classification／bypass-regression fixture。 |

> 本批沒有採用上游產品 patch。既有 exact-patch 映射僅證明先前已讀相同上游 diff；它不等於 fork 已採用。特別是未發布 schema 候選與 #3703/#3706 proxy 風險均仍未修復。

## 0. 2026-10-18 上游增量覆核：PR #3685–#3706／Issue #3684–#3707

- **範圍與證據**：逐筆閱讀 `lbjlaq/Antigravity-Manager` 的保存 metadata、完整 PR diff、issue 本文與當時留言：`checkpoint-tailwind4-braces/upstream-3684-3707/{pr-*.json,pr-*.diff,issue-*.json,issue-*-comments.jsonl}`；並對照本 fork `140d663a` 的實際程式路徑。此節的「採用候選」僅表示應另立有限批次評估，**不是已採用或已修復**。
- **不變基線**：release `v4.9.6`、commit `b601f5e7375343343922ccab5e50653bc3450c3b` 不變；本輪只在完成每筆覆核後更新 PR／issue review watermark。

### 0.1 Pull requests

| 項目 | 判定 | 實際差異、fork 對照與可驗證後續條件 |
|---|---|---|
| PR #3685 | 延後：獨立 retry/backoff 候選 | diff 改 `modules/quota.rs`、`handlers/common.rs`、`token_manager.rs`、`upstream/client.rs` 等的零秒 reset／冷卻策略；fork 仍有 `proxy/rate_limit.rs` 的 optimistic reset 與 `token_manager.rs` 呼叫。Issue #3684 後續留言已撤回「新二進位直接造成 429」的因果判定，不能以此直接移植。需先有 fake-clock、多帳號、429 分類與 endpoint health fixture。 |
| PR #3687 | 延後：小型相容候選 | diff 只改 `handlers/common.rs`，使 `extract_retry_after_seconds` 接受小寫 `wait`；fork 現有同函式及測試僅覆蓋 `Wait`。需有實際小寫訊息 fixture 與輸出 `Retry-After` header regression，才可採用。 |
| PR #3689 | 延後 | diff 跨 Claude request/handler/stream、collector 與 `prompt_sanitizer.rs`，含 Claude Code 2.1.301 協定及 WAF 推論；fork 已有 `mappers/claude/request.rs`／`prompt_sanitizer.rs` 的 `CLAUDE_CODE_CLI_IDENTITY`。未保存可公開、無敏感資訊的 2.1.301 wire fixture 前，不移植多點協定與識別變更。 |
| PR #3691 | 拒絕目前 patch；持續觀察 | diff 移除 Prod endpoint 並調整 120 秒 stream watchdog；fork `upstream/client.rs` 仍有 `Prod` 與 `Sandbox → Daily → Prod` fallback。未重現 endpoint 問題，且 #3684 的 429 因果已被更正；須以 endpoint 400/429/5xx 與 first-byte 60/120 秒 fake transport fixture 證明。 |
| PR #3694 | 部分已有獨立候選，其餘延後 | diff 混合 schema、rate/retry、prompt、token 多項變更。`security/tool-schema-main-port` 有未合併的 strict schema 候選，採 typed depth/resource error；刻意**不**採 upstream `active_refs` 循環降級為 terminal object 的語意變更。該候選仍待獨立 review/owner CI；其餘 rate/retry/prompt 需逐項另立驗證。 |
| PR #3696 | 延後 | open diff 跨 auto-switch、DB、pipeline、stream lifecycle、token manager，涉及角色輪替與工具順序。需協定順序／失敗回復 fixture，不能由靜態 diff 直接採用。 |
| PR #3698 | 延後 | open diff 變更多長 context、quota/retry、signature 與多個 handler/collector。需提供 provider timing、quota 與 stream signature 的可重現 fixture，才評估。 |
| PR #3699 | 延後 | `handlers/openai.rs` 的 in-flight accounting／response path diff；PR 明示只是 static audit，沒有 production observation。需測試 stream/non-stream 並發與實際 route canonicalization。 |
| PR #3700 | 延後 | `session_manager.rs` 大幅變更 session fingerprint／multimodal；無可公開的穩定 fingerprint fixture，且不得以原始敏感 payload 作測試輸入。 |
| PR #3701 | 延後 | `mappers/claude/request.rs` 與 `upstream/client.rs` 處理 orphan tool result／最後 endpoint watchdog；需 malformed tool-result 與最終 endpoint hang 的 fake transport fixture。 |
| PR #3702 | 延後 | `model_specs`、`pipeline/inbound.rs`、`upstream/client.rs` 增加 countTokens／thinking config；公開 Gemini 文件不等於 fork 的 internal provider contract。需經核准的內部 request-shape/capability fixture。 |
| PR #3705 | 延後 | `pipeline/estimator.rs` 改 Cowork token estimator；需精確 Cowork compression/token-threshold fixture，現無契約證據。 |
| PR #3706 | 採用候選：高優先安全後續 | `proxy_pool.rs` diff 處理 authenticated proxy health、credentials 與 direct fallback；fork `proxy_pool.rs:133,195` 明確記錄路由至 `Direct`。須另立安全批次，以 fake authenticated HTTP/SOCKS proxy 驗證 health failure 不外洩至 direct、credentials 不可讀／不記錄、專用帳號不跨路由；未完成前不宣稱已修。 |

### 0.2 Issues

| 項目 | 判定 | 實際內容、fork 對照與可驗證後續條件 |
|---|---|---|
| Issue #3684 | 拒絕原因果主張；監看 | 本文稱 harness／identity 觸發 429，但後續留言確認舊 process 在 PR #3685 編譯／重啟前已成功 11 分鐘，不能把 binary/harness 當因果。fork identity sanitizer 僅證明轉換存在，不證明 provider enforcement；若重現，需遮罩 response 的受控比較，不能 spoof/bypass。 |
| Issue #3686 | 拒絕 | 是外部 agy shell wrapper 內硬編碼 `GEMINI_API_KEY="sk-"`／localhost 的提議，非 app 整合。除非 owner 要求該 CLI 功能且先定義安全 credential storage、Windows 路徑與 parity，否則不納入。 |
| Issue #3688 | 延後／監看 | thinking_budget RFC 與「已支援 custom budget」留言；fork `pipeline/inbound.rs` 有 client-direct 設定，但公開文件不足以證明 internal provider contract。需 capability/request fixture。 |
| Issue #3690 | 採用候選：獨立 schema 批次待驗收 | Docker OOM 報告的重複 schema flatten 是 strict schema 候選的風險來源；候選仍未合併，採 typed error 而非 silent fallback。需 fresh review、owner CI 與 in-memory depth/cycle/resource tests 成功後才可稱修復。 |
| Issue #3692 | 延後 | Gemini 4 Argon 的 reverse-engineered root-cause／beta 建議，缺 model discovery 與 request/response 契約；不得以猜測改 production。 |
| Issue #3693 | 拒絕作為整包修復依據 | 38 項 static audit 應逐項拆分；本輪只對已具體的 #3690 等個案建候選，不接受 blanket patch。 |
| Issue #3695 | 延後 | 六項 audit 對應 PR #3696；以該 PR 的協定與失敗回復 fixture 為採用門檻。 |
| Issue #3697 | 延後 | 十二項 audit 對應 PR #3698–#3705；各項須分別有可驗證契約，不能整包接受。 |
| Issue #3703 | 採用候選：高優先安全後續 | authenticated proxy health／direct fallback 風險與 fork `proxy_pool.rs:133,195` 的 `Direct` 路徑相符。需 isolation fixture 證明 proxy 失敗不改走 direct、credentials 不寫 log；未實作。 |
| Issue #3704 | 拒絕／不適用 | 地理定位錯誤已在留言中標示修正，屬多 NIC／soft-router 情境，沒有本 fork 可採用程式差異；僅在有目前 provider response 細節時再查。 |
| Issue #3707 | 拒絕：規格不足 | 本文僅「request adapt dsh」，沒有問題、契約、重現步驟或可驗收範圍；需完整 specification 後才重新開案。 |

**watermark 結論**：以上 24 項均已逐筆實讀，僅將 `reviewed_pr_through` 推進至 `3706`、`reviewed_issue_through` 推進至 `3707`；這些水位表示已覆核，絕不表示產品已採用。未實作的候選（特別是 #3690／#3694 schema 與 #3703／#3706 proxy）保留為獨立、可測試的後續工作。

- **覆核時間**：2026-09-26（第二輪，接續同日第一輪的獨立覆核）
- **覆核對象**：`SanHsien/Antigravity-Manager`（fork from `lbjlaq/Antigravity-Manager` @ `v4.8.1` / `27ee35b7`）
- **執行環境**：Windows 11 原生（PowerShell / Node.js v26.7.0 / npm 11.19.0 / Python 3.14 / Git 2.55）
- **本輪異動 commit**：`1334af79`（改寫本檔＋修 Deploy Pages 閘門，已被下一步取代）→ `2a9b9e03`（移除 Deploy Pages workflow、清 npm audit）→ 本次 commit（觸發上游 issue triage、恢復 dev_check 綠燈、重寫本檔）

---

## 1. 覆核結論

**目前狀態：`dev_check.ps1` 綠燈，`npm audit` 0 vulnerabilities，CI 三個 workflow（CI / Upstream check）綠燈，Deploy Pages workflow 已移除不再是紅燈來源。**

上一輪覆核發現的兩個問題本輪都已處理：
1. `Deploy static content to Pages` workflow 因這個 fork 從未啟用 GitHub Pages 而必然失敗——維護者確認本 fork 不需要 Pages 網站，**直接刪除該 workflow**（而非上一輪暫定的條件閘門）。
2. `npm audit` 原有 24 筆漏洞（2 low / 15 moderate / 7 high），透過 `npm audit fix`（無 `--force`）與移除未使用的 `vitepress` devDependency 全部清除，見第 2、3 節。

---

## 2. `npm audit` 修復過程與證據

### 2.1 修復前（本輪覆核首次 `npm ci` 後）

```
npm ci
added 821 packages, and audited 822 packages in 49s
24 vulnerabilities (2 low, 15 moderate, 7 high)
```

### 2.2 `npm audit fix`（無 `--force`，semver-safe）

```
added 3 packages, removed 17 packages, changed 50 packages, and audited 808 packages in 16s
3 vulnerabilities (2 moderate, 1 high)
```

清掉 21 筆。剩餘 3 筆（`esbuild <=0.24.2` moderate、`vite <=6.4.2` high/moderate 混合、`vitepress <=1.6.4` moderate）**全部**來自 `vitepress` 私有依賴樹（`node_modules/vitepress/node_modules/{vite,esbuild}`），`npm audit fix` 回報 `No fix available`。

### 2.3 移除未使用的 `vitepress`

- 全 repo 搜尋（`package.json`、`src/`、`docs/`、`tools/`、npm scripts）找不到任何地方引用 `vitepress`——它是完全沒被呼叫的 devDependency。
- `vitepress` 目前最新穩定版仍是 `1.6.4`（同樣受影響），下一版只有 `2.0.0-alpha.*`，沒有非 alpha 的修復版本可升，所以「升級」這條路不通。
- 決定：**從 `package.json` 移除 `vitepress`**，重新 `npm install` 產生 lockfile。

```
npm install
removed 62 packages, and audited 746 packages in 2s
found 0 vulnerabilities
```

- 移除後跑 `npm run build`（`tsc && vite build`）確認未破壞任何東西：

```
✓ 17041 modules transformed.
...
✓ built in 1m 23s
```

移除決定與理由已記錄於 `FORK.md`「相依套件偏移」一節（依維護者指示，所有偏離上游 `package.json`/`package-lock.json` 的地方都要留痕）。

### 2.4 Dependabot alerts（`gh api repos/SanHsien/Antigravity-Manager/dependabot/alerts`）

- Dependabot security alerts 與 automated security fixes 已由維護者／主 session 開啟（本次覆核僅用 `gh api` 讀取驗證，未重新切換設定）：
  - `GET .../vulnerability-alerts` → `204 No Content`（已啟用）
  - `GET .../automated-security-fixes` → `200 OK`（已啟用）
- 目前列出的 alerts 全部是 **npm 生態系**（`colord`、`browserslist`、`mermaid`、`dompurify`、`vite`、`js-cookie`、`lodash`/`lodash-es`、`uuid`、`rollup`、`picomatch`、`yaml`、`esbuild` 等，多筆 `state: open`，少數 `auto_dismissed`）。這批是 Dependabot 對現有 `package-lock.json` 的历史掃描結果，與本次 `npm audit` 抓到的 24 筆有重疊但編號體系不同（Dependabot 以 GHSA 為單位、按套件版本區間列出，不會因為某個套件被移除就自動清空舊 alert，需要等下次掃描或手動 dismiss）。**這些 Dependabot alert 條目不在本次「待維護者決策」範圍內處理**，因為 `npm audit` 這條路徑（實際 lockfile 狀態）已驗證歸零；是否要手動到 GitHub UI 把 Dependabot 上對應已解決套件的 alert 標記為 resolved，留給維護者決定。
- **Cargo 生態系 alerts：目前 0 筆**（`gh api .../dependabot/alerts --jq '[.[] | select(.dependency.package.ecosystem=="cargo")] | length'` → `0`）。可能是還在建立索引（維護者在同一時段剛啟用），也可能 Rust 依賴目前沒有已知漏洞。本機沒裝 `cargo`，依指示不動 `Cargo.lock`/`Cargo.toml`。**列為待觀察的 open item**，之後重新查一次確認是否跑出新項目。

---

## 3. GitHub Pages 移除

- `gh api repos/SanHsien/Antigravity-Manager --jq '.has_pages'` → `false`：這個 fork 從未啟用過 GitHub Pages。
- 繼承自上游的 `.github/workflows/deploy-pages.yml` 因此在每次 push `main` 時都失敗：

  ```
  ##[error]Get Pages site failed. Please verify that the repository has Pages
  enabled and configured to build using GitHub Actions ...
  HttpError: Not Found
  ```

- 維護者決定本 fork 不需要 Pages 網站 → **直接刪除該 workflow**（上一輪覆核暫時加了條件閘門，這次改為直接刪除，更乾淨）。
- 已確認 repo 內（README、`docs/`、`web_site/`、`package.json`、`src-tauri` 設定、`index.html`）沒有任何 `github.io` / Pages 相關連結需要改寫——`lbjlaq.github.io` 只出現在 GitHub repo 設定的 homepage 欄位，不在任何檔案內。該欄位已由維護者清空（`gh api repos/SanHsien/Antigravity-Manager --jq '.homepage'` 現在回傳空字串），本次覆核未變更任何 repo 設定，只是驗證這件事已完成。
- `web_site/`（`index.html`、`qa.html`、圖片）是上游原始靜態頁原始碼，維持不動——沒有東西建置或部署它，留著只是縮小與上游的 diff，不影響本 fork 運作。

---

## 4. 上游 issue/PR Triage

依 `tools/upstream_baseline.json` 的既有機制（`reviewed_pr_through` / `reviewed_issue_through`），本輪 triage：

| 項目 | 判定 | 理由 |
|---|---|---|
| PR：無新項目（`> #3521`） | — | `gh pr list` 確認上游沒有新 PR |
| Issue **#3523**「你们有遇到死循环的情况吗 感觉昨晚开始gemini开始死循环了？」 | **Skip / not applicable** | 上游維護者自己回報的產品行為問題（Gemini 陷入迴圈、不呼叫編輯工具），無重現步驟、無留言、無 label。本 fork 的 overlay 只碰文件/工具/CI，未修改任何 pipeline 或協定邏輯，這個問題與本 fork 的維護範圍無關；待上游自己 triage 或釋出修復後，下次 `check_upstream_updates.py` 抓到新 release 時一併重新檢視。 |
| Issue **#3524**「反代报错400 User location is not supported for the API use」 | **Skip / not applicable** | 使用者所在地區不被 Google API 支援的求助；根因與 #3525 相同，一併追蹤。 |
| Issue **#3525**「sandbox 返回地区错误但 daily 可用：HTTP 400 阻止上游回退（v4.8.1）」 | **Defer / track upstream** | 真實 bug：sandbox 回地區錯誤時沒有回退到 daily。上游 PR #3526 已提出修正、尚未合併；待上游合併或發行新版時依 release 追蹤一併帶入，不在 fork 先行 cherry-pick。 |
| PR **#3526**「fix(proxy): prefer daily upstream before sandbox」 | **Defer / track upstream** | #3525 的修正，OPEN 未合併。合併後隨上游 release 帶入。 |
| Issue **#3527**「怎么突然开始全部 403了」 | **Skip / track upstream** | 多位使用者同時回報全面 403、重新授權無效，留言指向 Google 端近期異常，不是本 fork 程式錯誤；上游若有修正隨 release 帶入。 |

處理後 `tools/upstream_baseline.json.reviewed_issue_through` 已由 `3519` 提升為 `3527`（#3523–#3527），`reviewed_pr_through` 由 `3521` 提升為 `3526`。

---

## 5. `dev_check.ps1` 最終實跑（本輪，非沿用舊輸出）

```
==> Checking Frontend Build (npm run build)
✓ 15025 modules transformed.
✓ built in 19.40s
==> Compiling Python tools
==> Checking fork document links
共 8 份 overlay 文件，0 份有缺檔。
==> Checking upstream updates
## Upstream pull requests
Triaged through #3521.
No new items above that number.
## Upstream issues
Triaged through #3527 (issues) / #3526 (PRs).
No new items above that number.

WINDOWS DEV CHECK GREEN
```

---

## 6. CI 狀態

| Workflow | 前一輪結論 | 本輪 push 後 |
|---|---|---|
| CI（前端建置 + 3 平台 Rust fmt/clippy/check + Tauri debug build） | ✅ success | 待新 commit push 後以 `gh run list` 覆核 |
| Upstream check | ✅ success | 同上 |
| Deploy static content to Pages | ❌ failure（已知必然失敗） | 已移除，不再產生 workflow run |

（本節於 push 後以實際 `gh run list` 結果為準，見送出後的 commit 訊息與後續覆核。）

---

## 7. 第二輪：依賴安全與地區錯誤回退（2026-09-26）

### 7.1 Dependabot PR 合併

Cargo 生態系 alert 建好索引後出現 15 筆（全在 `src-tauri/Cargo.lock`）。Dependabot 開的 10 個 PR 逐一讀完 diff（只改 lockfile、來源皆 crates.io／npmjs.org、每個 PR 7 項 CI 綠燈）後 squash merge：#10 `rustls-webpki`、#11 `quinn-proto`、#8 `tar`、#9 `serde_with`、#7 `dompurify`、#3 `colord`、#2 `postcss-selector-parser`、#4 `decode-uri-component`/`query-string`、#5 `baseline-browser-mapping`、#1 `browserslist`。

#8、#9 另帶入 `windows-sys`／`windows-core` 的較舊版本（皆在各 crate 宣告的版本範圍內，CI 三平台綠燈），只是多保留幾份舊版 Windows 綁定，無安全影響。

### 7.2 手動升級（本機 rustup minimal，無 MSVC，編譯驗證靠 CI）

| 項目 | 變更 | commit |
|---|---|---|
| Tauri origin confusion（Windows/Android 會把遠端頁面當本地來源） | `tauri` 2.10.2 → 2.11.1（`cargo update -p tauri --precise 2.11.1`，連帶 tauri-build/runtime/wry/tao）；npm `@tauri-apps/api` ^2.11.1、`@tauri-apps/cli` ^2.11.5 對齊版本檢查 | `aef80c8b` |
| `rand` 0.8.5 unsound | `rand` 0.8.5 → 0.8.8 | `aef80c8b` |

### 7.3 標記可接受風險（Dependabot dismissed: tolerable_risk，附理由）

| Alert | 原因 |
|---|---|
| #55 `lru` 0.13 | 被 `rquest` 5.1（`lru ^0.13`）綁住；`rquest` 已停更並改名 `wreq`，根治需更換 HTTP client。 |
| #54 `glib` 0.18 | 來自 Tauri Linux GTK3 堆疊，fork 無法單獨升級；僅 Linux。 |
| #63 `rand` 0.7.3 | `phf_codegen` 的 build-dependency（建置期程式碼產生），執行期 `rand` 已升到 0.8.8。 |

### 7.4 地區錯誤回退（上游 #3525；不採用上游 PR #3526）

上游 PR #3526 把端點順序改成 daily 優先，會改變所有使用者的行為。本 fork 改為保留原順序，只有收到 HTTP 400 且內容含 `User location is not supported` 時才切到下一個端點；其他 400 讀出後原樣重建回傳（`rebuild_response`，移除已解碼的 `content-encoding`／`content-length`）。

- `src-tauri/src/proxy/upstream/client.rs`：`is_location_unsupported()`、`rebuild_response()`、回退分支與兩個單元測試；`Cargo.toml` 加 `http = "1"`（依賴圖中已有 1.4.0）。
- commit `81909ac4`（首次 CI 因 rustfmt 格式失敗）→ `aef80c8b` 套用 rustfmt，本機 `cargo fmt -- --check` 通過。

### 7.5 CI（`aef80c8b`，run `36249443064`）

Build Frontend、Check Rust Code（ubuntu／macos／windows-2025：fmt＋clippy＋check＋測試）、Build Tauri App（三平台）全部 success。

### 7.6 上游分流補記

#3524–#3527 記錄於第 4 節表格；`tools/upstream_baseline.json`：issues through `3527`、PRs through `3526`。本機 `tools\dev_check.ps1` → `WINDOWS DEV CHECK GREEN`。

---

## 8. 待觀察（Open Items）

1. **HTTP client 遷移**：`rquest` 已停更（改名 `wreq`），`lru` 警示要根治需換 client，屬上游層級改寫，待上游處理或另案評估。
2. **地區錯誤回退**：無法在本機以真實帳號重現，只有單元測試＋CI 驗證；上游若合併 #3526 或另有修法，同步時需比對後擇一，避免兩套邏輯疊加。
3. **上游全面 403（#3527）**：Google 端異常，持續觀察上游 release。
4. 是否要重新引入文件產生工具（`vitepress` 或替代品）；目前完全未使用，已移除。
5. **上游 v4.8.4 整批合併**：見第 9 節，adoption pending（本機無 MSVC/cargo，Rust 變更無法在 `dev_check` 驗證；與 fork 地區回退分歧）。

---

## 9. 上游 v4.8.4 審查（2026-09-30）

範圍：`27ee35b`（v4.8.1）→ `0269f04`（tag `v4.8.4`）共 40 commit；PR `#3541`–`#3557`（9 筆）；issue `#3528`–`#3566`（30 筆）。release 軌，不審查 tag 之後的 `d7438d61`。

**總決策：adoption pending，本輪不合併任何上游程式碼。** 理由：(1) v4.8.4 是同一批 proxy pipeline 重構（簽章 sentinel、端點順序、工具封包），commit 互相依賴，無法乾淨挑出單一小修復；(2) 上游 `bbbf734`／`635767f` 改為 daily 優先，與 fork 在 `client.rs` 的地區錯誤回退（第 7.4 節）分歧，需擇一，不可疊加；(3) 本機無 cargo/MSVC，`dev_check` 只覆蓋前端建置，Rust 變更只能靠 CI 事後驗證。維護者決定要跟 v4.8.4（或更後的 release）時，建議整批合併並先在分支上跑 CI。

### 9.1 Commit（40 筆，依類別）

| 類別 | Commit | 決策 |
|---|---|---|
| Release／版號／changelog／merge（12） | `9c17149` `ca7598e` `ad07a38` `06f458d` `0269f04` `7c0b574` `08187c3` `cd30a5b` `ee7b9a6` `9243338` `6bf17c1` `a9c1ffd` | not-applicable：版務與 merge 標記；`6bf17c1`／`a9c1ffd` 是 #3520／#3521 的空 merge，實質內容見下方 `399e334`／`0708ec2` |
| Gemini 簽章／thinking／工具封包 pipeline（12） | `775158d` `7d6f8c7` `fa5fbf3` `1ba7f17` `dbbfb07` `5321c49` `639209b` `441510d` `2bb52ee` `c8529c4` `68e7310` `219b850` | adoption pending：相依的整批重構（見總決策）；對應使用者回報的 `thought_signature` 400（#3529／#3531／#3535） |
| 端點順序／per-account client（2） | `bbbf734` `635767f` | adoption pending：與 fork 地區回退分歧，需擇一；`635767f` 另動 `AGENTS.md`、PR 模板、`RELEASE_GUIDE.md`，合併時須保留 fork 版本 |
| 功能（4） | `399e334`（週配額重置統計）`0708ec2`（帳號優先度設定）`7ed6b83` `34dcacf`（更新檢查雙軌／自訂端點） | follow-upstream：非缺陷修復，涉及 UI、設定與 Rust；更新檢查指向上游 release，fork 不採用 |
| 非 Windows 編譯修復（3） | `ee83986` `999af6c` `1899489` | not-applicable：修的是上游同批 commit 引入的編譯錯誤，隨整批合併才有意義 |
| 文件／連結（7） | `d6f9e5e` `3b4ff8e` `9fcbc5b` `572a9e8` `6a0b72e` `e505152` `4561638` | not-applicable：README 為 fork 自有版本；Docker beta 拉取說明與 JeikCode 導覽屬上游作者專案推廣 |

### 9.2 Pull requests

| PR | 決策 | 理由 |
|---|---|---|
| #3541 #3542 #3544 | follow-upstream | 上游已合併，屬 v4.8.4 之後的 proxy 修復（HAR 工具鏈、`data:image` 誤判、`toolConfig`）；隨下個 release 整批帶入 |
| #3543 #3554 | follow-upstream | 上游已關閉未合併；待上游另案修復 |
| #3549 #3553 #3557 | not-applicable | `--minimized` 啟動、移除 WebView2、prompts 同步（2582 檔）皆已關閉未合併 |
| #3552 | not-applicable | 僅上游 release workflow 的 Rust cache |

### 9.3 Issues

| Issue | 決策 | 理由 |
|---|---|---|
| #3529 #3531 #3535 | follow-upstream | `thought_signature` 缺失 400；對應 C 類簽章重構，隨整批合併 |
| #3537 #3539 #3540 #3558 #3560 #3561 #3562 | follow-upstream | 上游 pipeline 缺陷（orphaned tool_result、`googleSearch` 注入、`data:image` 誤判、結尾為 model turn、多圖 tool_result 順序、`toolConfig` 被剝除）；未在 fork 先行修補 |
| #3545 #3547 #3556 #3564 | follow-upstream | 功能請求／顯示 bug（圖片上限、`/v1/model/{id}`、儀表板 5h／週配額顯示）；上游未列入 v4.8.4 |
| #3551 #3536 | not-applicable | 針對 v4.8.5／v4.8.6 beta 的回歸；本 fork 追 release 軌（#3536 已關閉） |
| #3538 | not-applicable | 針對 `hermes_sync.rs` 的 yaml-rt workaround 移除建議；本 fork 未修改該檔，隨上游處理 |
| #3563 #3566 #3546 #3550 | not-applicable | RFC／指南／公告，非缺陷 |
| #3528 #3530 #3532 #3533 #3534 #3548 #3555 #3559 #3565 | not-applicable | 帳號登入／授權／403／預熱／環境求助；#3559 回報刷新即恢復，屬 Google 端異常（延續 #3527） |

共 30 筆 issue、9 筆 PR、40 筆 commit 全數 triage；水位：`reviewed_release=v4.8.4`、`reviewed_through=0269f045f4e35f34b9ee3b3bcd6c0ff1e741378f`、`reviewed_pr_through=3557`、`reviewed_issue_through=3566`、`reviewed_date=2026-09-30`。**Baseline 代表已審查，不代表已合併。**

---

Maintained per `AGENTS.md` 協作約定：修 bug 需回註本檔並附 commit hash；對應 commit：`1334af79`、`2a9b9e03`、`bca736e9`、`49b6f567`、`a7a7ab0e`、`5fba79d0`、`81909ac4`、`aef80c8b`。

---

## 10. 上游 v4.9.6 審查（2026-10-07）

範圍：前次水位 `0269f04`（v4.8.4）至 `b601f5e7`（v4.9.6）共 **174 commit**；另審 PR `#3567`–`#3622`（34 筆）及 issue `#3569`–`#3621`（22 筆）。依 `tools/check_upstream_updates.py` 的 release 軌，v4.9.6 tag 是本次邊界；tag 之後的修正只列為後續追蹤。上游 v4.9.6 release 說明確認它是 v4.9.5 內容的重新發布，並非獨立的程式功能批次。

**總決策：已審查，整批程式碼採用仍 pending。** 本 fork 仍在 v4.8.1 衍生樹；上游這段改動橫跨 proxy pipeline、模型路由、Cowork、帳號處理、桌面端與 UI，共 140 個檔案、約 31,206 行新增／9,802 行刪除。既有第 9 節的地區錯誤回退與上游端點優先序分歧仍未解決。這輪只完成審查與水位，不假稱已合併或已驗證上游整樹。日後若採用，應另開隔離分支處理衝突、CI 與回歸，不能零散 cherry-pick 相依提交。下列每組列出該類**全部**短 SHA；分組計數 `70+18+67+9+8+2=174`。

| 類別 | Commit（全部） | 決策與依據 |
| --- | --- | --- |
| 發版、merge、CI、格式與上游依賴（70） | `87de06cf` `ff8c3870` `100322e3` `10c44ef7` `ba2a3668` `f51a92ca` `e24ed63f` `7850e046` `5e719a9c` `4c709c97` `e4f455c4` `c6d6687e` `c3951922` `b661d301` `f89d262c` `a2464cf3` `c373e161` `3d015d84` `62a23b53` `f67422da` `e99a6586` `4fbdab0b` `69f7a0fb` `02ad2b49` `a3ddf8d5` `9e41d7c8` `de0f0e22` `a978bcc1` `a6637bcd` `bd48eb00` `a2dfd515` `45fc6d37` `72699a7f` `c829cf38` `6eca4510` `3ec6824d` `99c9528a` `6e8b982a` `2201173a` `f666237c` `6a360c3a` `42d9a732` `1d81d64f` `4e10eee3` `be403fe6` `3732e117` `5f952e0b` `04d2fd2c` `b5de8c8f` `e63e8bc0` `39608f2d` `8ab0d37e` `1873899c` `d74ba8f0` `325e787a` `083039d2` `f094b29c` `84b0b71f` `6b3b00a9` `6702090d` `e927fb8d` `f04bce68` `ab176a84` `ff56fed1` `e82405a4` `f2a97ad3` `b5eed068` `b4ff91f1` `56513c7f` `b601f5e7` | not-applicable：上游版號、merge 標記、release workflow 與格式整理不能單獨移植。`e24ed63f` 的 yaml-rt 依賴升級應在採用上游整樹時重新驗證，而非以格式／版務提交直接套入 fork。 |
| 上游文件與品牌（18） | `76124c29` `4568c352` `23d8c11e` `16d3cdbf` `ffdbe996` `d7438d61` `1fbe00f4` `ffc557f0` `b4dafd8c` `a82ee988` `8813f0ad` `1011b684` `67c5fdf9` `9ea713db` `79dc54c3` `277c0062` `6b589798` `80bf086d` | not-applicable：README、changelog、抓包與 Cowork 規格屬上游版本或作者資料；fork 文件與治理指引獨立維護，採用功能時再對照技術文件。 |
| Proxy、模型、Cowork、設定與 gateway（67） | `fe8aee68` `d04fc5fb` `eb5c1e1d` `af0e3224` `0c36bcac` `cc6fb217` `c9be9d05` `41855f7c` `5f0bae66` `3f00eec7` `6b56f5f5` `49f855a7` `3059a2c9` `b57872fc` `ea515250` `45bb067d` `34c2cfc6` `0c88f1b2` `3f8363a4` `2c7cf017` `c5ad0622` `026d4097` `a690dfaa` `3e92accd` `e642d257` `9a547bd4` `36f5706e` `d2150fa3` `7103e28d` `d00085dd` `f3ab5873` `6ea73c46` `9d1690cf` `09bab118` `30654785` `5b337a32` `3be28fe6` `4a1c88b7` `669d6c45` `d0fccd32` `5d5d3537` `0e5a0ca7` `96eb11f1` `5cfc607d` `913c7dda` `84eb5413` `9ca5ad5e` `8fdf6d61` `4e8487df` `331d5982` `fd9c30c6` `322587be` `af5b791b` `11cf588a` `f3d74cf2` `9912ccd9` `2303ed33` `a80cd495` `58a4e1a8` `8f5ff297` `dbd0786c` `aadfa547` `ecdb1862` `0dc45751` `a4903ef5` `215443a5` `04198598` | follow-upstream／adoption pending：同一條 pipeline 的簽章、模型、HTTP/2、429、SSE、Cowork 與路由修正相依。`9912ccd9` 明確修回 `#3571` 引入的危險 HTTP/2 設定，不能只挑前者；`e642d257` 刪除 z.ai/MCP（22 檔、約 2,506 行刪除），會改變 fork 現有功能，採用前須另做產品決策。`913c7dda`／`a80cd495` 的路徑與 process 隔離值得後續優先審查，但非本輪 CodeQL alert 的直接修補。 |
| 桌面端與整合（9） | `675703a6` `38dc82e6` `6e421677` `cb6f1135` `d1ec3fd4` `99d32a68` `68ce996f` `a163b61d` `64bb357f` | follow-upstream／adoption pending：PATH／keyring／資料庫隔離、啟動模式、Linux 圖形與 macOS 重簽需跨平台驗證；本機無 MSVC，不能只憑靜態審查宣稱已驗收。 |
| UI、monitor、i18n（8） | `a60e7d12` `75112aeb` `5994437b` `5d2ac56b` `7c07bb3f` `dad8f006` `4d2b5717` `58a22ea0` | follow-upstream／adoption pending：配額、mini view 與 monitor 改動須跟新資料模型及 UI 一起驗證。 |
| 其他（2） | `4736f80a` `31d219f7` | `4736f80a` not-applicable：只修上游新批次引入的型別／格式門禁；`31d219f7` defer：新增大量錯誤與入參日誌，採用前須先審核憑證與個資遮罩。 |

### 10.1 上游 PR（34 筆）

| 決策 | PR | 理由 |
| --- | --- | --- |
| follow-upstream／adoption pending | `#3567` `#3568` `#3571` `#3574` `#3578` `#3580` `#3584` `#3589` `#3590` `#3591` `#3592` `#3595` `#3599` `#3600` `#3601` `#3602` `#3603` `#3604` `#3606` `#3607` `#3608` `#3609` `#3611` | 已合併到 v4.9.6 邊界的程式碼；依上表按整批處理。`#3571` 的 HTTP/2 PING 之後被 `9912ccd9` 修正。 |
| follow-upstream（tag 之後） | `#3613` `#3615` `#3618` `#3620` | 上游已合併，但不在本次 v4.9.6 tag；等待下一個 release 審查。 |
| follow-upstream（未合併） | `#3616` | 仍開啟的 token stats 功能 PR，不能當作已發布修補。 |
| follow-upstream（tag 之後，未合併） | `#3622` | 2026-10-07 新開、目標 beta 的 Claude SSE 超時／重試修復，對應未解 `#3621`；尚未進入 v4.9.6 release，不能當作 fork 已修。 |
| not-applicable | `#3579` `#3582` | 上游 README 與 Cowork RFC 文件；fork 文件獨立。 |
| not-adopt | `#3583` `#3588` `#3594` | 上游已關閉而未合併；`#3588` 功能由 `#3592` 接替，`#3594` Claude 規格由後續提交處理。 |

### 10.2 上游 issues（22 筆）

| 決策 | Issue | 理由 |
| --- | --- | --- |
| follow-upstream／adoption pending | `#3570` `#3573` `#3577` `#3585` `#3586` `#3587` `#3593` `#3598` `#3605` `#3610` | 上游已關閉的功能缺陷；相關修正分散於上述版本，fork 尚未採用，不能宣稱已修。 |
| follow-upstream（後續 release） | `#3612` `#3614` `#3617` `#3619` `#3621` | v4.9.6 後續 SSE、Cowork、語系與競態回報；`#3621` 仍開啟，下一次 release 繼續追。 |
| needs-info／follow-upstream | `#3572` `#3581` | 登入授權與 Fedora UI 問題沒有足夠 fork 重現資料；先保留觀察，不移植特定修補。 |
| not-applicable | `#3569` `#3575` `#3576` `#3596` `#3597` | 撤回問候、Cowork RFC、社群與第三方訂閱問題，無 fork 程式修補。 |

審查水位：`reviewed_release=v4.9.6`、`reviewed_through=b601f5e7375343343922ccab5e50653bc3450c3b`、PR through `#3622`、issue through `#3621`，日期 `2026-10-07`。**水位只代表逐項審查與記錄，不代表已合併或已驗證上游程式碼。**

### 10.3 新增 issue 審查（2026-10-08）

| Issue | 決策 | 依據與後續 |
| --- | --- | --- |
| [`#3623`](https://github.com/lbjlaq/Antigravity-Manager/issues/3623) | follow-upstream／needs fork reproduction | 回報 v4.9.6 將不存在的 `claude-sonnet-4-6-thinking` 列出並回傳誤導性 429。fork 的 `src-tauri/src/proxy/common/model_mapping.rs` 也有同名映射，因此存在相關風險；上游帳號配額與三次請求紀錄不是 fork 的 runtime 證據。後續須對照帳號可用模型、列表產生及錯誤分類，在隔離測試中驗證後修正；本輪不擅改模型路由。 |
| [`#3624`](https://github.com/lbjlaq/Antigravity-Manager/issues/3624) | follow-upstream／needs timing evidence | 回報 thinking 約 3.5 秒批次送出，原因仍是推測。fork 的 `src-tauri/src/proxy/mappers/claude/streaming.rs` 已有 `thinking_delta`／`signature_delta` 處理，但僅此不能證明或排除延遲。後續須比對上游到達與下游送出時間，區分模型端與 mapper 緩衝；不憑回報直接改簽章或 flush 行為。 |

本次只審查上述兩筆新增 issue；issue 水位提升至 `#3624`，release、commit 與 PR 水位維持不變。決策為追蹤與待重現，未宣稱問題已修復。

### 10.4 Beta 串流回歸與帳號冷卻報告（2026-10-08）

已閱讀下列 PR 的說明、檔案範圍及串流錯誤／超時相關 diff，並對照 fork 的 Claude／OpenAI handler 與 mapper。這輪只記錄決策，不採用上游程式碼。

| 項目 | 決策 | 依據與後續 |
| --- | --- | --- |
| [PR #3625](https://github.com/lbjlaq/Antigravity-Manager/pull/3625) | follow-upstream／未採用 | 針對 beta #3622 的假截斷收尾，改為傳出錯誤並把滑動超時 45 秒改為 120 秒；涉及 lifecycle、handler、mapper、設定與語系。fork 尚未採用該 lifecycle，不能把此修補直接套入，也不能把作者的測試當成 fork 驗收。後續 release 審查需保留「錯誤後不追加成功尾幀」的回歸案例。 |
| [PR #3628](https://github.com/lbjlaq/Antigravity-Manager/pull/3628) | follow-upstream／未採用 | 同一 beta 回歸的另一方案：移除 lifecycle 與全域 120 秒熔斷，回復串流邏輯並使用 `overloaded_error`。與 #3625 方案相互影響，不能兩份任意 cherry-pick。fork 的 Claude mapper 已有 `overloaded_error`，但未做 runtime 串流驗收；等待上游收斂後獨立檢查錯誤後尾幀、長等待及 OpenAI 路徑。 |
| [Issue #3626](https://github.com/lbjlaq/Antigravity-Manager/issues/3626) | follow-upstream／beta 回歸待追蹤 | 回報 #3622 引入的假 `end_turn`／`message_stop`、45 秒滑動超時及 120 秒全域截止時間。fork 未採用該 beta lifecycle；回報不能證明 fork 同樣受影響。保留為後續採用前的測試要求，不宣稱本輪已修或已重現。 |
| [Issue #3627](https://github.com/lbjlaq/Antigravity-Manager/issues/3627) | needs-info／待 fork 重現 | 回報額度充足但帳號池全數冷卻，等待 182805 秒。缺少帳號池與限流時間證據，不能據此縮短冷卻或繞過限流。後續用遮罩後的帳號狀態、冷卻截止時間與實際 provider 回應，區分排程、配額與帳號停用原因。 |

PR 水位提升至 `#3628`，issue 水位提升至 `#3627`；release／commit 水位維持 v4.9.6／`b601f5e7`。上述紀錄表示已審查，並非已採用或通過 fork 的 runtime 驗收。

### 10.5 合成人類訊息回報（2026-10-09）

已閱讀 [Issue #3629](https://github.com/lbjlaq/Antigravity-Manager/issues/3629) 與 maintainer 回覆。決策：follow-upstream／上游已有修正，fork 未採用。作者回報 Gemini defense 的 `ok go on` 可能干擾 Agent 等待人類確認的狀態；maintainer 已確認根因，並指出修正 [d8b6e3f9](https://github.com/lbjlaq/Antigravity-Manager/commit/d8b6e3f90ee8cbd4700c75c876c6998b9f8537f8) 移除末尾 model／assistant turn 的合成 user turn，但仍保留空 user turn 的填補處理。已確認 `v4.9.7-beta.5` tag 存在；本次審查時 GitHub Release API 尚未列出該 release，不把 tag 存在當成正式 release 或 fork runtime 驗收。

fork 的 `src-tauri/src/proxy` 精準搜尋未找到 `ok go on` 或該兩條完整 Defense 訊息；但 `mappers/common_utils.rs` 的 `ensure_gemini_payload_ends_with_user` 確有補齊 user turn，使用 `TRANSIT_DEFENSE_FALLBACK_TEXT = "Please continue your analysis."`。文字不同不代表安全問題不存在，本輪也未修復或驗證它是否被下游視為人類授權。後續應比對來源版本與 request mapper，使用隔離 payload fixture 確認補齊訊息是否被當作人類授權；不得把合成訊息當成操作者同意，也不直接採用未驗證的開關／替代文字方案。issue 水位更新至 `#3629`，其他水位不變。

### 10.6 驗證封禁與管理 API 欄位（2026-10-09）

已閱讀 [PR #3632](https://github.com/lbjlaq/Antigravity-Manager/pull/3632) 的完整三檔 diff，以及 [Issue #3630](https://github.com/lbjlaq/Antigravity-Manager/issues/3630)／[Issue #3631](https://github.com/lbjlaq/Antigravity-Manager/issues/3631) 的回報。決策：follow-upstream／待隔離驗證，未採用。

- fork 的 `refresh_all_quotas_logic` 同樣會跳過 `quota.is_forbidden`，與 #3630 所述循環相關；但沒有本 fork 的實際帳號重現。PR 會在驗證封禁過期後清掉 `is_forbidden` 並允許重新探測，可能增加上游請求，不能僅凭過期就宣稱帳號已解封。後續測試須區分永久禁止、尚在驗證期及已過期可重試三種狀態。
- fork 的 `AccountResponse` 確實缺少 `validation_url`，而前端 `AccountErrorDialog` 有讀取它；#3631 的欄位缺口具有靜態依據。PR 補齊三個 response 建構點並清除過期 URL；採用前須驗證管理 API 序列化、URL 安全檢查與清理一致性，不使用真實帳號作 smoke。

本輪只記錄審查，沒有移植該 PR 或宣稱 runtime 已修復。PR 水位至 `#3632`，issue 水位至 `#3631`；release／commit 水位不變。

### 10.7 Beta 後續項目逐項審查（2026-10-11）

已逐一閱讀下列 issue／PR 的說明與實際 diff，並以 fork 現有對應模組作靜態比對。本輪只更新 `follow-upstream` 紀錄，**沒有移植任何上游程式碼**；release／commit 水位仍維持 `v4.9.6`／`b601f5e7`。

| 項目 | 判定 | 實際 diff 與 fork 對照、後續理由 |
| --- | --- | --- |
| [Issue #3633](https://github.com/lbjlaq/Antigravity-Manager/issues/3633) | defer／follow-upstream | 回報 Claude Code 串流終止、重試與狀態問題，後續由 #3634 的 lifecycle 改寫處理。fork 未採用該 lifecycle，且沒有 fork runtime 串流重現；保留「錯誤後不得追加成功尾幀」作為日後採用前回歸條件。 |
| [PR #3634](https://github.com/lbjlaq/Antigravity-Manager/pull/3634) | defer／follow-upstream | 已關閉且曾合併 beta；實際變更多達 10 檔（Claude/OpenAI handler、mapper、common 與文件），加入 heartbeat、terminal state machine、429/403 分流與 timeout/budget 行為。fork 的 Claude mapper 雖有 `message_stop_sent`，但沒有相同 `stream_lifecycle`／heartbeat 架構；此為相依的協定生命週期改寫，不能片段移植。 |
| [Issue #3635](https://github.com/lbjlaq/Antigravity-Manager/issues/3635) | defer／follow-upstream | 針對 overloaded/error 傳播，與 #3634 同一串流狀態問題相關。fork 已有部分 `overloaded_error` mapper 邏輯，但沒有問題 payload 的 runtime 證據；且需與先前 #3625／#3628 的互斥方案一併判定，不能單獨改尾幀行為。 |
| [PR #3636](https://github.com/lbjlaq/Antigravity-Manager/pull/3636) | not-applicable | 已關閉且合併的 10 檔 React/UI 動畫（entry／hover，含 motion 相關改動），不是安全或功能缺陷修補。fork 已有自己的 UI 與本輪已驗收的 layout；導入會造成無授權的視覺設計變更。 |
| [Issue #3637](https://github.com/lbjlaq/Antigravity-Manager/issues/3637) | needs-info／follow-upstream | Standalone language server 熱切換回報只提供特定 Windows vendor app 經驗，沒有可驗證的目標 executable／版本／父子程序或未儲存緩衝資料。fork 有 integration/process 路徑，但不可據此直接調整程序生命週期；待可重現資料或上游修補。 |
| [PR #3638](https://github.com/lbjlaq/Antigravity-Manager/pull/3638) | not-applicable | 已關閉未合併的 token stats 擴充，實際跨 63 檔、約 +5,407/-1,573，涵蓋資料模型、設定、後端、UI、文件與 heatmap。是未發行大型功能而非可獨立修補，且會和 fork 自有文件／在地化相衝突。 |
| [Issue #3639](https://github.com/lbjlaq/Antigravity-Manager/issues/3639) | defer／follow-upstream | 請求在帳號配額歸零時自動切換；#3642 提出 beta 實作。沒有 fork 帳號排程、速率帳務與使用者選擇的驗收證據，不應藉由猜測直接改切換行為。 |
| [PR #3640](https://github.com/lbjlaq/Antigravity-Manager/pull/3640) | defer／follow-upstream | OPEN beta，`token_manager.rs` 約 +175/-34，將 quota reset 查詢改為 per-account/per-model。fork 有相同 `get_quota_reset_time` 與呼叫點，故具相關性；但 API 語意與模型選擇需 unit/integration 測試，不能只移植函式簽章。 |
| [PR #3641](https://github.com/lbjlaq/Antigravity-Manager/pull/3641) | defer／follow-upstream | OPEN beta，3 個 Rust 檔約 +84，擴展 Imagen grace retry 與 cooldown rescue。fork 已有 `GraceRetry` 與帳號協調邏輯；直接疊加可能重複 retry／冷卻排程，需 account-pool/queue 時序測試後才可評估。 |
| [PR #3642](https://github.com/lbjlaq/Antigravity-Manager/pull/3642) | defer／follow-upstream | OPEN beta，`token_manager.rs` 約 +200/-8，處理固定帳號配額歸零後的自動切換。fork 已有 model quota 與 target filtering；仍需釐清固定帳號語意、限流與使用者意圖，沒有真實帳號或隔離 scheduler 測試時不採用。 |
| [PR #3643](https://github.com/lbjlaq/Antigravity-Manager/pull/3643) | not-applicable | OPEN beta，新增 Veo video 端點、模型 mapping 與 OpenAI handler 路由（5 檔約 +327）。不是本輪安全鏈或既有 bug 修補，也沒有此 API capability 的產品需求；不擴大 fork 功能面。 |
| [PR #3644](https://github.com/lbjlaq/Antigravity-Manager/pull/3644) | defer／follow-upstream | OPEN beta，2 檔約 +63，將 Cowork deep compact 的 immunity／scan 閾值調整為 60／5。fork 沒有對應 compact detector 常數與 RFC state machine，孤立移植只會引入不可驗證的行為差異。 |

水位更新為 PR 至 `#3644`、issue 至 `#3639`，只表示每項已讀說明、相關 diff 與 fork 對照後作出採用判定；**不表示這些上游程式碼已合併、已修復或通過 fork runtime 驗收。**

### 11. Dependency freshness major deferrals 與 Action patch（2026-10-11）

本輪針對 freshness report 的十個過期 major deferral，讀取各發布者的 registry metadata／release notes及 fork 實際引用；只更新有到期點的治理紀錄，沒有變更產品依賴或 Rust runtime。全部十項的 major migration 風險仍成立：

| 項目 | 最新審查版本與來源 | fork 對照與判定 | 下次重查條件 |
| --- | --- | --- | --- |
| `@lobehub/ui` | [`5.57.3`](https://www.npmjs.com/package/@lobehub/ui/v/5.57.3) | v5 要求 Node `>=22.22` 與 `antd ^6.1.1`，但 fork CI 是 Node 20、直接使用 antd 5；defer。 | 核准 Node/antd 協同遷移後，build 與 light/dark UI 驗收。 |
| `@vitejs/plugin-react` | [`6.1.2`](https://github.com/vitejs/vite-plugin-react/releases/tag/plugin-react%406.1.2) | v6 peer 為 Vite `^8`；defer，不能與 Vite 8/Rolldown toolchain 分拆。 | 與 Vite 8 一併遷移並 clean-install build。 |
| `framer-motion` | [Motion upgrade guide](https://motion.dev/docs/react-upgrade-guide)／`14.1.0` | 11→14 跨越 v12 render scheduling 與 v13 Emotion prop-filtering；fork 有 animated modal/mini/debug UI 及 Emotion 相依；defer。 | 動畫互動與 accessibility focused regression。 |
| `i18next` | [`26.4.3`](https://github.com/i18next/i18next/releases/tag/v26.4.3) | `react-i18next` 17 同時將 peer floor 提至 `>=26.2`；fork 的初始化與全部 locale type surface 必須配對驗證；defer。 | 與 `react-i18next` 升級、typecheck、切換語言驗收。 |
| `lucide-react` | [Lucide v1 guide](https://lucide.dev/guide/version-1)／`1.55.0` | v1 移除品牌圖示並將裝飾圖示預設 `aria-hidden`；fork 59 個檔案引用 icons，屬可見及可及性行為面；defer。 | 全部 import audit，加上鍵盤／螢幕閱讀器驗收。 |
| `react-i18next` | [`17.0.16`](https://www.npmjs.com/package/react-i18next/v/17.0.16) | v17 peer 需要 i18next `>=26.2`；不能單獨升級；defer。 | 與 i18next 26 同批驗證。 |
| `vite` | [`8.3.4`](https://github.com/vitejs/vite/releases/tag/v8.3.4) | v8 引入 Rolldown toolchain dependency，且 React plugin v6 peer 為 Vite 8；defer。 | Vite/plugin-react 協同遷移、clean-install frontend build。 |
| `toml` | [`1.1.8+spec-1.1.0`](https://crates.io/crates/toml/1.1.8%2Bspec-1.1.0) | TOML 1.1 新增 inline-table、escape、datetime parse 語意；defer，避免未驗證地改寫設定解析。 | 與 `toml_edit` 升級、managed-config fixtures、完整 Tauri build。 |
| `toml_edit` | [`0.25.17+spec-1.1.0`](https://crates.io/crates/toml_edit/0.25.17%2Bspec-1.1.0) | `cli_sync.rs` 直接用 `DocumentMut`/`Item` 改寫 CLI TOML；格式保留與 parser 行為需要驗證；defer。 | 與 `toml` 升級、preservation fixtures、完整 Tauri build。 |
| `windows` | [`0.62.2`](https://crates.io/crates/windows/0.62.2) | 0.x minor 為 major-series；fork 直接使用 Windows shortcut/COM bindings；defer。 | Windows shortcut test 與 Windows Tauri debug/signed build。 |

Actions 的官方 release notes已覆核並直接採用 patch：download/upload artifact `v8.0.2`／`v7.0.2` 改善 429 Retry-After；setup-node `v7.1.0` 增加版本驗證與 manifest retry；CodeQL `v4.38.3` 更新 bundle 並修正 custom-query bundle 選擇。本輪更新的 Action `uses:` 都維持不可變 commit SHA 與版本註解，沒有轉為 floating tag；release workflow 沒有被執行。

### 12. 新增 upstream beta／issue 逐項審查（2026-10-11）

已讀取下列五個 OPEN beta PR 的說明與實際 diff，以及 [Issue #3648](https://github.com/lbjlaq/Antigravity-Manager/issues/3648)；並對照 fork 的相應模組。這一輪只更新治理水位，**沒有移植上游程式碼或變更產品 runtime**；release／commit 基線維持 `v4.9.6`／`b601f5e7`。

| 項目 | 判定 | 實際 diff、fork 對照與後續 |
| --- | --- | --- |
| [PR #3645](https://github.com/lbjlaq/Antigravity-Manager/pull/3645) | defer／follow-upstream | 對 `token_manager.rs` 加入 weekly reset 欄位、24 小時 EDF 優先權與約 344 行排程變更。fork 有 model quota／reset 排程，但沒有此週期資料契約或對應測試；這會改變帳號選擇與限流行為，須以遮罩 quota fixture 與 scheduler 時序測試整批驗證，不能片段採用。 |
| [PR #3646](https://github.com/lbjlaq/Antigravity-Manager/pull/3646) | defer／follow-upstream | 對 `model_mapping.rs` 正規化 Claude Pro tier alias 至 Gemini 上游 ID。fork 有同一 mapping surface，但 custom mapping、實體 upstream ID 與 provider alias 的優先順序相依；上游 PR 仍 OPEN 且未有 fork 的問題請求重現，待以 alias matrix／實際 provider error fixture 驗證後再決定。 |
| [PR #3647](https://github.com/lbjlaq/Antigravity-Manager/pull/3647) | not-applicable | 將 Cowork compact 的免疫 lease／掃描深度改為 90 秒／五則，連同 README。fork 沒有相同 Cowork compact detector state machine；單獨加入常數不會修到既有路徑，且屬 beta 行為調校，不擴大功能面。 |
| [PR #3649](https://github.com/lbjlaq/Antigravity-Manager/pull/3649) | 需獨立產品安全修補；本批未採用 | 上游只把 Gemini 空輪次 fallback 改為惰性 `.`。fork `src-tauri/src/proxy/mappers/common_utils.rs` 的 `TRANSIT_DEFENSE_FALLBACK_TEXT = "Please continue your analysis."` 仍被 `ensure_gemini_payload_ends_with_user` 注入空／末尾 model／空 user turn，並由 Claude、Gemini、OpenAI handlers 呼叫；這是已確認的合成 user 指令面，不能視為操作者授權。後續應在獨立產品變更以隔離 payload fixture 驗證惰性填補、協定合法性與 Agent confirmation 狀態，再採用最小修補。 |
| [Issue #3648](https://github.com/lbjlaq/Antigravity-Manager/issues/3648) | needs fork reproduction／follow-upstream | 回報上游忽略 `thinkingBudget=4000` 而產生約 82k thought tokens。fork `mappers/gemini/wrapper.rs` 確會讀／注入 `thinkingBudget`，但目前只使 request 的 `maxOutputTokens > thinkingBudget` 並依模型 static cap 限制 request；沒有 provider response thought-token 計數或 stream cutoff。這證實同類成本風險可達，但沒有 fork 帳號 telemetry／response payload，不能宣稱已重現或安全地中止 stream；後續需以可重現的 provider 回應 fixture 定義計數、終止與錯誤語意。 |
| [PR #3650](https://github.com/lbjlaq/Antigravity-Manager/pull/3650) | defer／follow-upstream | 調整 Claude Code session 的 usage scaling 與 95% compact probe，改動 handler compact／quota 路徑。fork 有自己的 thinking/compact 與 quota 行為，沒有對應帳號 session 的 usage data；直接套用可能改變自動壓縮與用量判斷，待上游收斂及隔離 compact regression 後評估。 |

PR 水位提升至 `#3650`、issue 水位提升至 `#3648`；release／commit 水位不變。水位只表示已逐項讀取、對照與作出決策，**不表示 OPEN beta 已採用、fork runtime 已修復，或 #3649 的產品安全修補已完成。**

### 13. Dependency freshness 六項重審（2026-10-13）

本輪只處理 freshness report 的六個到期項目。已讀取官方 registry/crates metadata、相容性文件與 fork 實際引用；**沒有調高相依版本、修改 lockfile、Cargo 或產品碼**。下列 `deferredLatest` 均精準更新至本輪檢查版本，下一個更新版本會再次要求實質重審。

| 項目 | 官方來源與 fork 對照 | 判定與下一步 |
| --- | --- | --- |
| [`@lobehub/ui` 5.62.1](https://www.npmjs.com/package/@lobehub/ui/v/5.62.1) | registry metadata 要求 Node `>=22.22.0`、`antd ^6.1.1`；fork 有五個檔案直接 import `@lobehub/icons`，且 `npm ls` 顯示目前 `@lobehub/icons` 的 UI v5 peer 與 resolved UI v4 不相容。 | defer；不是單純延後。應獨立決定移除未直接 import 的 UI package/lockfile，或做 Node、UI、antd、icons 的協同遷移，再 clean-install、build 與 light/dark 驗收。 |
| [`antd` 6.6.6](https://ant.design/docs/react/migration-v6/) | 官方 v6 指南要求 `@ant-design/icons >=6`，並列出 CSS variables、DOM 與 component API 調整；fork 直接宣告 antd/icons v5，且是上述 Lobe peer topology 的一部分。 | defer；不得把 antd 單獨升到 v6。與 Lobe cleanup 或 antd/icons v6 協同工作一併做，包含 clean install 和視覺驗收。 |
| [`framer-motion` 14.2.0](https://motion.dev/docs/react-upgrade-guide) | 2026-10-13 補查 14.2.0 metadata；fork 在 DebugConsole、MiniView、ApiKeyFun、UserToken 有直接 import。官方升級指南指出 v13 對 Emotion prop filtering 需顯式注入，v14 則收緊內部相依版本配對。 | defer；14.2.0 沒有消除 major migration 風險。日後以互動動畫、prop forwarding 與 accessibility regression 覆核。 |
| [`i18next` 26.4.4](https://www.i18next.com/misc/migration-guide) | fork 在 `src/i18n.ts` 初始化並在多個畫面切換語言；目前 `react-i18next` v16（宣告 `^16.5.0`；lock `16.5.4`）peer 是 i18next `>=25.6.2`，並不強制 v17。 | defer；改正先前錯誤的 paired-v17 敘述。這是獨立 core major migration，需 typecheck/build 與語言切換驗收。 |
| [`lucide-react` 1.56.0](https://lucide.dev/guide/version-1) | fork 有 59 個直接 import；官方 v1 移除 brand icons，且預設 `aria-hidden`。 | defer；仍須完整 import audit 及鍵盤／螢幕閱讀器驗收，不能因 patch 更新而跳過 v0→v1 影響。 |
| [`sha2` 0.11.1](https://docs.rs/crate/sha2/0.11.1) | crates metadata 為 digest `0.11`、Rust `1.88`、edition `2024`；fork 在 crypto、cache、session、schema、thinking-store 路徑使用 SHA-256。 | defer；hash 輸出屬 runtime/persistent identifier 行為，須以 coordinated Cargo update、hash-stability fixture 與 Windows Tauri build 驗證，不能只為 freshness 調高版本。 |

本輪的 package/lockfile、Node、Cargo 與產品 runtime 工作均超出本次治理檔 ownership，應另立工作；本紀錄不把 deferral 當成已完成的遷移或相容性承諾。

### 14. 新增 upstream beta／issue 批次審查（2026-10-14）

本輪逐一讀取下列九個 PR 的 metadata、完整 diff 與檔案清單，並讀取兩個可存取 issue；各原始輸入保存在本次 checkpoint `upstream-3651-3663`。沒有移植上游程式碼、調整產品、manifest、workflow 或 checker。release／commit 基線仍為 `v4.9.6`／`b601f5e7`。

| 項目 | 判定 | 實際 delta、fork 對照與後續 |
| --- | --- | --- |
| [PR #3651](https://github.com/lbjlaq/Antigravity-Manager/pull/3651) | reject | 已關閉未合併、目標 beta，實際跨 20 檔 `+1535/-73`：混合 HTTP API validation 欄位、帳號／device storage、CLI sync、handler、token manager、測試及其他 proxy 功能。這不是可獨立採用的 #3630／#3631 修補；fork 的 API 欄位與 validation 清理若要處理，須另以最小 API serialization／狀態轉換 fixture 審查。 |
| [PR #3652](https://github.com/lbjlaq/Antigravity-Manager/pull/3652) | defer | 已合併 beta，4 個 pipeline／mapper／model-spec／token-manager 檔 `+149/-35`，實際含 safety category 過濾、Claude tool sentinel、shell alias 與 Pro output cap。它改變安全分類與工具協定，不以 upstream 測試代替 fork payload fixture；待 release 與隔離 request/response regression 後再評估。 |
| [PR #3655](https://github.com/lbjlaq/Antigravity-Manager/pull/3655) | reject | 已關閉未合併，只改 `AccountCard`／`AccountTable` 的 weekly quota pill 排版（2 檔 `+82/-39`）。沒有 fork bug 或可驗收需求，不擴大自有 UI。 |
| [PR #3656](https://github.com/lbjlaq/Antigravity-Manager/pull/3656) | reject | 已關閉未合併，68 檔 `+6160/-1578` 同時重寫帳號排程、proxy handlers、token stats、設定、UI、README 與 scripts。minute stats 與 multi-agent spillover 不是小修補，且與 #3662／#3663 重疊；不可片段採用。 |
| [PR #3657](https://github.com/lbjlaq/Antigravity-Manager/pull/3657) | defer | 已關閉未合併，5 個 Rust 模組 `+303/-36`，加入跨 quota／project resolver／proxy pool 共用的 endpoint health tracker，並改動 `loadCodeAssist` 與 quota timeout／retry 次序。fork 有相近路徑，但沒有 provider timing、重試與帳號池 fixture；先保留 upstream 追蹤。 |
| [PR #3658](https://github.com/lbjlaq/Antigravity-Manager/pull/3658) | reject | 已關閉未合併，11 檔 `+174/-14` 把實際 upstream model 寫入 proxy DB、三個 handler、warmup、monitor 與 UI。這是監控功能擴張（對應 #3654），沒有 fork 產品需求；也不能在未定義 log retention／隱私語意下新增持久化欄位。 |
| [PR #3660](https://github.com/lbjlaq/Antigravity-Manager/pull/3660) | defer／獨立 security follow-up | 已關閉未合併，3 檔 `+70/-5` 以 `ConnectInfo` 嚴格判定 TCP loopback、拒絕偽造 forwarded header，並在停服時只放行 loopback `/internal/`。fork 靜態確認現有 auth 與 service-status 都無條件放行 `/internal/`，而 local warmup 本身呼叫 `127.0.0.1`；缺陷已確認但**尚未修復**。後續必須獨立以外部／偽造 header／IPv4、IPv6、mapped loopback／停服 fixture 驗證最小修補。 |
| [PR #3662](https://github.com/lbjlaq/Antigravity-Manager/pull/3662) | defer | 已合併 beta，9 檔 `+346/-18` 在三個 handler 與 token manager 引入 in-flight guard、priority spillover 與 `max_spillover_accounts`。這會改變帳號選擇、公平性與配額消耗；fork 現有排程不可直接疊加，待有 account-pool 時序 fixture 再評估。 |
| [PR #3663](https://github.com/lbjlaq/Antigravity-Manager/pull/3663) | defer | 已合併 beta，8 檔 `+264/-6` 新增 minute bucket 統計 query、Tauri commands 與 token-stats UI。fork 已有 hourly/daily/weekly 統計；新增 minute-level 儲存／查詢與本地時區語意是產品與資料契約變更，沒有本輪需求或 migration 驗收。 |
| [Issue #3654](https://github.com/lbjlaq/Antigravity-Manager/issues/3654) | reject | 僅請求顯示實際路由模型名稱，對應 #3658 的持久化／monitor 功能，沒有 fork 驗收需求；不因單一請求新增 proxy log 資料面。 |
| [Issue #3659](https://github.com/lbjlaq/Antigravity-Manager/issues/3659) | defer／獨立 security follow-up | 回報非 loopback `/internal/warmup` 無鑑權與停服仍可達。已用 fork 現行 auth、service-status、server `ConnectInfo` 與 local warmup 呼叫作靜態對照，確認根因；不把 #3660 視為已採用或已修。 |
| [Issue #3661](https://github.com/lbjlaq/Antigravity-Manager/issues/3661) | reject／無可審 delta | GitHub REST 精準讀取 `issues/3661` 回覆 404，且同次 `gh issue list --state all` 的 `#3651+` 清單只有 #3654、#3659、#3665；目前沒有可讀 issue 內容或 diff。此編號保留為不存在／已刪除的水位缺口，不虛構議題或修補。 |

PR 水位提升至 `#3663`，issue 水位提升至 `#3661`，只表示上述範圍已有逐項結論；release／commit 基線不變。執行 strict checker 時另發現 **PR #3664** 與 **Issue #3665**，兩項不在本批授權範圍，故本輪不審、不提高水位跨過它們，也不宣稱 upstream gate 已清除。

### 15. 剩餘 upstream gate 審查（2026-10-14）

本輪只處理前一批 focused strict checker 列出的 [PR #3664](https://github.com/lbjlaq/Antigravity-Manager/pull/3664) 與 [Issue #3665](https://github.com/lbjlaq/Antigravity-Manager/issues/3665)。已讀取 PR metadata、五檔完整 diff 與 issue 原文；原始輸入保存在 checkpoint `upstream-3664-3665`。沒有移植上游程式碼或改動產品／checker／workflow。release／commit 基線仍為 `v4.9.6`／`b601f5e7`。

| 項目 | 判定 | 實際 delta、fork 對照與後續 |
| --- | --- | --- |
| [PR #3664](https://github.com/lbjlaq/Antigravity-Manager/pull/3664) | defer | 已合併 beta，5 個 Rust 檔 `+253/-46`：切號 fallback 再寫憑據、保留大小寫 restart args、OpenAI 429 fast mark、`QuotaExhausted` 後即時將 `model_quotas` 設為 0，及 optimistic reset 保留未到期的 quota lock。fork 已有 `credentials_applied`、`mark_rate_limited_fast`、`QuotaExhausted` 與 `clear_for_optimistic_reset` 相鄰路徑，表示風險相關；但切號重啟、帳號池選擇、quota 快取與鎖定期限具相依時序，且沒有 fork account-pool／provider fixture 或 Windows Rust runtime 驗證，不能片段採用。後續須獨立以 cold-restart、大小寫 workspace、429 重選、quota-zero 與 reset-time fixture 評估。 |
| [Issue #3665](https://github.com/lbjlaq/Antigravity-Manager/issues/3665) | reject | 只有「Gemini4」請求，無描述、模型 ID、provider capability、錯誤 payload 或預期路由契約。fork 的 generic Gemini flash 規則已涵蓋部分 4.x 名稱判定，但這不能證明真實 upstream model 可用、thinking／quota／fallback 語意正確；不因無規格請求擴張 model mapping。 |

PR 水位提升至 `#3664`，issue 水位提升至 `#3665`；只表示兩項已讀取並有結論，release／commit 基線不變，亦不表示 #3664 已採用或 fork runtime 已修復。

### 16. Dependency freshness：兩個新 release 重評（2026-10-14）

root freshness run 只列出這兩個新 release。本輪讀取官方 metadata 與有界 tag diff；此紀錄**不宣稱**任一 patch release 已在本 fork 完成相容性驗證。

| 套件 | 已讀證據 | 判定與明確重查條件 |
| --- | --- | --- |
| `@lobehub/ui` 5.64.2 | [npm 5.62.1](https://registry.npmjs.org/@lobehub/ui/5.62.1) 與 [npm 5.64.2](https://registry.npmjs.org/@lobehub/ui/5.64.2) 都要求 Node `>=22.22.0`、`antd ^6.1.1`、`@lobehub/icons ^5`、React 19 與 Motion 12。官方 [v5.62.1...v5.64.2 compare](https://github.com/lobehub/lobe-ui/compare/v5.62.1...v5.64.2) 為 19 commits／107 files，包含 DatePicker、theme 與 layout 變更。fork 仍直接宣告 antd v5、resolved UI 4.34.1、有既有 icon/UI peer mismatch，且 CI 為 Node 20。 | **defer**，reviewed watermark 前進至 5.64.2。僅在核准 package/lockfile cleanup，或完成 Node／antd／icons／UI 協同遷移後，以 clean install、frontend build 及 light/dark UI acceptance 重查。 |
| `lucide-react` 1.57.0 | [npm 1.56.0](https://registry.npmjs.org/lucide-react/1.56.0) 與 [npm 1.57.0](https://registry.npmjs.org/lucide-react/1.57.0) 的 React peer range 相同。官方 [1.56.0...1.57.0 compare](https://github.com/lucide-icons/lucide/compare/1.56.0...1.57.0) 為 12 commits／35 files，主要是新增 icon assets 與 versioning，並未驗證本 fork 獨立的 0.561.0-to-v1 migration；有界 source audit 為 59 個 `lucide-react` use sites。 | **defer**，reviewed watermark 前進至 1.57.0。既有 v1 accessibility-default／brand-icon-removal 風險仍需在核准 v1 migration 後，以完整 import audit、keyboard 與 screen-reader acceptance 重查。 |

### 17. 最終 maintenance gate 的兩項新增 delta（2026-10-15）

本輪只處理 root final run 列出的 [PR #3666](https://github.com/lbjlaq/Antigravity-Manager/pull/3666) 與 i18next 26.4.5；原始官方輸入、完整 PR diff、fork 對照與命令紀錄保存在 checkpoint `maintenance-two-deltas-20261015`。沒有採用上游產品 patch、變更 manifest／lockfile／workflow／checker，release／commit 基線維持 `v4.9.6`／`b601f5e7`。

| 項目 | 判定 | 實際 delta、fork 對照與後續 |
| --- | --- | --- |
| [`i18next` 26.4.5](https://www.npmjs.com/package/i18next/v/26.4.5) | defer | 官方 [v26.4.5 release](https://github.com/i18next/i18next/releases/tag/v26.4.5) 修正 `hasLoadedNamespace(ns, { lng })` 對 resolved／unsupported language code 的 readiness：否則 react-i18next 的 `useTranslation(ns, { lng })` 可能永遠不 ready，造成 Suspense retry／SSR 卡住。這是實質上游修正，但 fork 目前是內嵌本地 resources aliases、未設定 `supportedLngs`，且 source 沒有帶 `lng` 的 `useTranslation` 呼叫，不能把它當作已驗證的 v26 採用理由。v26 仍會影響 locale 初始化、型別與切換；現有 react-i18next 16 peer `>=25.6.2` 並不強制 v17。僅於獨立 core migration 進行 typecheck／build 與 language-switch acceptance 時重查。 |
| [PR #3666](https://github.com/lbjlaq/Antigravity-Manager/pull/3666) | defer | 已合併 beta，5 個 Rust 檔 `+302/-100`：對低於 10% quota 的 EDF／P2C 候選移除 imminent-reset 提權、將 proxy toggle 改為帳號檔與 `accounts.json` index 的 locked 同步，並在已輸出內容後的 upstream error／idle timeout 以 Claude terminal triad 結束串流。fork 的 token manager 也有 quota／reset 排序及 P2C；command 仍直接寫 account 檔，雖已有可同步 index 的 `modules::account::toggle_proxy_status`；但 fork 沒有相同 `stream_lifecycle.rs`，Claude mapper 有不同的 thinking-without-content recovery。直接摘取會同時改變帳號公平性、持久化原子性與跨協定 client stream 語意。後續僅能在獨立產品候選，以低 quota/reset EDF-P2C、account/index atomicity、content/tool-after-error 與 idle-timeout 的 protocol fixtures 評估。 |

PR 水位提升至 `#3666`；issue 水位仍為 `#3665`，release／commit 基線不變。水位只表示完整 diff 與 fork 對照已作出結論，**不表示 #3666 已採用、i18next v26 已遷移或 runtime 已驗證。**

### 18. Full gate 新增 upstream PR #3667／#3668（2026-10-15）

本輪只處理 root final Full 列出的 [PR #3667](https://github.com/lbjlaq/Antigravity-Manager/pull/3667) 與 [PR #3668](https://github.com/lbjlaq/Antigravity-Manager/pull/3668)。兩項的 metadata、完整 diff、檔案清單與 fork 對照保存在 checkpoint `upstream-3667-3668-20261015`。兩項都是已關閉、未合併的 beta 變更；沒有採用產品 patch、改動 runtime／manifest／workflow／checker，issue／release／commit 基線維持不變。

| 項目 | 判定 | 實際 delta、fork 對照與後續 |
| --- | --- | --- |
| [PR #3667](https://github.com/lbjlaq/Antigravity-Manager/pull/3667) | defer／獨立 cost-safety 候選 | 已關閉未合併，9 個 Rust 檔 `+388/-17`：新增 thinking-budget runaway circuit breaker、thought-token 增量累計、Claude/OpenAI budget 傳遞與通用 `stream_lifecycle` 熔斷。fork 已有全域 thinking-budget config、model-spec budget 解析與 request 注入，且 #3648 已確認 provider 可能無視 budget；但 fork 沒有相同 lifecycle 驅動器，現有 #3648 紀錄也沒有 provider response thought-token 計數或安全 cutoff 語意。不能以文字長度估算、閾值預設或 upstream beta 測試直接改寫本 fork。後續需獨立以遮罩 provider stream fixture 驗證累積 thought-token、閾值／budget 邊界、純 thinking 中止、content/tool 後豁免、帳號 quota 成本與各協定錯誤語意。 |
| [PR #3668](https://github.com/lbjlaq/Antigravity-Manager/pull/3668) | defer／獨立 protocol 候選 | 已關閉未合併，2 個 Rust 檔 `+180/-92`：在通用 lifecycle 對 content 或 thinking 後的 error／idle timeout／非正常 EOF 執行 protocol-specific finalize；Claude 另插入 interruption notice 以閉合 thinking block。fork 沒有該 `stream_lifecycle.rs`，Claude mapper 已有 thinking-without-content recovery 與直接 timeout 路徑，且 #3666 已被記為相鄰但未採用的 triad 行為。直接移植會同時改變 Claude／OpenAI／Gemini 的中斷、重試、history 與 tool-block 語意。後續只能以各協定的 pre-output error、thinking-only、content、tool-use、idle timeout 與 premature EOF fixture 驗證完整 closure，並明確決定 interruption notice 是否屬產品契約。 |

PR 水位提升至 `#3668`；issue 水位仍為 `#3665`，release／commit 基線不變。水位只表示兩份完整 diff 已有採用判定，**不表示 #3667／#3668 已採用、#3648 已修復，或任何 client stream 行為已通過 runtime 驗證。**

### 19. Full gate 新增 upstream PR #3669／#3670／#3672 與 Issue #3671／#3673–#3675（2026-10-15）

本輪只處理 root Full 列出的 7 項。以 authenticated GitHub REST 實際讀取 3 份 PR metadata、完整 diff、檔案清單，及 4 份 issue 原文與全部當時留言；輸入 URL、SHA-256 與命令／exit 紀錄保存在 checkpoint `upstream-triage-20261015`。沒有採用上游程式碼或改動產品、manifest、lockfile、workflow、checker。release／commit 基線仍為 `v4.9.6`／`b601f5e7`。

| 項目 | 判定 | 實際 delta、fork 對照與後續 |
| --- | --- | --- |
| [PR #3669](https://github.com/lbjlaq/Antigravity-Manager/pull/3669) | reject／已由 #3670 取代 | 已關閉未合併，28 檔 `+1890/-15`：新增 Chat route、SSE client、localStorage history、三協定本機 proxy 呼叫、導航／設定／12 locale、CSP loopback 與 `react-markdown`／`remark-gfm` root dependencies。fork 沒有 `pages/Chat`、chat components/service/store；雖 lockfile 已有兩套件的 transitive entries，並不代表可採用此 UI。此 PR 是較早版本，#3670 已以同一功能擴充附件／Rust payload 路徑；不保留兩份平行產品候選。若產品 owner 明確要求內建 proxy Chat，僅以 #3670 作為獨立設計起點，先定義 desktop CSP、三協定 streaming／abort、history/privacy、無服務狀態與繁中-only locale acceptance。 |
| [PR #3670](https://github.com/lbjlaq/Antigravity-Manager/pull/3670) | defer／獨立 Chat 與附件產品候選 | 開啟中，33 檔 `+2533/-16`、4 commits：在 #3669 Chat 面加入 IndexedDB 附件、PDF／圖片三協定 payload，並改 `context_manager.rs`、OpenAI content model/request 以接受 inline file；同時改 CSP、drag-drop、root dependencies、route、設定與 locales。fork 沒有上述 Chat 檔案，且現有 OpenAI mapper 與 token/context 行為已偏離；直接 cherry-pick 會同時改資料儲存、inline payload 大小計算、CSP、UI 與多協定安全界面。僅在 owner 核准產品需求後，以附件 MIME／大小、IndexedDB 清理、OpenAI／Claude／Gemini streaming+abort、desktop CSP 與繁中 UI fixture 驗收。 |
| [PR #3672](https://github.com/lbjlaq/Antigravity-Manager/pull/3672) | defer／獨立 Responses 相容性修補 | 已合併，單一 Rust 檔 `+77/-50`，修正 `/v1/chat/completions` 收到 `instructions`／`input` 而無 `messages` 時，把 array `input.to_string()` 壓成單一 user 的 role-collapse；改為重用 `convert_codex_to_openai_request`，並為 string input 補 2 測試。fork 現行 handler 亦有相同簡化分支，但本 fork converter 另含 interaction ledger、custom/tool call、圖片輸出與 terminal-prefill 規則；上游 converter 的 string／非 array 行為不能無差別覆蓋。後續獨立修補必須以 Chat endpoint 的 instructions+多輪 user/assistant、string、非 array、tool/image、ledger 與 Gemini role payload fixture 驗收。 |
| [Issue #3671](https://github.com/lbjlaq/Antigravity-Manager/issues/3671) | defer／隨 #3672 的獨立相容性修補 | 原文精確重現 Responses array 在 Chat endpoint 失去 role 邊界，已由 #3672 關閉。fork 對照確認同一 `input.to_string()` 路徑存在；這是可追蹤缺陷，非已修復聲明。觸發條件與 fixture 同 #3672，不在 ledger 批次直接改產品。 |
| [Issue #3673](https://github.com/lbjlaq/Antigravity-Manager/issues/3673) | reject | 勝算雲商務／贊助接洽及聯絡方式，沒有可審產品 delta、錯誤報告或 fork 維護需求；不將第三方合作訊息轉成 provider 或配置改動。 |
| [Issue #3674](https://github.com/lbjlaq/Antigravity-Manager/issues/3674) | defer／獨立 provider-discovery 調查 | 原始回報為找不到「Gmini4」；上游留言稱 beta 以官方 Hub User-Agent 調整 discovery，後續留言仍稱最新 beta 缺 Gemini 3.1 Pro。fork 已有 `gemini-4` generic mapping 與受控出站 User-Agent，但沒有該帳號、可驗證的 model-list payload、精確 model ID 或 provider contract。不能因 issue 文案改 UA、硬編 model 名稱或宣稱 4.x 可用。僅在有授權帳號與遮罩 discovery fixture 時，驗證 request UA、回傳清單、mapping／quota 與 fallback。 |
| [Issue #3675](https://github.com/lbjlaq/Antigravity-Manager/issues/3675) | defer／與 #3674 同一 discovery 證據條件 | Jio Pro 帳號缺 Gemini 3.1 Pro 的簡短回報，留言重複 #3674 的缺模型資訊，未附 response、帳號能力、model ID 或重現條件。保留為 provider availability 信號；不推論為本 fork regression，待 #3674 所列的授權 discovery fixture 一併驗證。 |

PR 水位提升至 `#3672`，issue 水位提升至 `#3675`；只表示上述 7 項均已讀取並有明確採用／延後／拒絕結論。release／commit 基線不變，**不表示 Chat、附件、Responses role 修補或任何 Gemini 4／3.1 Pro discovery 已採用、已修復或已通過 runtime 驗證。**

### 20. Full gate 新增 upstream PR #3678 與 Issue #3676／#3677（2026-10-15）

本輪只處理 root Full 列出的 [PR #3678](https://github.com/lbjlaq/Antigravity-Manager/pull/3678) 與 [Issue #3676](https://github.com/lbjlaq/Antigravity-Manager/issues/3676)、[Issue #3677](https://github.com/lbjlaq/Antigravity-Manager/issues/3677)。以 authenticated GitHub 讀取 PR metadata、19 檔完整 diff、檔案清單，以及兩份 issue 原文與全部當時留言；端點、SHA-256 與命令／exit 紀錄保存在 checkpoint `upstream-triage-3678-20261015`。沒有採用上游程式碼、變更產品、manifest、lockfile、workflow 或 checker。release／commit 基線仍為 `v4.9.6`／`b601f5e7`。

| 項目 | 判定 | 實際 delta、fork 對照與後續 |
| --- | --- | --- |
| [PR #3678](https://github.com/lbjlaq/Antigravity-Manager/pull/3678) | defer／獨立 diagnostics 產品候選 | 開啟中，19 檔 `+1007/-12`：在 Supported Models 加入單一／並行三個的 request probe 與 model check、原始 body／headers／scheduler account／mapped model 顯示、12 語系，並把 desktop CSP 擴至 loopback、CORS 改為 expose all response headers、Vite 加 `/v1` proxy。fork 已有 `ApiProxy` Supported Models、`X-Account-Email`／`X-Mapped-Model` 與 `cors_layer()` 的 `allow_origin(Any)`；上游的 `expose_headers(Any)` 會讓跨 origin caller 讀取既有 account telemetry，probe 的 raw response 與 Test all 也會產生真實帳號配額／routing 成本。fork 另採繁中-only locale policy，不能直接併入其 12 locale UI。僅在 owner 核准此產品面後，以 auth on/off、loopback／非 loopback、可讀 header 最小 allowlist、API key 不外洩、三協定 success/429/retired-model/stream/abort、concurrency/Stop 與不重送 fixture，連同 desktop CSP 與繁中 UI acceptance 評估。 |
| [Issue #3676](https://github.com/lbjlaq/Antigravity-Manager/issues/3676) | reject／無可審規格 | 原文只有「token 統計頁面能否依使用者 token 的 API key 查詢」標題與圖片，無預期輸出、帳號／管理員授權、查詢範圍、資料保留或錯誤重現，且沒有留言或對應 diff。fork 的 user token DB 保存 token，security log 僅保存 `api_key_hash`；不能把截圖當成可安全實作的明文 key 查詢需求。若 owner 明確提出需求，須先定義權限、hash-only lookup／遮罩、audit、retention 與無匹配行為，再以多租戶 token fixture 驗證不可枚舉或洩露 key。 |
| [Issue #3677](https://github.com/lbjlaq/Antigravity-Manager/issues/3677) | defer／獨立 models capability contract 候選 | 原文要求把帳號 `quota.models[]` 的 image／thinking／token-limit metadata 透過 `/v1/models` 等清單回應。fork 實際的 `get_all_dynamic_models` 合併 raw quota、normalized bucket、custom mapping 與內建 ID 後只回 `Vec<String>`；OpenAI、Claude 清單皆輸出固定四欄，Gemini 則輸出靜態 limits。這不是只加欄位：跨帳號 quota 可能互相衝突，tier alias／內建與 custom ID 未必有同一 capability，且三協定 schema 不同。僅在 owner 定義公開 metadata schema、帳號衝突優先序與 cache/privacy 契約後，以完整／缺欄舊帳號、衝突帳號、tier alias、custom/builtin、only-raw mode 與 OpenAI／Claude／Gemini compatibility fixture 實作並驗收。 |

PR 水位提升至 `#3678`，issue 水位提升至 `#3677`；只表示此三項已逐項讀取並作出結論。release／commit 基線不變，**不表示 request probe、明文 API key 查詢或 models capability metadata 已採用、已修復或已通過 runtime 驗證。**

### 21. Full gate 新增 upstream Issue #3679（2026-10-16）

本輪只讀取 [Issue #3679](https://github.com/lbjlaq/Antigravity-Manager/issues/3679) 原文與留言（metadata `comments=0`）。回報稱原始 request 沒有 `unknown`，但轉出報文出現 `function.name: "unknown"` 而被上游拒絕；沒有附可重放的 request／provider response、協定、模型、stream 狀態或實際 function-call payload。輸入 URL、SHA-256、fork 檔案 hash 與命令／exit 紀錄保存在 checkpoint `upstream-triage-3679-20261016`。沒有採用上游程式碼或改動產品、manifest、lockfile、workflow 或 checker；release／commit 基線仍為 `v4.9.6`／`b601f5e7`。

| 項目 | 判定 | 實際 delta、fork 對照與後續 |
| --- | --- | --- |
| [Issue #3679](https://github.com/lbjlaq/Antigravity-Manager/issues/3679) | defer／獨立 malformed tool-call 修補候選 | fork 可確認 OpenAI 非串流 `src-tauri/src/proxy/mappers/openai/response.rs:92` 與兩個串流 function-call 分支 `streaming.rs:165`、`:757`，都在 Gemini `functionCall.name` 缺失或非字串時以 `unwrap_or("unknown")` 產出下游 function name；`response.rs:26-31` 的 `resolve_shell_tool_name` 又保持該值透傳。這與回報的輸出形狀相符，但 issue 沒有 payload，不能證明是哪一分支、哪一 provider 回應或 name 應如何還原；直接以 client tool 清單猜配，會在多工具、namespace／shell alias、retries 或 tool-call id 下改變協定語意。僅在獨立產品修補中，以 Gemini functionCall 有效 name、缺 name、非字串 name、空 client tool／單一工具／多工具、非串流與兩個串流路徑的 fixture，明確決定 fail-closed error、丟棄 malformed call 或可證明映射的契約，並驗證不輸出 literal `unknown`、不虛構 tool call、SSE completion／error 語意與 interaction ledger。 |

issue 水位提升至 `#3679`；PR 水位仍為 `#3678`，release／commit 基線不變。水位只表示 #3679 已讀取並有結論，**不表示 unknown function name 已修復、任何 provider response 已重現，或上述獨立產品修補已採用或通過 runtime 驗證。**

### 22. Full gate 新增 upstream PR #3680（2026-10-16）

本輪只讀取 [PR #3680](https://github.com/lbjlaq/Antigravity-Manager/pull/3680) 的 metadata、5 個 commits 與 9 檔完整 diff（`+481/-89`）；PR 開啟中、目標為 upstream `beta`。輸入 URL、SHA-256、fork 檔案 hash 與命令／exit 紀錄保存在 checkpoint `upstream-triage-3680-20261016`。沒有採用上游程式碼或改動產品、manifest、lockfile、workflow 或 checker；release／commit 基線仍為 `v4.9.6`／`b601f5e7`。

| 項目 | 判定 | 實際 delta、fork 對照與後續 |
| --- | --- | --- |
| [PR #3680](https://github.com/lbjlaq/Antigravity-Manager/pull/3680) | defer／拆分為 routing/retry、account-state 與 Claude contract 的獨立產品候選 | 此 PR 同時改 `modules/{account,quota}.rs`、`proxy/{upstream/client,project_resolver,handlers/common,handlers/claude,common/model_mapping,token_manager}.rs` 與 retry tests：最終 diff 把端點設為 Daily→Sandbox→Prod、Sandbox 400 視為可 fallback、候選端點加 12 秒 response-header watchdog、health cooldown 改 300 秒、請求級無 delay 429 在第一輪全池後直接 `NoRetry`、entity/index 停用狀態互相同步、剝除 Claude model `[1m]` 類後綴並合併 client `anthropic-beta`／頂級 `effort`。commit 歷史卻先後主張 Daily→Prod→Sandbox、Prod→Daily→Sandbox、再切回 Daily→Sandbox→Prod，不能把 PR 標題或個別 benchmark 主張當成穩定端點契約。fork 現行 `upstream/client.rs:74-77` 是 Sandbox→Daily→Prod 且兩個 client 皆為 60 秒 TCP keepalive；`handlers/common.rs:246-319` 已讓多帳號第一輪全池快切、第二輪依 `Retry-After`／quota 再退避；`token_manager.rs:260-334` 僅按 entity 載入，`modules/account.rs:1208-1225` 亦未回寫 index；`model_mapping.rs`／`handlers/claude.rs:1300-1305` 尚未有 bracket canonicalization 或 client beta 合併。直接合併會在沒有 provider 實證下同時改端點地域失敗、長流首包、帳號檔案權威性、全池 rate-limit 成本與出站 Claude headers。僅在獨立批次以 fake endpoint 驗證 Daily/Sandbox/Prod 的 400／408／429／5xx、11/12/13 秒首包、最後候選與 health cooldown；以單／多帳號、explicit retry delay、hard quota、request-level 429 與 account rotation fixture 決定 retry 契約；以 index/entity 一致、漂移、毀損、並行 reload／quota update、停用持久化 fixture 決定原子來源；並以 bracket model、top-level effort、client/official beta 去重與非 Claude header fixture 驗證出站契約後，才可分項評估。 |

PR 水位提升至 `#3680`；issue 水位仍為 `#3679`，release／commit 基線不變。水位只表示 #3680 已讀取並有結論，**不表示端點排序、429 fail-fast、帳號狀態同步或 Claude Code 相容性已採用、已修復或通過 runtime 驗證。**

### 23. Full gate 新增 upstream Issue #3681／#3682（2026-10-16）

本輪只讀取 [Issue #3681](https://github.com/lbjlaq/Antigravity-Manager/issues/3681) 與 [Issue #3682](https://github.com/lbjlaq/Antigravity-Manager/issues/3682) 的原文、metadata 與當時全部留言（分別為 1、0 則）。輸入 URL、SHA-256、fork 檔案 hash 與命令／exit 紀錄保存在 checkpoint `upstream-3681-3682-20261016`。沒有採用上游程式碼或改動產品、manifest、lockfile、workflow 或 checker；release／commit 基線仍為 `v4.9.6`／`b601f5e7`。

| 項目 | 判定 | 實際內容、fork 對照與後續 |
| --- | --- | --- |
| [Issue #3681](https://github.com/lbjlaq/Antigravity-Manager/issues/3681) | defer／帳號安全與 provider enforcement 觀測 | 原文只回報 Google 以第三方軟體封鎖 3 個帳號並回傳 403，附申訴表單連結；唯一留言只有圖片，沒有可遮罩的 response body／headers、帳號驗證／生命週期、request fingerprint 或申訴結果。fork 的 `modules/quota.rs:329-347` 已把 quota 403 標為 `is_forbidden`，且明確不再剝除 project 後重送；warmup 在 `:804-814` 以統一帳號停用處理，`proxy/handlers/common.rs:329-330` 則將 401／403 視為帳號切換前的短暫延遲。這是安全敏感的 provider enforcement，不可藉由改 UA、重試、帳號指紋或申訴流程盲目繞過，也不能由單一回報宣稱 fork 已重現或已修復。僅在取得遮罩的 provider 403 body／headers 與明確帳號狀態分類後，以 fake provider fixture 驗證 forbidden 與暫態 403、停止／輪換／cooldown、持久化帳號狀態及不增加繞過請求，才開獨立產品批次。 |
| [Issue #3682](https://github.com/lbjlaq/Antigravity-Manager/issues/3682) | defer／獨立 deep-schema safety 修補候選 | 原文提供超過深度 10 的巢狀 tool schema，最深層 itemless array 造成 upstream 400。fork `proxy/common/json_schema.rs:3` 同樣定義 `MAX_RECURSION_DEPTH = 10`；`clean_json_schema_recursive` 在 `:164-171` 超限即返回，而 itemless-array 的 Gemini fallback 在 `:296-308` 才插入，因此該路徑與回報相符。fork 既有 `test_nested_array_without_items_gets_gemini_fallback` 只覆蓋未跨深度上限的案例。不可直接提高上限或無界遞迴：需獨立修補以超過 10 層、無 ref 的 itemless-array fixture 證明 fallback 仍插入，同時以 ref cycle／大型 schema fixture 證明深度與堆疊界限保留，並以 Gemini 與共用 tool-schema 輸出 fixture 驗證不再形成無效 `items`／400 語意。未有 owner 核准的獨立產品批次前，不採用。 |

issue 水位提升至 `#3682`；PR 水位仍為 `#3680`，release／commit 基線不變。水位只表示這兩項已讀取並有明確判定，**不表示 Google 帳號封鎖已重現或修復，亦不表示深層 tool schema fallback 已採用或通過 provider runtime 驗證。**

### 24. Full gate 新增 upstream Issue #3683（2026-10-16）

本輪只讀取 [Issue #3683](https://github.com/lbjlaq/Antigravity-Manager/issues/3683) 原文與留言（metadata `comments=0`）。建議在 OpenAI tools parameters 轉 Gemini parameters 時，遞迴將 `{"const": x}` 轉換替換為 `{"enum": [x]}` 以相容 MCP 生態工具。

| 項目 | 判定 | 實際內容、fork 對照與後續 |
| --- | --- | --- |
| [Issue #3683](https://github.com/lbjlaq/Antigravity-Manager/issues/3683) | already-implemented／本 fork 已支援 | 經對照代碼庫，本 fork 於 `src-tauri/src/proxy/common/json_schema.rs:179-210` 早已完整實作 `const` 關鍵字規範化（`#3327`）：在 `clean_json_schema_recursive` 進入時即主動判斷 `map.remove("const")`，推導其型別（string/integer/number/boolean/array/object）並插入 `type`，同時將 `const` 值注入 `enum` 陣列（去重處理）。此功能已有完整單元測試覆蓋（`test_clean_json_schema_normalizes_const_to_enum`）。上游 issue 為社群建議提案，本 fork 無需重複變更產品代碼。 |

issue 水位提升至 `#3683`；PR 水位仍為 `#3680`，release／commit 基線不變。水位只表示 #3683 已讀取並比對 fork 行為，**確認本 fork 已具備該遞迴 const 轉換能力。**

### 25. 安全分支整併與 PR #41 驗收落地（2026-10-16）

完成對剩餘分支 `security/internal-warmup-loopback-20261015` 與 [PR #41](https://github.com/SanHsien/Antigravity-Manager/pull/41)（`fix(security): require process-local capability for internal warmup`）之排查與驗收：

1. **根因定位與測試修復**：
   - 失敗測試 `internal_namespace_boundary_and_noninternal_health_and_options_are_unchanged` 原先設定為 `ProxyAuthMode::Strict`，但在該嚴格模式下，非管理端點之 `/health` 必須攜帶 API Key，導致未帶 token 的探活請求被 `auth_middleware` 判定為 401 Unauthorized，使測試預期與實作者意圖不一致。
   - 將測試環境改為 `ProxyAuthMode::AllExceptHealth`，精確測試「非 internal 的 health 探活豁免與 OPTIONS 預檢不受 warmup 私有 capability 限制」，且計數器恰好自增 2 次，完全符合設計規範。
2. **CI 驗證**：
   - 推送至遠端後，GitHub Actions CI（Run ID: 38875911592 與 38875911620）共 10 項檢查全數綠燈 PASS（涵蓋 macOS、Ubuntu、Windows-2025 的 Rust 測試與 Tauri 打包，以及 CodeQL 安全掃描）。
3. **分支整併與清理**：
   - PR #41 於 2026-10-16 順利合併入 `main`。
   - 遠端分支 `security/internal-warmup-loopback-20261015` 與其餘 7 個已整併分支全數清理完畢，`origin` 僅保留單一主分支 `main` 與標籤/發布。

### 26. 上游 PR #3782–#3814／Issue #3783–#3816 積壓審查（2026-11-02）

本輪逐一讀取下列 13 個 PR 的 metadata 與完整 diff（用 `gh pr diff` 取目前版本，對 diff 掃描空白夾內容、`eval(`、`new Function(`、`globalThis`、200 字元以上 base64 形字串，唯一命中是 #3796 的測試 mock `(globalThis as any).localStorage = {`，無害），以及 22 個 issue 的 metadata 與必要原文。release 軸沒有新版本（upstream `main` tip 仍是 `0067fe0`／v5.0.0，`check_upstream_updates.py` 報 behind 0），所以這些已合併 PR 全在上游 `beta`（#3808 目標 `main`、已關閉未合併），依 ROADMAP 維護方式「beta 內容等上游正式版再整批審」處理。沒有採用上游程式碼，沒有改產品、manifest、workflow 或 checker。release／commit 基線不變。

| 項目 | 判定 | 實際 delta、fork 對照與後續 |
| --- | --- | --- |
| [PR #3782](https://github.com/lbjlaq/Antigravity-Manager/pull/3782) | not-applicable | 已合併 beta，`AccountCard.tsx`／`AccountTable.tsx` 兩檔 `+10/-2`，解除 QoS 小黑屋後重拉帳號列表。fork 沒有 QoS 元件：`grep -ril qos src-tauri/src` 只命中 `lib.rs` 的 Windows EcoQoS 電源節流 FFI。ROADMAP「刻意不做」已列 QoS。 |
| [PR #3784](https://github.com/lbjlaq/Antigravity-Manager/pull/3784) | not-applicable | 已合併 beta，7 檔 `+271/-61`，核心是 `pipeline/qos.rs`、`qos_guardian.rs`（fork 無此二檔，`src-tauri/src/proxy/pipeline/` 只有 inbound／policy／usage）。其餘 `handlers/*` 與 `upstream/client.rs` 的變更是 QoS 重放與思考模型小黑屋誤封，缺陷元件在 fork 不存在。 |
| [PR #3787](https://github.com/lbjlaq/Antigravity-Manager/pull/3787) | defer（掛到中期表整批審上游 v5.0.3 之後的 defer 項目列） | 已合併 beta，13 檔 `+604/-145`，新增 `common/model_gate.rs`、改 `model_mapping.rs`／`variant_mapping.rs`／`model_specs.rs`／`server.rs` 與前端。fork 沒有 `model_gate.rs`（`ls src-tauri/src/proxy/common/` 無此檔），是入站門禁與映射的產品契約變更，須有隔離 request／response fixture；等 release 後與 `e2c89ff8`／`8ce78b2f` 一起評估。 |
| [PR #3792](https://github.com/lbjlaq/Antigravity-Manager/pull/3792) | reject | 已合併 beta，14 檔 `+47/-11`，Web／Docker 模式「記住登入憑據」，改 `AdminAuthGuard.tsx`、`utils/request.ts` 與 12 個 locale。fork 的 `AdminAuthGuard.tsx:24-25` 同時從 `sessionStorage` 與 `localStorage` 清除 `abv_admin_api_key`；持久化管理金鑰到 `localStorage` 是安全面倒退，且 v5.0.0 起 fork 為 Windows 原生桌面，沒有 Docker 發行（ROADMAP「刻意不做」）。 |
| [PR #3794](https://github.com/lbjlaq/Antigravity-Manager/pull/3794) | defer（mapper 行為；管線本體不移植） | 已合併 beta，7 檔 `+763/-23`，核心是新增 `pipeline/stream_lifecycle.rs` 並改三套 streaming mapper。`stream_lifecycle` 家族在 fork 不存在（ROADMAP「刻意不做」已列），整套生命週期管線不移植；但上游最終行為是 mapper 層的：串流在已有內容後中途斷線，改為正常收尾（OpenAI `finish_reason` 為 `tool_calls`／`length` 加 `[DONE]`，Claude `stop_reason` 為 `tool_use`／`max_tokens`，正文不改寫），fork 仍是舊行為（`mappers/openai/streaming.rs:320-329,489-498` 送 error chunk，`mappers/claude/mod.rs:93-104` 送 `overloaded_error`）。mapper 行為改判 defer，追蹤在中期表『串流中途斷線時正常收尾』列（見 §32 第 1、5、7、8 筆）。Issue #3813 是其後續，同判定。 |
| [PR #3796](https://github.com/lbjlaq/Antigravity-Manager/pull/3796) | reject | 已合併 beta，8 檔 `+871/-0`，全新「蹬額度模式」（`stores/usePedalModeStore.ts`、`components/pedal/*`、`Layout.tsx`）。純新功能、無 fork 驗收需求；fork 無 pedal 相關檔。 |
| [PR #3800](https://github.com/lbjlaq/Antigravity-Manager/pull/3800) | defer（掛到中期表整批審上游 v5.0.3 之後的 defer 項目列） | 已合併 beta，27 檔 `+1808/-137`，改 `constants.rs`（User-Agent 指紋）、`handlers/common.rs`、`handlers/warmup.rs`、`upstream/client.rs`、i18n 與多個除錯 UI。混合指紋、診斷 UI 與設定儲存，不可片段採用；UA 指紋變更屬 provider 相容性，無 runtime 驗證前不動。 |
| [PR #3803](https://github.com/lbjlaq/Antigravity-Manager/pull/3803) | reject | 已於 2026-11-01 關閉未合併，4 檔 `+283/-51`（`oauth.rs`、`oauth_server.rs`、`server.rs`、`AddAccountDialog.tsx`），被 #3805 取代；對應 Web／Docker 公網回調，fork 無此發行形態。 |
| [PR #3805](https://github.com/lbjlaq/Antigravity-Manager/pull/3805) | defer（掛到中期表整批審上游 v5.0.3 之後的 defer 項目列） | 已合併 beta，3 檔 `+45/-3`：換碼失敗時清掉 Flow 髒狀態、手動回填補 CSRF 雙向驗證。fork 的 `oauth_server.rs` 已有 state 比對（`submit_oauth_code` 約 482-484 行：`provided_state != state.state` 回 `OAuth state mismatch (CSRF protection)`），所以 CSRF 面已在；換碼失敗後 Flow 髒狀態是否殘留尚未以測試確認，不以讀碼代替失敗測試。重新開案條件：維護者遇到手動貼碼失敗後無法重試。 |
| [PR #3807](https://github.com/lbjlaq/Antigravity-Manager/pull/3807) | defer（升 ROADMAP 條件列） | 已合併 beta，3 檔 `+182/-36`（`modules/account.rs`、`proxy/server.rs`、`proxy/token_manager.rs`）：清理不在索引的孤兒憑據檔，並在調度池載入時以 `accounts.json` 索引做白名單。fork 對照：`token_manager.rs:271-309` `load_accounts` 直接 `read_dir(accounts)` 並載入每個 `*.json`，沒有索引白名單；`account.rs:1433-1467` `delete_account` 只在索引移除後 `remove_file`。缺陷路徑存在（索引外的殘留檔會進調度池），但觸發前提是檔案刪除失敗或外部寫入，且改動在號池主流程，需 Rust 測試與帳號池時序 fixture，超出本輪範圍；已寫進 ROADMAP 中期表。 |
| [PR #3808](https://github.com/lbjlaq/Antigravity-Manager/pull/3808) | defer（與 #3807 同案） | 已關閉未合併，目標 `main`，2 檔 `+87/-61`（`account.rs`、`token_manager.rs`），與 #3807 同一缺陷的社群版本；diff 已掃描無隱藏內容。上游採用的是 #3807，併入同一 ROADMAP 列。 |
| [PR #3812](https://github.com/lbjlaq/Antigravity-Manager/pull/3812) | defer（隨配額調度整批評估，ROADMAP.md:24） | 已合併 beta，7 檔 `+308/-16`（`models/account.rs`、`modules/quota.rs`、`token_manager.rs`、Dashboard），3P 模型（Claude／GPT）無授權時配額留空而非顯示滿額。對應 Google 2026-11-02 停止部分方案第三方模型存取（見 Issue #3811）。是真實使用者可見行為，但動配額模型與帳號資料結構；隨中期表配額調度列整批評估（ROADMAP.md:24）。 |
| [PR #3814](https://github.com/lbjlaq/Antigravity-Manager/pull/3814) | defer（隨配額調度整批評估，ROADMAP.md:24） | 已合併 beta，2 檔 `+2/-2`，將自動刷新配額預設間隔 15 分改 10 分（Fixes #3809）。fork 的 `models/config.rs:196` 為 `refresh_interval: 15`，隨中期表配額調度列整批評估（ROADMAP.md:24）。 |
| [Issue #3783](https://github.com/lbjlaq/Antigravity-Manager/issues/3783) | not-applicable | 要求加「自動關進小黑屋」開關，QoS 功能，fork 無 QoS。 |
| [Issue #3785](https://github.com/lbjlaq/Antigravity-Manager/issues/3785) | reject | 要求像 cockpit-tools 多開客戶端；功能請求，無 fork 驗收需求。 |
| [Issue #3786](https://github.com/lbjlaq/Antigravity-Manager/issues/3786) | defer | IDE 2.6 以 tool 切號失敗；ROADMAP 中期表已有「提前移植 Antigravity IDE 2.6.0 切號修正（#3771）」，觸發條件不變。 |
| [Issue #3788](https://github.com/lbjlaq/Antigravity-Manager/issues/3788)、[#3798](https://github.com/lbjlaq/Antigravity-Manager/issues/3798)、[#3810](https://github.com/lbjlaq/Antigravity-Manager/issues/3810) | reject | #3788 詢問發版時程與 Gemini 4 模型（已 COMPLETED 關閉）；#3798 與專案無關的閒聊；#3810 是 token 統計邏輯的提問，無可重現缺陷。 |
| [Issue #3789](https://github.com/lbjlaq/Antigravity-Manager/issues/3789)、[#3790](https://github.com/lbjlaq/Antigravity-Manager/issues/3790) | #3789：defer（monitor）；#3790：reject | 功能請求（依 API-Key 的黏性路由、代理雙向字串替換脫敏）；改動排程公平性與請求內容，須產品決策。#3789 等維護者或使用者回報多代理子會話擊穿 Prompt Cache 再評估（§32 第 3 筆）；#3790 的雙向字串替換會改寫請求與回應內容，與清洗守則衝突，拒絕。 |
| [Issue #3791](https://github.com/lbjlaq/Antigravity-Manager/issues/3791) | reject | 對應 #3792，同判定。 |
| [Issue #3793](https://github.com/lbjlaq/Antigravity-Manager/issues/3793) | reject | Antigravity CLI 強制手機掃碼驗證；留言指向第三方工具，不是本專案缺陷，也不引入第三方繞過驗證的工具。 |
| [Issue #3795](https://github.com/lbjlaq/Antigravity-Manager/issues/3795) | reject | 對應 #3796，同判定。 |
| [Issue #3797](https://github.com/lbjlaq/Antigravity-Manager/issues/3797)、[#3816](https://github.com/lbjlaq/Antigravity-Manager/issues/3816) | not-applicable | 遠端 Docker 部署反代 Argon 503／504；Argon 模型與 Docker 部署在 fork 都不存在（ROADMAP「刻意不做」）。 |
| [Issue #3799](https://github.com/lbjlaq/Antigravity-Manager/issues/3799) | not-applicable | 已以 DUPLICATE 關閉；v5.0.0 並發串流加 QoS Guardian 觸發限流時 Worker 死鎖，缺陷元件 QoS Guardian 在 fork 不存在。 |
| [Issue #3801](https://github.com/lbjlaq/Antigravity-Manager/issues/3801) | not-applicable | Web／Docker 模式 batch-import 回 422；`grep -rn "batch-import\|batch_import" src-tauri/src` 在 fork 無命中。 |
| [Issue #3802](https://github.com/lbjlaq/Antigravity-Manager/issues/3802)、[#3804](https://github.com/lbjlaq/Antigravity-Manager/issues/3804) | not-applicable | Web／Docker 模式 OAuth 回調落 localhost、`redirect_uri_mismatch`；fork 為 Windows 原生桌面，本機回調。手動貼碼失敗後的 Flow 狀態殘留已併入 PR #3805 的重新開案條件。 |
| [Issue #3806](https://github.com/lbjlaq/Antigravity-Manager/issues/3806) | defer（同 PR #3807） | 刪帳號後憑據殘留成孤兒檔，反代仍派發已刪帳號回 503；fork 對照與 ROADMAP 列同 PR #3807。 |
| [Issue #3809](https://github.com/lbjlaq/Antigravity-Manager/issues/3809) | defer（同 PR #3812／#3814） | Claude 配額問題，上游以 #3812／#3814 回應；隨中期表配額調度列整批評估（ROADMAP.md:24）。 |
| [Issue #3811](https://github.com/lbjlaq/Antigravity-Manager/issues/3811) | defer（觀察） | 公告：Google 自 2026-11-02 起部分方案第三方模型（Claude／GPT）存取停止。純通知，無可修補 delta；影響面是配額顯示，見 PR #3812。重新開案條件：維護者的帳號出現 3P 模型假滿額或報錯。 |
| [Issue #3813](https://github.com/lbjlaq/Antigravity-Manager/issues/3813) | not-applicable | #3794 後續（Gemini 原生流中斷原因遺失），`stream_lifecycle` 家族在 fork 不存在，同 PR #3794。 |
| [Issue #3815](https://github.com/lbjlaq/Antigravity-Manager/issues/3815) | not-applicable | `ModelGate` 前置攔截使 `custom_mapping` 失效；fork 沒有 `ModelGate`（`grep -rn "ModelGate\|model_gate" src-tauri/src` 無命中）。若日後移植 #3787，須把本 issue 的情境納入測試。 |

PR 水位提升至 `#3814`，issue 水位提升至 `#3816`，release／commit 基線不變（仍 `v5.0.0`／`0067fe0`）。水位只表示上述範圍已讀取並有明確結論，**不表示任何 beta 內容已採用、已修復或通過 provider runtime 驗證；defer 項目的處理都在 ROADMAP 中期表。**

### 27. 上游 PR #3817／#3822／#3828／#3830 與 Issue #3818–#3827／#3829 審查（2026-11-04）

本輪逐一讀取 4 個 PR 的 metadata 與完整 diff（`gh pr diff` 取目前版本；對 diff 掃描空白夾內容、`eval(`、`new Function(`、`globalThis`、200 字元以上 base64 形字串、400 字元以上的行，唯一命中是 #3822 的 CHANGELOG 長句與縮排，無隱藏內容），以及 10 個 issue 的原文、留言與 timeline。release 軸沒有新版本（upstream `main` tip 仍是 `0067fe0`／v5.0.0，檢查器報 behind 0），4 個 PR 全在上游 `beta`（#3817、#3822、#3828 已合併，#3830 仍 open），依 ROADMAP 維護方式「beta 內容等上游正式版再整批審」處理。**沒有採用上游程式碼，沒有改產品、manifest、workflow 或 checker；因此沒有需要 CI 驗證的 Rust 改動，也沒有 Co-authored-by 對象。**

先確認這批 PR 的前提在 fork 都不存在：`grep -rn "quiet_autostart\|startup_quiet\|apply_login_launch_policy\|enable_sliding_window\|get_multimodal_config\|MAX_FIRST_BYTE_BUDGET_SECS\|abandon_session\|UpstreamTerminal\|enable_cowork_auto_compact" src-tauri/src src` 為 0 筆；`src-tauri/src/proxy/pipeline/` 只有 `inbound.rs`／`policy.rs`／`usage.rs`（沒有 `terminal.rs`、`stream_peek.rs`、`stream_lifecycle.rs`）；`grep -rn "get_stream_timeout_config\|transition_secs\|streaming_sliding_secs" src-tauri/src` 為 0 筆。

| 項目 | 判定 | 實際差異、fork 對照與重新開案條件 |
| --- | --- | --- |
| [PR #3817](https://github.com/lbjlaq/Antigravity-Manager/pull/3817)（已合併 beta，head `8f9f4c098b1184db7abc6d4f3d1edd873f3774a9`，合併 `bab28086c7d1a15f1695d8ccdef4a7d376644415`；作者 cubelikeplayDaniel `cubelikeplay@163.com`、JeikCode `code@jeikcode.top`） | not-applicable | 2 檔 `+150/-16`。缺陷是 Codex／Legacy SSE 以固定 `streaming_sliding_secs`（120 秒）靜默計時，思考後上游整包緩衝巨型 `functionCall` 時被誤判逾時（`8f9f4c09:src-tauri/src/proxy/mappers/openai/streaming.rs` 新影像 626、961、1352 行起），另把 `MAX_FIRST_BYTE_BUDGET_SECS` 由 150 改 180（`.../upstream/client.rs:174-180`）。fork 沒有任何靜默逾時計時器：`streaming.rs:429-430,505`（Legacy）與 `:616-617,952-954`（Codex）的 `heartbeat_interval` 只送 `: ping`，永不因靜默中斷串流；`upstream/client.rs:184,213` 的請求逾時是固定 600 秒，沒有首字預算。缺陷元件不存在。重新開案條件：fork 引入串流靜默逾時或首字預算。 |
| [PR #3822](https://github.com/lbjlaq/Antigravity-Manager/pull/3822)（已合併 beta，head `c11801f50faf569c47b0717c2f9d07adf91db35b`，合併 `bfe0939777e997bac552564631c514220e99440b`；作者 cubelikeplayDaniel `cubelikeplay@163.com`，另有 Jeik `jeikliu@outlook.com`、jeikl `jeikl@users.noreply.github.com`） | not-applicable | 16 檔 `+135/-36`，其中 8 檔是版本與 changelog 例行改動。核心是全鏈路 160 秒預算硬頂（`client.rs` 新影像 174、1129 行起）與 `TerminalDisposition.abandon_sticky_account`（`pipeline/terminal.rs` 61、70 行起，各 handler 呼叫 `token_manager.abandon_session`，`claude.rs:2032`、`gemini.rs:487`、`openai.rs:2637`）。fork 沒有 `pipeline/terminal.rs`、`stream_peek.rs`、`stream_lifecycle.rs`、`abandon_session`（上方 grep），也沒有首字／上傳預算規劃，缺陷路徑不存在。版本升級至 `5.0.3-beta.1` 屬 release metadata，同 00.1 的版本號判定，拒絕。重新開案條件：fork 引入 `stream_lifecycle`／預算規劃（ROADMAP「刻意不做」）。 |
| [PR #3828](https://github.com/lbjlaq/Antigravity-Manager/pull/3828)（已合併 beta，head `89c7b8fbf0fe6379b2f5b8fb59f1350905615186`，合併 `17d82226844d92fe4a825d57c80a7cc367fe7540`；作者 cubelikeplayDaniel `cubelikeplay@163.com`） | not-applicable | 1 檔 `src-tauri/src/proxy/handlers/claude.rs` `+332/-60`：把「分流 D」Cowork 自動壓縮的假 400（`prompt is too long: 42590 tokens > 42090 maximum`）加上 1M 模型與 `tool_result` 豁免（新影像 149、1500 行起）。fork 沒有分流 D，也沒有該功能：`grep -rniE "cowork\|present_files\|enable_cowork_auto_compact" src-tauri/src` 無命中（`auto_compact` 只出現在 `cli_sync.rs:857` 的 Codex `model_auto_compact_token_limit`，與此無關），所以不會發出該假 400。重新開案條件：fork 引入 Cowork 自動壓縮。 |
| [PR #3831](https://github.com/lbjlaq/Antigravity-Manager/pull/3831)（已合併 beta，head `6d4e2ff6deb73d9e0013fe78ed54537e2b756408`，合併 `c2f2e5fc944e5d8455f1a609b33d2cbf22da8eec`；作者 cubelikeplayDaniel） | not-applicable | 1 檔 `src-tauri/src/proxy/handlers/claude.rs` `+58/-313`：整筆撤回 #3828（Cowork 自動壓縮假 400 豁免）。#3828 已判 not-applicable（fork 沒有分流 D／Cowork 自動壓縮，見上一列），撤回同樣不影響本線，不需動作。 |
| [PR #3830](https://github.com/lbjlaq/Antigravity-Manager/pull/3830)（快照：**open**，base `beta`，head `4c8353ae8aecf427e5f513d2030a544d80beeb9a`，審查前後兩次取得同一 SHA，`updatedAt` 2026-11-04T11:33:31Z；現況：已於 2026-11-04 合併至 beta，查核時間 2026-11-08T08:20Z；作者 mclinyeshi `mclinyeshi@users.noreply.github.com`） | (2) 已在 fork 修復（見下方註記）；(1)(3) 監看（掛到中期表整批審上游 v5.0.3 之後的 defer 項目列） | 3 檔 `+387/-93`，三個修正綁在同一 PR：(1) `handlers/openai.rs` 啟用滑窗時入口不累計 32MB；(2) `payload_audit.rs` 簡要日誌對 Responses 圖片 Base64 脫敏；(3) `pipeline/estimator.rs` 為 `input`／`instructions` 補 Token 估算。fork 對照：(1) 依賴 `get_multimodal_config().enable_sliding_window`，fork 無此設定（上方 grep）；fork 另有自己的作法，`openai.rs:3158-3160` 在 `validate_responses_input_image_limits`（`:528`，呼叫 `:3207`）之前先 `omit_media_before_latest_user_turn`（`:647`）裁掉最新使用者輪次之前的內聯媒體，所以歷史圖片不會累積觸發 32MB（`:24`），同一輪內大量圖片的情況未驗證。(3) 依賴 `PipelineTokenEstimator`，fork 沒有（`grep` 無命中）。(2) **缺陷在 fork 存在（2026-11-04 已修於 `6ef03b3d`，待 CI 驗證）**：`payload_audit.rs:246-256` 的 `simplify_responses_input_item` 把 `output` 原樣回填，`:323-336` 的 `simplify_content` 只處理物件形態 `image_url.url`，字串形態 `image_url: "data:..."` 原樣保留，簡要模式仍會寫入完整 Base64。未採用的理由：PR 尚未合併、diff 已隨 PR 變動、且三個修正耦合 fork 沒有的元件，不依單一 head 抄寫。(2) 的 fork 修復：新增 `redact_data_url`／`simplify_image_url_value`，字串形態與物件形態 `image_url` 的 `data:` URL 都脫敏為 `<header>,[base64 image: N bytes]`，`simplify_responses_input_item` 的 `output` 改走 `simplify_content`（整串是 data URL 才脫敏，普通文字不動），並加 5 個單元測試（含 `data: {...}` 這類 SSE 文字不被當成圖片）；做法參考 #3830 的 `redact_data_url`／`simplify_image_url_value`，Co-authored-by mclinyeshi `mclinyeshi@users.noreply.github.com`。剩餘 (1) 32MB 與 (3) 估算器維持監看。重新開案條件：上游合併 #3830，或維護者看到 `proxy_logs.db` 異常膨脹／`Total input image data is too large` 400；屆時先寫會失敗的 `payload_audit` 測試（Responses `function_call_output` 帶 `data:image/...`），只移植 (2) 的做法。 |
| [Issue #3818](https://github.com/lbjlaq/Antigravity-Manager/issues/3818) | reject | 要求 Android ARM64（Termux）原生建置；上游維護者回覆已在預覽分支 `feat/headless-termux-web` 提供。fork 為 Windows 原生桌面，不出其他平台包（ROADMAP「刻意不做」第一列）。 |
| [Issue #3819](https://github.com/lbjlaq/Antigravity-Manager/issues/3819) | reject | 帳號同時在 Linux 使用後 Manager 切換失敗；由提問者自己關閉（timeline 的 `closed` actor 為 realfshaw-crypto），無留言、無修復 commit、無重現資訊，且版本是 `v5.0.2-beta.9`。沒有可對照的缺陷。重新開案條件：維護者的帳號在別台裝置登入後出現同樣的切換失敗。 |
| [Issue #3820](https://github.com/lbjlaq/Antigravity-Manager/issues/3820) | defer（掛到中期表整批審上游 v5.0.3 之後的 defer 項目列） | 「免打擾模式」開機自啟仍顯示介面；上游 beta `8c707b330d406c9c2507ea379e145a46fbc8ddcf`（lbjlaq `469054080@qq.com`）在既有 `apply_login_launch_policy`（`src-tauri/src/lib.rs:84-92`）把 `--minimized` 由全等改為包含比對，並讓 `toggle_auto_launch` 同步 `config.auto_launch`。fork 沒有該功能：`quiet_autostart`／`startup_quiet`／`apply_login_launch_policy` 皆無命中。fork 現況是 `lib.rs:290-292` 對自啟項註冊 `--minimized`，但全專案沒有讀取它的程式（`grep -rn minimized src-tauri/src src` 只有 `lib.rs:48` 註解與 `:292`），主視窗由 `src/components/common/ThemeManager.tsx:15-19` 在設定載入後 100ms 一律 `show()`，所以開機自啟一定顯示介面。這是目前行為不是回歸；要做是新功能（設定、模組、介面），不在本輪範圍。重新開案條件：維護者要求開機自啟時留在托盤。 |
| [Issue #3821](https://github.com/lbjlaq/Antigravity-Manager/issues/3821) | not-applicable | `v5.0.2-beta.9` 的 180 秒寬限期造成 504 並且要等 3 分鐘才換帳號；修法是 PR #3822。fork 沒有首字預算與終態會話解綁（見 PR #3822），請求逾時是固定 600 秒（`client.rs:184,213`），這個失效模式不存在。 |
| [Issue #3823](https://github.com/lbjlaq/Antigravity-Manager/issues/3823) | defer（掛到中期表整批審上游 v5.0.3 之後的 defer 項目列） | 要求支援 Google Cloud 專案（Vertex AI）企業帳號；上游 beta `8c707b33` 新增第二組官方 GCP OAuth client（`oauth.rs` 的 `GCP_CLIENT_ID`／`GCP_CLIENT_SECRET`）、`oauth_client_key`／`is_gcp_tos` 欄位與 IDE 資料庫 protobuf 注入。fork 的 `oauth.rs:4-5` 只有一組 client。這是新功能，並牽涉第二組內嵌憑據，須先過憑據來源與合法性審查（不照抄密鑰）；維護者沒有企業帳號可驗收。重新開案條件：維護者有企業帳號且要用。 |
| [Issue #3824](https://github.com/lbjlaq/Antigravity-Manager/issues/3824) | not-applicable | 標 `duplicate`，與 #3821 同一類 504；留言建議關閉「User Agent 覆蓋」。上游 `8c707b33` 的回應是多模態滑窗預設開啟（`config.rs` 的 `enable_sliding_window`），fork 無該設定（上方 grep）。同 #3821。 |
| [Issue #3825](https://github.com/lbjlaq/Antigravity-Manager/issues/3825) | not-applicable | macOS（Darwin arm64）上的 Antigravity IDE 2.5.5 回報 `Agent execution terminated due to error.`；無閘道日誌，上游已要求補完整錯誤，fork 是 Windows 原生桌面。 |
| [Issue #3826](https://github.com/lbjlaq/Antigravity-Manager/issues/3826) | not-applicable | 5.0.3 beta 持續 400，提問者自己判斷像 Cowork 壓縮機制；對應 PR #3828，fork 無該功能（見上）。 |
| [Issue #3827](https://github.com/lbjlaq/Antigravity-Manager/issues/3827) | reject | `Upstream send failed at https://daily-cloudcode-pa.sandbox.googleapis.com/v1internal`，提問者以為 sandbox 位址是新改的。fork 的 sandbox 優先端點是既有設計（`upstream/client.rs:66-77`，順序 Sandbox → Daily → Prod，來自 Issue #1176），失敗是「網路連線失敗」類診斷，且已有 Daily／Prod 回退，不是新缺陷。 |
| [Issue #3829](https://github.com/lbjlaq/Antigravity-Manager/issues/3829) | defer（同 #3786） | 「切到經典版」無法切換、只彈出客戶端要求登入；本文只有一張截圖（未讀取圖片內容），沒有版本與日誌。性質同 #3786（IDE 2.6 切號失敗），ROADMAP 中期表已有「提前移植 Antigravity IDE 2.6.0 切號修正（#3771）」，觸發條件不變。 |

PR 水位提升至 `#3830`（2026-11-05 補審撤回 PR #3831 後為 `#3831`），issue 水位提升至 `#3829`，release／commit 基線不變（仍 `v5.0.0`／`0067fe0`）。水位只表示上述範圍已讀取並有明確結論，**不表示 #3830、#3820、#3823 的任何內容已採用或修復；它們的後續只在 ROADMAP 中期表的「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列。**


### 28. 上游 PR #3832–#3840／Issue #3837、#3838、#3841 分流（2026-11-05）

來源為唯讀 `gh pr view`、`gh pr diff`、`gh issue view`（含留言）；下表固定於所列 head SHA，逐段對照 patch 與 fork 原始碼，不以檔案統計代替審查。release 基線維持 v5.0.0；beta 的既有整體功能延後政策見 ROADMAP。沒有移植產品程式碼，沒有新增 Rust 測試或 Co-authored-by 對象。open PR 僅記監看，不將未合併提案當成修復。

| 項目與上游證據 | 判定 | fork 證據、理由與重新開案條件 |
| --- | --- | --- |
| [PR #3832](https://github.com/lbjlaq/Antigravity-Manager/pull/3832)，closed、未合併，head `6c77a893f1b5ed401dc122edeff535f7961b40d8`；`src-tauri/src/proxy/handlers/claude.rs:149-277,1516` 新增長上下文／tool-result 豁免與 Cowork 門禁 | not-applicable | fork `src-tauri/src/proxy/handlers/claude.rs:718-790` 使用既有 compression level／L1–L3，沒有 Cowork 分流 D、`enable_cowork_auto_compact` 或假 `prompt is too long` 門禁。該提案未合併，後續 #3835 還採不同的閾值政策；不引入整套 Cowork 功能。fork 引入 Cowork 時重開。 |
| [PR #3833](https://github.com/lbjlaq/Antigravity-Manager/pull/3833)，merged beta，head `3019654bab8172ba82e89b4bdba0b3b398581863`；`src-tauri/src/proxy/upstream/client.rs:530-548,632-680,1905`：sandbox 永不搶到健康主端點之前、延長冷卻，且不轉成 terminal 預算失敗 | not-applicable | fork `src-tauri/src/proxy/upstream/client.rs:67-77,511-529` 只按固定 Sandbox→Daily→Prod 順序，無 `EndpointHealthTracker`、動態升級或 terminal budget；`:584-614` 對地區 400 已可回退。上游修的是重排後 sandbox 搶位與預算污染；不是把 fork 的既定首選順序改掉。引入端點健康重排／預算規劃時重開，須保留地區 400 回退測試。 |
| [PR #3834](https://github.com/lbjlaq/Antigravity-Manager/pull/3834)，merged beta，head `81cdd6d00656dd00ebfa968076a57e1de705c528`；`src-tauri/src/modules/integration.rs:200-312,817-830,1016-1036`：Classic SQLite／Keyring／Standalone 憑證雙寫，並區隔 agy 檔案同步 | defer，併既有切號相容性列 | Windows 有對應路徑：fork `src-tauri/src/modules/integration.rs:132-175` 在 Keyring 成功時不注入 SQLite；但 `:674-677` **已對所有 Keyring 成功分支**同步 `oauth_creds.json`，與提案所述「Classic 完全未同步檔案」不同。fork `:684-742` 的 writer 沒有上游既有的 jetski／agy 原生檔案格式或 `sync_agy_cli` 介面；移植整筆會新增憑證目的地與覆寫規則，不能只改一個呼叫。上游的 SQLite fallback 亦重構錯誤傳播，須與已有 #3771／#3780 憑證格式一起驗證。重開條件：ROADMAP「提前移植 Antigravity IDE 2.6.0 切號修正」觸發，或上游正式 release；須先以暫存目錄／SQLite 測出 Keyring 成功仍同步、雙寫失敗不誤報成功、Classic 不覆蓋 agy，以及 Windows 實機切號。作者 modded-soldier-9；尚未採碼，不附 email。 |
| [PR #3835](https://github.com/lbjlaq/Antigravity-Manager/pull/3835)，merged beta，head `fb31ead676a9e7312639d1decec10cfcce62d9ff`；`src-tauri/src/proxy/handlers/claude.rs:152-245,1489-1545` 依使用者閾值觸發 Cowork 壓縮，`src-tauri/src/proxy/upstream/client.rs:1624-1633` 調整 upload budget 預留 | not-applicable | fork `src-tauri/src/proxy/handlers/claude.rs:718-790` 無 Cowork 門禁；`src-tauri/src/proxy/upstream/client.rs:184,213,511-529` 是固定 600 秒 timeout，沒有 upload／first-byte／hard-deadline 預算。兩部分都依賴未採用元件，不需要修復上游的預算倒扣。引入相同功能時重開，閾值與工具輪次須先有測試。 |
| [PR #3836](https://github.com/lbjlaq/Antigravity-Manager/pull/3836)，merged beta，head `297ea0270745a87b0459556be2f77250127566a3`；`src-tauri/src/proxy/handlers/claude.rs:1489,5185-5407` 修正文案並新增十種 Cowork／Code 對照案例 | not-applicable | fork `src-tauri/src/proxy/handlers/claude.rs:484,718-790` 沒有被測的 `should_trigger_cowork_auto_compact`、Cowork tool veto 或分流 D。不能把 beta 預期套成 fork 斷言；同 #3835 功能引入時再採測試性質。 |
| [PR #3839](https://github.com/lbjlaq/Antigravity-Manager/pull/3839)，merged beta，head `f3c6ae80c85552720416b074c61f312be37ab2fc`；`src-tauri/src/proxy/pipeline/budget.rs:35-44,257-304` 將大 body 重放閾值改成 4MB／3 次；其餘 `models/quota.rs:317`、`modules/account.rs:1707,1738`、`proxy/token_manager.rs:1054` 僅格式 | not-applicable | fork `src-tauri/src/proxy/pipeline/mod.rs:10-12` 只匯出 inbound／policy／usage，無 budget 模組或跨帳號重放計數；`src-tauri/src/proxy/upstream/client.rs:511-529` 直接遍歷端點。沒有被調整的 256KB／2 次護欄。fork 引入請求預算／重放上限時重開並測邊界、子任務各自計數；不為格式變更移植。 |
| [PR #3840](https://github.com/lbjlaq/Antigravity-Manager/pull/3840)，已合併（merged at 2026-11-05T13:52Z，commit `39ef36cf`），head `3a8455b11c60d96f52a1536fe323c3e5ebe8abec`；`src/stores/usePedalModeStore.ts:155-198,280-331` 由掛起其他帳號改為提升目標 priority，保留舊掛起狀態恢復；`src/components/layout/Layout.tsx:15-48` 接線 | not-applicable | fork `src/components/layout/Layout.tsx:1-23` 無 Pedal 接線，`src/stores/useAccountStore.ts:1` 起亦非 Pedal store；全 src 無 `Pedal`／`pedal` 命中，沒有被此 PR 修復的暫停其他帳號行為；已於 2026-11-05T13:52Z 合併，commit `39ef36cf`，8 檔 (+149/-101)。fork 無 pedal 相關功能，ROADMAP「刻意不做」已列。上游合併且 fork 明確引入臨期額度消耗功能時重開；須測原優先級恢復、禁用旗標保留、並行與舊狀態遷移，並補 zh-TW，不引回已移除的 zh.json。 |
| [Issue #3837](https://github.com/lbjlaq/Antigravity-Manager/issues/3837)，open；原文比較 5.0.3-beta.3 的 Gemini 30 秒以上與 Claude 約 10 秒，沒有請求／回應 fixture 或修復 | monitored | fork `src-tauri/src/proxy/upstream/client.rs:184,213` 是 600 秒 timeout，與 beta 的短預算不同。單次主觀延遲比較無法歸因閘道或提供可移植修正；有相同 model／payload／帳號／出口的受控對照，或上游合併獨立修正時重開，不自行收緊全域 timeout。 |
| [Issue #3838](https://github.com/lbjlaq/Antigravity-Manager/issues/3838)，open；維護者原文與留言列 pool／replay cap／model tier 對照，指向 `handlers/common.rs:571`、`pipeline/policy.rs:31` 與 `token_manager.rs:3641,3654` 的 `all accounts limited`／`All accounts rate-limited` 不匹配 | monitored，不能將上游數據當 fork 結果 | fork `src-tauri/src/proxy/pipeline/policy.rs:53-65`、`src-tauri/src/proxy/handlers/common.rs:721` 也比對 `all accounts limited`，但 `src-tauri/src/proxy/token_manager.rs:2320-2323` 實際回傳 **All accounts limited. Wait…／All accounts failed or unhealthy.**，可被現有表辨識；`:2250` 的 rate-limited 只是 log，不是返回錯誤。fork `:1659` 還先按模型 quota key 篩選；不可把 beta 的全池放行、terminal 403→503 或重放上限直接認作 fork 缺陷。合併的獨立修正或 fork 脫敏 fixture 證實錯誤歸因時重開；先測本機錯誤與真上游 503 分類，不根據 issue 的延遲數據更改檔位。 |
| [Issue #3841](https://github.com/lbjlaq/Antigravity-Manager/issues/3841)，open；5.0.0＋IDE 2.6.0 切換無效，提報者留言稱最新預覽版可用 | defer，同既有 #3771 列 | fork `src-tauri/src/modules/integration.rs:85-95,684-730` 的版本分流與舊憑證格式仍在，問題與 REVIEW 00.5 #3771、00.8 #3780 重疊。預覽版整體成功不能隔離哪個 patch 生效，也沒有 Windows fixture；維護者遇到同症狀或正式 release 時，沿 ROADMAP 切號列整合驗收，不另做重複追蹤。 |

水位只在上述連續 ticket 範圍有逐筆判定後推進；release／commit 基線不變。切號延後項的唯一計畫入口仍為 ROADMAP 中期表，其他元件未引入的項目保留各列重開條件。

### 29. 上游 commit 軸第一批審查（v5.0.0 之後 29 筆，至 8454033b，2026-11-07）

因應上游發布 `v5.0.3`，依序審查 commit 軸。自 `0067fe045ddd77f4462ea8e2c25384839d869f32`（v5.0.0）起，依 `git rev-list --reverse 0067fe04..8454033b` 的順序逐筆讀取前 29 個 commit 的 diff（筆數以 `git rev-list --count` 實算）與 fork 現況，逐筆裁決採用／不採用／延後。PR 軸與 issue 軸水位維持不變，待後續批次推進。第 4 筆 `4e00a667` 拆成兩列：Argon 部分 not-applicable，自適應重試部分採用並已改程式碼（4-b）；其餘 28 筆沒有需要變更產品程式碼的項目。此 29 筆沒有改動代理監聽、`allow_lan`、啟用或自動啟動的預設值：`git diff 0067fe04..8454033b` 觸及的設定檔只有 `models/config.rs` 新增 `tray_click_action`（預設 `"mini"`，第 7 筆）與 `types/config.ts` 對應型別。`c4763cb1`（#3758 壞圖自愈）不是 `8454033b` 的祖先，要經 merge `910a6985` 才進入（`git merge-base --is-ancestor c4763cb1 8454033b` 回 1），留給下一批；fork 已於 `704e9fd9` 移植其設計（本檔 00.4）。

| 序號與上游 commit | 判定 | 實際差異、fork 對照與裁決理由 |
| --- | --- | --- |
| 1. [`dcd270e9`](https://github.com/lbjlaq/Antigravity-Manager/commit/dcd270e9d06e31f3b9ae93707ade849ccefae24a)（`dcd270e9d06e31f3b9ae93707ade849ccefae24a`，2026-10-25）：`fix(proxy,qos): 修复 QoS 到期巡检 DashMap 读写自死锁 (Fixes #3749)` | not-applicable | 變更 `src-tauri/src/proxy/qos_guardian.rs` (+101) 與 `src-tauri/src/proxy/token_manager.rs` (+48/-64)。fork 沒有 `qos_guardian.rs`；`src-tauri/src`、`src` 全樹 grep `qos`（不分大小寫）只命中 `src-tauri/src/lib.rs:47-108` 的 Windows EcoQoS 電源節流註解與呼叫，不是 QoS 小黑屋排程。缺陷所在的元件不存在（`ROADMAP.md`「刻意不做」第二列已列 QoS）。重新開案條件：fork 引入 QoS 元件時。 |
| 2. [`a6499ac7`](https://github.com/lbjlaq/Antigravity-Manager/commit/a6499ac7f58899ed99d249560f38bf5f1805c4cb)（`a6499ac7f58899ed99d249560f38bf5f1805c4cb`，2026-10-25）：`fix(proxy,headless): 升级官方 Hub 指纹基准至 2.24.0 并修复 Headless 异步探测 (Fixes #3750)` | not-applicable | 變更 `src-tauri/src/constants.rs` (+12/-3)、`src-tauri/src/lib.rs` (+18) 與 `src-tauri/src/modules/hub_version.rs` (+4/-4)。commit 訊息說明這是把官方 Hub 指紋基準 `OFFICIAL_HUB_VERSION` 升到 2.24.0，並在 Headless／GUI 啟動時加背景探測，避免陳舊指紋觸發 Cloud Code 404 而讓 Argon 模型全池 503。fork 沒有 `src-tauri/src/modules/hub_version.rs`，`src-tauri/src` 與 `src` 全樹 grep `OFFICIAL_HUB_VERSION`、`hub_version` 皆無命中，元件不存在。重新開案條件：fork 引入官方 Hub 版本探測時。 |
| 3. [`3434fd06`](https://github.com/lbjlaq/Antigravity-Manager/commit/3434fd06281ee37dafee7eea07ac682cf14fcd50)（`3434fd06281ee37dafee7eea07ac682cf14fcd50`，2026-10-25）：`Merge pull request #3751 from cubelikeplayDaniel/fix/qos-deadlock-and-argon-headless` | not-applicable | PR #3751 合併提交，與第 1、2 筆的內容相同（5 檔 +183/-71，`git diff --numstat` 實算）。fork 無 QoS 與 Hub 指紋探測元件，判定同第 1、2 筆。 |
| 4-a. [`4e00a667`](https://github.com/lbjlaq/Antigravity-Manager/commit/4e00a6670a54907be0806458b78e03804b3e8472)（`4e00a6670a54907be0806458b78e03804b3e8472`，2026-10-25）：`fix(quota): 修复 Argon 虚假配额继承与全链路防呆隔离 (Fixes #3745, Ref PR #3747)` | not-applicable | Argon 部分：`src-tauri/src/modules/quota.rs` (+35/-45)、`src-tauri/src/proxy/token_manager.rs` (+35)、`src/utils/quotaDisplay.ts` (+41/-8)。嚴格要求 Argon 模型命中專屬配額組、無權帳號從 `model_quotas`／`available_models`／`model_limits` 剔除。`src-tauri/src` 與 `src` 全樹 grep `argon`（不分大小寫）無命中，fork 沒有 Argon 模型，也就沒有可繼承的假配額（`ROADMAP.md`「刻意不做」第二列已列 Argon 模型）。重新開案條件：fork 引入 Argon 模型時。 |
| 4-b. 同上（自適應重試部分） | adopted | 自適應重試部分：`src-tauri/src/proxy/handlers/common.rs` (+2/-2) 把 `determine_retry_strategy_adaptive` 的硬配額分支由 `if is_hard_quota_exhausted {` 改成 `if is_hard_quota_exhausted && attempt < pool_size {`；`src-tauri/src/proxy/tests/retry_strategy_tests.rs` (+2/-2)。**fork 有同一個缺陷**：修前 `common.rs:231-233` 的硬配額分支不看 `attempt`，整池耗盡後第二輪（`attempt >= pool_size`）仍每次回 `FixedDelay(50ms)`，與函式文件註解 `common.rs:144-147`「Round 1 閃電快切 + Round 2 退避小等重試」不符，三帳號池 6 次重試約 300ms 內打完，第二輪的線性退避對硬配額錯誤永遠走不到。**採用**：`common.rs:231-235` 照上游一行條件移植並加註解。測試 hunk 不能照抄：上游被改動的測試 `test_adaptive_retry_explicit_hard_quota_rotates_full_pool_and_backs_off` 在 fork 不存在，所以在 `retry_strategy_tests.rs` 新增 fork 版同名測試——第一輪 attempt 0..2 斷言 `FixedDelay(50ms)`，第二輪 attempt 3、4、5 斷言 fork 的線性退避 2000／4000／5000ms（上游斷言 1500ms，因為上游另有 request-level 429 分支，fork 沒有）。`RetryStrategy` 沒有 `PartialEq`，測試用 `match`，不改型別。`.github/workflows/ci.yml` 新增 `Test hard-quota retry rounds` 步驟，因為 `proxy::tests::retry_strategy_tests` 原本不在 CI。證據：本機 `cargo test` 在 `boring-sys2` 建置即失敗（缺 NASM，`ROADMAP.md` 已記載），改以隔離 harness 紅綠對照——抽出 fork 實際的 `RetryStrategy`、`determine_retry_strategy_adaptive`、`is_model_not_found_error` 原文與新測試原文，只 stub 此測試輸入用不到的 `parse_retry_delay_with_source`：修前 `Round 2 attempt 3 should enter gentle linear backoff` 失敗（left 50ms／right 2s），修後 1 passed；真正的 `cargo test --locked --lib proxy::tests::retry_strategy_tests::test_adaptive_retry_explicit_hard_quota` 以 CI 為準。修復 commit：`bbb127ee`（2026-11-07）。 |
| 5. [`2945f6ed`](https://github.com/lbjlaq/Antigravity-Manager/commit/2945f6ed6654f2a003e7d22ad23e7f2630f30167)（`2945f6ed6654f2a003e7d22ad23e7f2630f30167`，2026-10-25）：`chore(release): bump version to 5.0.0-beta.3 and update changelog (Fixes #3749, Fixes #3750, Fixes #3745, PR #3751, Ref PR #3747)` | reject | 9 檔 (+36/-8)：`package.json`、`package-lock.json`、`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/tauri.conf.json`、`Casks/antigravity-tools.rb`、`src/pages/Settings.tsx` 的版本字串與兩份 CHANGELOG。上游 beta 版本號與更新日誌；fork 獨立維護版本號（`package.json` 為 5.0.0）與 `CHANGELOG.md`。 |
| 6. [`819fb285`](https://github.com/lbjlaq/Antigravity-Manager/commit/819fb285100279252ea317054c75a0f4150ad390)（`819fb285100279252ea317054c75a0f4150ad390`，2026-10-25）：`fix(desktop): 修复 macOS 悬浮窗唤起主控制台跨线程死锁与窗口挂起 (Fixes #3744, Ref PR #3747)` | not-applicable | 變更 `src-tauri/src/commands/mod.rs` (+8/-9) 與 `src-tauri/src/modules/lightweight.rs` (+11/-2)，修 macOS 懸浮窗喚起主控台的跨執行緒死鎖。fork 為 Windows 原生，不出 macOS 包（`ROADMAP.md`「刻意不做」第一列）；`set_activation_policy` 在 fork 只出現在 `lightweight.rs:88-92`、`:109-113` 的 `#[cfg(target_os = "macos")]` 區塊，Windows 路徑 `exit_lightweight_mode`（`lightweight.rs:67-92`）已有延後顯示與 3 秒保底（`:79`）。重新開案條件：fork 支援 macOS 時。 |
| 7. [`0dca64e8`](https://github.com/lbjlaq/Antigravity-Manager/commit/0dca64e84d303fb4c88ec46afa07a870f21700c4)（`0dca64e84d303fb4c88ec46afa07a870f21700c4`，2026-10-25）：`feat(settings,tray): 在通用设置中提供托盘左键单击行为偏好配置 (Ref #3748)` | reject | 變更 `src-tauri/src/models/config.rs` (+21)、`src-tauri/src/modules/tray.rs` (+15/-1)、`src/pages/Settings.tsx` (+23)、`src/types/config.ts` (+1) 與 `en.json`／`zh.json`。新增 `tray_click_action`（預設 `"mini"`）讓托盤左鍵選開 Mini 窗或主控台。fork 的 `src-tauri/src/models/config.rs` 無托盤設定，`src/pages/Settings.tsx` 也沒有 tray 相關項目；托盤左鍵在 `src-tauri/src/modules/tray.rs:230-239` 直接呼叫 `exit_lightweight_mode`，還原並聚焦主視窗，沒有 Mini 窗可切換（見第 10 筆）。此設定依賴 Mini 視窗，不採用。重新開案條件：fork 新增獨立 Mini 窗並要求托盤偏好時。 |
| 8. [`c41818fc`](https://github.com/lbjlaq/Antigravity-Manager/commit/c41818fcaa71a3ca68a52a47911c9216c753347f)（`c41818fcaa71a3ca68a52a47911c9216c753347f`，2026-10-25）：`style(settings): 重构托盘左键行为设置为紧凑胶囊卡片交互 (Ref #3748)` | reject | 變更 `src/pages/Settings.tsx` (+35/-18) 與 `en.json`／`zh.json`，把第 7 筆的設定改成膠囊卡片。依賴第 7 筆的設定與 Mini 視窗；fork 的 `src/pages/Settings.tsx` 無該設定（grep `tray` 無命中），不採用。 |
| 9. [`76a0a3e4`](https://github.com/lbjlaq/Antigravity-Manager/commit/76a0a3e4db5676db046352a59edd0a53b97de21d)（`76a0a3e4db5676db046352a59edd0a53b97de21d`，2026-10-25）：`i18n(settings): 补齐托盘左键行为设置的多国语言字典 (Ref #3748)` | reject | 10 個語系檔 (+70/-10)：`ar`、`es`、`ja`、`ko`、`my`、`pt`、`ru`、`tr`、`vi`、`zh-TW`。這些鍵只服務第 7 筆的托盤設定；fork 有同一批語系檔（`src/locales/` 共 11 個，另有 `en.json`），但因為沒有該設定，補鍵只會留下無人讀取的孤兒鍵。不採用。 |
| 10. [`afd9b098`](https://github.com/lbjlaq/Antigravity-Manager/commit/afd9b09865e32a2ca19a39f3609aa62fa7028769)（`afd9b09865e32a2ca19a39f3609aa62fa7028769`，2026-10-25）：`fix(desktop,ui): 消除 Mini 悬浮窗底部背景直角与阴影截断 (Ref #3748)` | reject | 變更 `src/App.css` (+10/-3) 與 `src/components/layout/MiniView.tsx` (+6/-3)，修 Mini 懸浮窗的圓角與陰影截斷。fork 沒有獨立 mini 視窗：`src-tauri/tauri.conf.json` 的 `app.windows` 只有 `main`；`MiniView` 是主視窗內的 `isMiniView` 變體（`src/components/layout/Layout.tsx:13,24-29`、`src/stores/useViewStore.ts:10`，`REVIEW.md:162` 同結論）。這次修正依賴的 `mini-root`／`mini-window` CSS 掛點，`src` 全樹 grep 無命中。不採用。 |
| 11. [`d4727c44`](https://github.com/lbjlaq/Antigravity-Manager/commit/d4727c448532fd513672fa0e9efef1eb5ae5c574)（`d4727c448532fd513672fa0e9efef1eb5ae5c574`，2026-10-25）：`fix(desktop,tray): 解决非轻量模式下打开 Mini 误将主控制台提至前台的问题 (Ref #3744, Ref #3748)` | not-applicable | 變更 `src-tauri/src/commands/mod.rs` (+2/-8)、`src-tauri/src/lib.rs` (+10/-5) 與 `src-tauri/src/modules/tray.rs` (+27/-15)，修非輕量模式下開 Mini 窗誤把主控台提到前景（macOS AppKit 視窗策略）。fork 沒有 Mini 窗，托盤左鍵本來就是還原並聚焦主視窗（`src-tauri/src/modules/tray.rs:230-239`）；activation policy 只在 macOS 區塊（`lightweight.rs:88-92`、`:109-113`）。重新開案條件：fork 新增 Mini 窗或支援 macOS 時。 |
| 12. [`fdc6a638`](https://github.com/lbjlaq/Antigravity-Manager/commit/fdc6a6382b4b47cf21b4e97536f3b69bf1476fc6)（`fdc6a6382b4b47cf21b4e97536f3b69bf1476fc6`，2026-10-25）：`docs(changelog): 更新 v5.0.0-beta.3 变更日志 (Fixes #3744, Ref #3748)` | reject | 變更 `CHANGELOG.md` (+10) 與 `CHANGELOG_EN.md` (+10)。上游 beta 更新日誌，fork 獨立維護自己的 `CHANGELOG.md`。 |
| 13. [`2bf2133b`](https://github.com/lbjlaq/Antigravity-Manager/commit/2bf2133b7d2ca9eaf87e8cf269002d9b04ad3618)（`2bf2133b7d2ca9eaf87e8cf269002d9b04ad3618`，2026-10-25）：`fix(desktop): 消除 macOS 平台主窗口图标初始化未使用变量警告 (Ref #3748)` | not-applicable | 變更 `src-tauri/src/lib.rs` (+1/-1)，消除 macOS 主視窗圖示初始化的未使用變數警告。fork 為 Windows 原生，圖示初始化在 `src-tauri/src/lib.rs:317-328`，沒有 macOS 分支。 |
| 14. [`427e0c33`](https://github.com/lbjlaq/Antigravity-Manager/commit/427e0c3388695b86e03fb9b67bf01073cdcede63)（`427e0c3388695b86e03fb9b67bf01073cdcede63`，2026-10-25）：`fix(desktop,proxy): 修正跨平台编译作用域门禁与冗余 mut (Ref #3748)` | already-implemented | 變更 `src-tauri/src/lib.rs` (+11/-13) 與 `src-tauri/src/proxy/mappers/openai/request.rs` (+1/-1)：把圖示初始化的 `#[cfg(not(target_os = "macos"))]` 提到 `if let` 外面，並移除 `final_name` 的多餘 `mut`。fork 的 `src-tauri/src/lib.rs:317` 本來就直接 `if let Some(window) = app.get_webview_window("main")` 設圖示、沒有 cfg 包裹；`src-tauri/src/proxy/mappers/openai/request.rs:889` 的 `final_name` 已無 `mut`。無需變更。 |
| 15. [`94dd8fd3`](https://github.com/lbjlaq/Antigravity-Manager/commit/94dd8fd37c2626f479efa9bf8e1fbb6a79133182)（`94dd8fd37c2626f479efa9bf8e1fbb6a79133182`，2026-10-26）：`feat(proxy): 支持入站请求 Gzip 解压缩并完善鉴权防御与模型审计 (Ref #425, Ref #146, PR #3746)` | defer | 變更 `src-tauri/Cargo.toml` (+1/-1)、`src-tauri/src/proxy/server.rs` (+4/-2)、新測試 `src-tauri/src/proxy/tests/gzip_decompression_tests.rs` (+241) 與 `tests/mod.rs` (+1)，在 auth 之後、monitor 之前掛 `RequestDecompressionLayer`。這是新功能（支援客戶端送 gzip 請求體），不是缺陷修復，也沒有 fork 使用者回報。fork 對照：`src-tauri/Cargo.toml:53` 的 `tower-http` features 只有 `cors`、`trace`、`fs`；`RequestDecompressionLayer` 全樹無命中；`src-tauri/src/proxy/server.rs:667-681` 的中介層鏈只有 monitor、auth、ip_filter。重訪條件：維護者要求支援客戶端 gzip 請求體時。 |
| 16. [`7f3e828e`](https://github.com/lbjlaq/Antigravity-Manager/commit/7f3e828e492d006e2408cdcc8b11ae9cb6d5c2e4)（`7f3e828e492d006e2408cdcc8b11ae9cb6d5c2e4`，2026-10-26）：`feat:紧急加强谷歌风控提示词清洗到首个非model节点` | reject | 變更 `src-tauri/src/proxy/mappers/prompt_sanitizer.rs` (+366/-60)，把全文的競品廠牌（OpenAI、Anthropic、DeepSeek、Qwen 等）統一替換成 Google。這會改寫使用者正文，上游自己的 Issue #3764 就是回報這個破壞（見本檔 00.5）；也違反 `AGENTS.md:34` 的提示詞清洗守則（優先用 regex 樣式比對、不得剝除管線系統提示詞或使用者查詢）。不採用。 |
| 17. [`d8d51e27`](https://github.com/lbjlaq/Antigravity-Manager/commit/d8d51e272b1f830dd2eb39eb75bc91ff1d668661)（`d8d51e272b1f830dd2eb39eb75bc91ff1d668661`，2026-10-26）：`chore(release): bump version to 5.0.0-beta.4 and update changelog` | reject | 10 檔 (+60/-16)：版本字串、兩份 CHANGELOG，以及 `prompt_sanitizer.rs` (+30/-8)；該檔變更只有 rustfmt 換行（`git show d8d51e27 -- prompt_sanitizer.rs` 實讀），清洗行為的內容在第 16 筆。上游 beta 版本號與更新日誌，fork 獨立維護版本號；清洗部分隨第 16 筆不採用。 |
| 18. [`588d8b73`](https://github.com/lbjlaq/Antigravity-Manager/commit/588d8b7374466214f7b0e8f92c0becb1436e36d9)（`588d8b7374466214f7b0e8f92c0becb1436e36d9`，2026-10-26）：`fix(linux): 修复 xrdp/X11 远程桌面断开时程序异常退出 (Fixes #3752)` | not-applicable | 變更 `src-tauri/src/linux_display_guard.rs` (+195/-30)、`src-tauri/src/lib.rs` (+12/-2)、`src-tauri/src/commands/mod.rs` (+3) 與 `src-tauri/src/modules/tray.rs` (+3)，處理 Linux xrdp／X11 斷線時行程異常退出。fork 為 Windows 原生，不出 Linux 包（`ROADMAP.md`「刻意不做」第二列已列 Linux 顯示守衛），`src-tauri/src` 下沒有 `linux_*.rs`。重新開案條件：fork 發行 Linux 桌面包時。 |
| 19. [`73b6dcd0`](https://github.com/lbjlaq/Antigravity-Manager/commit/73b6dcd0b9b8c9c48019598be400089383bb3209)（`73b6dcd0b9b8c9c48019598be400089383bb3209`，2026-10-26）：`chore(release): bump version to 5.0.1-beta.0 and update changelog` | reject | 9 檔 (+20/-8)：版本字串與兩份 CHANGELOG。上游 beta 版本號與更新日誌，fork 獨立維護。 |
| 20. [`1ff0f572`](https://github.com/lbjlaq/Antigravity-Manager/commit/1ff0f572c4437e6785b7f548b1c1b381da20ed80)（`1ff0f572c4437e6785b7f548b1c1b381da20ed80`，2026-10-26）：`fix(linux): 针对 xrdp/VNC 远程桌面启用 WebKitGTK 纯软件安全渲染 (Fixes #3752)` | not-applicable | 變更 `src-tauri/src/linux_graphics.rs` (+51/-2)、`src-tauri/src/lib.rs` (+25/-2) 與兩份 CHANGELOG，Linux WebKitGTK 軟體安全渲染。fork 為 Windows 原生（WebView2），`src-tauri/src` 下沒有 `linux_graphics.rs`。重新開案條件：fork 發行 Linux 桌面包時。 |
| 21. [`1f8b6082`](https://github.com/lbjlaq/Antigravity-Manager/commit/1f8b6082e520fa2b318711b6444262c8178992b3)（`1f8b6082e520fa2b318711b6444262c8178992b3`，2026-10-26）：`fix(updates): 修复 Web/Headless 保存更新设置返回 400 并防止通道被重置 (Fixes #3754)` | already-implemented | 變更 `src-tauri/src/proxy/server.rs` (+92/-8)、`src-tauri/src/modules/update_checker.rs` (+105)、`src-tauri/src/commands/mod.rs` (+3/-3) 與 `src/pages/Settings.tsx` (-8)。fork commit `2a5a73fa`（`fix(proxy): accept the wrapped body in Web-mode save_update_settings (port upstream #3754)`）已移植：`src-tauri/src/proxy/server.rs:2849-2886` 以 untagged `SaveUpdateSettingsPayload { Wrapped, Flat }` 收斂兩種請求體，落盤失敗回 500；測試在 `server.rs:5001`（`task_admin_save_accepts_wrapped_and_flat_bodies`）與 `server.rs:5035-5091`（`save_update_settings_payload_tests`，4 筆 `task_`），CI 以 `.github/workflows/ci.yml` 的 `save_update_settings_payload_tests::task_` 與 `http_api_settings_tests::task_` 步驟涵蓋，本輪未重跑。 |
| 22. [`e3b9a937`](https://github.com/lbjlaq/Antigravity-Manager/commit/e3b9a9377c715962e6c452a91cd26649ff999e0c)（`e3b9a9377c715962e6c452a91cd26649ff999e0c`，2026-10-26）：`chore(release): bump version to 5.0.1-beta.1 and update changelog (Fixes #3754)` | reject | 9 檔 (+24/-8)：版本字串與兩份 CHANGELOG。上游 beta 版本號與更新日誌，fork 獨立維護。 |
| 23. [`62ddcffe`](https://github.com/lbjlaq/Antigravity-Manager/commit/62ddcffe230caa5665dbbbc85ed9faafc386aeb6)（`62ddcffe230caa5665dbbbc85ed9faafc386aeb6`，2026-10-26）：`fix(token-stats): eliminate zero-usage fake bars & strict hit-rate floor (Fixes #3755, PR #3755)` | not-applicable | 變更 `src/components/token_stats/CyberCockpitView.tsx` (+33/-21)。fork 的 `src/components` 沒有 `token_stats` 目錄，`src`、`src-tauri/src` 全樹 grep `CyberCockpit` 無命中，缺陷所在的元件不存在（`REVIEW.md` 00.3 已確認）。重新開案條件：fork 引入 token_stats 儀表板元件時。 |
| 24. [`9a2936d5`](https://github.com/lbjlaq/Antigravity-Manager/commit/9a2936d584333506fef63b48df7e1dcf487f7207)（`9a2936d584333506fef63b48df7e1dcf487f7207`，2026-10-27）：`fix(linux): 托盘跨线程调度至主线程，重构 _exit 隔离保护工作线程并优化 MiniView 高频 IPC 颠簸 (Fixes #3757, Ref #3752)` | not-applicable | 變更 `src-tauri/src/linux_display_guard.rs` (+23/-15)、`src-tauri/src/modules/tray.rs` (+119/-86)、`src/components/layout/MiniView.tsx` (+4/-1) 與兩份 CHANGELOG。Linux 部分（GTK 主執行緒調度、`_exit` 隔離）：fork 沒有 `linux_display_guard.rs`，不出 Linux 包。MiniView 部分是移除單帳號刷新後多餘的 `fetchAccounts` 並在視窗隱藏時略過定時刷新：fork 的 `src/components/layout/MiniView.tsx` 沒有 `fetchAccounts` 呼叫，定時刷新（`:86-91`）只刷單一帳號配額，無使用者回報的高頻 IPC 問題，不為此移植。重新開案條件：fork 發行 Linux 桌面包時。 |
| 25. [`297e63ff`](https://github.com/lbjlaq/Antigravity-Manager/commit/297e63ff25445065086456a6d98c1627cc83a667)（`297e63ff25445065086456a6d98c1627cc83a667`，2026-10-27）：`支持 DeepSeek Harness 一键配置 (Web GUI 与 CLI 适配) 并优化反代导航与配额样式` | defer | 19 檔 (+879/-128)，含 `src-tauri/src/modules/cli_handler.rs` (+129/-11)、`src-tauri/src/proxy/cli_sync.rs` (+384)、`src/components/proxy/CliSyncCard.tsx` (+21/-11)、`GroupQuotaCard.tsx` (+49/-76) 與語系檔。新增 DeepSeek Harness（DSH）的一鍵配置同步，是新功能不是缺陷修復。fork 無 DSH 解析：`CliApp` 列舉（`src-tauri/src/proxy/cli_sync.rs:219-226`）只有 Claude、Codex、Gemini、OpenCode、JeikCode、GrokBuild；`DSH` 在 fork 只出現於 `src-tauri/src/proxy/mappers/openai/response.rs:5-8` 的工具參數清洗註解，沒有配置同步。fork 的卡片在 `src/components/proxy/CliSyncCard.tsx`（上游路徑是 `src/components/proxy/CliSyncCard.tsx`）。重訪條件：維護者明確要求 DSH 一鍵同步時。 |
| 26. [`97712fa4`](https://github.com/lbjlaq/Antigravity-Manager/commit/97712fa4e95cacb54b09462f5a75aa839ce3a479)（`97712fa4e95cacb54b09462f5a75aa839ce3a479`，2026-10-27）：`对齐 Claude Code/DSH/Codex/agy/Droid 与 OpenCode 的按钮交互与配置常驻展示` | defer | 變更上游 `src/components/proxy/CliSyncCard.tsx` (+30/-39)，調整含 DSH 在內各客戶端卡片的按鈕與常駐展示。依附第 25 筆的 DSH 卡片，隨之延後；fork 對應檔是 `src/components/proxy/CliSyncCard.tsx`，沒有 DSH 項目。 |
| 27. [`a3ddd2a9`](https://github.com/lbjlaq/Antigravity-Manager/commit/a3ddd2a940e3d67f234157444fe5be577b28d363)（`a3ddd2a940e3d67f234157444fe5be577b28d363`，2026-10-27）：`fix(quota,proxy,ui): 统一高阶 Argon 模型多套餐收敛判据并修复 Ultra 调度缺失与徽章隐藏 (Fixes #3750, Ref #3745)` | not-applicable | 7 檔 (+416/-41)：`src-tauri/src/modules/quota.rs` (+45/-16)、`src-tauri/src/proxy/token_manager.rs` (+114/-4)、`src/types/account.ts` (+59)、`src/utils/quotaDisplay.ts` (+45/-15)、`AccountCard.tsx`、`AccountTable.tsx` 與新測試 `src/utils/__tests__/argonCapability.test.ts` (+147)。統一 Argon 模型多套餐判據並補 Ultra 調度。`src-tauri/src` 與 `src` 全樹 grep `argon`（不分大小寫）無命中，fork 沒有 Argon 模型（`ROADMAP.md`「刻意不做」第二列已列）。重新開案條件：fork 引入 Argon 模型時。 |
| 28. [`7947ca65`](https://github.com/lbjlaq/Antigravity-Manager/commit/7947ca656527beb6dfe6f1ee9868da8da131d317)（`7947ca656527beb6dfe6f1ee9868da8da131d317`，2026-10-27）：`Merge pull request #3761 from wakeupnotfound/main` | defer | PR #3761 合併提交，20 檔 (+863/-94)，包含第 25、26 筆的 DSH 變更與 README 兩處。隨 DSH 功能延後；fork 對照同第 25 筆。 |
| 29. [`8454033b`](https://github.com/lbjlaq/Antigravity-Manager/commit/8454033b5026fe04c5c2c831ee8ba4961068523f)（`8454033b5026fe04c5c2c831ee8ba4961068523f`，2026-10-27）：`fix(sync,dsh,ui): 重构 DSH 文本分块解析消除运行时 panic 并对齐生产 Web 路由与模型规范 (Ref #3761)` | defer | 5 檔 (+284/-390)：`src-tauri/src/modules/cli_handler.rs` (+38/-10)、`src-tauri/src/proxy/cli_sync.rs` (+240/-122)、`src/components/proxy/CliSyncCard.tsx` (+4/-4)、`src/utils/request.ts` (-8)、`vite.config.ts` (+2/-246，移除 mock)。修 DSH 文字分塊解析的 lookahead 正則 panic，依附 DSH 功能，隨第 25 筆延後；fork 無 DSH 解析，對照同第 25 筆。 |

commit 水位提升至 `8454033b5026fe04c5c2c831ee8ba4961068523f`（連續 29 筆前綴覆核完畢）；PR 軸與 issue 軸水位維持不變。水位推進僅代表上述 29 筆提交已逐筆讀取 diff、比對 fork 現狀並有明確判定；`c4763cb1` 在下一批以 `git rev-list --reverse 8454033b..<新水位>` 的順序處理。

### 30. 上游 commit 軸第二批審查（v5.0.0 之後 25 筆，8454033b 至 26f34ede，2026-11-07）

接續 §29（水位 `8454033b`），依 `git rev-list --reverse 8454033b..upstream/main` 順序審查前 25 個 commit（筆數以 `git rev-list --count` 實算）。經 `git merge-base --is-ancestor <sha> 26f34edec37fe9bc0737b0050f16fc94c3af8890` 驗證，本批 25 筆提交全數成立為新水位 `26f34ede` 之祖先。本批包含上一批移出的 PR #3759（`c4763cb1`、`f2b11c96` 與 merge `910a6985`），fork 已於 commit `704e9fd9` 移植其主要設計（本檔 §00.4）：FIFO 2000 淘汰佇列與零圖熔斷已採用，多圖不寫全域黑名單的防護刻意不同（第 3 筆）。本批 25 筆無任何變更代理監聽、`allow_lan`、啟用或自動啟動預設值之行為；本批沒有需要修改 fork 產品程式碼的項目；唯一的程式碼變動是第 14 筆新增的 sanitizer 回歸測試與對應 CI 步驟。第 5 筆（生圖首塊逾時）判為 defer 並掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」列。PR 軸與 issue 軸水位維持不變（仍為 `#3840` 與 `#3841`）。

| 序號與上游 commit | 判定 | 實際差異、fork 對照與裁決理由 |
| --- | --- | --- |
| 1. [`c4763cb1`](https://github.com/lbjlaq/Antigravity-Manager/commit/c4763cb11474acb2c5616f8d90c8a4eeca928bc3)（`c4763cb11474acb2c5616f8d90c8a4eeca928bc3`，2026-10-26）：`fix(proxy): 400 Unable to process input image 坏图就地自愈与指纹黑名单免疫 (Fixes #3758)` | adopted | 變更 5 檔 (+373/-1，`git diff --numstat` 實算)：`src-tauri/src/proxy/handlers/claude.rs` (+49)、`gemini.rs` (+24)、`openai.rs` (+48)、`mappers/common_utils.rs` (+183)、`pipeline/policy.rs` (+69/-1)。上游 PR #3758/#3759 第一階段提交。fork 已於 `704e9fd9`（2026-10-27，本檔 00.4）移植其設計，結構不同、不套 diff：`src-tauri/src/proxy/pipeline/policy.rs:41` 新增 `UpstreamClassification::ImageProcessingError`，`:94` 在分類時回傳，`:139` `is_image_processing_error_str` 是唯一謂詞（僅 status 400，不鎖帳號）；`src-tauri/src/proxy/mappers/corrupted_image_guard.rs:31` 設 `MAX_FINGERPRINTS = 2000`，`:163-170` `record_corrupted_images_in_gemini_payload` 記錄失敗 payload 的圖片指紋；出口淨化在 `src-tauri/src/proxy/mappers/common_utils.rs:1439`（`validate_and_sanitize_inline_data` 查 `is_corrupted_image`），並由 `src-tauri/src/proxy/upstream/client.rs:380,397` 的共用出口對每個 payload 執行；四個 handler 同帳號單次重試：`handlers/claude.rs:1825`、`handlers/gemini.rs:1000`、`handlers/openai.rs:2900,4928`。fork 沒有上游 beta 專屬的 `degraded_gemini_body`、`abandons_sticky_account` 依賴。多圖處理與上游不同，見第 3 筆。 |
| 2. [`c240766b`](https://github.com/lbjlaq/Antigravity-Manager/commit/c240766b455b48379364d224f466a98f4b327402)（`c240766b455b48379364d224f466a98f4b327402`，2026-10-27）：`chore(release): bump version to 5.0.1-beta.2 and update changelog (PR #3761, Fixes #3750, Fixes #3755)` | reject | 9 檔 (+36/-8)：`CHANGELOG.md` (+14)、`CHANGELOG_EN.md` (+14)、`Casks/antigravity-tools.rb` (+1/-1)、`package-lock.json` (+2/-2)、`package.json` (+1/-1)、`src-tauri/Cargo.lock` (+1/-1)、`src-tauri/Cargo.toml` (+1/-1)、`src-tauri/tauri.conf.json` (+1/-1)、`src/pages/Settings.tsx` (+1/-1)。上游 beta 發版 bump 與更新日誌；fork 獨立維護版本號（`package.json:2` 為 `"5.0.0"`，`src-tauri/Cargo.toml:3` 為 `"5.0.0"`）與 `CHANGELOG.md`。 |
| 3. [`f2b11c96`](https://github.com/lbjlaq/Antigravity-Manager/commit/f2b11c96dc78e1d4444dfd1c1a1570a7f9bfc9ab)（`f2b11c96dc78e1d4444dfd1c1a1570a7f9bfc9ab`，2026-10-27）：`fix(proxy): refine image defense with FIFO eviction, multi-image guard, and root resolution (Ref #3758, PR #3759)` | adopted（部分） | 變更 5 檔 (+300/-160)：`src-tauri/src/proxy/handlers/claude.rs` (+17/-41)、`gemini.rs` (+17/-17)、`openai.rs` (+36/-34)、`mappers/common_utils.rs` (+229/-55)、`pipeline/policy.rs` (+1/-13)。PR #3759 第二階段含四項：(1) 多圖時只在當輪降級為占位符、不寫全域黑名單，避免誤殺健康圖；(2) 黑名單改成上限 2000 的 FIFO 佇列；(3) 相容 Gemini 請求體頂層 `request` 包裝與 `systemInstruction`／`system_instruction` 兩種命名；(4) 零圖熔斷，沒有圖就不重試。fork 對照：(2) 採用——`src-tauri/src/proxy/mappers/corrupted_image_guard.rs:31` `MAX_FINGERPRINTS`，`:59-66` 滿了逐項淘汰最舊的；(4) 採用——`:163-170` `record_corrupted_images_in_gemini_payload` 回傳圖片數，handler 只在 `image_count > 0` 時重試（例 `handlers/claude.rs:1825-1837`）；(3) 未採用，依附上游 handler 結構，fork 的 handler 每輪重建 Gemini body（本檔 00.4）。**(1) 刻意不同**：fork 不分單圖或多圖，把失敗 payload 內的所有圖片都記入黑名單（`corrupted_image_guard.rs` 檔頭註解：上游錯誤不指出哪一張壞，二分需額外請求），所以多圖請求裡的健康圖片，之後重送歷史時也會被占位符取代。這是 fork 現行取捨，不是遺漏，但第 1、3、4 筆先前記成「完整移植」並不準確。重新開案條件：維護者看到多圖對話在一次壞圖 400 之後，健康圖片也被換成占位符；追蹤在 `ROADMAP.md:30`（中期表）。 |
| 4. [`910a6985`](https://github.com/lbjlaq/Antigravity-Manager/commit/910a69856a20d88853b5ccfaa886808c613fa7fb)（`910a69856a20d88853b5ccfaa886808c613fa7fb`，2026-10-27）：`Merge pull request #3759 from cubelikeplayDaniel/fix/corrupted-image-400-auto-heal` | adopted（部分） | PR #3759 合併提交，內容為第 1 筆與第 3 筆（5 檔 +518/-6，`git diff --numstat` 實算）。判定同第 1、3 筆：FIFO 佇列與零圖熔斷已移植，多圖不寫全域黑名單的防護刻意不採用。 |
| 5. [`aeb64597`](https://github.com/lbjlaq/Antigravity-Manager/commit/aeb64597718397efb2bee8883cb4b533f14d476f)（`aeb64597718397efb2bee8883cb4b533f14d476f`，2026-10-27）：`fix(proxy): 放宽生图看门狗与预算至 90s/135s，收拢流水线空图诊断与多协议对齐 (Fixes #3756)` | defer | 變更 9 檔 (+693/-181)：`src-tauri/src/proxy/handlers/claude.rs` (+80/-24)、`handlers/common.rs` (+4/-4)、`handlers/gemini.rs` (+13/-45)、`handlers/openai.rs` (+124/-68)、`mappers/claude/models.rs` (+3)、`mappers/claude/response.rs` (+32/-1)、`pipeline/image.rs` (+292)、`pipeline/mod.rs` (+6)、`upstream/client.rs` (+139/-39)。上游把生圖請求的首塊 peek 逾時由 60s 放寬到 90s（`handlers/common.rs` 的 `calculate_adaptive_peek_timeout`，其註解說明 4K 高解析渲染耗時較長）、總預算放寬到 135s，並新增 `pipeline/image.rs` 空圖診斷提取器。fork 現況：沒有 `src-tauri/src/proxy/pipeline/image.rs`，`extract_image_generation_diagnostic`、`calculate_adaptive_peek_timeout`、`calculate_total_upstream_budget_secs` 全樹 grep 皆無命中，`src-tauri/src/proxy/upstream/client.rs:184,213` 是固定 600 秒總逾時；診斷器與預算分流不必移植。**但同類缺陷風險在 fork 存在**：首塊逾時是固定短值且沒有生圖例外——`src-tauri/src/proxy/handlers/claude.rs:1473-1477` 為 30s，`src-tauri/src/proxy/handlers/openai.rs:4383-4385`、`:4523-4525` 為 60s，4K 或慢速生圖可能在首塊被截斷。尚無維護者回報，不預先改動。重新開案條件：維護者看到 4K 或慢速生圖在首塊被截斷（日誌出現首塊逾時並重試）；追蹤掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」列。 |
| 6. [`6d44a6fe`](https://github.com/lbjlaq/Antigravity-Manager/commit/6d44a6fe7ec5ef9198a7cb4e65603aec2647a1de)（`6d44a6fe7ec5ef9198a7cb4e65603aec2647a1de`，2026-10-27）：`fix(proxy): 修复生图看门狗改造中的 token_manager 签名与诊断类型编译缺陷 (Ref #3756)` | defer | 變更 4 檔 (+6/-6)：`src-tauri/src/proxy/handlers/claude.rs` (+2/-4)、`handlers/openai.rs` (+1/-1)、`mappers/claude/response.rs` (+2)、`pipeline/image.rs` (+1/-1)。修第 5 筆生圖看門狗改造的編譯缺陷（元組包裝與診斷型別欄位）。依附第 5 筆；fork 沒有 `pipeline/image.rs`，`ImageDiagnostic` 全樹 grep 無命中，本身無可移植的內容，隨第 5 筆一併延後。 |
| 7. [`f1d355fb`](https://github.com/lbjlaq/Antigravity-Manager/commit/f1d355fb5667a52b44ff951c8cfa64978a15f386)（`f1d355fb5667a52b44ff951c8cfa64978a15f386`，2026-10-27）：`fix(proxy): 修复 claude handler 中 get_image_token 错误元组解构类型不一致缺陷 (Ref #3756)` | not-applicable | 變更 `src-tauri/src/proxy/handlers/claude.rs` (+1/-1)：把 `get_image_token` 錯誤元組顯式解構為 `Err((_status, err))`。fork 的 `claude.rs` 沒有呼叫 `get_image_token`（只在 `:990` 與 `:2513` 呼叫 `get_token`），沒有這個解構點；fork 的 `get_image_token` 呼叫在 `handlers/gemini.rs:258`、`handlers/openai.rs:2192,5355,5875`，各自的錯誤型別不是這次修正的對象。重新開案條件：fork 的 `claude.rs` 開始呼叫 `get_image_token` 時（例如移植第 5 筆之後）。 |
| 8. [`3c04d521`](https://github.com/lbjlaq/Antigravity-Manager/commit/3c04d521598b3dc1892f3ca13ee488eae2791f50)（`3c04d521598b3dc1892f3ca13ee488eae2791f50`，2026-10-27）：`chore(release): bump version to 5.0.1-beta.3 and update changelog (PR #3759, Fixes #3756, Fixes #3758)` | reject | 9 檔 (+28/-8)：`CHANGELOG.md` (+10)、`CHANGELOG_EN.md` (+10)、`Casks/antigravity-tools.rb` (+1/-1)、`package-lock.json` (+2/-2)、`package.json` (+1/-1)、`src-tauri/Cargo.lock` (+1/-1)、`src-tauri/Cargo.toml` (+1/-1)、`src-tauri/tauri.conf.json` (+1/-1)、`src/pages/Settings.tsx` (+1/-1)。上游 beta 發版 bump 與更新日誌；fork 獨立維護版本號（`package.json:2` 為 `"5.0.0"`，`src-tauri/Cargo.toml:3` 為 `"5.0.0"`）與 `CHANGELOG.md`。 |
| 9. [`5de1d5fa`](https://github.com/lbjlaq/Antigravity-Manager/commit/5de1d5fac93952d3b260a0a44312c1ca0e83751c)（`5de1d5fac93952d3b260a0a44312c1ca0e83751c`，2026-10-27）：`fix(proxy): 大文件上传分阶段自适应超时与大体积重传放大抑制 (Fixes #3763)` | defer | 變更 26 檔 (+2256/-671，`git diff --numstat` 實算)：`src-tauri/src/commands/mod.rs` (+2)、`commands/proxy.rs` (+1)、`proxy/config.rs` (+197)、`handlers/claude.rs` (+7)、`handlers/common.rs` (+8/-1)、`handlers/gemini.rs` (+64/-11)、`handlers/openai.rs` (+14)、`proxy/mod.rs` (+3)、`server.rs` (+1)、`upstream/client.rs` (+881/-224)，前端 `src/components/settings/StreamTimeoutSettings.tsx` (-333)、`TimeoutSettings.tsx` (+532)、`src/pages/ApiProxy.tsx` (+8/-7)、`src/types/config.ts` (+11)，以及 12 個語系檔（`ar`、`en`、`es`、`ja`、`ko`、`my`、`pt`、`ru`、`tr`、`vi`、`zh-TW`、`zh`）。大幅重構上游逾時設定（連線、上傳、首響應頭、大檔案重試），新增前端設定介面與環境變數覆寫。fork 現況：`src-tauri/src/proxy/config.rs` 全檔 grep `Timeout` 無命中；`src/components/settings/` 沒有 `TimeoutSettings.tsx` 或 `StreamTimeoutSettings.tsx`；`src-tauri/src/proxy/upstream/client.rs:184,213` 是固定 600 秒逾時。本項屬大功能改造與設定結構變更，掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」列延後。重訪條件：整批審上游 v5.0.3 之後的 defer 項目推進時。 |
| 10. [`cfe81b89`](https://github.com/lbjlaq/Antigravity-Manager/commit/cfe81b89c63117c1c57471a2df6b5b56642a1604)（`cfe81b89c63117c1c57471a2df6b5b56642a1604`，2026-10-27）：`refactor(proxy): Gemini 流水线统一与四协议签名重试收敛 (Ref #3763)` | defer | 12 檔 (+862/-416)：`src-tauri/src/modules/proxy_db.rs` (+15)、`proxy/handlers/claude.rs` (+16/-33)、`handlers/gemini.rs` (+96/-314)、`handlers/openai.rs` (+48/-28)、`mappers/claude/request.rs` (+1/-1)、`mappers/gemini/mod.rs` (+1)、`mappers/gemini/streaming.rs` (+221)、`mappers/gemini/wrapper.rs` (+10/-1)、`mappers/openai/request.rs` (+9/-1)、`pipeline/inbound.rs` (+334/-1)、`pipeline/stream_lifecycle.rs` (+1/-1)、`thinking_store.rs` (+110/-36)。PR #3767 第二階段重構：把 Gemini 流式解析抽出到 `streaming.rs`，並在 `inbound.rs` 統一四協議簽名重試 `strip_signatures_for_retry`。fork 現況：`src-tauri/src` 全樹 grep `strip_signatures_for_retry` 無命中；`src-tauri/src/proxy/mappers/gemini/` 只有 `collector.rs`、`mod.rs`、`models.rs`、`wrapper.rs`，沒有 `streaming.rs`。隨 #3767 延後，掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」列處理。 |
| 11. [`f349445d`](https://github.com/lbjlaq/Antigravity-Manager/commit/f349445dfa0f6b3e775df0013104bc2bf8ffff3b)（`f349445dfa0f6b3e775df0013104bc2bf8ffff3b`，2026-10-28）：`fix(proxy): 修正媒体分类函数调用导致的编译错误 (Ref #3763)` | defer | 變更 `src-tauri/src/proxy/upstream/client.rs` (+1/-1)：修正第 9 筆引入的 `detect_payload_media_kind` 自由函式呼叫點（E0599）。依附第 9 筆與 PR #3767，隨之延後。 |
| 12. [`d22d2edb`](https://github.com/lbjlaq/Antigravity-Manager/commit/d22d2edb43382f1169cc561593aba1564c96ce71)（`d22d2edb43382f1169cc561593aba1564c96ce71`，2026-10-28）：`Merge pull request #3767 from lbjlaq/fix/3763-upload-timeout-signature-pipeline` | defer | PR #3767 合併提交，包含第 9、10、11 筆（35 檔 +3060/-1029）。隨 PR #3767 延後，對照同第 9、10 筆。 |
| 13. [`44aa9e53`](https://github.com/lbjlaq/Antigravity-Manager/commit/44aa9e539eed7ca5b591afb110bf32c25c401230)（`44aa9e539eed7ca5b591afb110bf32c25c401230`，2026-10-28）：`chore(release): bump version to v5.0.1-beta.4 and update changelog (PR #3767, Fixes #3763)` | reject | 9 檔 (+24/-8)：`CHANGELOG.md` (+8)、`CHANGELOG_EN.md` (+8)、`Casks/antigravity-tools.rb` (+1/-1)、`package-lock.json` (+2/-2)、`package.json` (+1/-1)、`src-tauri/Cargo.lock` (+1/-1)、`src-tauri/Cargo.toml` (+1/-1)、`src-tauri/tauri.conf.json` (+1/-1)、`src/pages/Settings.tsx` (+1/-1)。上游 beta 發版 bump 與更新日誌；fork 獨立維護版本號（`package.json:2` 為 `"5.0.0"`，`src-tauri/Cargo.toml:3` 為 `"5.0.0"`）與 `CHANGELOG.md`。 |
| 14. [`b9be749f`](https://github.com/lbjlaq/Antigravity-Manager/commit/b9be749fd615f1d37f625e54a0e1ea5205751b8e)（`b9be749fd615f1d37f625e54a0e1ea5205751b8e`，2026-10-28）：`fix(proxy): 提示词清洗按注入区/当前轮分轨，彻底保护用户正文 (Fixes #3764)` | not-applicable | 變更 `src-tauri/src/proxy/mappers/prompt_sanitizer.rs` (+446/-44)。上游用它修第 29 節第 16 筆 `7f3e828e`（激進清洗競品名）在 beta 擴張清洗範圍後改寫使用者正文的 Issue #3764。fork 於第 29 節拒絕採用 `7f3e828e`（本檔 §29 第 16 筆）。**本輪補證，不再停在「未驗證」（本檔 00.5 的 #3764 列）**：(1) fork 的 `prompt_sanitizer.rs` 在 v5.0.0 就是兩軌分治——檔頭 `:24` 起說明，`sanitize_parts_core(parts, system_scope)`（`:309`），內容軌 `sanitize_parts`（`:391`）只做 Header 軌，只有 `sanitize_system_parts`（`:396`）做身份歸一化，呼叫點 `:455`（systemInstruction）與 `:474`（contents）；上游 v5.0.0（`0067fe04`）的同名檔同樣已有 `system_scope`，此設計早於 beta 的範圍擴張。(2) 新增測試 `test_competitor_names_in_user_assistant_tool_and_system_body_round_trip_unchanged`（`prompt_sanitizer.rs` 檔尾）：user、model、functionResponse 與非身份宣告的 system 正文含 Anthropic、DeepSeek、OpenAI、Qwen 等廠牌名，清洗後逐字不變，清洗計數為 0。(3) 證據：用 scratch crate 引入 fork 的真實 `prompt_sanitizer.rs`（只 stub 此測試用不到的 `deep_clean_undefined`）執行 `cargo test --offline competitor_names`，1 passed；同一個測試放進上游 `7f3e828e` 版的 `prompt_sanitizer.rs` 則 FAILED（`left: 1`、`right: 0`），證明測試擋得住該回歸。(4) `.github/workflows/ci.yml` 新增 `Test sanitizer keeps competitor names` 步驟，因為 sanitizer 測試原本不在 CI。判定 not-applicable：缺陷不在 fork。重新開案條件：上游正式版後比對其新增測試，或維護者回報正文被改寫。 |
| 15. [`d264dca6`](https://github.com/lbjlaq/Antigravity-Manager/commit/d264dca60d550f8797e09a1ff0818967a2ca87c9)（`d264dca60d550f8797e09a1ff0818967a2ca87c9`，2026-10-28）：`test(proxy): 修正 OpenAI 适配层陈旧的身份清洗断言 (Ref #3764)` | not-applicable | 變更 `src-tauri/src/proxy/mappers/openai/request.rs` (+21/-13)：配合第 14 筆的新契約改寫測試斷言（注入區改為 System 軌歸一化，不再斷言 `"You are an AI Agent."`）。fork 的對應測試在 `src-tauri/src/proxy/mappers/openai/request.rs:1735-1747`，斷言的是 fork 現行契約（`Top-level: You are an AI Agent.` 等），與 fork 的 sanitizer 一致；fork 不採第 14 筆的分軌改寫，所以這個斷言不需要改。判定同第 14 筆。 |
| 16. [`8083e4c5`](https://github.com/lbjlaq/Antigravity-Manager/commit/8083e4c50cb6c584bfc360ae3924f9b678d6e497)（`8083e4c50cb6c584bfc360ae3924f9b678d6e497`，2026-10-28）：`fix(desktop): 进程身份判定收敛为唯一入口，杜绝 args 制造身份与 IDE 误判 (Fixes #3762)` | defer | 變更 2 檔 (+416/-99)：`src-tauri/src/modules/integration.rs` (+42/-1) 與 `src-tauri/src/modules/process.rs` (+374/-98)。Fixes #3762：行程身份判定收斂為 `classify_process`（身份只看檔名與路徑），刪除「`antigravity` 且 `vscode`」的弱特徵；`integration.rs` 在目標是 IDE 時硬性走 SQLite 注入，避免 2.6.0 被當成經典版 >= 2.0.0 而寫 Keyring。fork 結構不同：`process.rs` 沒有 `classify_process`，grep `vscode` 也無命中；但 IDE 身份仍由命令列／路徑判定——`process.rs:41`（`args_str` 含 `antigravity ide` 或 `antigravity-ide`）、`:226-234`、`:449`、`:1347` 的 `is_ide_match`；`integration.rs:22-66` 的 `resolve_effective_target` 沒有「可執行檔路徑是 IDE 就強制 IDE」的硬防護，`:74-132` 的 Keyring 分支只看 `is_ide`。是否在 fork 造成誤判未驗證，沒有 Windows 實機證據。本項與 `ROADMAP.md:28`（提前移植 IDE 2.6.0 切號修正）同屬切號項目，`REVIEW.md:80` 已記 defer，掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」列。重新開案條件：`ROADMAP.md:28` 觸發，或維護者回報 IDE 2.6.0 切號失效或誤關行程。 |
| 17. [`96729b4d`](https://github.com/lbjlaq/Antigravity-Manager/commit/96729b4d18c2ee091e857d4f8a1f2d00a6fa1c45)（`96729b4d18c2ee091e857d4f8a1f2d00a6fa1c45`，2026-10-28）：`Merge branch 'fix/3764-prompt-sanitizer-scope' into beta` | not-applicable | 合併分支 `fix/3764-prompt-sanitizer-scope`（第 14、15 筆，2 檔 +467/-57，`git diff --numstat` 實算）。判定同第 14、15 筆：缺陷不在 fork，並有回歸測試與 CI 步驟（見第 14 筆）。 |
| 18. [`21f25efe`](https://github.com/lbjlaq/Antigravity-Manager/commit/21f25efed07b2b48b223442475d34cd5bc6718c8)（`21f25efed07b2b48b223442475d34cd5bc6718c8`，2026-10-28）：`Merge branch 'fix/3762-ide-process-identity' into beta` | defer | 合併分支 `fix/3762-ide-process-identity`（包含第 16 筆，2 檔 +416/-99）。判定同第 16 筆延後。 |
| 19. [`1d2b58b6`](https://github.com/lbjlaq/Antigravity-Manager/commit/1d2b58b6533803b2464eaf6648b9677ad6b5eb58)（`1d2b58b6533803b2464eaf6648b9677ad6b5eb58`，2026-10-28）：`chore(release): bump version to v5.0.1-beta.5 and update changelog (Fixes #3764, Fixes #3762, PR #3769)` | reject | 9 檔 (+32/-8)：`CHANGELOG.md` (+12)、`CHANGELOG_EN.md` (+12)、`Casks/antigravity-tools.rb` (+1/-1)、`package-lock.json` (+2/-2)、`package.json` (+1/-1)、`src-tauri/Cargo.lock` (+1/-1)、`src-tauri/Cargo.toml` (+1/-1)、`src-tauri/tauri.conf.json` (+1/-1)、`src/pages/Settings.tsx` (+1/-1)。上游 beta 發版 bump 與更新日誌；fork 獨立維護版本號（`package.json:2` 為 `"5.0.0"`，`src-tauri/Cargo.toml:3` 為 `"5.0.0"`）與 `CHANGELOG.md`。 |
| 20. [`c3220670`](https://github.com/lbjlaq/Antigravity-Manager/commit/c3220670261164196c8ec3ceec513d75c50ef1d1)（`c3220670261164196c8ec3ceec513d75c50ef1d1`，2026-10-28）：`fix(proxy,monitor): 上游物理模型统一收敛至 X-Upstream-Model，移除 modelVersion 覆写 (Ref #3658, Ref #3654)` | not-applicable | 變更 `src-tauri/src/proxy/middleware/monitor.rs` (+0/-24)：移除中間件從 SSE 與回應體取 `modelVersion` 覆寫 `upstream_model` 的邏輯（上游物理模型改由 `X-Upstream-Model` 標頭提供）。fork 現況：`src-tauri/src/proxy/middleware/` 全目錄 grep `modelVersion`、`upstream_model` 無命中，`monitor.rs` 沒有這段覆寫邏輯；全樹 `upstream_model` 只出現在 `src-tauri/src/proxy/mappers/common_utils.rs:75,83` 的區域變數，也沒有 `X-Upstream-Model` 標頭。`modelVersion` 在其他檔案是正常的回應解析（例 `mappers/claude/mod.rs:198,544,576`、`mappers/claude/streaming.rs:170`、`mappers/openai/response.rs:341`），不屬於這個缺陷。重新開案條件：fork 的監控日誌引入上游物理模型欄位時。 |
| 21. [`e2c89ff8`](https://github.com/lbjlaq/Antigravity-Manager/commit/e2c89ff82eefd33b2dd6d42e8671aaf8d53f2d03)（`e2c89ff82eefd33b2dd6d42e8671aaf8d53f2d03`，2026-10-28）：`feat(proxy): 新增入站模型门禁与惩罚链豁免，修复 429/503 误伤号池 (Ref #3764, Ref #3769)` | defer | 15 檔 (+1262/-264)：`src-tauri/src/modules/scheduler.rs` (+37/-4)、`proxy/common/mod.rs` (+1)、`proxy/common/model_gate.rs` (+549)、`proxy/common/model_mapping.rs` (+56)、`proxy/common/variant_mapping.rs` (+7/-10)、`proxy/handlers/claude.rs` (+40/-16)、`proxy/handlers/common.rs` (+58)、`proxy/handlers/gemini.rs` (+47)、`proxy/handlers/openai.rs` (+32/-4)、`proxy/mappers/gemini/wrapper.rs` (+8/-5)、`proxy/opencode_sync.rs` (+3/-187)、`proxy/pipeline/policy.rs` (+21)、`proxy/rate_limit.rs` (+3/-1)、`proxy/token_manager.rs` (+378/-34)、`src/components/proxy/ProxyMonitor.tsx` (+22/-3)。新增入站模型門禁 `proxy/common/model_gate.rs` 與懲罰鏈豁免，徹底杜絕因下線模型觸發 429 擴散為全池 503 假死。fork 現狀：fork 全樹無 `model_gate.rs`（`src-tauri/src/proxy/common/` 目錄無此檔）。此改動為入站模型過濾與號池懲罰鏈的大規模核心重構，在 `REVIEW.md:81` 與中期表「提前移植號池 429／503 的入站模型門禁」列（ROADMAP.md:27）已記錄，掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」列。重訪條件：號池門禁觸發或整批審 defer 項目推進時。 |
| 22. [`8ce78b2f`](https://github.com/lbjlaq/Antigravity-Manager/commit/8ce78b2f7facc05c069c6ab5b2f6b4112bfab3db)（`8ce78b2f7facc05c069c6ab5b2f6b4112bfab3db`，2026-10-28）：`fix(proxy): 修复模型门禁在 Gemini handler 中触发 E0382 借用错误 (Ref #3769)` | defer | 變更 `src-tauri/src/proxy/handlers/gemini.rs` (+13/-12)：修復第 21 筆在 `gemini.rs` 中 state 被 partial move 後借用的編譯錯誤。依附第 21 筆，隨之延後。 |
| 23. [`2b66b994`](https://github.com/lbjlaq/Antigravity-Manager/commit/2b66b994d515e994b804a178ab8f180d3f76d881)（`2b66b994d515e994b804a178ab8f180d3f76d881`，2026-10-28）：`chore(release): bump version to v5.0.1-beta.6 and update changelog (Ref #3764, Ref #3769)` | reject | 9 檔 (+30/-8)：`CHANGELOG.md` (+11)、`CHANGELOG_EN.md` (+11)、`Casks/antigravity-tools.rb` (+1/-1)、`package-lock.json` (+2/-2)、`package.json` (+1/-1)、`src-tauri/Cargo.lock` (+1/-1)、`src-tauri/Cargo.toml` (+1/-1)、`src-tauri/tauri.conf.json` (+1/-1)、`src/pages/Settings.tsx` (+1/-1)。上游 beta 發版 bump 與更新日誌；fork 獨立維護版本號（`package.json:2` 為 `"5.0.0"`，`src-tauri/Cargo.toml:3` 為 `"5.0.0"`）與 `CHANGELOG.md`。 |
| 24. [`ea379ca0`](https://github.com/lbjlaq/Antigravity-Manager/commit/ea379ca0ef2e5e9e81c4bb0d52d6ccb7881db8a7)（`ea379ca0ef2e5e9e81c4bb0d52d6ccb7881db8a7`，2026-10-28）：`fix(auth): adapt credential schema and agy language server process for Antigravity IDE 2.6.0` | defer | 變更 2 檔 (+40/-7)：`src-tauri/src/modules/integration.rs` (+12) 與 `src-tauri/src/modules/process.rs` (+28/-7)。PR #3771 第一階段：憑證結構加 `id_token_email` 與固定 `expires_in: 3599`，並在 `process.rs` 擴大 `is_language_server_process`，把 `agy`／`agy.exe` 也當語言服務。fork 現況：`src-tauri/src/modules/integration.rs:426-431` 的 `KeyringPayload` 只有 `token` 與 `auth_method`，全檔 grep `id_token_email`、`expires_in` 無命中；`src-tauri/src/modules/process.rs:533` 的 `is_language_server_process` 只認 `language_server`，不認 `agy`。`REVIEW.md:80` 已記不採用上游只看名稱的 `agy` 判定（待收窄到 `.gemini\bin` 或安裝目錄，避免誤殺使用者本機 CLI）。併入中期表「提前移植 IDE 2.6.0 切號修正」（ROADMAP.md:28）與「整批審上游 v5.0.3 之後的 defer 項目」列。重訪條件：`ROADMAP.md:28` 觸發，或上游 release 發佈。 |
| 25. [`26f34ede`](https://github.com/lbjlaq/Antigravity-Manager/commit/26f34edec37fe9bc0737b0050f16fc94c3af8890)（`26f34edec37fe9bc0737b0050f16fc94c3af8890`，2026-10-28）：`Merge pull request #3771 from fuyangtian2003-beep/fix/antigravity-ide-2.6-auth-and-process-sync` | defer | PR #3771 合併提交，包含第 24 筆（2 檔 +37/-7）。隨 PR #3771 延後，對照同第 24 筆。 |

commit 水位提升至 `26f34edec37fe9bc0737b0050f16fc94c3af8890`（連續 25 筆前綴覆核完畢）；PR 軸與 issue 軸水位維持不變（仍為 `#3840` 與 `#3841`）。水位推進僅代表上述 25 筆提交已逐筆讀取 diff、比對 fork 現狀並有明確判定；後續提交在下一批以 `git rev-list --reverse 26f34ede..<新水位>` 的順序處理。

### 31. 上游 commit 軸第三批審查（v5.0.0 之後 25 筆，26f34ede 至 e922c943，2026-11-08）

接續 §30（水位 `26f34ede`），依 `git rev-list --reverse 26f34ede..upstream/main` 順序審查前 25 個 commit（筆數以 `git rev-list --count` 實算）。經 `git merge-base --is-ancestor <sha> e922c9432a6a98d56ce65d2b1d053bd99bb43cf2` 驗證，本批 25 筆提交全數成立為新水位 `e922c943` 之祖先。本批 25 筆無任何變更代理監聽、`allow_lan`、啟用或自動啟動預設值之行為；本批有一項採用：第 14 筆 `7227d249` 的 14-a（Claude 每請求 Grace 上限，改 `handlers/claude.rs` 與 `handlers/common.rs`，附測試與 CI 步驟）；其餘沒有需要修改 fork 產品程式碼的項目；第 7、12 筆（#3775 預算與超時歸一）掛到中期表「評估上游配額調度、首字預算、熔斷解耦與 403 治理」（ROADMAP.md:24）判 defer，並已把 ROADMAP「刻意不做」對首字預算的排除移除。本批涵蓋 PR #3765（工具簽名 SQLite 寫入去重與非同步批次）、PR #3774（自適應快取設定）、PR #3775（四協議預算與重放護欄）、PR #3780（IDE 2.6.0+ 切號雙寫）、PR #3781（動態清洗 CTF 安全提示詞）、PR #3782/#3783/#3784（QoS 與小黑屋控制）及相關 beta 版本號與 changelog 更新。其中第 22 筆（PR #3784）拆為兩部分：QoS/管線部分因 fork 無對應元件判定 not-applicable，prompt_sanitizer 放寬部分隨第 18 筆延後。PR 軸與 issue 軸水位維持不變（仍為 `#3840` 與 `#3841`）。

| 序號與上游 commit | 判定 | 實際差異、fork 對照與裁決理由 |
| --- | --- | --- |
| 1. [`cb464650`](https://github.com/lbjlaq/Antigravity-Manager/commit/cb46465094bcdfa901c646725b8e39cf2b542677)（`cb46465094bcdfa901c646725b8e39cf2b542677`，2026-10-28）：`feat(ui): 优化全局滚动条为4px超细轮廓与仅滚动显隐微交互 (Fixes #3768, Thanks to @ddmixi)` | reject | 變更 2 檔 (+77/-42，`git diff --numstat` 實算)：`src/App.css` (+49/-42)、`src/App.tsx` (+28/-0)。上游 UI 微交互偏好：在 `App.css` 將全域捲軸改為 4px 膠囊，並在 `App.tsx` 的 window 上掛全域 capture 捲動監聽器動態注入 `data-scrolling="true"` 以在停止捲動 1 秒後淡出。fork 現況：`src/App.css:122-126` 的全域捲軸為 `width: 0px`、`background: transparent`（隱藏）；`src/App.tsx` 與 `src/App.css` grep `data-scrolling` 皆無命中，沒有捲動顯隱的全域監聽器。此為純外觀偏好，不採用。重新開案條件：維護者明確要求 4px 捲軸與捲動顯隱微交互時。 |
| 2. [`e3261413`](https://github.com/lbjlaq/Antigravity-Manager/commit/e326141397a333245659f655356a0e8b8d5c0c06)（`e326141397a333245659f655356a0e8b8d5c0c06`，2026-10-28）：`chore(release): bump version to v5.0.1-beta.7 and update changelog (Fixes #3770, Fixes #3768, PR #3771)` | reject | 10 檔 (+27/-12)：`CHANGELOG.md` (+9)、`CHANGELOG_EN.md` (+9)、`Casks/antigravity-tools.rb` (+1/-1)、`package-lock.json` (+2/-2)、`package.json` (+1/-1)、`src-tauri/Cargo.lock` (+1/-1)、`src-tauri/Cargo.toml` (+1/-1)、`src-tauri/src/modules/process.rs` (+1/-4)、`src-tauri/tauri.conf.json` (+1/-1)、`src/pages/Settings.tsx` (+1/-1)。上游 beta 發版 bump 與更新日誌；fork 獨立維護版本號（`package.json:2` 為 `"5.0.0"`，`src-tauri/Cargo.toml:3` 為 `"5.0.0"`）與 `CHANGELOG.md`。其中 `src-tauri/src/modules/process.rs` 僅為 `loose_file_stem` 的 rustfmt 單行收攏（+1/-4）；fork 全樹 grep `loose_file_stem` 無命中（該函式源自上游 PR #3762 行程身份重構，fork 於 §30 第 16 筆記 defer），在 fork 本身不存在。不採用。 |
| 3. [`9dacd74c`](https://github.com/lbjlaq/Antigravity-Manager/commit/9dacd74c57514b80b82c504d5e02d17355e92fee)（`9dacd74c57514b80b82c504d5e02d17355e92fee`，2026-10-27）：`perf(proxy,db): eliminate synchronous SQLite write amplification and per-write table pruning for tool signatures (Ref #753, PR #3765)` | defer | 變更 3 檔 (+1000/-87)：`src-tauri/src/modules/proxy_db.rs` (+350/-28)、`src-tauri/src/proxy/signature_cache.rs` (+649/-58)、`src-tauri/src/proxy/thinking_store.rs` (+1/-1)。上游 PR #3765 第一階段：在 L1 SignatureCache 去重工具簽名寫入、加入 epoch 保護的負快取、以非同步後台批次交易寫入 L2 SQLite、持久化寫連線，並將全表修剪節流為每 128 次寫入或 5 分鐘執行一次。fork 現狀：`src-tauri/src/proxy/signature_cache.rs:2,9-11` 是以 `std::sync::Mutex` 保護的三層快取（L1 tool、L2 family、L3 session 的容量常數），`src-tauri/src/modules/proxy_db.rs:133-149` 在啟動時建立 `idx_thinking_rec_*` 索引；PR #3765 為 SQLite 儲存層與非同步排程大規模效能重構，且與 beta 的 `strip_signatures_for_retry` 耦合。已改掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」列。依既有政策延後。重訪條件：整批審上游 v5.0.3 之後的 defer 項目推進，或維護者回報工具簽名 SQLite 寫入放大造成卡頓。 |
| 4. [`7cbba740`](https://github.com/lbjlaq/Antigravity-Manager/commit/7cbba7405c4c9ef5f7717620100930bb5888bdd4)（`7cbba7405c4c9ef5f7717620100930bb5888bdd4`，2026-10-28）：`perf(proxy,db): 工具签名缓存闭环优化（10 天滑动保留 + 会话水位清理 + 重试短路） (Ref #753, PR #3765)` | defer | 變更 3 檔 (+250/-70)：`src-tauri/src/modules/proxy_db.rs` (+88/-21)、`src-tauri/src/proxy/signature_cache.rs` (+128/-22)、`src-tauri/src/proxy/thinking_store.rs` (+34/-27)。PR #3765 第二階段：10 天滑動保留、會話水位清理與重試短路。依附第 3 筆與 PR #3765，隨第 3 筆延後並掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」列。 |
| 5. [`6202c7ae`](https://github.com/lbjlaq/Antigravity-Manager/commit/6202c7ae1be3a6cf7d0d91b2319ecfd68c08102e)（`6202c7ae1be3a6cf7d0d91b2319ecfd68c08102e`，2026-10-28）：`Merge pull request #3765 from zepeng-jin/fix/tool-signature-sqlite-write-amplification` | defer | 變更 3 檔 (+1228/-135，`git diff --numstat` 實算)：`src-tauri/src/modules/proxy_db.rs` (+438/-49)、`src-tauri/src/proxy/signature_cache.rs` (+756/-59)、`src-tauri/src/proxy/thinking_store.rs` (+34/-27)。PR #3765 合併提交，內容為第 3、4 筆。隨 PR #3765 延後，對照同第 3、4 筆。 |
| 6. [`1c96a05d`](https://github.com/lbjlaq/Antigravity-Manager/commit/1c96a05d9cd8b3e6ebd03831c22d22881ddada1f)（`1c96a05d9cd8b3e6ebd03831c22d22881ddada1f`，2026-10-28）：`perf(proxy): 签名读路径批量化、只读连接池与环境自适应缓存 (Ref #753, #3765) (#3774)` | defer | 變更 23 檔 (+1311/-262)：`src-tauri/src/commands/proxy.rs` (+22)、`lib.rs` (+5)、`modules/proxy_db.rs` (+114/-64)、`proxy/cache_profile.rs` (+108)、`proxy/mod.rs` (+2)、`proxy/pipeline/inbound.rs` (+26/-4)、`proxy/server.rs` (+35)、`proxy/signature_cache.rs` (+612/-172)、`proxy/thinking_store.rs` (+101/-19)、前端 `ThinkingBudget.tsx` (+137)、`utils/request.ts` (+2)，以及 12 個語系檔（ar、en、es、ja、ko、my、pt、ru、tr、vi、zh-TW、zh 各 +12/-0 到 +13/-1）。上游 PR #3774：簽名讀路徑批次化、新增 `proxy/cache_profile.rs`、唯讀連線池與自適應快取設定介面。fork 現況：全樹 grep `cache_profile` 無命中，沒有該快取設定檔。改掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」列。依既有政策延後。重訪條件：整批審上游 v5.0.3 之後的 defer 項目推進時。 |
| 7. [`ca314dc8`](https://github.com/lbjlaq/Antigravity-Manager/commit/ca314dc8048f48c88ce1bee08755c16008acc204)（`ca314dc8048f48c88ce1bee08755c16008acc204`，2026-10-28）：`fix(proxy): 首响应头并入统一首字延迟，四协议预算与重放护栏 (Ref #3763) (#3775)` | defer | 變更 27 檔 (+1687/-245)：`src-tauri/src/proxy/config.rs` (+6/-1)、`handlers/claude.rs` (+165/-21)、`handlers/common.rs` (+13/-6)、`handlers/gemini.rs` (+9/-4)、`handlers/openai.rs` (+18/-8)、`proxy/mod.rs` (+1)、`proxy/monitor.rs` (+13/-1)、`pipeline/budget.rs` (+247)、`pipeline/mod.rs` (+7)、`qos_guardian.rs` (+139/-11)、`server.rs` (+5/-1)、`stage_trace.rs` (+522)、`token_manager.rs` (+19)、`upstream/client.rs` (+426/-109)、前端 `TimeoutSettings.tsx` (+37/-35) 與 12 個語系檔。上游 PR #3775：把首響應頭時間併入首字延遲，新增 `pipeline/budget.rs` 四協議預算與 `stage_trace.rs`，並改動 `qos_guardian.rs`。fork 現況：全樹 grep `pipeline::budget`、`stage_trace`、`qos_guardian`、`TimeoutSettings` 皆無命中。**判定依 ROADMAP**：#3775 預算與超時歸一掛到中期表「評估上游配額調度、首字預算、熔斷解耦與 403 治理」（ROADMAP.md:24）列延後；`qos_guardian.rs` 部分屬 ROADMAP 刻意不做的 QoS。刻意不做表先前把「首字預算」也列為刻意不做，已在配額調度列統一（刻意不做表只保留 `stream_lifecycle` 家族與 `pipeline/terminal.rs` 終態會話解綁、上傳預算 #3857 與 Pedal 模式 #3840/#3870）。fork 自己的固定首塊逾時另列為 §30 第 5 筆 `aeb64597` 的追蹤項（掛至中期表 defer 列）。重訪條件：配額調度與預算列推進，或維護者看到首塊逾時截斷。 |
| 8. [`63aabaeb`](https://github.com/lbjlaq/Antigravity-Manager/commit/63aabaebc467fc644f3f4945ccb3d5f960851062)（`63aabaebc467fc644f3f4945ccb3d5f960851062`，2026-10-28）：`test(proxy): 对齐思考签名/预算/图片用例到当前实现 (Ref #3763) (#3777)` | not-applicable | 變更 13 檔 (+217/-198)：`src-tauri/src/commands/patch.rs` (+1)、`proxy/cli_sync.rs` (+2/-2)、`proxy/common/variant_mapping.rs` (+2/-1)、`proxy/handlers/openai.rs` (+4/-4)、`proxy/mappers/claude/request.rs` (+9/-11)、`proxy/mappers/gemini/wrapper.rs` (+21/-22)、`proxy/mappers/openai/request.rs` (+57/-55)、`proxy/opencode_sync.rs` (+13/-30)、`proxy/pipeline/inbound.rs` (+22/-19)、`proxy/pipeline/official_alignment_tests.rs` (+6/-6)、`proxy/tests/security_ip_tests.rs` (+2)、`proxy/thinking_store.rs` (+68/-40)、`proxy/token_manager.rs` (+10/-8)。上游 PR #3777，為純測試斷言校準（commit 訊息註明「产品代码零改动」），校準 beta 思考簽名、預算與圖片測試斷言。fork 現況：全樹 grep `official_alignment_tests` 無命中；fork 各模組單元測試斷言均對齊 fork 目前產品行為，不需同步 beta 的測試期望變更。 |
| 9. [`abfa4c59`](https://github.com/lbjlaq/Antigravity-Manager/commit/abfa4c5956916b0b36b04f499704994d51444838)（`abfa4c5956916b0b36b04f499704994d51444838`，2026-10-29）：`feat(ui): 支持界面与字体缩放及全局快捷键调节 (PR #3766)` | reject | 變更 18 檔 (+314/-0)：`index.html` (+14)、`src-tauri/capabilities/default.json` (+1)、`src/App.tsx` (+2)、`src/components/common/ZoomManager.tsx` (+102)、`src/pages/Settings.tsx` (+47)、`src/utils/zoom.ts` (+100) 與 12 個語系檔（各 +4）。上游 PR #3766：新增介面與字體縮放管理器（`ZoomManager.tsx`、`zoom.ts`）、全域快捷鍵與設定項目。fork 現況：為 Windows 原生桌面，WebView2 遵循作業系統原生高 DPI 縮放；全樹 grep `ZoomManager`、`zoom.ts` 皆無命中。純前端新功能，無 fork 驗收需求。不採用。重新開案條件：維護者明確要求介面縮放與縮放快捷鍵時。 |
| 10. [`b2079d2d`](https://github.com/lbjlaq/Antigravity-Manager/commit/b2079d2d4dcb6419a8d65ef158eeba59b404dcc4)（`b2079d2d4dcb6419a8d65ef158eeba59b404dcc4`，2026-10-29）：`fix(ui): 隔离 mini 悬浮窗缩放并统一启动档位 (Ref #3766, PR #3766)` | not-applicable | 變更 5 檔 (+50/-16)：`index.html` (+15/-8)、`src/components/common/ZoomManager.tsx` (+6/-3)、`src/pages/Settings.tsx` (+2/-3)、`src/utils/env.ts` (+7)、`src/utils/zoom.ts` (+20/-2)。依附第 9 筆 PR #3766，修復 Mini 懸浮窗不受主控台縮放影響。fork 沒有獨立 Mini 懸浮視窗（`ROADMAP.md:39`「刻意不做」已列 Mini 窗；`src-tauri/tauri.conf.json:14-16` 的 `app.windows` 只有 `main`），且無 `ZoomManager`／`zoom.ts`，缺陷與元件在 fork 皆不存在。 |
| 11. [`5ef6c910`](https://github.com/lbjlaq/Antigravity-Manager/commit/5ef6c910d583e89557177bb8b3ce7bf4424a7ad0)（`5ef6c910d583e89557177bb8b3ce7bf4424a7ad0`，2026-10-29）：`chore(release): bump version to 5.0.1-beta.8 and update changelog (PR #3765, PR #3774, PR #3775, PR #3766)` | reject | 9 檔 (+42/-8)：`CHANGELOG.md` (+17)、`CHANGELOG_EN.md` (+17)、`Casks/antigravity-tools.rb` (+1/-1)、`package-lock.json` (+2/-2)、`package.json` (+1/-1)、`src-tauri/Cargo.lock` (+1/-1)、`src-tauri/Cargo.toml` (+1/-1)、`src-tauri/tauri.conf.json` (+1/-1)、`src/pages/Settings.tsx` (+1/-1)。上游 beta 發版 bump 與更新日誌；fork 獨立維護版本號（`package.json:2` 為 `"5.0.0"`，`src-tauri/Cargo.toml:3` 為 `"5.0.0"`）與 `CHANGELOG.md`。不採用。 |
| 12. [`09a3e9c5`](https://github.com/lbjlaq/Antigravity-Manager/commit/09a3e9c562c691c78f051c07e643b09a11533b4a)（`09a3e9c562c691c78f051c07e643b09a11533b4a`，2026-10-29）：`排除法定端点超时，所有协议超时控制归一到流水线` | defer（預算與超時歸一部分）；not-applicable（terminal 部分） | 變更 10 檔 (+778/-248)：`src-tauri/src/proxy/handlers/audio.rs` (+14/-1)、`claude.rs` (+45/-92)、`common.rs` (+5/-24)、`gemini.rs` (+36/-13)、`openai.rs` (+163/-59)、`pipeline/budget.rs` (+62)、`pipeline/mod.rs` (+9/-4)、`pipeline/terminal.rs` (+257)、`stage_trace.rs` (+92/-7)、`upstream/client.rs` (+95/-48)。上游把所有協議的超時控制歸一到 `pipeline::budget`，並以 `pipeline::terminal` 做終態分流。fork 現況：全樹 grep `pipeline::terminal`、`pipeline::budget` 皆無命中。拆兩部分：(1) 預算與超時歸一屬 #3775／#3767 同一組，掛到中期表「評估上游配額調度、首字預算、熔斷解耦與 403 治理」（`ROADMAP.md:24`）列延後（`ROADMAP.md:39` 已不再把首字預算列為刻意不做，見第 7 筆）；fork 自己的固定首塊逾時（`handlers/claude.rs:1473-1477` 30s、`handlers/openai.rs:4383-4385`、`:4523-4525` 60s）另列為 §30 第 5 筆 `aeb64597` 的追蹤項（掛至中期表 defer 列）。(2) `pipeline/terminal.rs` 的終態會話解綁屬 `ROADMAP.md:39` 刻意不做，照抄會引入整套新功能。重新開案條件：ROADMAP 配額調度整批推進時（預算部分），或 fork 引入 `pipeline/terminal.rs` 時（終態部分）。 |
| 13. [`6cb39a5b`](https://github.com/lbjlaq/Antigravity-Manager/commit/6cb39a5b60279639286496dc1212ed3b9580f80a)（`6cb39a5b60279639286496dc1212ed3b9580f80a`，2026-10-29）：`feat(proxy,ui): align official thinking-tier migration and restrict model exposure to available sets (Ref #3751, #3763, #3735)` | defer | 40 檔 (+1135/-1330)：`src-tauri/resources/official_models.json` (+30/-9)、`commands/proxy.rs` (+34/-1)、`constants.rs` (+18/-6)、`lib.rs` (+4/-19)、`models/official_model.rs` (+2/-2)、`modules/config.rs` (+18)、`modules/hub_version.rs` (+219/-42)、`modules/quota.rs` (+5/-6)、`proxy/cli_sync.rs` (+192/-141)、`common/model_mapping.rs` (+33/-17)、`common/variant_mapping.rs` (+6/-12)、`config.rs` (+9/-2)、`handlers/claude.rs` (+3/-2)、`handlers/gemini.rs` (+18/-6)、`handlers/openai.rs` (+27/-2)、`mappers/gemini/wrapper.rs` (+9/-3)、`mappers/openai/request.rs` (+48/-47)、`model_specs.rs` (+69/-49)、`opencode_sync.rs` (+48/-55)、`pipeline/inbound.rs` (+125/-112)、`pipeline/mod.rs` (+1/-1)、`pipeline/official_alignment_tests.rs` (+12/-9)、`project_resolver.rs` (+4/-1)、`token_manager.rs` (+29/-4)、`upstream/client.rs` (+8/-6)、前端 `App.tsx` (+36/-1)、`ThinkingBudget.tsx` (+29/-773)、`useProxyModels.tsx` (+3/-2) 與 12 個語系檔。官方思考字段遷移、Hub 指紋基準升級至 2.28.0、下線 Gemini < 3 模型與可用模型集合收斂。fork 現況：全樹 grep `official_models.json`、`hub_version.rs`、`official_alignment_tests.rs` 皆無命中；此改動涉及官方模型快照結構與指紋探測，改掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列。依既有政策隨 v5.0.3 之後 defer 整批延後。重訪條件：ROADMAP v5.0.3 之後 defer 整批推進時。 |
| 14-a. [`7227d249`](https://github.com/lbjlaq/Antigravity-Manager/commit/7227d2498e674c24fab656575b84769c11661d26)（`7227d2498e674c24fab656575b84769c11661d26`，2026-10-29）：`refactor(proxy): 流水线收敛——终态/自愈/首包/预算/路由/轮换与观测统一 (Ref #3763, #3751, #3735)` | adopted（部分：每請求 Grace 上限） | 35 檔 (+3923/-3727)：`src-tauri/src/commands/mod.rs` (+2)、`commands/proxy.rs` (+37)、`constants.rs` (+2/-2)、`lib.rs` (+4/-2)、`modules/tray.rs` (+2)、`proxy/cli_sync.rs` (-4)、`proxy/common/model_gate.rs` (+217/-16)、`proxy/common/variant_mapping.rs` (+187/-106)、`proxy/config.rs` (+10/-6)、`handlers/claude.rs` (+300/-568)、`handlers/common.rs` (+113/-638)、`handlers/gemini.rs` (+142/-209)、`handlers/openai.rs` (+596/-682)、`mappers/claude/request.rs` (+11/-178)、`mappers/gemini/wrapper.rs` (+27/-247)、`mappers/openai/request.rs` (+15/-87)、`model_specs.rs` (+101/-633)、`pipeline/auto_heal.rs` (+214/-8)、`pipeline/errors.rs` (+84)、`pipeline/inbound.rs` (+65/-153)、`pipeline/mod.rs` (+23/-3)、`pipeline/official_alignment_tests.rs` (+61/-111)、`pipeline/policy.rs` (+25/-1)、`pipeline/qos.rs` (+29)、`pipeline/rotation.rs` (+746)、`pipeline/stream_lifecycle.rs` (+11/-1)、`pipeline/stream_peek.rs` (+435)、`pipeline/terminal.rs` (+178)、`pipeline/timing.rs` (+77)、`signature_cache.rs` (+31/-7)、`tests/retry_strategy_tests.rs` (+13/-7)、`token_manager.rs` (+71)、`upstream/client.rs` (+23/-13)、前端 `TimeoutSettings.tsx` (+46/-28)、`types/config.ts` (+25/-17)。上游此提交含多件事，第一件是 `pipeline/rotation.rs` 的有狀態重試裁決：同一帳號在一次請求內最多 GraceRetry 一次（commit 訊息稱「杜絕 Claude 活鎖」；其程式註解說明 Claude 歷史上用無狀態裁決加排程模式 `allow_grace`，在單帳號或快取優先場景會反覆原地重試）。**fork 有同一個形狀**：修前 `src-tauri/src/proxy/handlers/claude.rs:2015-2029` 呼叫無狀態的 `determine_retry_strategy_adaptive`，`allow_grace` 在 `CacheFirst` 恆為 true（`:2019`），而 `handlers/gemini.rs:935-944` 與 `handlers/openai.rs:2834,4971` 也走 `RequestRetryState`，但（一）它們算了 `allow_grace` 卻沒傳入、（二）單帳號分支（`pool_size <= 1`）根本不看每帳號額度，所以「已用 `RequestRetryState`（每帳號限一次）」對單帳號池並不成立，見下方「後續發現」。fork 的 `for attempt in 0..max_attempts`（`claude.rs:939`）每輪都耗一次 attempt，所以不會無限循環，影響是有界的浪費：第二輪（`attempt >= pool_size`）遇到 5 秒內的 `quotaResetDelay` 時，同一個冷卻中的帳號被連續原地小等重試（三帳號池 3 次、每次約 3.2s），而不是輪換。**採用最小修法**：`handlers/common.rs` 新增 `RequestRetryState::determine_strategy_adaptive_gated(.., mode_allows_grace)`（排程模式許可且該帳號本請求尚未 Grace 才允許），原 `determine_strategy_adaptive` 改為以 `true` 呼叫它；`claude.rs:931` 每請求建一份 `retry_state`，`claude.rs:2022-2032` 改用它。**未移植**：上游把 GraceRetry 改成不耗輪換次數、重用同帳號憑證的整套 `rotation.rs`。測試 `test_per_request_grace_cap_stops_same_account_retry_loop_in_round_2`（`src-tauri/src/proxy/tests/retry_strategy_tests.rs` 檔尾）：三帳號池、3s `quotaResetDelay`、第二輪 attempt 3-5，斷言同一帳號只 Grace 一次、attempt 4 輪換（50ms）、排程模式不許可時一次都不 Grace、不同帳號各有一次額度。紅綠證據：本機 `cargo` 因缺 NASM 無法建置整個 crate，改用隔離 harness 引入 fork 的真實 `RetryStrategy`、`RequestRetryState`、`determine_retry_strategy_adaptive` 與新測試原文（只 stub 解析 `quotaResetDelay` 的函式）；把 `grace_retried_accounts.insert` 拿掉的變體（等同修前行為）FAILED，`got [GraceRetry(3.2s), GraceRetry(3.2s), GraceRetry(3.2s)]`（left 3／right 1），修好的版本 1 passed。`claude.rs` 的接線無法在本機編譯，以 CI 為準；`.github/workflows/ci.yml` 新增 `Test per-request grace retry cap` 步驟，`CHANGELOG.md`／`CHANGELOG_EN.md` 的 v5.0.1 草案各加一條。 **後續發現（2026-11-10，CI 完整 `cargo test --lib` 探測，run 42799780665）**：`determine_retry_strategy_adaptive` 的單帳號分支（`pool_size <= 1`）忽略 `allow_grace_retry`，單帳號持續 429 時每次都回 `GraceRetry`，每帳號一次的上限對單帳號池無效。`GraceRetry` 不消耗 attempt 預算（`next_rotation_attempt` 在 `retry_same_account` 時回 `used_attempts - 1`），所以 `handlers/gemini.rs:193` 與 `handlers/openai.rs:2160／4097／5344／5863` 的 `while let Some(attempt) = next_rotation_attempt(..)` 是**真正的無限迴圈**；只有 `claude.rs:939` 的 `for attempt in 0..max_attempts` 有界（上文「影響是有界的浪費」只對 Claude 成立）。既有測試 `handlers::common::tests::task_short_429_preserves_rotation_budget_and_structured_status`（與上游逐字相同）就是這個形狀，探測時它卡住直到 40 分鐘步驟逾時。**修法與上游 `pipeline/rotation.rs:267-293` 一致**：單帳號分支只在額度未用完時回 `GraceRetry`，否則回 `FixedDelay`（有明確延遲取該延遲、上限 30s；沒有則 `3s×(attempt+1)`、上限 10s）。修後單帳號持續 429 為 1 次 grace 加最多 3 次 `FixedDelay`（`calculate_max_retry_attempts(1)=3`，每次最多 30s）後回 429，與上游相同。紅綠證據：同一個隔離 harness（真實 `common.rs` 片段與真實 `upstream/retry.rs`），修前 `sends so far: [0, 0, 0, 0, 0, 0, 0, 0, 0]` 且新測試 `test_per_request_grace_cap_single_account_degrades_to_fixed_delay` 得 `GraceRetry(1.2s)`，修後 8 passed；`task_short_429_…` 迴圈另加 8 次上限，之後再退化會失敗而不是卡住。`gemini.rs`／`openai.rs` 算了未用的 `allow_grace` 已刪除並加註：上游同處明寫排程模式不參與 gemini／openai 的 Grace 裁決（`[Grace Policy]` 註解），只有 Claude 依模式，所以不改成 `determine_strategy_adaptive_gated`。修復 commit：`b6cca13b`、`06ada2d4`（2026-11-10）。 修復 commit：`02a83267`（2026-11-08）。 |
| 14-b. 同上（其餘通用部分與管線重構本體） | defer | 上游同一提交的其餘通用部分，與管線重構本體一併延後，改掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列（#3763）：(b) 404 統一歸為 ModelNotFound → NoRetry 並移出 `should_rotate_account` 的輪換集合（上游測試改為 404 一律 NoRetry）；fork 的 404 仍是 `FixedDelay(300ms)`（`src-tauri/src/proxy/handlers/common.rs:365`）且 `:505` 的輪換集合含 404，測試 `src-tauri/src/proxy/tests/retry_strategy_tests.rs:12-17` 仍期望 300ms；上游那樣改依賴 `policy::apply_model_not_found` 熔斷單模型並換號，fork 全樹 grep 無此函式，單改 404 會失去換號。(c) Pro 預設檔位回退與門禁基準線過濾：commit 訊息稱 `model_gate`／`model_specs` 修了 Pro 預設檔位回退，動到 `variant_mapping.rs`、`model_specs.rs`、`handlers/common.rs`；fork 有 `src-tauri/src/proxy/model_specs.rs` 與 `proxy/common/variant_mapping.rs`，但沒有 `model_gate.rs`，是否有同一缺陷未驗證。其餘管線重構（`pipeline/rotation.rs`、`stream_peek.rs`、`auto_heal.rs`、`terminal.rs`、`stream_lifecycle.rs`、`qos.rs`、`timing.rs`）：fork 全樹 grep `pipeline::rotation`、`stream_lifecycle`、`pipeline::terminal` 皆無命中，其中 terminal／stream_lifecycle／QoS 屬 `ROADMAP.md:39` 刻意不做，其餘隨 v5.0.3 之後 defer 整批。重訪條件：ROADMAP v5.0.3 之後 defer 整批推進時。 |
| 15. [`282bd571`](https://github.com/lbjlaq/Antigravity-Manager/commit/282bd5719a66eb838b43846588ab218add1b8bf7)（`282bd5719a66eb838b43846588ab218add1b8bf7`，2026-10-29）：`chore(release): bump version to 5.0.1-beta.9` | reject | 9 檔 (+16/-8)：`CHANGELOG.md` (+4)、`CHANGELOG_EN.md` (+4)、`Casks/antigravity-tools.rb` (+1/-1)、`package-lock.json` (+2/-2)、`package.json` (+1/-1)、`src-tauri/Cargo.lock` (+1/-1)、`src-tauri/Cargo.toml` (+1/-1)、`src-tauri/tauri.conf.json` (+1/-1)、`src/pages/Settings.tsx` (+1/-1)。上游 beta 發版 bump；fork 獨立維護版本號（`package.json:2` 為 `"5.0.0"`，`src-tauri/Cargo.toml:3` 為 `"5.0.0"`）與 `CHANGELOG.md`。不採用。 |
| 16. [`7bc58b5c`](https://github.com/lbjlaq/Antigravity-Manager/commit/7bc58b5c2cdf8a86b7e315368687778a040c1959)（`7bc58b5c2cdf8a86b7e315368687778a040c1959`，2026-10-29）：`fix(proxy,ui): 闭环流式端点真实 TTFT 回填与防负数展示 (Ref #3763, #3751)` | not-applicable | 7 檔 (+245/-39)：`src-tauri/src/proxy/handlers/claude.rs` (+15/-9)、`gemini.rs` (+12/-9)、`openai.rs` (+17/-9)、`middleware/monitor.rs` (+105/-5)、`pipeline/timing.rs` (+30)、前端 `ProxyMonitor.tsx` (+28)、`RequestDetailModal.tsx` (+38/-7)。上游利用 `pipeline::timing::StreamTtftCapture` 捕獲純淨流式 TTFT，並於流結束時回填 `monitor` 與前端彈窗。fork 現況：全樹 grep `pipeline::timing`、`StreamTtftCapture`、`RequestDetailModal` 皆無命中；此改動依附第 14 筆未引入之 timing 管線容器，元件在 fork 不存在。重新開案條件：fork 引入流式計時管線容器時。 |
| 17. [`ca8bf97a`](https://github.com/lbjlaq/Antigravity-Manager/commit/ca8bf97a1871d57e260a673036015475474ce735)（`ca8bf97a1871d57e260a673036015475474ce735`，2026-10-29）：`fix(integration): 修复 Antigravity IDE 2.6.0+ 切号失败与后台孤儿进程问题 (Fixes #3778, Fixes #3770, Ref #3762) (#3780)` | defer | 變更 2 檔 (+213/-60)：`src-tauri/src/modules/integration.rs` (+142/-60)、`src-tauri/src/modules/process.rs` (+71/-0)。上游 PR #3880：在 `integration.rs` 對 Antigravity IDE 2.6.0+ 實施全鏈路雙寫（SQLite `state.vscdb` + 系統 Keyring + 文件回退 `~/.gemini/jetski-standalone-oauth-token`），並在 `process.rs` 擴大 `is_language_server_process` 識別 `agy` 語言服務及重啟時清理孤兒服務。fork 現況：`src-tauri/src/modules/integration.rs:132-175` 是 Keyring 寫入失敗才回退 SQLite 注入，不是雙寫；`:426-431` 的 `KeyringPayload` 只有 `token` 與 `auth_method`，無 `id_token_email`；`src-tauri/src/modules/process.rs:533` 的 `is_language_server_process` 仍只認 `language_server`。本項與 PR #3771 屬同一切號缺陷，由 `ROADMAP.md:28`（提前移植 Antigravity IDE 2.6.0 切號修正）追蹤；`REVIEW.md:1399`（PR #3834 的雙寫審查）是同一議題的相關審查，不是追蹤項。未採用的理由：上游僅憑名稱判定 `agy` 容易誤傷使用者本機 CLI，且缺乏 Windows 實機切號驗證。重新開案條件：`ROADMAP.md:28` 觸發（維護者回報 IDE 2.6.0 切號後未登入或黑屏），或上游正式 release 發布。 |
| 18. [`ff7e7b7b`](https://github.com/lbjlaq/Antigravity-Manager/commit/ff7e7b7b88bbf116e1eaacb17e6db9ee09b8226a)（`ff7e7b7b88bbf116e1eaacb17e6db9ee09b8226a`，2026-10-29）：`feat(proxy): 在前置请求流水线中支持动态清洗客户端 CTF 与安全策略约束指令 (Fixes #3781)` | defer | 變更 1 檔 (+159/-5)：`src-tauri/src/proxy/mappers/prompt_sanitizer.rs` (+159/-5)。上游 Fixes #3781：在 `PromptSanitizer` 新增 `RE_SECURITY_CTF_POLICY`，匹配並剝離客戶端（如 Antigravity）注入的 CTF 與安全測試約束指令（`IMPORTANT: Assist with authorized security testing...`）。fork 現況：全樹 grep `RE_SECURITY_CTF_POLICY`、`authorized security testing` 皆無命中；此功能在 `REVIEW.md:123`（Issue #3781）已審查並判定為「defer／獨立產品需求：要求清除 system 中的特定安全／CTF 提示詞，會改變使用者訊息語意，尚無維護者需求或保留邊界」。依既有決定維持延後。重訪條件：維護者明確要求過濾 CTF 安全免責宣告或因此遭風控拒答時。 |
| 19. [`3c2b6b7a`](https://github.com/lbjlaq/Antigravity-Manager/commit/3c2b6b7afa2c8e215e81fdbb20ee55ce34ebfbd5)（`3c2b6b7afa2c8e215e81fdbb20ee55ce34ebfbd5`，2026-10-29）：`fix(accounts): 解除 QoS 小黑屋后直接重拉账号列表 (Ref #3749, Ref #3768) (#3782)` | not-applicable | 變更 2 檔 (+10/-2)：`src/components/accounts/AccountCard.tsx` (+5/-1)、`src/components/accounts/AccountTable.tsx` (+5/-1)。上游 PR #3782：在手動解除 QoS 小黑屋後重新整理帳號列表。fork 現況：`src/components/accounts/` 全目錄 grep `qos` 無命中；fork 沒有 QoS 元件（`ROADMAP.md:39`「刻意不做」第二列已列 QoS），本項在 `REVIEW.md:1331`（§26 PR #3782）已判定 not-applicable。缺陷元件在 fork 不存在。 |
| 20. [`5bddeb66`](https://github.com/lbjlaq/Antigravity-Manager/commit/5bddeb66e61062a886221ce3fa190e9c6a38c0ea)（`5bddeb66e61062a886221ce3fa190e9c6a38c0ea`，2026-10-29）：`chore(release): update changelog for 5.0.1-beta.9` | reject | 變更 2 檔 (+36/-4)：`CHANGELOG.md` (+18/-2)、`CHANGELOG_EN.md` (+18/-2)。上游 beta changelog 更新；fork 獨立維護 `CHANGELOG.md`。不採用。 |
| 21. [`cd942d00`](https://github.com/lbjlaq/Antigravity-Manager/commit/cd942d00118a5f0653c1a9471aaca055993dc77f)（`cd942d00118a5f0653c1a9471aaca055993dc77f`，2026-10-30）：`feat(proxy,ui): 新增 QoS 自动限流进小黑屋手动控制开关与忽略校验时长机制 (Fixes #3783)` | not-applicable | 29 檔 (+337/-11)：`CHANGELOG.md` (+6)、`CHANGELOG_EN.md` (+6)、`Casks/antigravity-tools.rb` (+1/-1)、`package-lock.json` (+2/-2)、`package.json` (+1/-1)、`src-tauri/Cargo.lock` (+1/-1)、`src-tauri/Cargo.toml` (+1/-1)、`src-tauri/src/commands/mod.rs` (+8)、`commands/proxy.rs` (+1)、`proxy/config.rs` (+7)、`proxy/qos_guardian.rs` (+97/-1)、`proxy/server.rs` (+10)、`proxy/token_manager.rs` (+13/-1)、`tauri.conf.json` (+1/-1)、12 個語系檔（各 +7）、`src/pages/Dashboard.tsx` (+54)、`src/pages/Settings.tsx` (+43/-2)、`src/types/config.ts` (+1)。上游 Fixes #3783：在 `qos_guardian.rs`、儀表板與設定頁新增 QoS 自動限流進小黑屋開關。fork 現況：全樹 grep `qos_guardian` 無命中；fork 沒有 QoS 元件（`ROADMAP.md:39`「刻意不做」已列 QoS），本項在 `REVIEW.md:1344`（§26 Issue #3783）已判定 not-applicable。元件在 fork 不存在。 |
| 22. [`394ef6d5`](https://github.com/lbjlaq/Antigravity-Manager/commit/394ef6d5c767b613597a5c40b0a762cce5f4236d)（`394ef6d5c767b613597a5c40b0a762cce5f4236d`，2026-10-30）：`fix(proxy,qos): 修复大请求上传超时挤压重放与思考模型小黑屋误封 (Ref #3763, Fixes #3772, Ref #3768, Ref #3781, Ref #3783) (#3784)` | not-applicable（QoS/管線部分）；defer（prompt_sanitizer 部分、upload 逾時部分） | 變更 7 檔 (+271/-61)：`src-tauri/src/proxy/handlers/claude.rs` (+1/-21)、`handlers/gemini.rs` (+4/-5)、`handlers/openai.rs` (+22/-29)、`mappers/prompt_sanitizer.rs` (+44/-2)、`pipeline/qos.rs` (+135)、`qos_guardian.rs` (+39)、`upstream/client.rs` (+26/-4)。上游 PR #3784 包含兩部分：(1) QoS 與上傳超時部分：核心為 `pipeline/qos.rs`（思考特徵識別）與 `qos_guardian.rs`（小黑屋誤封），fork 無此二檔（全樹 grep 無命中），`ROADMAP.md:39` 已列 QoS 為刻意不做，`REVIEW.md:1332`（§26 PR #3784）已判定 not-applicable。(2) `prompt_sanitizer.rs` (+44/-2) 部分：放寬 `RE_SECURITY_CTF_POLICY` 支援無 `authorized` 前綴的安全策略清洗；此 hunk 屬於第 18 筆 PR #3781 的微調，隨第 18 筆延後。`upstream/client.rs` 上傳逾時部分依附 §30 第 9 筆 `5de1d5fa`（defer，#3767／`ROADMAP.md:25`），fork 無 `stall_secs`／`upload_budget_secs`。 |
| 23. [`ea175aca`](https://github.com/lbjlaq/Antigravity-Manager/commit/ea175aca84f210dd8d2bd8b3380a4dbcf482a8b5)（`ea175aca84f210dd8d2bd8b3380a4dbcf482a8b5`，2026-10-30）：`docs(changelog): 补充 PR #3784 修复记录与单测协同 (Ref #3784)` | not-applicable | 變更 3 檔 (+9/-0)：`CHANGELOG.md` (+4)、`CHANGELOG_EN.md` (+4)、`src-tauri/src/proxy/qos_guardian.rs` (+1)。補充 PR #3784 之 CHANGELOG 記錄與 `qos_guardian.rs` 測試。fork 獨立維護 `CHANGELOG.md`，且全樹 grep `qos_guardian` 無命中，元件在 fork 不存在。 |
| 24. [`40f7f86f`](https://github.com/lbjlaq/Antigravity-Manager/commit/40f7f86f63d9ed1d29dd624b362bee5b11e8cc40)（`40f7f86f63d9ed1d29dd624b362bee5b11e8cc40`，2026-10-30）：`chore(release): bump version to 5.0.2-beta.1 and update changelog (PR #3784)` | reject | 9 檔 (+22/-16)：`CHANGELOG.md` (+7/-4)、`CHANGELOG_EN.md` (+7/-4)、`Casks/antigravity-tools.rb` (+1/-1)、`package-lock.json` (+2/-2)、`package.json` (+1/-1)、`src-tauri/Cargo.lock` (+1/-1)、`src-tauri/Cargo.toml` (+1/-1)、`src-tauri/tauri.conf.json` (+1/-1)、`src/pages/Settings.tsx` (+1/-1)。上游 beta 發版 bump 至 5.0.2-beta.1 與更新日誌；fork 獨立維護版本號（`package.json:2` 為 `"5.0.0"`，`src-tauri/Cargo.toml:3` 為 `"5.0.0"`）與 `CHANGELOG.md`。不採用。 |
| 25. [`e922c943`](https://github.com/lbjlaq/Antigravity-Manager/commit/e922c9432a6a98d56ce65d2b1d053bd99bb43cf2)（`e922c9432a6a98d56ce65d2b1d053bd99bb43cf2`，2026-10-30）：`fix(i18n): 更新超时链路三阶段总览与停滞超时保底说明文案` | defer | 12 檔 (+24/-24)：12 個語系檔各 +2/-2（ar、en、es、ja、ko、my、pt、ru、tr、vi、zh-TW、zh）。上游更新 `proxy.timeouts.banner_desc` 與 `proxy.upload_timeouts.stall_desc` 翻譯詞條。fork 現況：`src/locales/` 全樹 grep `upload_timeouts` 無命中，`src/locales/en.json` 全檔 grep `timeouts` 無命中；此處翻譯對應 PR #3767 之超時設定面板，該面板在 fork 尚未引入（隨 PR #3767 延後），若單獨合入會成為孤兒鍵。隨超時面板設定改掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列。重訪條件：ROADMAP v5.0.3 之後 defer 整批推進時。 |

commit 水位提升至 `e922c9432a6a98d56ce65d2b1d053bd99bb43cf2`（連續 25 筆前綴覆核完畢）；PR 軸與 issue 軸水位維持不變（仍為 `#3840` 與 `#3841`）。水位推進僅代表上述 25 筆提交已逐筆讀取 diff、比對 fork 現狀並有明確判定；後續提交在下一批以 `git rev-list --reverse e922c943..<新水位>` 的順序處理。

### 32. 上游 commit 軸第四批審查（v5.0.0 之後 24 筆，e922c943 至 6a886a0f，2026-11-08）

接續 §31（水位 `e922c943`），依 `git rev-list --reverse e922c943..upstream/main` 順序審查（從 `d01d760f` 起至 `6a886a0f`，共 24 筆，筆數以 `git rev-list` 實算）。經 `git merge-base --is-ancestor <sha> 6a886a0f24897bdad2e4da6ae6c945ee96a1a63d` 驗證，本批 24 筆提交全數成立為新水位 `6a886a0f` 之祖先（`c2264253` 與 `6a886a0f` 為同級分流，其與後續提交由下一批以 `6a886a0f..upstream/main` 順序處理）。本批 24 筆無任何變更代理監聽、`allow_lan`、啟用或自動啟動預設值之行為；本批無採用項目，沒有需要修改 fork 產品程式碼的項目；第 1、5、7、8 筆（PR #3794 串流中途斷線的正常收尾）判 defer 並新增 ROADMAP 中期表追蹤列，原因是 fork 仍是舊行為而本機無法對串流產生器做紅綠驗證；涵蓋 PR #3787（Claude Code 2.1.312 模型映射與暗路由）、PR #3789（根會話歸一化與強粘性）、PR #3792（Web 記住登入憑據）、PR #3794（流式斷流零篡改狀態機）、PR #3796（蹬額度模式）、PR #3800（UA 官方 Hub 指紋升級）、PR #3802/#3803/#3805（Web OAuth 回調與 CSRF）、PR #3807（號池索引白名單）、PR #3812（3P 模型無授權配額留空）及相關 beta 版本號與 changelog 更新。PR 軸與 issue 軸水位維持不變（仍為 `#3840` 與 `#3841`）。

| 序號與上游 commit | 判定 | 實際差異、fork 對照與裁決理由 |
| --- | --- | --- |
| 1. [`d01d760f`](https://github.com/lbjlaq/Antigravity-Manager/commit/d01d760f8b778e56e8957bcc285eb18b6ab062c3)（`d01d760f8b778e56e8957bcc285eb18b6ab062c3`，2026-10-31）：`fix(proxy): 修复流式长文本中途异常截断丢弃与代码块破坏` | defer | 變更 7 檔 (+522/-21，`git diff --numstat` 實算)：`src-tauri/src/proxy/mappers/claude/mod.rs` (+118/-6)、`mappers/claude/streaming.rs` (+4/-4)、`mappers/error_classifier.rs` (+103/-1)、`mappers/gemini/streaming.rs` (+104/-0)、`mappers/openai/streaming.rs` (+144/-0)、`pipeline/stream_lifecycle.rs` (+45/-10)、`thinking_store.rs` (+4/-0)。上游 PR #3794 第一階段：串流中途異常中斷時注入未閉合程式碼圍欄修復與提示橫幅，並發送假 `stop_reason: max_tokens`（橫幅與圍欄注入在第 5 筆撤回）。上游最終行為（第 5、8 筆之後）：串流在已有正文或工具呼叫後中途斷線，改為正常收尾——OpenAI 端 `emit_abnormal_finalize` 送 `finish_reason`（有工具呼叫為 `tool_calls`，否則 `length`）再送 `[DONE]`，Claude 端 `stop_reason` 為 `tool_use` 或 `max_tokens`，正文一律不改寫；沒有任何內容時不偽造收尾。**fork 仍是舊行為**：中途斷線時 `src-tauri/src/proxy/mappers/openai/streaming.rs:320-329`（chat）先送 `error` chunk 再 `[DONE]`，`:489-498`（legacy completions）同樣送 `error` chunk 加 `[DONE]`，`src-tauri/src/proxy/mappers/claude/mod.rs:93-104` 送 `overloaded_error` 後 `break`；已串出的長回覆或工具回合因此可能被客戶端當成失敗丟棄。fork 有 `src-tauri/src/proxy/mappers/error_classifier.rs`（111 行，`classify_stream_error` 在 `:12`，由 `openai/streaming.rs:321,490` 呼叫），先前記載『fork 無此檔』是錯的。fork 沒有 `pipeline/stream_lifecycle.rs`、`ProtocolStreamHandler`、`gemini/streaming.rs`（`mappers/gemini/` 只有 `collector.rs`、`mod.rs`、`models.rs`、`wrapper.rs`）。`TurnAccumulator` 的 `visible` 欄位在 `thinking_store.rs:1202`，沒有上游第 1 筆新增、第 8 筆又刪除的 getter。本輪評估只移植 mapper 行為，未做：(1) 本機 `cargo` 因缺 NASM 無法建置整個 crate，而這段邏輯在 `async_stream` 產生器裡，依賴 `SignatureCache`、`thinking_store::TurnAccumulator`、`pipeline::CanonicalUsage` 等 crate 內部模組，無法像前面幾次用隔離 harness 做紅綠，盲改 2105 行的串流檔再盲寫測試有把 CI 推紅的風險；(2) 把中途斷線改成正常的 `length`／`max_tokens` 收尾是客戶端可見的契約變更，應在能紅綠驗證時做。`pipeline/stream_lifecycle.rs` 本身不需要移植（`ROADMAP.md:39` 刻意不做），缺陷在 mapper。延後，追蹤在中期表『串流中途斷線時正常收尾』（`ROADMAP.md:31`）列，驗收用上游測試改寫成 fork 版（上游 `test_openai_stream_abnormal_interruption_preserves_content_without_tampering`、`..._preserves_tool_calls`、`..._completed_stream_does_not_double_finalize`）。重訪條件：長串流回覆在上游斷線後被客戶端丟棄，或工具回合在斷線後 400 迴圈。 |
| 2. [`2b6f5f35`](https://github.com/lbjlaq/Antigravity-Manager/commit/2b6f5f35d4eff6d8f81cabdd20132a754a969f2f)（`2b6f5f35d4eff6d8f81cabdd20132a754a969f2f`，2026-10-31）：`feat(web,auth): 支持 Web/Docker 模式记住登录凭据选项 (Fixes #3791, PR #3792)` | reject | 變更 14 檔 (+47/-11)：`src/components/common/AdminAuthGuard.tsx` (+32/-10)、`src/utils/request.ts` (+3/-1) 與 12 個語系檔各 +1/-0（ar、en、es、ja、ko、my、pt、ru、tr、vi、zh-TW、zh）。上游 PR #3792（Fixes #3791）：在 Web/Docker 模式鑑權彈窗新增「記住登入憑據」選項並持久化至 `localStorage`。fork 對應位置逐 hunk 檢查：(1) `AdminAuthGuard.tsx`：fork 對應位置是 `src/components/common/AdminAuthGuard.tsx:24-25`，進入時刻意主動執行 `sessionStorage.removeItem('abv_admin_api_key')` 與 `localStorage.removeItem('abv_admin_api_key')`，嚴禁持久化明文管理金鑰至瀏覽器儲存空間，上游將憑證持久化至 `localStorage` 屬安全面倒退，行為不同；(2) `request.ts`：fork 的 `getAdminApiKey` 在 `src/utils/adminAuth.ts:4-6`，只回傳記憶體變數 `adminApiKey`，不讀 `localStorage`，行為不同；(3) 語系檔：上游新增 `login.remember_me` 詞條。fork 不發布 Docker 包（`ROADMAP.md:38`），但 Web 管理頁仍在（`src-tauri/src/proxy/server.rs:821-826` 有管理與 OAuth 路由），所以拒絕的主因是安全面：`REVIEW.md:1334` 已判定持久化管理金鑰到 `localStorage` 是安全倒退，fork 還主動清除舊的儲存。不採用。 |
| 3. [`3c8ef454`](https://github.com/lbjlaq/Antigravity-Manager/commit/3c8ef4547c61398ec7476719386a039cf192aec6)（`3c8ef4547c61398ec7476719386a039cf192aec6`，2026-10-31）：`feat(scheduler,proxy): 支持多智能体根会话归一化与凭据级强粘性路由 (Fixes #3789)` | defer（monitor） | 變更 17 檔 (+416/-7)：`src-tauri/src/proxy/mod.rs` (+1/-0)、`proxy/sticky_config.rs` (+85/-1)、`proxy/thinking_store.rs` (+130/-6)、`src/pages/ApiProxy.tsx` (+38/-0)、`src/types/config.ts` (+2/-0) 與 12 個語系檔。上游 Fixes #3789：針對多智能體框架頻繁派生子會話導致 Prompt Cache 擊穿，引入根會話字串裁剪與 ApiKey 級強粘性。fork 對應位置逐 hunk 檢查：(1) `sticky_config.rs`：fork 對應位置是 `src-tauri/src/proxy/sticky_config.rs:1-35`，`StickySessionConfig` 只有 `enabled: bool`、`ttl_seconds: u64`、`strategy: SchedulingStrategy`，無 `AffinityScope`（Session 級與 ApiKey 級切換），行為不同；(2) `thinking_store.rs`：fork 對應位置是 `src-tauri/src/proxy/thinking_store.rs:10-15`，隔離鍵固定為 `{tenant}:{client_session_id}`，無 `extract_root_session_id` 剝離 `:step:N` 或 `--step-N` 標記，行為不同；(3) `ApiProxy.tsx`：fork 對應位置是 `src/pages/ApiProxy.tsx:1-50`，無粘性綁定維度切換膠囊，行為不同。此為獨立功能請求（Issue #3789），改動排程公平性與粘性策略，須產品決策；fork 目前沒有使用者回報多代理框架的子會話擊穿 Prompt Cache。延後並監看，不採用目前的 diff。重訪條件：維護者或使用者回報多代理子會話造成 Prompt Cache 命中率崩潰；屆時以剝離 `:step:N`／`--step-N` 的根會話歸一化評估。`REVIEW.md:1348` 的 #3789 一列同步改為 defer（monitor）。 |
| 4. [`6f63dd82`](https://github.com/lbjlaq/Antigravity-Manager/commit/6f63dd82b5bb4261221986ebe1ad1a5deb692466)（`6f63dd82b5bb4261221986ebe1ad1a5deb692466`，2026-10-31）：`chore(release): bump version to 5.0.2-beta.2 and update changelog` | reject | 變更 9 檔 (+30/-8)：`CHANGELOG.md` (+11/-0)、`CHANGELOG_EN.md` (+11/-0)、`Casks/antigravity-tools.rb` (+1/-1)、`package-lock.json` (+2/-2)、`package.json` (+1/-1)、`src-tauri/Cargo.lock` (+1/-1)、`src-tauri/Cargo.toml` (+1/-1)、`src-tauri/tauri.conf.json` (+1/-1)、`src/pages/Settings.tsx` (+1/-1)。上游 beta 發版 bump 至 5.0.2-beta.2 與日誌更新。fork 對應位置逐 hunk 檢查：(1) 版本號與清單檔：fork 對應位置是 `package.json:2`（`"5.0.0"`）、`src-tauri/Cargo.toml:3`（`"5.0.0"`），fork 獨立維護正式版版本號，不跟進上游 beta bump，行為不同；(2) `CHANGELOG.md`：fork 獨立維護繁體中文更新日誌，不採用上游未發布的 beta 更新日誌，行為不同。不採用。 |
| 5. [`704b323c`](https://github.com/lbjlaq/Antigravity-Manager/commit/704b323cbe6f29aa93238e64e763e7531a775b5b)（`704b323cbe6f29aa93238e64e763e7531a775b5b`，2026-10-31）：`fix(proxy): 遵循审查意见重构异常断流保护契约与零正文篡改原则 (PR #3794)` | defer | 變更 4 檔 (+353/-114)：`src-tauri/src/proxy/mappers/claude/mod.rs` (+29/-45)、`mappers/claude/streaming.rs` (+4/-4)、`mappers/gemini/streaming.rs` (+156/-29)、`mappers/openai/streaming.rs` (+164/-36)。PR #3794 第二階段：依審查意見撤回橫幅與程式碼圍欄注入，回歸零正文篡改，並把異常收尾定為上述最終行為（新增 OpenAI 三個測試）。上游最終行為（第 5、8 筆之後）：串流在已有正文或工具呼叫後中途斷線，改為正常收尾——OpenAI 端 `emit_abnormal_finalize` 送 `finish_reason`（有工具呼叫為 `tool_calls`，否則 `length`）再送 `[DONE]`，Claude 端 `stop_reason` 為 `tool_use` 或 `max_tokens`，正文一律不改寫；沒有任何內容時不偽造收尾。**fork 仍是舊行為**：中途斷線時 `src-tauri/src/proxy/mappers/openai/streaming.rs:320-329`（chat）先送 `error` chunk 再 `[DONE]`，`:489-498`（legacy completions）同樣送 `error` chunk 加 `[DONE]`，`src-tauri/src/proxy/mappers/claude/mod.rs:93-104` 送 `overloaded_error` 後 `break`；已串出的長回覆或工具回合因此可能被客戶端當成失敗丟棄。fork 有 `src-tauri/src/proxy/mappers/error_classifier.rs`（111 行，`classify_stream_error` 在 `:12`，由 `openai/streaming.rs:321,490` 呼叫），先前記載『fork 無此檔』是錯的。判定同第 1 筆：fork 的舊行為是缺陷風險，不是已具備。本輪評估只移植 mapper 行為，未做：(1) 本機 `cargo` 因缺 NASM 無法建置整個 crate，而這段邏輯在 `async_stream` 產生器裡，依賴 `SignatureCache`、`thinking_store::TurnAccumulator`、`pipeline::CanonicalUsage` 等 crate 內部模組，無法像前面幾次用隔離 harness 做紅綠，盲改 2105 行的串流檔再盲寫測試有把 CI 推紅的風險；(2) 把中途斷線改成正常的 `length`／`max_tokens` 收尾是客戶端可見的契約變更，應在能紅綠驗證時做。`pipeline/stream_lifecycle.rs` 本身不需要移植（`ROADMAP.md:39` 刻意不做），缺陷在 mapper。延後，追蹤在中期表『串流中途斷線時正常收尾』（`ROADMAP.md:31`）列，驗收用上游測試改寫成 fork 版（上游 `test_openai_stream_abnormal_interruption_preserves_content_without_tampering`、`..._preserves_tool_calls`、`..._completed_stream_does_not_double_finalize`）。重訪條件：長串流回覆在上游斷線後被客戶端丟棄，或工具回合在斷線後 400 迴圈。 |
| 6. [`26b8bf94`](https://github.com/lbjlaq/Antigravity-Manager/commit/26b8bf94248b44d8f9184112bbeaf91b5b07a1b8)（`26b8bf94248b44d8f9184112bbeaf91b5b07a1b8`，2026-10-31）：`feat(proxy,models): 支持 Claude Code 2.1.312 新一代模型映射与号池自适应暗路由 (Fixes #2065, Ref #1724, Ref #3731, Ref #3751, PR #3787)` | defer | 變更 13 檔 (+604/-145)：`src-tauri/src/commands/proxy.rs` (+1/-0)、`modules/config.rs` (+49/-0)、`proxy/common/model_gate.rs` (+39/-44)、`proxy/common/model_mapping.rs` (+260/-74)、`proxy/common/variant_mapping.rs` (+1/-1)、`proxy/config.rs` (+35/-2)、`proxy/model_specs.rs` (+92/-16)、`proxy/server.rs` (+1/-0)、`src/hooks/useProxyModels.tsx` (+37/-3)、`src/locales/en.json` (+4/-0)、`src/locales/zh.json` (+4/-0)、`src/pages/ApiProxy.tsx` (+79/-5)、`src/types/config.ts` (+2/-0)。上游 PR #3787：支援 Claude Code 2.1.312 新一代模型映射與暗路由。fork 對應位置逐 hunk 檢查：(1) `model_gate.rs`：fork 對應位置在 `src-tauri/src/proxy/common/`，全樹 grep `model_gate` 無命中，無此檔案，行為不同；(2) `model_mapping.rs`：fork 對應位置是 `src-tauri/src/proxy/common/model_mapping.rs:57`，尚未引入 2.1.312 暗路由轉發鏈，行為不同；(3) `model_specs.rs`：fork 對應位置是 `src-tauri/src/proxy/model_specs.rs:350-420`，無 2.1.312 暗路由旗標，行為不同。此改動涉及入站門禁與模型映射的產品契約變更，改掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列，`REVIEW.md:1333`（PR #3787）已判 defer。依既有政策隨 v5.0.3 之後 defer 整批延後。重訪條件：ROADMAP v5.0.3 之後 defer 整批推進，或維護者回報 Claude Code 2.1.312 切號或模型映射失敗。 |
| 7. [`5f884ecf`](https://github.com/lbjlaq/Antigravity-Manager/commit/5f884ecf969e29b0927670397d45a621cf1e45d0)（`5f884ecf969e29b0927670397d45a621cf1e45d0`，2026-10-31）：`Merge pull request #3794 from cubelikeplayDaniel/fix/stream-abnormal-drop-recovery-banner` | defer | 變更 7 檔 (+763/-23)：`src-tauri/src/proxy/mappers/claude/mod.rs` (+102/-6)、`mappers/claude/streaming.rs` (+1/-1)、`mappers/error_classifier.rs` (+103/-1)、`mappers/gemini/streaming.rs` (+236/-5)、`mappers/openai/streaming.rs` (+272/-0)、`pipeline/stream_lifecycle.rs` (+45/-10)、`thinking_store.rs` (+4/-0)。PR #3794 合併提交，內容為第 1、5 筆之總和。各 hunk 判定同第 1、5 筆：fork 仍是舊行為（`openai/streaming.rs:320-329,489-498`、`claude/mod.rs:93-104`），defer，追蹤在中期表『串流中途斷線時正常收尾』（`ROADMAP.md:31`）列。 |
| 8. [`8fa49bc4`](https://github.com/lbjlaq/Antigravity-Manager/commit/8fa49bc47acb17ee533b4200f4792ecf00b3fe7c)（`8fa49bc47acb17ee533b4200f4792ecf00b3fe7c`，2026-10-31）：`fix(proxy): 修复流式异常收尾终态、清理死代码与校正零篡改契约 (Ref #3794)` | defer | 變更 5 檔 (+67/-119)：`src-tauri/src/proxy/mappers/claude/mod.rs` (+1/-1)、`mappers/error_classifier.rs` (+0/-102)、`mappers/gemini/streaming.rs` (+60/-5)、`pipeline/stream_lifecycle.rs` (+6/-7)、`thinking_store.rs` (+0/-4)。PR #3794 後續：刪除第 1 筆新增的 `error_classifier.rs` 102 行與 `thinking_store.rs` 的 getter，校正 `stream_lifecycle` 與 Gemini 串流的異常收尾終態，`claude/mod.rs` 只改註解（純淨收尾，工具呼叫優先 `tool_use`，純文字斷流標 `max_tokens`）。清理的死程式碼在 fork 本來就不存在（fork 的 `error_classifier.rs` 是 111 行的 `classify_stream_error`，`thinking_store.rs` 沒有該 getter），所以這些 hunk 沒有東西可做；但『收尾終態』的行為差異與第 1 筆相同：**fork 仍是舊行為**：中途斷線時 `src-tauri/src/proxy/mappers/openai/streaming.rs:320-329`（chat）先送 `error` chunk 再 `[DONE]`，`:489-498`（legacy completions）同樣送 `error` chunk 加 `[DONE]`，`src-tauri/src/proxy/mappers/claude/mod.rs:93-104` 送 `overloaded_error` 後 `break`；已串出的長回覆或工具回合因此可能被客戶端當成失敗丟棄。fork 有 `src-tauri/src/proxy/mappers/error_classifier.rs`（111 行，`classify_stream_error` 在 `:12`，由 `openai/streaming.rs:321,490` 呼叫），判定同第 1 筆，defer。 |
| 9. [`0df4421d`](https://github.com/lbjlaq/Antigravity-Manager/commit/0df4421dd14bed7d445cc5be530125999306b2e3)（`0df4421dd14bed7d445cc5be530125999306b2e3`，2026-11-01）：`feat(accounts,quota): 支持账号周配额临期“蹬额度模式”与自动熔断恢复机制 (Fixes #3795) (#3796)` | reject | 變更 8 檔 (+871/-0)：`src/components/layout/Layout.tsx` (+34/-0)、`src/components/pedal/PedalBanner.tsx` (+56/-0)、`src/components/pedal/PedalNoticeModal.tsx` (+110/-0)、`src/locales/en.json` (+12/-0)、`src/locales/zh.json` (+12/-0)、`src/stores/usePedalModeStore.ts` (+349/-0)、`src/types/pedal.ts` (+23/-0)、`src/utils/__tests__/pedalMode.test.ts` (+275/-0)。上游 PR #3796（Fixes #3795）：支援週配額臨期「蹬額度模式」。fork 對應位置逐 hunk 檢查：(1) `usePedalModeStore.ts`：fork 對應位置在 `src/stores/`，全樹 grep `usePedalModeStore` 無命中，檔案不存在，行為不同；(2) `components/pedal/`：fork 對應位置在 `src/components/`，無 `pedal` 目錄，行為不同；(3) `Layout.tsx`：fork 對應位置是 `src/components/layout/Layout.tsx:1-25`，無 Pedal 橫幅與彈窗掛載，行為不同。純前端新功能，無 fork 驗收需求，`REVIEW.md:1336` 已判定 reject。不採用。 |
| 10. [`2e8d0a2c`](https://github.com/lbjlaq/Antigravity-Manager/commit/2e8d0a2c5fbc2b0f3ea332430ab9f72cfdb9e752)（`2e8d0a2c5fbc2b0f3ea332430ab9f72cfdb9e752`，2026-11-01）：`feat(proxy,ui): 升级 User-Agent 官方 Hub 指纹、强化多语种门禁诊断与修复设置保存 (Fixes #3797, Ref #3750)` | defer | 變更 27 檔 (+1808/-137)：`src-tauri/src/constants.rs` (+3/-2)、`modules/i18n.rs` (+411/-1)、`proxy/handlers/common.rs` (+333/-25)、`proxy/handlers/warmup.rs` (+109/-6)、`proxy/upstream/client.rs` (+5/-0)、`src/components/debug/DebugConsole.tsx` (+2/-1)、`src/components/proxy/KeyValueHeadersTable.tsx` (+2/-2)、`src/components/proxy/RequestDetailModal.tsx` (+4/-4)、`src/components/proxy/VirtualizedPayloadViewer.tsx` (+10/-10)、`src/components/settings/CircuitBreaker.tsx` (+11/-7)、`src/hooks/useProxyModels.tsx` (+4/-2)、`src/pages/ApiProxy.tsx` (+351/-34)、`src/services/accountService.ts` (+4/-2)、`src/stores/useDebugConsole.ts` (+1/-1)、`src/utils/request.ts` (+4/-0) 與 12 個語系檔。上游 PR #3800（Fixes #3797）：混合 Hub 指紋升級、診斷 UI 與設定儲存修復。fork 對應位置逐 hunk 檢查：(1) `constants.rs`：fork 的 `src-tauri/src/constants.rs` 沒有 `OFFICIAL_HUB_VERSION`（§29 第 2 筆已確認全樹無此常數），無法直接套用上游的 User-Agent 指紋升級，行為不同；(2) `modules/i18n.rs`：fork 的 `src-tauri/src/modules/i18n.rs` 共 214 行，上游此提交增加 411 行多語系錯誤詞條，行為不同；(3) `handlers/common.rs`：上游 +333/-25 的入站門禁多語系診斷與暖機邏輯（`warmup.rs` +109/-6）依附 `model_gate`（fork 無），行為不同。改掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列，`REVIEW.md:1337`（PR #3800）已判 defer。依既有政策隨 v5.0.3 之後 defer 整批延後。重訪條件：ROADMAP v5.0.3 之後 defer 整批推進，或維護者回報 Hub 指紋過期遭 Google 拒絕請求。 |
| 11. [`c83ba00e`](https://github.com/lbjlaq/Antigravity-Manager/commit/c83ba00e026499faafe225aa574c4a81e94a9eaa)（`c83ba00e026499faafe225aa574c4a81e94a9eaa`，2026-11-01）：`chore(release): bump version to 5.0.2-beta.3 and update changelog (Fixes #3795, Ref #2065, PR #3787, PR #3794, PR #3796)` | reject | 變更 9 檔 (+42/-8)：`CHANGELOG.md` (+17/-0)、`CHANGELOG_EN.md` (+17/-0)、`Casks/antigravity-tools.rb` (+1/-1)、`package-lock.json` (+2/-2)、`package.json` (+1/-1)、`src-tauri/Cargo.lock` (+1/-1)、`src-tauri/Cargo.toml` (+1/-1)、`src-tauri/tauri.conf.json` (+1/-1)、`src/pages/Settings.tsx` (+1/-1)。上游 beta 發版 bump 至 5.0.2-beta.3 與日誌更新。fork 對應位置逐 hunk 檢查：(1) 版本號與清單檔：fork 對應位置是 `package.json:2`（`"5.0.0"`）、`src-tauri/Cargo.toml:3`（`"5.0.0"`），fork 獨立維護版本號，行為不同；(2) `CHANGELOG.md`：fork 獨立維護繁體中文更新日誌，行為不同。不採用。 |
| 12. [`542eb8d4`](https://github.com/lbjlaq/Antigravity-Manager/commit/542eb8d42c4aff080d6be75c6590aac1b8427a96)（`542eb8d42c4aff080d6be75c6590aac1b8427a96`，2026-11-01）：`Merge pull request #3800 from cubelikeplayDaniel/feat/user-agent-hub-diagnostics` | defer | 變更 27 檔 (+1808/-137)：PR #3800 之合併提交，內容即第 10 筆。各 hunk 對照同第 10 筆：fork 的 `constants.rs`、`modules/i18n.rs`、`handlers/common.rs` 等與此分歧。隨 PR #3800 改掛至中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列延後。 |
| 13. [`5a764e18`](https://github.com/lbjlaq/Antigravity-Manager/commit/5a764e18acaa472af61534bd9695c5ff3af8c1aa)（`5a764e18acaa472af61534bd9695c5ff3af8c1aa`，2026-11-01）：`feat(ui): add temporary Double 11 promo badge for apikey.fun with auto-expiry guard` | reject | 變更 5 檔 (+60/-4)：`scripts/bump-version.mjs` (+39/-0)、`src/pages/ApiKeyFun.tsx` (+18/-4) 與 3 個語系檔。上游為第三方商業服務 `apikey.fun` 新增雙十一限時促銷角標。fork 對應位置逐 hunk 檢查：(1) `ApiKeyFun.tsx`：fork 對應位置是 `src/pages/ApiKeyFun.tsx`，為純淨介面；fork 在 `FORK.md:46` 明文規定移除 PackyCode、apikey.fun 等所有商業 sponsor 與 affiliate 推廣標籤，行為不同；(2) `bump-version.mjs`：fork 對應位置是 `scripts/bump-version.mjs`，無雙十一活動標籤自動過期檢查邏輯，行為不同。fork 治理政策明訂移除商業推廣，不採用。 |
| 14. [`4eac1a9f`](https://github.com/lbjlaq/Antigravity-Manager/commit/4eac1a9f9e0f37b27054a025fbcdb21eb80a7b36)（`4eac1a9f9e0f37b27054a025fbcdb21eb80a7b36`，2026-11-01）：`chore(release): bump version to 5.0.2-beta.4 and update changelog (Fixes #3797, Fixes #3801, Ref #3750, PR #3800)` | reject（版本 bump）／ not-applicable（端點部分） | 變更 11 檔 (+135/-14)：`CHANGELOG.md` (+12/-0)、`CHANGELOG_EN.md` (+12/-0)、`Casks/antigravity-tools.rb` (+1/-1)、`package-lock.json` (+2/-2)、`package.json` (+1/-1)、`src-tauri/Cargo.lock` (+1/-1)、`src-tauri/Cargo.toml` (+1/-1)、`src-tauri/src/proxy/server.rs` (+99/-2)、`src-tauri/tauri.conf.json` (+1/-1)、`src/pages/Settings.tsx` (+1/-1)、`src/utils/request.ts` (+4/-4)。上游 beta 發版 bump 至 5.0.2-beta.4，並在 `server.rs` 補充 PR #3800 的指紋路由與 Web 模式 batch-import 封裝容錯。fork 對應位置逐 hunk 檢查：(1) `server.rs`：新增 `/system/hub/*` 與 `/system/timeouts/*` 端點，依附 fork 未引入的 `modules/hub_version.rs`；`BatchImportPayload { Wrapped, Bare }`（Fixes #3801）：fork 對應位置在 `src-tauri/src/proxy/server.rs`，全檔 grep `batch_import` 無命中，fork 無 Web 模式 HTTP 批次匯入端點（帳號匯入走原生 Tauri IPC `commands/account.rs:165`），缺陷元件在 fork 不存在，行為不同；(2) 版本號與清單檔：fork 對應位置是 `package.json:2`（`"5.0.0"`）、`src-tauri/Cargo.toml:3`（`"5.0.0"`），fork 獨立維護版本號與日誌，行為不同。版本號部分拒絕，端點部分因 fork 無對應元件不適用。 |
| 15. [`34d8998e`](https://github.com/lbjlaq/Antigravity-Manager/commit/34d8998e6cd06ccdbf53f665b2cad82b7741d8b8)（`34d8998e6cd06ccdbf53f665b2cad82b7741d8b8`，2026-11-01）：`chore(release): bump version to 5.0.2-beta.5 and update changelog (Fixes #3802)` | reject（版本 bump）／ superseded，OAuth 部分 defer（併 #3805，`ROADMAP.md:25`） | 變更 26 檔 (+238/-167)：`CHANGELOG.md` (+7/-0)、`CHANGELOG_EN.md` (+7/-0)、`Casks/antigravity-tools.rb` (+1/-1)、`package-lock.json` (+2/-2)、`package.json` (+1/-1)、`src-tauri/Cargo.lock` (+1/-1)、`src-tauri/Cargo.toml` (+1/-1)、`src-tauri/src/commands/mod.rs` (+9/-2)、`modules/account_service.rs` (+3/-2)、`modules/oauth_server.rs` (+131/-39)、`proxy/server.rs` (+38/-98)、`tauri.conf.json` (+1/-1)、`src/components/accounts/AddAccountDialog.tsx` (+23/-18)、`src/pages/Settings.tsx` (+1/-1) 與 12 個語系檔。上游 beta 發版 bump 至 5.0.2-beta.5 與 Web/Docker 容器模式 OAuth 回調初版修改（隨後在 PR #3803/#3805 收斂）。fork 對應位置逐 hunk 檢查：(1) `oauth_server.rs` 與 `server.rs`：Fixes #3802，把 Web 模式的 OAuth 回調路由掛在 8045 服務並由前端手動貼碼提交。**fork 的 Web 模式管理伺服器同樣有 OAuth 路由**（`src-tauri/src/proxy/server.rs:821-826`：prepare、start、complete、cancel、submit-code、clients），所以不能以『fork 走原生瀏覽器、無公網回調需求』判不適用。此提交是 beta.5 發版草稿，其 OAuth 修改隨後被 PR #3803（2026-11-01 關閉未合併，`REVIEW.md:1338`）與 PR #3805（`REVIEW.md:1339`，defer，`ROADMAP.md:25`）取代；判定依被取代：不單獨採用，OAuth 部分隨 #3805 延後；(2) 版本號與清單檔：fork 對應位置是 `package.json:2`、`src-tauri/Cargo.toml:3`，獨立維護版本號，行為不同。版本號拒絕，OAuth 修改隨 #3805 改掛至中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列延後。 |
| 16. [`985141ac`](https://github.com/lbjlaq/Antigravity-Manager/commit/985141ac6c14428aab8c1db7e68fe712b0deef02)（`985141ac6c14428aab8c1db7e68fe712b0deef02`，2026-11-01）：`feat(oauth): harden web oauth exchange with built-in client loopback fallback and resilient manual input parsing (Fixes #3802, PR #3803, Thanks to @cubelikeplayDaniel, @dandelion-promise520)` | reject（被取代：#3803 關閉未合併，由 #3805 取代） | 變更 7 檔 (+290/-106)：`CHANGELOG.md` (+6/-5)、`CHANGELOG_EN.md` (+6/-5)、`src-tauri/src/modules/account_service.rs` (+1/-1)、`modules/oauth.rs` (+14/-0)、`modules/oauth_server.rs` (+126/-41)、`proxy/server.rs` (+126/-45)、`src/components/accounts/AddAccountDialog.tsx` (+11/-9)。上游 PR #3803（Fixes #3802）：強化 Web/Docker 模式下的 OAuth 換碼容錯與回退解析。fork 對應位置逐 hunk 檢查：(1) `oauth_server.rs` 與 `server.rs`：fork 的 `submit_oauth_code` 在 `src-tauri/src/modules/oauth_server.rs:474`，且 Web 模式管理伺服器有 OAuth 路由（`src-tauri/src/proxy/server.rs:821-826`），所以不能以『fork 無公網回調』為由。判定依據是被取代：PR #3803 於 2026-11-01 關閉未合併（`REVIEW.md:1338`），其修正由 PR #3805 取代並在 `REVIEW.md:1339` 判 defer（`ROADMAP.md:25`）；已關閉未合併的內容不單獨採用。 |
| 17. [`9635bb6e`](https://github.com/lbjlaq/Antigravity-Manager/commit/9635bb6e48df90e1506d293a391f686315bcccd9)（`9635bb6e48df90e1506d293a391f686315bcccd9`，2026-11-01）：`fix(oauth): cleanup dirty flow state on exchange errors and protect manual submit csrf (Fixes #3802, Ref #3804, Thanks to @cubelikeplayDaniel, @dandelion-promise520)` | defer | 變更 3 檔 (+45/-3)：`src-tauri/src/modules/oauth_server.rs` (+30/-2)、`src-tauri/src/proxy/server.rs` (+1/-0)、`src/components/accounts/AddAccountDialog.tsx` (+14/-1)。Ref #3804：修復手動回填 OAuth 授權碼時換碼失敗的髒狀態殘留並補齊 CSRF 防護。fork 對應位置逐 hunk 檢查：(1) `oauth_server.rs`：fork 對應位置是 `src-tauri/src/modules/oauth_server.rs:480-486`，fork 的 `submit_oauth_code` 僅在提供 state 時比對（`oauth_server.rs:481-486`，`provided_state != state.state` 回 `OAuth state mismatch (CSRF protection)`），與上游相同（上游 6a886a0f 版也是只在 `effective_state` 有值時比對）；換碼失敗後清理 Flow 髒狀態部分與第 18 筆 PR #3805 同案，行為不同；(2) `AddAccountDialog.tsx`：前端手動貼碼提交帶入 state。比對行為與上游一致；換碼失敗後在 `submit_oauth_code` 內呼叫 `cancel_oauth_flow()` 清理髒狀態的部分，fork 沒有，依附 PR #3805，改掛至中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列延後。 |
| 18. [`360579b8`](https://github.com/lbjlaq/Antigravity-Manager/commit/360579b8f1241cb235233db57256aa6f86e3f4d4)（`360579b8f1241cb235233db57256aa6f86e3f4d4`，2026-11-01）：`fix(oauth): cancel stale flow state on exchange error and enforce fallback csrf verification (Fixes #3802, PR #3803, PR #3805, Thanks to @cubelikeplayDaniel, @dandelion-promise520)` | defer | 變更 5 檔 (+51/-7)：`CHANGELOG.md` (+3/-2)、`CHANGELOG_EN.md` (+3/-2)、`src-tauri/src/modules/oauth_server.rs` (+30/-2)、`proxy/server.rs` (+1/-0)、`src/components/accounts/AddAccountDialog.tsx` (+14/-1)。上游 PR #3805（取代 PR #3803，Fixes #3802）。fork 對應位置逐 hunk 檢查：(1) `oauth_server.rs`：fork 對應位置是 `src-tauri/src/modules/oauth_server.rs:480-486`（CSRF 校驗）與 `:527-535`（`prepare_oauth_flow_manually` 重置舊 state），fork 既有實作已校驗 CSRF state，且在建立新手動 flow 時主動清空舊狀態；在 `submit_oauth_code` 內呼叫 `exchange_code_with_client` 失敗時執行 `cancel_oauth_flow()` 依附上游 Web 模式架構，行為不同。改掛至中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列，`REVIEW.md:1339`（PR #3805）已判 defer。依既有政策隨 v5.0.3 之後 defer 整批延後。重訪條件：維護者回報手動貼碼換碼失敗後無法重試。 |
| 19. [`87c29148`](https://github.com/lbjlaq/Antigravity-Manager/commit/87c29148d1badcebc5b76f671a15d53735b50fc2)（`87c29148d1badcebc5b76f671a15d53735b50fc2`，2026-11-01）：`Merge pull request #3805 from cubelikeplayDaniel/fix/web-docker-oauth-3802` | defer | 變更 0 檔 (+0/-0，`git diff --numstat` 實算)。PR #3805 之空合併提交。各 hunk 對照同第 18 筆。隨 PR #3805 改掛至中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列延後。 |
| 20. [`e89d6fa9`](https://github.com/lbjlaq/Antigravity-Manager/commit/e89d6fa9b1c69c8becabe445d1133112ea0d2d43)（`e89d6fa9b1c69c8becabe445d1133112ea0d2d43`，2026-11-01）：`更新agents.md 优先远端合并的规范` | reject | 變更 1 檔 (+1/-0，`git diff --numstat` 實算)：`AGENTS.md` (+1/-0)。上游規範其維護者處理社群 PR 時優先整合原始遠端 PR。fork 對應位置逐 hunk 檢查：(1) `AGENTS.md`：fork 對應位置是 `AGENTS.md:74-78`（`Contributor Respect & Attribution`），fork 為個人維護型 fork（`AGENTS.md:1-5` 明定對外邊界硬閘門），不接收對外公眾 PR，行為不同。上游內部 PR 協作流程文件微調，不適用於本 fork。不採用。 |
| 21. [`a43670a1`](https://github.com/lbjlaq/Antigravity-Manager/commit/a43670a12993ef16af52058d610e1106be989b22)（`a43670a12993ef16af52058d610e1106be989b22`，2026-11-01）：`Merge branch 'beta' of https://github.com/lbjlaq/Antigravity-Manager into beta` | defer | 變更 44 檔 (+2490/-343，`git diff --numstat` 實算)：涵蓋第 10 至 19 筆提交（PR #3800、PR #3803、PR #3805、5.0.2-beta.4、beta.5 等）。各 hunk 對照見前述第 10 至 19 筆各項說明。上游 beta 分支整併提交，所含功能隨 PR #3800／#3805 改掛至中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列延後。 |
| 22. [`f2f8a0d8`](https://github.com/lbjlaq/Antigravity-Manager/commit/f2f8a0d851b6504ca501eae64a731380ea944d36)（`f2f8a0d851b6504ca501eae64a731380ea944d36`，2026-11-01）：`fix(account,proxy): 调度池以索引为准、加载路径零副作用，删除流程失败点前置 (Fixes #3806, Ref #3807, Ref #3808)` | defer | 變更 3 檔 (+182/-36，`git diff --numstat` 實算)：`src-tauri/src/modules/account.rs` (+46/-7)、`src-tauri/src/proxy/server.rs` (+7/-0)、`src-tauri/src/proxy/token_manager.rs` (+129/-29)。上游 PR #3807（Fixes #3806，Ref #3807, #3808）：清理不在索引的孤兒憑證檔，並在調度池載入時以 `accounts.json` 索引做白名單。fork 對應位置逐 hunk 檢查：(1) `token_manager.rs`：fork 對應位置是 `src-tauri/src/proxy/token_manager.rs:271-309`，`load_accounts` 目前直接遍歷 `read_dir` 載入所有 `*.json`，無 `accounts.json` 索引白名單過濾，行為不同；(2) `account.rs`：fork 對應位置是 `src-tauri/src/modules/account.rs:1433-1467`，`delete_account` 先改索引再刪檔案，未將索引落盤與實體檔案清理失敗點嚴格原子化，行為不同；(3) `server.rs`：fork 對應位置在 `src-tauri/src/proxy/server.rs`，批次刪除後觸發熱重載，行為不同。此缺陷路徑在 fork 客觀存在，在 `ROADMAP.md:26` 已有專屬中期條件列追蹤（「以索引白名單載入號池並清理孤兒憑據檔」），`REVIEW.md:1340` 已判 defer。依既有政策維持延後。重訪條件：`ROADMAP.md:26` 條件成立（維護者遇到已刪帳號仍被反代派發 503 或帳號目錄殘留孤兒憑證）。 |
| 23. [`aedf4663`](https://github.com/lbjlaq/Antigravity-Manager/commit/aedf4663c03e2dfad825a6997fbbd2861eb2e20e)（`aedf4663c03e2dfad825a6997fbbd2861eb2e20e`，2026-11-01）：`chore(release): bump version to 5.0.2-beta.6 and update changelog (Fixes #3806, PR #3807, PR #3808)` | reject | 變更 9 檔 (+22/-8)：`CHANGELOG.md` (+7/-0)、`CHANGELOG_EN.md` (+7/-0)、`Casks/antigravity-tools.rb` (+1/-1)、`package-lock.json` (+2/-2)、`package.json` (+1/-1)、`src-tauri/Cargo.lock` (+1/-1)、`src-tauri/Cargo.toml` (+1/-1)、`src-tauri/tauri.conf.json` (+1/-1)、`src/pages/Settings.tsx` (+1/-1)。上游 beta 發版 bump 至 5.0.2-beta.6 與日誌更新。fork 對應位置逐 hunk 檢查：(1) 版本號與清單檔：fork 對應位置是 `package.json:2`（`"5.0.0"`）、`src-tauri/Cargo.toml:3`（`"5.0.0"`），fork 獨立維護版本號，行為不同；(2) `CHANGELOG.md`：fork 獨立維護更新日誌，行為不同。不採用。 |
| 24. [`6a886a0f`](https://github.com/lbjlaq/Antigravity-Manager/commit/6a886a0f24897bdad2e4da6ae6c945ee96a1a63d)（`6a886a0f24897bdad2e4da6ae6c945ee96a1a63d`，2026-11-02）：`fix(quota,dashboard): 3P模型解耦与无授权留空，杜绝虚假满额与报错 (Fixes #3809)` | defer | 變更 7 檔 (+308/-16)：`src-tauri/src/models/account.rs` (+114/-0)、`src-tauri/src/modules/quota.rs` (+18/-1)、`src-tauri/src/proxy/token_manager.rs` (+21/-1)、`src/components/dashboard/BestAccounts.tsx` (+8/-0)、`src/pages/Dashboard.tsx` (+38/-14)、`src/utils/__tests__/claudeQuotaSanitize.test.ts` (+93/-0)、`src/utils/quotaDisplay.ts` (+16/-0)。上游 PR #3812（Fixes #3809）：對應 Google 2026-11-02 停止部分方案第三方模型存取（Issue #3811），3P 模型（Claude／GPT）無授權時配額留空而非顯示滿額。fork 對應位置逐 hunk 檢查：(1) `models/account.rs`：fork 對應位置是 `src-tauri/src/models/account.rs:1-80`，`Account` 與 `ModelQuota` 尚未解耦 3P 配額無授權三態（無授權、零額度、已耗盡），行為不同；(2) `modules/quota.rs`：fork 對應位置是 `src-tauri/src/modules/quota.rs:388`，在 `build_model_quotas` 仍沿用舊的空值推斷，行為不同；(3) `Dashboard.tsx`：fork 對應位置是 `src/pages/Dashboard.tsx:1-50`，儀表板無 3P 模型未授權置灰與提示，行為不同。改為掛到中期表「評估上游配額調度、首字預算、熔斷解耦與 403 治理」（`ROADMAP.md:24`）列，`REVIEW.md:1342`（PR #3812）已判 defer。依既有政策隨配額調度整批評估。重訪條件：ROADMAP 配額調度整批推進，或維護者看到 3P 模型無授權顯示虛假滿額。 |

commit 水位提升至 `6a886a0f24897bdad2e4da6ae6c945ee96a1a63d`（連續 24 筆前綴覆核完畢）；PR 軸與 issue 軸水位維持不變（仍為 `#3840` 與 `#3841`）。水位推進僅代表上述 24 筆提交已逐筆讀取 diff、比對 fork 現狀並有明確判定；後續提交在下一批以 `git rev-list --reverse 6a886a0f..<新水位>` 的順序處理。


### 33. 上游 commit 軸第五批審查（v5.0.0 至 v5.0.3，6a886a0f 至 0144b0f2，共 35 筆，2026-11-08）

接續 §32（水位 `6a886a0f`），依 `git rev-list --reverse 6a886a0f..upstream/main` 順序審查（從 `c2264253` 起至 `0144b0f2`，共 35 筆，筆數以 `git rev-list` 實算）。經 `git merge-base --is-ancestor 6a886a0f24897bdad2e4da6ae6c945ee96a1a63d 0144b0f2a81592dc985e0b70d1bac4cc12aba9c8` 驗證，本批 35 筆提交全數成立為新水位 `0144b0f2` 之祖先（包含先前同級分流的 `c2264253` 在 `ceb05246` 重新整併入主線）。本批 35 筆無任何變更代理監聽、`allow_lan`、啟用或自動啟動預設值之行為；本批無直接採用項目，沒有需要修改 fork 產品程式碼的項目；涵蓋 Issue #3810/#3813（Token 雙視角統計與 Gemini 流中斷透傳）、PR #3812（3P 配額無授權解耦整併）、PR #3814（配額刷新預設值調整）、Ref #3815（模型門禁單測）、PR #3817（Codex/Responses 躍遷保活與 180s 預算）、Issue #3821 家族（首字預算、超時截斷、看門狗解鎖）、Issue #3823（GCP Project ID 管理）、Issue #3827（端點排序與沙箱隔離）、PR #3828/#3831/#3835/#3836（Cowork 壓縮門禁反覆修改與單測）、Issue #3829（經典版切號雙寫）、PR #3830（Responses 多模態滑窗與脫敏）、PR #3839（重放門檻放寬）、PR #3840（蹬額度模式重構）、PR #3845（客觀配額與熔斷解耦）及 5.0.2-beta.8 至 v5.0.3 正式版發版更新。

| 序號與上游 commit | 判定 | 實際差異、fork 對照與裁決理由 |
| --- | --- | --- |
| 1. [`c2264253`](https://github.com/lbjlaq/Antigravity-Manager/commit/c226425320d38682aef8dbf2d55547f42750f724)（`c226425320d38682aef8dbf2d55547f42750f724`，2026-11-02）：`feat(proxy,token_stats): 支持分模型双视角与首字耗时统计、极简控制栏升级及透传 Gemini 流中断真实原因 (Fixes #3810, Fixes #3813)` | defer（隨中期表配額與管線整批評估，ROADMAP.md:24）／ reject（版本 bump 與非繁中語系） | 變更 35 檔 (+840/-281，`git diff --numstat` 實算)：涵蓋 `src-tauri/src/modules/token_stats.rs` (+191/-37)、`src-tauri/src/proxy/mappers/gemini/streaming.rs` (+105/-2)、`src-tauri/src/proxy/monitor.rs` (+35/-2)、`src-tauri/src/proxy/server.rs` (+16/-5)、前端導航與統計元件及 12 個語系檔。fork 對應位置逐 hunk 檢查：(1) `token_stats.rs`：fork 對應位置是 `src-tauri/src/modules/token_stats.rs:1-821`，無分模型雙視角（AppleBentoView 與 CyberCockpitView）與首字耗時（TTFT）統計欄位，行為不同；(2) `gemini/streaming.rs`：`git ls-files "src-tauri/src/proxy/mappers/gemini/streaming.rs"` 確認不存在（fork 的 gemini mapper 僅有 collector/models/mod/wrapper），上游透傳中斷原因依附於未引入的流式映射器，行為不同；(3) 版本號與語系：fork 對應位置是 `package.json:2`、`src-tauri/Cargo.toml:3`，獨立維護版本號與繁中語系，行為不同。統計與流式中斷部分隨中期表配額與管線整批評估（ROADMAP.md:24），版本號與非繁中語系拒絕。 |
| 2. [`ceb05246`](https://github.com/lbjlaq/Antigravity-Manager/commit/ceb0524687bcf60b1bfb48b70af3805e66ca4b3a)（`ceb0524687bcf60b1bfb48b70af3805e66ca4b3a`，2026-11-02）：`Merge pull request #3812 from cubelikeplayDaniel/fix/claude-sliding-quota-reset` | not-applicable（merge commit） | 變更 7 檔 (+308/-16，相對於 parent 1 `c2264253` 實算)：上游 merge commit，將 PR #3812（commit `6a886a0f`）合併回主線。fork 對應位置逐 hunk 檢查：修改之 7 檔已在 §32 第 24 筆（`6a886a0f`）逐 hunk 審查並判 defer，此為歷史整併提交，無獨立新 diff。 |
| 3. [`6eb3e6ec`](https://github.com/lbjlaq/Antigravity-Manager/commit/6eb3e6ec3c576d325ce2b5675cda48ae9cd9a9fa)（`6eb3e6ec3c576d325ce2b5675cda48ae9cd9a9fa`，2026-11-02）：`fix(config): 将自动刷新配额默认间隔调整为10分钟 (Fixes #3809) (#3814)` | defer（隨配額調度整批評估，ROADMAP.md:24） | 變更 2 檔 (+2/-2)：`src-tauri/src/models/config.rs` (+1/-1)、`src/pages/Settings.tsx` (+1/-1)。上游 PR #3814（Fixes #3809）：配合 3P 模型滑窗配額刷新，將全域 `refresh_interval` 預設值由 15 分鐘收斂至 10 分鐘。fork 對應位置逐 hunk 檢查：(1) `config.rs`：fork 對應位置是 `src-tauri/src/models/config.rs:196`（`refresh_interval: 15`），行為不同；(2) `Settings.tsx`：fork 對應位置是 `src/pages/Settings.tsx:51`（`refresh_interval: 15`），行為不同。在 `ROADMAP.md:24` 已有配額調度整批追蹤，隨中期表帳號與配額設定整批評估。 |
| 4. [`329e9e62`](https://github.com/lbjlaq/Antigravity-Manager/commit/329e9e6289fff9b862e3ce3866b5729dd8415df1)（`329e9e6289fff9b862e3ce3866b5729dd8415df1`，2026-11-02）：`test(proxy): 锁定门禁先映射后下线判定并更正文档口径 (Ref #3815)` | not-applicable | 變更 1 檔 (+45/-3)：`src-tauri/src/proxy/common/model_gate.rs` (+45/-3)。上游鎖定入站模型門禁「先映射後下線判定」之單元測試。fork 對應位置逐 hunk 檢查：`git ls-files "src-tauri/src/proxy/common/model_gate.rs"` 確認為空，fork 無此檔；在 `REVIEW.md:1333`（PR #3787）已記錄 fork 無 `model_gate.rs`。依附於尚未採用的入站門禁體系，行為不同。 |
| 5. [`b25f6130`](https://github.com/lbjlaq/Antigravity-Manager/commit/b25f6130e18b9a1d892dd211124f923dc799ac11)（`b25f6130e18b9a1d892dd211124f923dc799ac11`，2026-11-02）：`chore(release): bump version to 5.0.2-beta.8 and update changelog (Fixes #3809, PR #3812, PR #3814, Ref #3815)` | reject | 變更 9 檔 (+30/-8)：`CHANGELOG.md` (+11/-0)、`CHANGELOG_EN.md` (+11/-0)、`Casks/antigravity-tools.rb` (+1/-1)、`package-lock.json` (+2/-2)、`package.json` (+1/-1)、`src-tauri/Cargo.lock` (+1/-1)、`src-tauri/Cargo.toml` (+1/-1)、`src-tauri/tauri.conf.json` (+1/-1)、`src/pages/Settings.tsx` (+1/-1)。上游 beta 發版 bump 至 5.0.2-beta.8。fork 對應位置逐 hunk 檢查：(1) 版本號清單檔：fork 對應位置是 `package.json:2`（`"5.0.0"`）、`src-tauri/Cargo.toml:3`（`"5.0.0"`），fork 獨立維護版本號，行為不同；(2) `CHANGELOG.md`：fork 獨立維護繁中更新日誌，不引進上游 beta 日誌，行為不同。不採用。 |
| 6. [`bab28086`](https://github.com/lbjlaq/Antigravity-Manager/commit/bab28086c7d1a15f1695d8ccdef4a7d376644415)（`bab28086c7d1a15f1695d8ccdef4a7d376644415`，2026-11-02）：`fix(proxy,codex): 修复 Codex/Responses 流式过渡断崖误判超时导致 200 无输出及首字预算硬上限截断 (Fixes #3816) (#3817)` | not-applicable | 變更 2 檔 (+150/-16)：`src-tauri/src/proxy/mappers/openai/streaming.rs` (+148/-12)、`src-tauri/src/proxy/upstream/client.rs` (+2/-4)。上游 PR #3817（Fixes #3816）：為 Responses/Codex 引入流生命週期狀態感知（InitialTtft -> Thinking/Streaming -> Transition）與 180s transition 寬限期，並將首字預算硬上限提升至 180s。fork 對應位置逐 hunk 檢查：(1) `streaming.rs`：fork 對應位置是 `src-tauri/src/proxy/mappers/openai/streaming.rs:1-80`，fork 走傳統 async stream 生成器，無 `stream_lifecycle` 狀態感知與 transition 躍遷，行為不同；(2) `client.rs`：fork 對應位置是 `src-tauri/src/proxy/upstream/client.rs:184,213`，為固定 600 秒超時，無首字預算倒扣硬上限，行為不同。依附於 fork 未採用的 stream_lifecycle 家族，ROADMAP.md:39「刻意不做」已列。 |
| 7. [`85e68e37`](https://github.com/lbjlaq/Antigravity-Manager/commit/85e68e37da00e2da7579548723270fd37c53c90d)（`85e68e37da00e2da7579548723270fd37c53c90d`，2026-11-03）：`chore(release): bump version to 5.0.2-beta.9 and update changelog (Fixes #3816, PR #3817)` | reject | 變更 9 檔 (+20/-8)：上游發版 bump 至 5.0.2-beta.9 與日誌更新。fork 對應位置檢查：fork 獨立維護版本號與日誌，行為不同。不採用。 |
| 8. [`ab423b86`](https://github.com/lbjlaq/Antigravity-Manager/commit/ab423b8652b1d8c90fae68c106aae08802979f34)（`ab423b8652b1d8c90fae68c106aae08802979f34`，2026-11-03）：`refactor(proxy): 收敛 Codex/Legacy 流至统一生命周期并补齐 Gemini 思考阶段 (Ref #3816, PR #3817)` | not-applicable | 變更 4 檔 (+1069/-797)：`AGENTS.md` (+1/-1)、`src-tauri/src/proxy/mappers/gemini/streaming.rs` (+58/-0)、`src-tauri/src/proxy/mappers/openai/streaming.rs` (+958/-790)、`src-tauri/src/proxy/pipeline/stream_lifecycle.rs` (+52/-6)。上游將 Codex 與 Legacy 流全面收斂至 `stream_lifecycle.rs` 的 `run_stream_lifecycle` 狀態機管線。fork 對應位置逐 hunk 檢查：(1) `stream_lifecycle.rs`：`git ls-files` 確認不存在，fork 無此檔（`ROADMAP.md:39`「刻意不做」已列：`stream_lifecycle 家族與終態會話解綁`）；(2) `gemini/streaming.rs`：`git ls-files` 確認不存在；(3) `openai/streaming.rs`：fork 仍保持獨立 generator 實作。依附於 fork 刻意不採用的 stream_lifecycle 家族，ROADMAP.md:39「刻意不做」已列。 |
| 9. [`52e64da2`](https://github.com/lbjlaq/Antigravity-Manager/commit/52e64da2933b4624e165716443d24f622f4f75aa)（`52e64da2933b4624e165716443d24f622f4f75aa`，2026-11-03）：`chore(release): bump version to 5.0.3-beta.0 and update changelog (Ref #3816, PR #3817)` | reject | 變更 9 檔 (+22/-8)：上游 bump 至 5.0.3-beta.0。fork 對應位置檢查：fork 獨立維護版本號與日誌，行為不同。不採用。 |
| 10. [`fdc3d45a`](https://github.com/lbjlaq/Antigravity-Manager/commit/fdc3d45a16d760ef55c64a4584c8c7e08458d4a1)（`fdc3d45a16d760ef55c64a4584c8c7e08458d4a1`，2026-11-04）：`fix(proxy): 修复首字超时预算穿透客户端看门狗与会话粘性死锁 (Fixes #3821)` | not-applicable | 變更 6 檔 (+87/-19)：`src-tauri/src/proxy/handlers/claude.rs` (+10/-0)、`handlers/gemini.rs` (+9/-0)、`handlers/openai.rs` (+18/-0)、`pipeline/stream_lifecycle.rs` (+9/-3)、`pipeline/terminal.rs` (+15/-1)、`upstream/client.rs` (+26/-15)。上游 Fixes #3821：在終態失敗觸發 `abandon_sticky_account` 解綁，並將首字硬上限調降至 150s。fork 對應位置逐 hunk 檢查：(1) `terminal.rs` 與 `stream_lifecycle.rs`：`git ls-files` 確認在 fork 均不存在（`ROADMAP.md:39`「刻意不做」已列：`stream_lifecycle 家族與終態會話解綁（pipeline/terminal.rs）`）；(2) 各 handlers：fork 對應位置 `claude.rs:1-2907`、`gemini.rs:1-1404`、`openai.rs:1-7916`，無呼叫 `abandon_sticky_account` 的終態管線掛鉤；(3) `client.rs`：fork 為固定 600s 超時。依附於 fork 未採用的 terminal.rs 與 stream_lifecycle，ROADMAP.md:39「刻意不做」已列。 |
| 11. [`705a2c13`](https://github.com/lbjlaq/Antigravity-Manager/commit/705a2c13ec6fda0be93448effa2f27b3d8d22b5d)（`705a2c13ec6fda0be93448effa2f27b3d8d22b5d`，2026-11-04）：`fix(proxy): 引入客户端安全超时截断防止全链路预算穿透看门狗 (Fixes #3821)` | not-applicable | 變更 2 檔 (+26/-12)：`src-tauri/src/proxy/pipeline/stream_peek.rs` (+2/-2)、`src-tauri/src/proxy/upstream/client.rs` (+24/-10)。上游設定 `MAX_CLIENT_SAFE_TOTAL_BUDGET_SECS = 160s` 提前 20s 截斷返回 504。fork 對應位置逐 hunk 檢查：(1) `stream_peek.rs`：`git ls-files` 確認不存在；(2) `client.rs`：fork 對應位置是 `src-tauri/src/proxy/upstream/client.rs:184,213`，走固定 600s timeout，無客戶端看門狗安全超時截斷機制。fork client.rs 走固定 600s timeout，無 stream_peek 元件，ROADMAP 刻意不做已列。 |
| 12. [`d3aa4f59`](https://github.com/lbjlaq/Antigravity-Manager/commit/d3aa4f593485b2a9368c62a85c076441d3ec327c)（`d3aa4f593485b2a9368c62a85c076441d3ec327c`，2026-11-04）：`fix(proxy): 修复上传停滞终态未解绑会话粘性导致的持续死锁 (Fixes #3821)` | not-applicable | 變更 1 檔 (+9/-10)：`src-tauri/src/proxy/pipeline/terminal.rs`。fork 對應位置逐 hunk 檢查：`git ls-files` 確認 `terminal.rs` 不存在。`ROADMAP.md:39`「刻意不做」已明列 `pipeline/terminal.rs`。fork 無 terminal.rs 元件，ROADMAP.md:39「刻意不做」已列。 |
| 13. [`bfe09397`](https://github.com/lbjlaq/Antigravity-Manager/commit/bfe0939777e997bac552564631c514220e99440b)（`bfe0939777e997bac552564631c514220e99440b`，2026-11-04）：`chore(release): bump version to 5.0.3-beta.1 and update changelog (Fixes #3821)` | reject | 變更 9 檔 (+26/-8)：上游 bump 至 5.0.3-beta.1。fork 對應位置檢查：fork 獨立維護版本號與日誌，行為不同。不採用。 |
| 14. [`8c707b33`](https://github.com/lbjlaq/Antigravity-Manager/commit/8c707b330d406c9c2507ea379e145a46fbc8ddcf)（`8c707b330d406c9c2507ea379e145a46fbc8ddcf`，2026-11-04）：`chore(release): update 5.0.3-beta.1 release notes and fix GCP/autostart/multimodal issues (Fixes #3820, #3823, #3824)` | defer（GCP 專案管理評估）／ reject（版本 bump 與非繁中語系）／ not-applicable（autostart 已有原生實作） | 變更 27 檔 (+366/-73)：包含 `commands/autostart.rs`, `modules/account.rs`, `modules/db.rs`, `modules/oauth.rs`, `proxy/config.rs`, `proxy/token_manager.rs`, `AddAccountDialog.tsx`, `MultimodalSettings.tsx` 與多語系檔。fork 對應位置逐 hunk 檢查：(1) `commands/autostart.rs`：fork 對應位置是 `src-tauri/src/commands/autostart.rs:1-38`，已有專屬 Windows 原生登錄檔/排程管理，行為不同；(2) GCP 專案 ID（Fixes #3823）：fork 尚未引入 GCP Project ID 自動獲取與配額階梯體系；(3) 多模態設定與非繁中語系：fork 獨立維護繁中語系。GCP 專案管理改掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列，版本號與非繁中語系拒絕，autostart 已有原生實作不適用。 |
| 15. [`17d82226`](https://github.com/lbjlaq/Antigravity-Manager/commit/17d82226844d92fe4a825d57c80a7cc367fe7540)（`17d82226844d92fe4a825d57c80a7cc367fe7540`，2026-11-04）：`fix(claude): 修复普通长文本对话误触发 Cowork 自动压缩 400 假限额报错 (Ref #3821) (#3828)` | not-applicable | 變更 1 檔 (+332/-60)：`src-tauri/src/proxy/handlers/claude.rs`。fork 對應位置逐 hunk 檢查：此提交已在隨後第 17 筆 `c2f2e5fc`（PR #3831）被上游官方完整回滾；且 fork `src-tauri/src/proxy/handlers/claude.rs:718-790` 根本無 Cowork 壓縮門禁（`ROADMAP.md:39` 刻意不做明列：`Cowork 自動壓縮`）。已回滾且 fork 無 Cowork 壓縮門禁，`ROADMAP.md:39`「刻意不做」已列。 |
| 16. [`7a056857`](https://github.com/lbjlaq/Antigravity-Manager/commit/7a056857aebdb1a0dfd844607d75fe63f5c93303)（`7a056857aebdb1a0dfd844607d75fe63f5c93303`，2026-11-04）：`fix(proxy,responses): 修复 Responses 协议多模态滑窗入口误杀、简要日志 Base64 膨胀与 Token 估算异常 (#3830)` | defer（隨多模態／日誌脫敏評估）／ not-applicable（estimator.rs 在 fork 不存在） | 變更 3 檔 (+387/-93)：`src-tauri/src/proxy/handlers/openai.rs` (+59/-6)、`src-tauri/src/proxy/payload_audit.rs` (+173/-82)、`src-tauri/src/proxy/pipeline/estimator.rs` (+155/-5)。fork 對應位置逐 hunk 檢查：(1) `estimator.rs`：`git ls-files` 確認不存在，fork 無此模組；(2) `payload_audit.rs`：fork 對應位置是 `src-tauri/src/proxy/payload_audit.rs:1-1024`，上游脫敏擴充依賴多模態滑窗配置；(3) `handlers/openai.rs`：fork 對應位置是 `src-tauri/src/proxy/handlers/openai.rs:1-7916`，入口圖片體積滑窗門禁依附於未引入的多模態滑窗。改掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列；estimator.rs 在 fork 不存在依 `ROADMAP.md:39` 不適用。 |
| 17. [`c2f2e5fc`](https://github.com/lbjlaq/Antigravity-Manager/commit/c2f2e5fc944e5d8455f1a609b33d2cbf22da8eec)（`c2f2e5fc944e5d8455f1a609b33d2cbf22da8eec`，2026-11-04）：`Revert "fix(claude): 修复普通长文本对话误触发 Cowork 自动压缩 400 假限额报错 (Ref #3821) (#3828)" (#3831)` | not-applicable | 變更 1 檔 (+60/-332)：`src-tauri/src/proxy/handlers/claude.rs`。完整回滾第 15 筆 `17d82226`。fork 對應位置檢查：fork 無 Cowork 壓縮門禁，無對應受影響程式碼。純回滾提交且 fork 無 Cowork 門禁，不適用。 |
| 18. [`abe02f40`](https://github.com/lbjlaq/Antigravity-Manager/commit/abe02f40a873d45c002e7124cea123e5cf7a9f4d)（`abe02f40a873d45c002e7124cea123e5cf7a9f4d`，2026-11-05）：`fix(claude): 移除1M豁免并放行工具轮次确保Cowork按配置阈值自愈压缩 (Fixes #3821, #3826) (#3835)` | not-applicable | 變更 2 檔 (+312/-61)：`src-tauri/src/proxy/handlers/claude.rs` (+308/-60)、`src-tauri/src/proxy/upstream/client.rs` (+4/-1)。上游 PR #3835（Fixes #3821, #3826）。fork 對應位置逐 hunk 檢查：fork `src-tauri/src/proxy/handlers/claude.rs:718-790` 無 Cowork 門禁；`src-tauri/src/proxy/upstream/client.rs:184,213,511-529` 是固定 600 秒 timeout，無 upload 預算倒扣。在 `REVIEW.md:1400`（PR #3835）已審查並判定 not-applicable。同 PR #3835 判定，fork 無 Cowork 門禁且 client.rs 無 upload 預算倒扣，ROADMAP.md:39「刻意不做」已列。 |
| 19. [`e3b1c5bb`](https://github.com/lbjlaq/Antigravity-Manager/commit/e3b1c5bbd1c0eb2b5ffaac7e353445c22114b2d1)（`e3b1c5bbd1c0eb2b5ffaac7e353445c22114b2d1`，2026-11-05）：`test(claude): 补充Cowork自动压缩与防误杀10次双轨对照实验矩阵单测 (Fixes #3821, Ref #3826) (#3836)` | not-applicable | 變更 1 檔 (+220/-1)：`src-tauri/src/proxy/handlers/claude.rs`。上游 PR #3836。fork 對應位置逐 hunk 檢查：fork `src-tauri/src/proxy/handlers/claude.rs:484,718-790` 無被測的 `should_trigger_cowork_auto_compact` 門禁函式。在 `REVIEW.md:1401`（PR #3836）已判定 not-applicable。同 PR #3836 判定，fork 無被測之 Cowork 門禁函式。 |
| 20. [`014689b2`](https://github.com/lbjlaq/Antigravity-Manager/commit/014689b2e0cfd45a3ba8e0aafec19a548cb0eac4)（`014689b2e0cfd45a3ba8e0aafec19a548cb0eac4`，2026-11-05）：`chore(release): bump version to 5.0.3-beta.2 and update changelog (Fixes #3828, #3830)` | reject | 變更 9 檔 (+24/-8)：上游 bump 至 5.0.3-beta.2。fork 對應位置檢查：fork 獨立維護版本號與日誌，行為不同。不採用。 |
| 21. [`88614d4c`](https://github.com/lbjlaq/Antigravity-Manager/commit/88614d4ce3fa1945517d06f09232976a04cd9862)（`88614d4ce3fa1945517d06f09232976a04cd9862`，2026-11-05）：`feat(accounts): support GCP Project ID management, auto-fetch, and tier precision (Fixes #3823)` | defer（隨帳號功能整批評估，ROADMAP.md:25）／ reject（非繁中語系與 changelog） | 變更 28 檔 (+464/-31)：包含 `src-tauri/src/commands/mod.rs` (+29/-0)、`src-tauri/src/models/quota.rs` (+22/-4)、`src-tauri/src/modules/account.rs` (+41/-0)、`src-tauri/src/proxy/project_resolver.rs` (+20/-2)、`src-tauri/src/proxy/token_manager.rs` (+8/-0)、`AccountDetailsDialog.tsx` (+103/-2) 與 12 個語系檔等。fork 對應位置逐 hunk 檢查：(1) `project_resolver.rs`：fork 對應位置是 `src-tauri/src/proxy/project_resolver.rs:1-65`，僅有基礎 `fetch_project_id` 函式，無多層端點支援與 tier 精確度判斷，行為不同；(2) `AccountDetailsDialog.tsx`：fork 對應位置是 `src/components/accounts/AccountDetailsDialog.tsx`，無 GCP 專案 ID 顯示與手動編輯抽屜，行為不同；(3) 語系檔：fork 獨立維護繁中語系。GCP Project ID 管理改掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列，非繁中語系與 changelog 拒絕。 |
| 22. [`5be4c951`](https://github.com/lbjlaq/Antigravity-Manager/commit/5be4c951a262a5a5cd5d081f6650d271feb7caa7)（`5be4c951a262a5a5cd5d081f6650d271feb7caa7`，2026-11-05）：`docs(changelog): update v5.0.3-beta.2 notes to incorporate Cowork auto-compact alignment (Fixes #3821, Ref #3826)` | reject | 變更 2 檔 (+6/-4)：`CHANGELOG.md` (+3/-2)、`CHANGELOG_EN.md` (+3/-2)。fork 對應位置檢查：fork 獨立維護繁中日誌，行為不同。不採用。 |
| 23. [`8fdab26f`](https://github.com/lbjlaq/Antigravity-Manager/commit/8fdab26f75a29fcc917972d1165ae964ea1e179a)（`8fdab26f75a29fcc917972d1165ae964ea1e179a`，2026-11-05）：`fix(proxy/upstream): 修复主端点偶发抖动沙箱降级抢占导致的端点毒化 (Fixes #3827)` | not-applicable | 變更 1 檔 (+164/-36)：`src-tauri/src/proxy/upstream/client.rs`。上游 PR #3833（Fixes #3827）。fork 對應位置逐 hunk 檢查：fork 對應位置是 `src-tauri/src/proxy/upstream/client.rs:67-77`（靜態 `V1_INTERNAL_BASE_URL_FALLBACKS`）與 `:511-529`（靜態遍歷端點），全檔無 `EndpointHealthTracker` 動態健康度排序元件，行為不同；無主端點被 sandbox 搶佔首位之毒化缺陷。fork 無 EndpointHealthTracker 動態端點排序元件，走靜態回退數組。 |
| 24. [`058ab0cf`](https://github.com/lbjlaq/Antigravity-Manager/commit/058ab0cf6ef5c22bd3407630868a77638cbfc060)（`058ab0cf6ef5c22bd3407630868a77638cbfc060`，2026-11-05）：`fix(desktop/integration): 修复经典版切号遗漏本地降级凭据及状态双写导致重新认证 (Fixes #3829)` | defer | 變更 1 檔 (+450/-87)：`src-tauri/src/modules/integration.rs`。上游 PR #3834（Fixes #3829）。fork 對應位置逐 hunk 檢查：fork 對應位置是 `src-tauri/src/modules/integration.rs:1-1203`（包括 `:23-63`、`:257-280`、`:1118-1171` 等），為 Windows 原生切號與版本分流。上游改動涉及大量 macOS / Linux 路徑與憑證狀態雙寫，在 `ROADMAP.md:18`「預設關閉的本機帳號切換 API」與切號整合驗收已列追蹤。隨切號整合驗收整批評估。 |
| 25. [`ca55fe68`](https://github.com/lbjlaq/Antigravity-Manager/commit/ca55fe6821f6ea5562b07b9b34376dd16fd62136)（`ca55fe6821f6ea5562b07b9b34376dd16fd62136`，2026-11-05）：`docs(changelog): update v5.0.3-beta.2 notes for PR #3833 and #3834 (Fixes #3827, #3829)` | reject | 變更 2 檔 (+12/-0)：`CHANGELOG.md` (+6/-0)、`CHANGELOG_EN.md` (+6/-0)。fork 對應位置檢查：fork 獨立維護繁中日誌，行為不同。不採用。 |
| 26. [`809a8ddb`](https://github.com/lbjlaq/Antigravity-Manager/commit/809a8ddbe563c91b109abb5d235b73ce871a3f8f)（`809a8ddbe563c91b109abb5d235b73ce871a3f8f`，2026-11-05）：`fix(proxy): 放宽长上下文大请求体跨账号重放护栏门槛至4MB并提升上限至3次 (Fixes #3821, Ref #3835) (#3839)` | not-applicable | 變更 4 檔 (+35/-22)：`src-tauri/src/models/quota.rs` (+1/-4)、`src-tauri/src/modules/account.rs` (+10/-2)、`src-tauri/src/proxy/pipeline/budget.rs` (+21/-15)、`src-tauri/src/proxy/token_manager.rs` (+3/-1)。上游 PR #3839（Fixes #3821, Ref #3835）。fork 對應位置逐 hunk 檢查：`git ls-files "src-tauri/src/proxy/pipeline/budget.rs"` 確認不存在，fork 無 `budget.rs` 模組或跨帳號重放計數；`src-tauri/src/proxy/upstream/client.rs:511-529` 直接遍歷端點，無 256KB／2 次護欄。在 `REVIEW.md:1402`（PR #3839）已審查並判定 not-applicable。同 PR #3839 判定，fork 無 budget 模組與重放計數護欄。 |
| 27. [`14b48b06`](https://github.com/lbjlaq/Antigravity-Manager/commit/14b48b060ea070da771b529114150d1b371d11fe)（`14b48b060ea070da771b529114150d1b371d11fe`，2026-11-05）：`docs(agents): 补充后端硬编码配置变更需同步前端与 CLI/无头配置面 (Ref #3838)` | reject | 變更 1 檔 (+1/-0)：`AGENTS.md`。上游要求硬編碼變更需同步前端與 CLI/無頭面。fork 對應位置逐 hunk 檢查：fork 對應位置是 `AGENTS.md`，fork 在「UI Design & Headless Compatibility」已具備 Headless & CLI Parity 原則，無需引入上游單行文字更新。上游專案文檔更新，fork 獨立維護。 |
| 28. [`41714953`](https://github.com/lbjlaq/Antigravity-Manager/commit/41714953edbba1cc47a25064385ff516d35abcdc)（`41714953edbba1cc47a25064385ff516d35abcdc`，2026-11-05）：`fix(proxy,quota,routing): 根治503归因污染与配额假死，重构大桶调度、自定义映射优先级与超时契约 (Fixes #3838, #3841, Ref #3821, #3827, #3840)` | defer（隨配額與調度體系評估，ROADMAP.md:24）／ not-applicable（Argon 模型與專屬桶） | 變更 18 檔 (+1059/-128，`git diff --numstat` 實算)：涵蓋 `src-tauri/src/modules/i18n.rs` (+40/-0)、`src-tauri/src/modules/quota.rs` (+38/-0)、`src-tauri/src/proxy/common/model_gate.rs` (+7/-1)、`src-tauri/src/proxy/common/model_mapping.rs` (+27/-24)、`src-tauri/src/proxy/common/variant_mapping.rs` (+3/-2)、`src-tauri/src/proxy/handlers/common.rs` (+19/-6)、`src-tauri/src/proxy/handlers/gemini.rs` (+27/-0)、`src-tauri/src/proxy/model_specs.rs` (+13/-6)、`src-tauri/src/proxy/pipeline/auto_heal.rs` (+21/-0)、`src-tauri/src/proxy/pipeline/budget.rs` (+12/-1)、`src-tauri/src/proxy/pipeline/inbound.rs` (+94/-0)、`src-tauri/src/proxy/pipeline/policy.rs` (+17/-8)、`src-tauri/src/proxy/pipeline/stream_lifecycle.rs` (+1/-1)、`src-tauri/src/proxy/pipeline/stream_peek.rs` (+2/-2)、`src-tauri/src/proxy/rate_limit.rs` (+153/-7)、`src-tauri/src/proxy/token_manager.rs` (+572/-55)、`src-tauri/src/proxy/upstream/client.rs` (+8/-11) 與 `src/utils/quotaDisplay.ts` (+5/-4)（`handlers/openai.rs` 與 `error_classifier.rs` 不在 diff 內）。fork 對應位置逐 hunk 檢查：(1) 503 歸因污染：fork 對應位置是 `src-tauri/src/proxy/pipeline/policy.rs:53-65` 與 `src-tauri/src/proxy/token_manager.rs:2320-2323`，fork 已能辨識 `All accounts limited`，但尚未統一至單一權威來源，行為不同；(2) 采信上游權威 `quotaResetTimeStamp` 與大桶架構：fork 對應位置是 `src-tauri/src/modules/quota.rs:1-1032` 與 `src-tauri/src/proxy/token_manager.rs:708-739,1646-1735`，尚未引入 Argon 大桶與 L1 權威 reset timestamp 優先鎖定；(3) `model_gate.rs`：`git ls-files` 確認不存在，fork 無此檔；(4) Argon 模型：`ROADMAP.md:39`「刻意不做」明列：`移植 fork 沒有對應程式的上游功能：QoS、Argon 模型...`。隨中期表配額與調度體系評估（`ROADMAP.md:24`），Argon 模型與專屬桶依 `ROADMAP.md:39`「刻意不做」已列。 |
| 29. [`8952121a`](https://github.com/lbjlaq/Antigravity-Manager/commit/8952121a534dbe3512d0aecde8a5f09c07441c6c)（`8952121a534dbe3512d0aecde8a5f09c07441c6c`，2026-11-05）：`fix(proxy): 配额过滤前置于优先级收敛，消除 0 配额高优账号饥饿全池 (Ref #3838, PR #3840)` | defer | 變更 1 檔 (+98/-16)：`src-tauri/src/proxy/token_manager.rs`。上游 Ref #3838, PR #3840。fork 對應位置逐 hunk 檢查：fork 對應位置是 `src-tauri/src/proxy/token_manager.rs:1373-1450`（`select_with_p2c`），fork 尚未將目標模型正配額過濾前置於優先級覆蓋（priority 分組），行為不同；但 fork 目前尚未引入 pedal 模式（priority=1 競爭），該優先級倒置飢餓全池的觸發前提在 fork 暫不明顯。改為掛到中期表「評估上游配額調度、首字預算、熔斷解耦與 403 治理」（`ROADMAP.md:24`）列。 |
| 30. [`39ef36cf`](https://github.com/lbjlaq/Antigravity-Manager/commit/39ef36cf3cc73ad091582ef74b7879322686eab3)（`39ef36cf3cc73ad091582ef74b7879322686eab3`，2026-11-05）：`fix(pedal): 重构蹬额度模式为最高调度优先级，消除会话粘性破坏与多会话并发挤兑 (#3840)` | not-applicable | 變更 8 檔 (+149/-101，`git show --numstat 39ef36cf` 實算)：`src/components/layout/Layout.tsx` (+5/-5)、`src/components/pedal/PedalBanner.tsx` (+5/-5)、`src/components/pedal/PedalNoticeModal.tsx` (+2/-2)、`src/locales/en.json` (+3/-2)、`src/locales/zh.json` (+3/-2)、`src/stores/usePedalModeStore.ts` (+74/-36)、`src/types/pedal.ts` (+1/-0)、`src/utils/__tests__/pedalMode.test.ts` (+56/-49)。上游 PR #3840 已於 2026-11-05T13:52Z 合併（非 open/monitored，`REVIEW.md:1403` 已更正）。fork 對應位置逐 hunk 檢查：fork `src/components/layout/Layout.tsx:1-61` 無 Pedal 接線，全 src 無 `pedal` / `Pedal` 相關 store 與組件。fork 無 pedal 相關組件與 store（全 src 無 pedal 命中），對應 `ROADMAP.md:39`「刻意不做」已列。 |
| 31. [`40e07e7d`](https://github.com/lbjlaq/Antigravity-Manager/commit/40e07e7d1ce23a785ca82bce1cf0f59066b74c53)（`40e07e7d1ce23a785ca82bce1cf0f59066b74c53`，2026-11-05）：`chore(release): bump version to 5.0.3-beta.3 and update changelog (Fixes #3838, #3841, PR #3840)` | reject（版本 bump 與 changelog）／ not-applicable（超時門限微調） | 變更 15 檔 (+65/-29，`git diff --numstat` 實算)：`CHANGELOG.md` (+16/-0)、`CHANGELOG_EN.md` (+16/-0)、`handlers/common.rs` (+3/-1)、`token_manager.rs` (+10/-7)、`Settings.tsx` (+1/-1)、版本清單檔等（無 `proxy/config.rs`）。上游 bump 至 5.0.3-beta.3 並微調超時門限與日誌。fork 對應位置逐 hunk 檢查：(1) 版本號清單：fork 獨立維護版本號與日誌；(2) `handlers/common.rs`：依附於上游超時契約解除 135s/160s 硬截斷，fork 走固定 600s timeout，行為不同。版本號與日誌拒絕，超時微調不適用。 |
| 32. [`f1e6ad05`](https://github.com/lbjlaq/Antigravity-Manager/commit/f1e6ad05693a2b1ebc5c13b8dac4a75a3679ff45)（`f1e6ad05693a2b1ebc5c13b8dac4a75a3679ff45`，2026-11-05）：`chore(release): bump version to 5.0.3-beta.4 and update changelog (Ref #3840)` | reject | 變更 9 檔 (+20/-8)：上游重新發布 beta.4 以修復 tag 重指導致的更新簽名不匹配。fork 對應位置檢查：fork 獨立維護版本號與日誌，行為不同。不採用。 |
| 33. [`ad125244`](https://github.com/lbjlaq/Antigravity-Manager/commit/ad125244403acdf571a2c7a548325ab445dba6b4)（`ad125244403acdf571a2c7a548325ab445dba6b4`，2026-11-06）：`fix(proxy,quota): 解耦客观物理配额耗尽与自适应熔断，增加单请求重试账号排除防反复锤击 (#3845)` | defer（隨熔斷與調度整批評估，ROADMAP.md:24）／ not-applicable（terminal.rs） | 變更 7 檔 (+334/-29)：`handlers/claude.rs` (+24/-2)、`handlers/gemini.rs` (+19/-2)、`handlers/openai.rs` (+45/-4)、`pipeline/terminal.rs` (+8/-0)、`rate_limit.rs` (+38/-0)、`token_manager.rs` (+198/-19)、`Settings.tsx` (+2/-2)。上游 PR #3845：將客觀物理配額耗盡（`QUOTA_EXHAUSTED`）與自適應熔斷開關解耦，並在各協議重試循環中引入 `attempted_accounts` 排除機制，防止單請求重試反复錘擊同一耗盡帳號。fork 對應位置逐 hunk 檢查：(1) 各 handlers 與 `token_manager.rs`：fork 對應位置是 `claude.rs:1-2907`、`gemini.rs:1-1404`、`openai.rs:1-7916`、`token_manager.rs:1373-1435`，fork 在重試循環中已有部分 `attempted` 集合傳遞（例如 `select_with_p2c` 的 `attempted` 參數），但尚未全面將 `is_quota_depleted_signal` 與熔斷開關完全解耦，行為不同；(2) `pipeline/terminal.rs`：`git ls-files` 確認不存在，fork 無此檔。隨中期表配額調度與熔斷整批評估（ROADMAP.md:24），terminal.rs 在 fork 不存在不適用。 |
| 34. [`ee4c6437`](https://github.com/lbjlaq/Antigravity-Manager/commit/ee4c643705e6b9139b965e75139c4e0db2fb4a24)（`ee4c643705e6b9139b965e75139c4e0db2fb4a24`，2026-11-06）：`chore(release): bump version to 5.0.3-beta.5 and update changelog (PR #3845, Ref #3838, #3840)` | reject | 變更 9 檔 (+28/-8)：上游 bump 至 5.0.3-beta.5。fork 對應位置檢查：fork 獨立維護版本號與日誌，行為不同。不採用。 |
| 35. [`0144b0f2`](https://github.com/lbjlaq/Antigravity-Manager/commit/0144b0f2a81592dc985e0b70d1bac4cc12aba9c8)（`0144b0f2a81592dc985e0b70d1bac4cc12aba9c8`，2026-11-06）：`chore(release): bump version to 5.0.3 and update changelog` | reject | 變更 11 檔 (+260/-14)：`CHANGELOG.md` (+123/-0)、`CHANGELOG_EN.md` (+123/-0)、`Casks/antigravity-tools.rb` (+1/-1)、`README.md` (+3/-3)、`README_ZH.md` (+3/-3)、`package-lock.json` (+2/-2)、`package.json` (+1/-1)、`src-tauri/Cargo.lock` (+1/-1)、`src-tauri/Cargo.toml` (+1/-1)、`src-tauri/tauri.conf.json` (+1/-1)、`src/pages/Settings.tsx` (+1/-1)。上游發布 **v5.0.3 正式版**，將 5.0.3-beta.0 ~ beta.5 轉正。fork 對應位置逐 hunk 檢查：(1) 版本號清單檔：fork 對應位置是 `package.json:2`（`"5.0.0"`）、`src-tauri/Cargo.toml:3`（`"5.0.0"`），fork 獨立維護版本號，行為不同；(2) `CHANGELOG.md` 與首頁 README：fork 獨立維護繁中更新日誌，不直接採用上游發版內容，行為不同。不採用。 |

commit 水位提升至 `0144b0f2a81592dc985e0b70d1bac4cc12aba9c8`（v5.0.3 正式版，連續 35 筆前綴覆核完畢）；upstream release 軸水位同步提升至 `v5.0.3`。水位推進代表上述 35 筆提交已逐筆讀取 diff、比對 fork 現狀並有明確判定。

### 34. 上游 PR #3844–#3885 與 Issue #3842–#3883 積壓審查（2026-11-08）

本輪逐一讀取下列 20 個 PR 與 23 個 issue 的 metadata、完整 diff 或原文討論。在完成 commit 軸審查後，PR 軸與 issue 軸全面清空積壓，推進至上游最新狀態。

| 項目 | 判定 | 實際 delta、fork 對照與後續 |
| --- | --- | --- |
| [PR #3844](https://github.com/lbjlaq/Antigravity-Manager/pull/3844) | monitored | open（draft，查核時間 2026-11-08T08:20Z），支援 Antigravity IDE Plugin（`antigravity-acp`）切號與狀態偵測（Fixes #3842）。fork `src-tauri/src/modules/integration.rs:1-1203` 為 Windows 原生切號，未採用 ACP 獨立客戶端目標；維持 draft 監看。 |
| [PR #3845](https://github.com/lbjlaq/Antigravity-Manager/pull/3845) | defer（併入配額調度與熔斷整批，ROADMAP.md:24，見 §33 第 33 筆） | 已合併至 5.0.3-beta.5（commit `ad125244`），解耦客觀物理配額耗盡與自適應熔斷，增加單請求重試帳號排除。已在 §33 第 33 筆詳細審查並判 defer。 |
| [PR #3852](https://github.com/lbjlaq/Antigravity-Manager/pull/3852) | defer（併入配額調度整批，ROADMAP.md:24） | 已合併至 5.0.4-beta.1，根治跨模型重置時間污染與零配額到期自愈（Ref #3840, #3845）。fork `src-tauri/src/modules/quota.rs:388` 與 `token_manager.rs:708-739,3775-3810` 尚未解耦 3P 與 Gemini 的配額重置時間模型，依附於上游未採用的大桶架構。隨中期表配額調度整批評估（ROADMAP.md:24）。 |
| [PR #3854](https://github.com/lbjlaq/Antigravity-Manager/pull/3854) | not-applicable | 已合併，修復 Docker HEALTHCHECK 無超時洩漏與缺少 tini init 導致容器假死 503（Fixes #3850）。fork v5.0.0 起收斂為 Windows 原生桌面版（NSIS/MSI），無 Docker 發行形態（ROADMAP「恢復 macOS／Linux／Docker」列與 `FORK.md:26`「與上游的差異」刻意不做已列）。不適用。 |
| [PR #3857](https://github.com/lbjlaq/Antigravity-Manager/pull/3857) | not-applicable | 已合併，上傳預算只允許放寬不允許收緊，根治大請求體 15s 誤殺。fork `src-tauri/src/proxy/upstream/client.rs:184,213,511-529` 是固定 600 秒 timeout，無 upload／first-byte 預算倒扣。fork client.rs 走固定 600s timeout，無 upload 預算倒扣，`ROADMAP.md:39`「刻意不做」已列。 |
| [PR #3864](https://github.com/lbjlaq/Antigravity-Manager/pull/3864) | defer（隨 Responses 多模態整批） | 已合併，停止將文字中內嵌的 base64 媒體計費為文字 token（Ref #3830）。fork 無 `pipeline/estimator.rs`，fork 的 token 統計依賴上游 API 回傳或本地估算，無 Responses 內聯圖片膨脹扣除。改掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列。 |
| [PR #3866](https://github.com/lbjlaq/Antigravity-Manager/pull/3866) | defer（隨 Claude / Responses 協定整批） | 已合併，在 tool call 與 result 之間折疊說明文字（commentary folding）以阻止 Responses 上的 Claude prefill 400。fork `src-tauri/src/proxy/handlers/claude.rs:1-2907` 尚未引入 commentary folding 管線轉換。隨協定適配整批評估，`ROADMAP.md:24` 已追蹤。 |
| [PR #3867](https://github.com/lbjlaq/Antigravity-Manager/pull/3867) | defer（與 #3866 同案） | 已合併，將 commentary folding 套用於 Gemini 目標以防止快取失效（Ref #3866）。fork 尚未引入 commentary folding。隨 #3866 同案評估。 |
| [PR #3868](https://github.com/lbjlaq/Antigravity-Manager/pull/3868) | defer（隨測活與憑證刷新整批） | 已合併，統合 Web 端測活自動調度選號與憑證刷新（Ref #3861, Follow-up to #3852）。fork 為 Windows 原生桌面，測活與帳號切換走本地 Tauri IPC 與本機 Local Account API，無 Web 端多租戶測活端點。改掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列。 |
| [PR #3869](https://github.com/lbjlaq/Antigravity-Manager/pull/3869) | defer（隨 403 治理整批） | 已合併，測活成功按模型與受限原因安全自愈，攔截 TOS 封禁與跨模型誤解限（Ref #3861, Follow-up to #3852）。fork 涉及行段為 `src-tauri/src/modules/account.rs:1257-1285,1570-1730`（實查全檔 2661 行）與 `token_manager.rs:406-585,4115-4175`，403 TOS 封禁在 fork 走手動刷新或禁用標記，尚未引入基於受限原因的自動解限自愈。隨 403 狀態治理（`ROADMAP.md:24`）整批評估。 |
| [PR #3870](https://github.com/lbjlaq/Antigravity-Manager/pull/3870) | not-applicable | 已合併，提升蹬額度穩定性與多帳號自愈，優化淺色主題與待蹬帳號視覺標識。fork 無 pedal 組件與 store（全 src 無 pedal 命中，`ROADMAP.md:39`「刻意不做」已列）。不適用。 |
| [PR #3871](https://github.com/lbjlaq/Antigravity-Manager/pull/3871) | defer（隨配額刷新整批） | 已合併，啟動後按帳號上限異步刷新配額並新增工具欄入口（Ref #3726）。fork `src-tauri/src/modules/quota.rs:1-1032` 與 `src/components/navbar/NavMenu.tsx:1-147` 目前在前端掛載時觸發自動刷新，尚未將啟動異步刷新收斂至後端固定並行上限。改掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列。 |
| [PR #3872](https://github.com/lbjlaq/Antigravity-Manager/pull/3872) | defer（隨前端 UI 整批） | 已合併，修復添加帳號按鈕 z-index 穿透更新彈窗缺陷（Fixes #3853）。fork `src/pages/Accounts.tsx` 與 `AddAccountDialog.tsx`，前端 UI 樣式微調。改掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列。 |
| [PR #3875](https://github.com/lbjlaq/Antigravity-Manager/pull/3875) | defer（隨 403 治理整批） | 已合併，修復配額刷新沖掉 403 狀態缺陷並新增異常封禁快捷篩選（Fixes #3863, Ref #3865）。fork `src-tauri/src/modules/quota.rs:1-1032` 與 `src/pages/Accounts.tsx`，403 帳號狀態保持在配額刷新時的覆蓋問題值得關注。隨 403 狀態治理與帳號頁篩選整批評估。 |
| [PR #3877](https://github.com/lbjlaq/Antigravity-Manager/pull/3877) | reject | 已合併，上游 5.0.4-beta.1 發版 changelog。fork 獨立維護繁中更新日誌。不採用。 |
| [PR #3878](https://github.com/lbjlaq/Antigravity-Manager/pull/3878) | not-applicable | 已於 2026-11-08T02:38:19Z 合併（2026-11-08T07:50Z 查核），修復 JSON schema 工具定義合併 object-only anyOf/oneOf。fork 在 `DECISIONS.md:29-30` 與 `REVIEW.md` 00.2 已有針對工具 schema 的 `tool_schema` 驗證與修復，判定 not-applicable。**2026-11-10 已推翻，改判 adopted 並移植，見 §35。** |
| [PR #3879](https://github.com/lbjlaq/Antigravity-Manager/pull/3879) | defer（隨模型族優先級調度整批） | 已於 2026-11-08T07:09:35Z 合併至 beta（查核時間 2026-11-08T08:20Z），支援每個帳號獨立的 Gemini / Claude 模型族優先級。fork 目前各帳號 priority 為全域整數，尚未拆分模型族優先級。改掛到中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列。 |
| [PR #3882](https://github.com/lbjlaq/Antigravity-Manager/pull/3882) | not-applicable | 已於 2026-11-08T03:10:30Z 合併至 beta，消除蹬額度模式重入死循環與 Windows 文件鎖並發退避（Fixes #3881）。fork 無 pedal 組件與 store（`ROADMAP.md:39`「刻意不做」已列），且無高頻並發寫盤風暴；`src-tauri/src/utils/fs.rs` 的瞬態鎖指數退避可在維護者回報時獨立評估。判定 not-applicable。 |
| [PR #3884](https://github.com/lbjlaq/Antigravity-Manager/pull/3884) | reject | 已於 2026-11-08T07:28:04Z 合併至 beta，上游 5.0.4-beta.3 發版 bump 與 changelog 更新（Ref #3879, #3881）。fork 獨立維護版本號（`package.json:2`、`Cargo.toml:3` 均為 `"5.0.0"`）與繁中日誌。不採用。 |
| [PR #3885](https://github.com/lbjlaq/Antigravity-Manager/pull/3885) | monitored | open（head `14098f67`，查核時間 2026-11-08T08:20Z），支援 Antigravity IDE Plugin（`antigravity-acp`）切號與狀態偵測（Fixes #3842，替代 #3844）。fork `src-tauri/src/modules/integration.rs:1-1203` 為 Windows 原生切號，未採用 ACP 獨立客戶端目標；PR 仍在 open 階段，維持 monitored（監看）。 |
| [Issue #3842](https://github.com/lbjlaq/Antigravity-Manager/issues/3842) | monitored | open，[Feature] 支援 Antigravity IDE Plugin（`antigravity-acp`）切號與偵測。同 PR #3844，社群外掛支援需求，fork 保持監看。 |
| [Issue #3843](https://github.com/lbjlaq/Antigravity-Manager/issues/3843) | reject | closed，使用者手動匯入格式疑難，已關閉，無具體程式修復。 |
| [#3846](https://github.com/lbjlaq/Antigravity-Manager/issues/3846) | not-applicable | 空號。上游 GitHub API 回傳 404（無對應 PR 或 Issue），註明空號，不適用。 |
| [Issue #3847](https://github.com/lbjlaq/Antigravity-Manager/issues/3847) | monitored | closed（已於 2026-11-08 06:18:30Z 關閉，2026-11-08T07:50Z 查核），社群回報帳號封禁討論，無 bug 修復，持續關注上游風控變更。 |
| [Issue #3848](https://github.com/lbjlaq/Antigravity-Manager/issues/3848) | not-applicable | closed，社群反饋工具輪次中斷，由 PR #3866/#3867 處理，已關閉。 |
| [Issue #3849](https://github.com/lbjlaq/Antigravity-Manager/issues/3849) | monitored | closed（已於 2026-11-08 06:19:50Z 關閉，2026-11-08T07:50Z 查核），社群回報 403 封號討論，非程式缺陷。 |
| [Issue #3850](https://github.com/lbjlaq/Antigravity-Manager/issues/3850) | not-applicable | closed，Docker 特有健康檢查洩漏缺陷，由 PR #3854 修復，fork 為 Windows 原生桌面，ROADMAP「刻意不做」已列。 |
| [Issue #3851](https://github.com/lbjlaq/Antigravity-Manager/issues/3851) | reject | open，非技術內容與灌水討論。不予採納。 |
| [Issue #3853](https://github.com/lbjlaq/Antigravity-Manager/issues/3853) | defer | closed，添加帳號按鈕 z-index 穿透，由 PR #3872 修復，改掛至中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列。 |
| [Issue #3855](https://github.com/lbjlaq/Antigravity-Manager/issues/3855) | reject | closed（已於 2026-11-08 06:19:26Z 關閉，2026-11-08T07:50Z 查核），社群灌水討論。 |
| [Issue #3856](https://github.com/lbjlaq/Antigravity-Manager/issues/3856) | reject | closed（已於 2026-11-08 06:18:09Z 關閉，2026-11-08T07:50Z 查核），社群灌水討論。 |
| [Issue #3858](https://github.com/lbjlaq/Antigravity-Manager/issues/3858) | reject | closed（已於 2026-11-08 06:17:32Z 關閉，2026-11-08T07:50Z 查核），社群灌水討論。 |
| [Issue #3859](https://github.com/lbjlaq/Antigravity-Manager/issues/3859) | reject | closed（已於 2026-11-08 06:17:50Z 關閉，2026-11-08T07:50Z 查核），社群灌水討論。 |
| [Issue #3860](https://github.com/lbjlaq/Antigravity-Manager/issues/3860) | defer | closed，風控建議在網關限制模型上下文長度（預設對齊官方 256K），改掛至中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列。 |
| [Issue #3861](https://github.com/lbjlaq/Antigravity-Manager/issues/3861) | not-applicable | closed，Web 伺服器部署批量測活 405 錯誤，由 PR #3868 修復，fork 為 Windows 原生桌面。 |
| [Issue #3862](https://github.com/lbjlaq/Antigravity-Manager/issues/3862) | reject | closed，社群灌水討論。 |
| [Issue #3863](https://github.com/lbjlaq/Antigravity-Manager/issues/3863) | defer | closed，403 封禁帳號狀態展示，由 PR #3875 處理，改掛至中期表「評估上游配額調度、首字預算、熔斷解耦與 403 治理」（`ROADMAP.md:24`）列。 |
| [Issue #3865](https://github.com/lbjlaq/Antigravity-Manager/issues/3865) | defer | closed，被封帳號統計需求，由 PR #3875 處理，改掛至中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列。 |
| [Issue #3873](https://github.com/lbjlaq/Antigravity-Manager/issues/3873) | defer | closed，被封帳號分類管理，同 #3865 改掛至中期表「整批審上游 v5.0.3 之後的 defer 項目」（`ROADMAP.md:25`）列。 |
| [Issue #3874](https://github.com/lbjlaq/Antigravity-Manager/issues/3874) | monitored | closed（已於 2026-11-08 06:16:56Z 關閉，2026-11-08T07:50Z 查核），社群詢問 AGY API 格式範本，無程式碼變更。 |
| [Issue #3876](https://github.com/lbjlaq/Antigravity-Manager/issues/3876) | monitored | open，ACP 協議 RFC 探討，無具體程式碼變更，fork 保持監看。 |
| [Issue #3880](https://github.com/lbjlaq/Antigravity-Manager/issues/3880) | reject | open，主觀速度抱怨，無受控測試數據或日誌。 |
| [Issue #3881](https://github.com/lbjlaq/Antigravity-Manager/issues/3881) | not-applicable | open（查核時間 2026-11-08T08:20Z），[Bug][Windows] 蹬額度模式重入死循環導致 100% CPU 與文件鎖風暴。由 PR #3882 修復；fork 無 Pedal Mode（`ROADMAP.md:39`「刻意不做」已列），此失效模式在 fork 不存在。 |
| [Issue #3883](https://github.com/lbjlaq/Antigravity-Manager/issues/3883) | reject | open（查核時間 2026-11-08T08:20Z），使用者詢問「Agent execution terminated due to error.」原因，屬使用疑難，無具體錯誤日誌與程式修復。不予採納。 |

PR 軸水位提升至 `#3885`，issue 軸水位提升至 `#3883`。水位推進代表上述連續 ticket 範圍已逐筆讀取判定，上游所有積壓項目全面覆核完畢。

### 35. 上游 PR #3888–#3899 與 Issue #3886–#3897 審查，並復核 #3878（2026-11-10）

來源為唯讀 `gh pr view`、`gh pr diff`、`gh issue view`（含留言）與 `git fetch upstream`；上游 `main` 在 `0144b0f2`（v5.0.3）之後只多 3 筆 commit（`40fcb7b9`、`547326f9` 與 PR #3878 的 merge `9b82fb7e`），release 軸沒有新正式版（`gh release list`：最新正式版仍是 v5.0.3，其後只有 v5.0.4-beta.0 至 beta.6，皆為 prerelease）。九個 PR 的 diff 逐個讀過；另對 diff 全文掃過零寬／方向控制字元、`<!--`、「ignore previous」類指令、`curl | sh`、`iex`、`dangerously` 字樣：#3898 有 33 處 `<!--`，全是被刪除行（`context_manager.rs` 內舊摘要提示的 XML 範本），其餘八個 diff 為 0 處，沒有夾帶指令。fork 不含 `qos_guardian.rs`、`pipeline/rotation.rs`、`pipeline/terminal.rs`、`pipeline/stream_peek.rs`，`token_manager.rs` 內也沒有 `quota_disparity_migration`、`migration_min_quota`、`attempted_accounts`（grep 無命中），所以下列 beta 調度修正的缺陷所在元件在 fork 不存在。

| 項目 | 判定 | 實際 delta、fork 對照與後續 |
| --- | --- | --- |
| [PR #3878](https://github.com/lbjlaq/Antigravity-Manager/pull/3878)（commit `40fcb7b9dd36e9eba427e3c7ce6bd850b9af0af1`、`547326f9c2896f5725653e770556983e2a537ee3`，merge `9b82fb7ef51c42e9d1662a14bd5b718da0525cd8`）復核 | **adopted（已移植，fork commit `99ae739b`，推翻 §34 的 not-applicable）** | §34 的判定理由（fork 有 `tool_schema` 驗證）不成立：該驗證擋的是深度，不管 anyOf 分支取捨。fork `src-tauri/src/proxy/common/json_schema.rs` 的 `clean_json_schema_recursive` 對 `anyOf`／`oneOf` 只留 `extract_best_schema_from_union` 選出的單一分支，依 `action` 區分的工具 schema（每個 action 一個 object 分支）會丟掉其他分支的欄位與 enum 值，模型看不到 `patch`、`delete` 等 action。移植 `merge_object_union_branches`（全部分支皆 object 且至少兩支才合併：properties 取聯集、各定義都有 enum 的欄位 enum 取聯集、任一定義無 enum 則該欄位不設限、required 取交集，其餘 union 維持原選分支）。先紅後綠：套用測試後暫時停用合併呼叫，`test_discriminated_object_union_merged`（`["create"]` ≠ `["create","patch","delete"]`）、`test_object_union_merge_never_narrows_free_field`（`free field was narrowed`）、`test_issue_3327_const_normalization`（`["element"]` ≠ `["element","coordinate"]`）三項失敗；還原合併呼叫後三項通過。fork 對該檔的增減行與上游 `0144b0f2..9b82fb7e` 逐行相同，沒有 fork 自有改寫。CI 新增 `Test discriminated object-union merge in tool schemas` 步驟。 |
| [PR #3888](https://github.com/lbjlaq/Antigravity-Manager/pull/3888) | reject | 已合併至 beta（2026-11-08T14:09:53Z），head `07bc34764df5d0fda4b12b2c6686adb614ad7a29`，改 `.github/CODEOWNERS` 與上游 `AGENTS.md` 末行的維護者署名。fork 的 `AGENTS.md` 是 fork overlay，維護規則以 `FORK.md` 為準；上游 CODEOWNERS 是上游的審查人指派。不採用。 |
| [PR #3889](https://github.com/lbjlaq/Antigravity-Manager/pull/3889) | not-applicable | 已合併至 beta（2026-11-08T14:32:28Z），head `90f3a8c69ec53fc9f2cea83c02e4ceb10d08f14d`，只改 `prompt_sanitizer.rs`：把 `leading_injection_boundary` 限制在 `&contents[..first_model]`，避免第二輪新提問把第一輪提問從 Anchored 軌回溯改判為 System 軌而擊穿 KV 快取（Ref #3764、#3769、#3867）；另讓 `strip_pipeline_markers` 只在實際剝除時才 `trim`。fork `prompt_sanitizer.rs` 沒有 `leading_injection_boundary`、`cur_turn`、Anchored 軌（grep 無命中），`sanitize_gemini_payload_inner` 對每個 turn 逐 part 套同一個 `sanitize_parts`，不依「最後一條 user 訊息」分軌，前綴不會因後續輪次改變，缺陷在 fork 不存在。`strip_pipeline_markers` 的無條件 `trim` 只用於 System 軌文字與 `claude/request.rs:974`，同輸入同輸出，不影響前綴穩定。 |
| [PR #3890](https://github.com/lbjlaq/Antigravity-Manager/pull/3890) | reject | 已合併至 beta（2026-11-08T13:48:25Z），head `b4c5feada71b600566846a93be5bbc026c1ba05b`，5.0.4-beta.4 版本號與 changelog（含 Casks、`package.json`、`Cargo.toml`、`tauri.conf.json`、`Settings.tsx`）。fork 獨立維護版本號與繁中日誌。不採用。 |
| [PR #3891](https://github.com/lbjlaq/Antigravity-Manager/pull/3891) | reject | 已合併至 beta（2026-11-08T15:21:24Z），head `977cebd29524d7a551d09f029d25e1fc8c1cb0c8`，5.0.4-beta.5 版本號與 changelog，另有 `integration.rs` 一處 ACP 測試的 `cargo fmt` 排版。fork 無對應 ACP 測試（PR #3844、#3885 維持 monitored）。不採用。 |
| [PR #3892](https://github.com/lbjlaq/Antigravity-Manager/pull/3892) | defer（併入配額調度整批，`ROADMAP.md:24`） | 已合併至 beta（2026-11-09T05:12:14Z），head `df21b5790a00d4c6fd9db83fd86cf421e60ae4a6`，新增 `pipeline::rotation::record_attempted_account`，讓連線失敗與終態路徑也把帳號記進 `attempted_accounts`；`UpstreamTerminal::FirstByte`／`Upload` 的 `stop_rotation` 改為 false；上傳階段 stage 判定、大請求體門檻（>=1 MiB 或估算 >=30000 token）與備用端點首字節預算封頂 45 秒。fork 沒有 `attempted_accounts`、`pipeline/rotation.rs`、`pipeline/terminal.rs`，`upstream/client.rs` 是固定 600 秒 timeout，沒有首字預算或上傳預算（`ROADMAP.md:39`「刻意不做」已列）。其 `scripts/simulate_upstream_rotation.py` 是內嵌假資料的示範腳本，沒有呼叫任何 gateway 程式。隨中期表配額調度列（同 §33 第 33 筆「單請求重試帳號排除」）整批評估。 |
| [PR #3893](https://github.com/lbjlaq/Antigravity-Manager/pull/3893) | not-applicable | 已合併至 beta（2026-11-09T05:11:41Z），head `d1a46f5a17d93014dca721e5d12b8b1ac375244f`，修 CacheFirst 模式被配額均衡（`quota_disparity_migration`）搶佔解綁，並讓 QoS 小黑屋期間 CacheFirst 原地等待、`stream_peek` 保留估算 token。fork 無 `quota_disparity_migration`、`qos_guardian`、`stream_peek.rs`，`token_manager.rs` 沒有因配額差距主動解綁的程式（上述 grep 無命中）。缺陷在 fork 不存在。 |
| [PR #3895](https://github.com/lbjlaq/Antigravity-Manager/pull/3895) | not-applicable | 已合併至 beta（2026-11-09T07:18:47Z），head `49ea6861d19e9a30f9f52f96ed22b324bc3353a6`，只改 `token_manager.rs`，+27/-169，整段刪除 #3893 之後殘留的配額差距遷移（`migration_min_quota`、`max_same_or_higher_priority_quota`）。這些程式在 fork 不存在，同 #3893。 |
| [PR #3898](https://github.com/lbjlaq/Antigravity-Manager/pull/3898) | monitored | open，draft，標題帶 `[BLOCKED]`（查核 2026-11-10），head `66288faada2b6d8da803b028343f5bda2643cccb`，52 個檔、+939/-4610（`gh pr view` 數字），移除 `EstimationCalibrator`、`SignatureStore`、`schema_cache`、`artifact_store`、`caveman_cleaner`、`rtk_cleaner` 等模組與 Layer-3 假摘要壓縮；描述自評高風險、尚未解除封鎖。fork 仍有 `estimation_calibrator.rs`、`schema_cache.rs`、`caveman_cleaner.rs`、`rtk_cleaner.rs`、`signature_store.rs`，但這是上游的死碼清理，沒有對 fork 使用者行為的修正，且 PR 未合併。維持監看；合併後再決定 fork 是否同步清理。 |
| [PR #3899](https://github.com/lbjlaq/Antigravity-Manager/pull/3899) | monitored | open（查核 2026-11-10），head `32eb078514984c5a6d76519822f5adfe2f8ecf2f`，7 個檔、+331/-25，CacheFirst 在傳輸重置與首字節終態時保留黏性帳號並原地重試（`plan_terminal`、`TerminalNextStep::RetrySameAccount`，Ref #3821、#3893、#3639）。依賴 `pipeline::terminal`、`rotation` 的終態處理，fork 都沒有；未合併，不當成修復。隨 #3892 一併掛在配額調度列。 |
| [Issue #3886](https://github.com/lbjlaq/Antigravity-Manager/issues/3886) | not-applicable | closed（2026-11-08T20:35:45Z，completed）。Remote-SSH 下切號後遠端 IDE 一直要求重新登入；上游維護者回覆原因是語言伺服器跑在遠端、憑據在遠端 `~/.gemini/`，本機切號碰不到，建議用 `scp` 同步 `oauth_creds.json` 或反向埠轉發。使用方式問題，非程式缺陷；fork 的本機帳號切換 API（`ROADMAP.md:18`）也只管本機。 |
| [Issue #3887](https://github.com/lbjlaq/Antigravity-Manager/issues/3887) | monitored | closed（2026-11-09T05:36:34Z，completed），RFC：以本機網關加 SSH 反向隧道做遠端切號聯動（Ref #3886、#525、#2200）。留言中上游維護者表示方案可行但不打算做。沒有程式碼變更；fork 保持監看，維護者實際有遠端開發需求時再評估。 |
| [Issue #3894](https://github.com/lbjlaq/Antigravity-Manager/issues/3894) | reject | open。Claude Code 快取命中率突降，只有兩張截圖；上游維護者要求提供 Claude 與工具版本，回報者補了 v5.0.4-beta.5 與自編 claude-code；上游留言指向 #3889、#3866、#3867。fork 沒有 #3889 修正的 Anchored 軌回溯缺陷，commentary folding 已掛在 `ROADMAP.md:24`；無重現資料，不採納。 |
| [Issue #3896](https://github.com/lbjlaq/Antigravity-Manager/issues/3896) | reject | open。要求支援尚未發布的 `gemini-4-hyperion-high`；上游留言回覆需要有號才能支援，另一則說「這玩意還沒發布」。fork 的 `src`、`src-tauri/src` 無 `hyperion` 命中；等模型實際發布且維護者帳號有額度再議（同 `ROADMAP.md:39` 對 `gemini-4-argon` 的處理）。 |
| [Issue #3897](https://github.com/lbjlaq/Antigravity-Manager/issues/3897) | reject | open。OAuth 換碼 `client error (Connect)`，錯誤訊息指向對 `oauth2.googleapis.com` 的連線失敗，使用者自述客戶端正常；單行回報、無日誌。fork 的 OAuth 換碼路徑與 `antigravity_enterprise` 金鑰處理（`modules/db.rs:117-120`、`modules/account.rs:1626`）未變，網路連線問題，不採納。 |

水位：`reviewed_pr_through` 3885 → 3899，`reviewed_issue_through` 3883 → 3897，`reviewed_date` 2026-11-10；`reviewed_release` 與 `reviewed_through` 維持 v5.0.3／`0144b0f2`，因為 release 軸沒有新正式版。`ROADMAP.md` 中期表兩個含「上游發布 v5.0.4 正式版」的觸發條件逐條對照：`gh release list` 沒有 v5.0.4 正式版，觸發條件都未成立，維持延後。

本機驗證限制：完整 crate 在本機無法編譯（`boring-sys2` 需要 cmake，未安裝），因此上列測試是用只引入 `src-tauri/src/proxy/common/json_schema.rs` 原檔（`#[path]`）與 `serde_json`、`tracing` 的獨立測試 crate 跑的，沒有走 CI 的 `cargo test --locked --lib` 路徑，CI 步驟要推送後才實跑。同一個模組內有三項既有失敗（修改前的 HEAD 檔就失敗，與本次移植無關）：`test_any_of_best_branch_selection`、`test_clean_json_schema_draft_2020_12`、`test_clean_json_schema_ensures_properties_on_object`；CI 沒有任何步驟跑整個 `json_schema::tests`，所以沒被發現。

**後續修復（2026-11-10，fork commit 見 `git log`）**：三項皆為測試過時，非行為回歸（從 fork 匯入 `123a6ad2` 起就紅；上游 `9b82fb7e` 同模組全綠）。對齊上游寫法、只改測試、不改生產碼：`test_clean_json_schema_draft_2020_12` 補回輸入 `location`（與 `pattern.regex`）缺的 `description`；`test_clean_json_schema_ensures_properties_on_object` 改期待 `"Some description\nwith newlines"`（`clean_json_schema` 不壓換行，與上游一致）；`test_any_of_best_branch_selection` 刪掉 `Accepts: string | object` 斷言（fork 程式從未產生，上游測試亦無此斷言）。`sanitize_description` 除測試外無生產呼叫，但上游 `9b82fb7e` 仍保留該函式，故照上游保留不刪（fork 版仍會折疊空白、上限 2048，與上游不折疊、上限 8192 不同，因無生產呼叫未對齊）。CI 新增 `Test whole json_schema module` 步驟跑 `proxy::common::json_schema::`。本機以 `#[path]` 獨立 harness 跑整個模組 46 項全綠。同步修正的 ROADMAP 近期列改為「CI 未跑完整 `cargo test --lib`」。

**完整 lib 測試探測的發現（2026-11-10，`full-lib-test-probe` 第 4 輪，998 項中 45 項紅）**：無一項是把真 bug 改成綠燈。真 bug 兩處：`remove_opencode_provider` 缺「只能移除本功能建立的 `apikey-fun*` 供應商」的檢查（可刪掉使用者設定裡的 `anthropic`／`openai`，修復 `964c16b5`）；`TokenManager` 單元測試讀寫真實資料目錄（`resolved_data_dir` 缺 `cfg(test)` 覆寫，七項測試因此在乾淨 runner 上紅，修復 `68b3feccf`）。IP 黑名單四項計時門檻（每次查詢開一次 SQLite 連線並寫入）改成斷言結果、不斷言牆鐘時間（`2662e0e2`）。其餘 32 項是過時期望：思考塊不帶簽名、簽名只掛在 functionCall 上且需像 Gemini 簽名、不再偽造 `...` 思考塊、只有 tiered 模型接管客戶端 effort、`503/529` 維持 5s～30s（上游 1s～4s 屬 PR #3634，維持延後）、404 一律不重試（`fc208e23` 及後續）。

**刻意的 fork 差異（待評估是否移植）**：純文字輪（沒有 functionCall）的思考記錄連真實 Gemini 簽名也不回填（`thinking_store.rs` 的 `restore_gemini_contents_with_model` 在無 functionCall 時不掛簽名；上游 `stores_full_thought_without_truncation` 則把簽名掛在可見文字上、並以錨點對應）。fork 的 `stores_full_thought_without_truncation` 已改成斷言「純文字輪無簽名」以符合現行程式。是否改採上游錨點做法見 ROADMAP 中期表同名列。

**完整 lib 測試納入 CI（2026-11-10）**：`.github/workflows/ci.yml` 的 `Check Rust Code` 以單一步驟 `Test whole lib`（`cargo test --locked --lib -- --test-threads=1`，`timeout-minutes: 30`）取代原本約 30 個零散 selector；Windows loader 診斷用的 `defense_tests` 子集步驟與三個整合測試（`windows_shortcut`、`password_crypto`、`custom_db_import_path`）保留。選單一步驟而非探測用的分批腳本：卡住的測試（單帳號 429 無限迴圈）與堆疊溢位已修，步驟逾時已足夠擋住日後的卡死，分批只為了在探測時一次看到所有失敗。`--test-threads=1` 必須保留，許多測試共用行程級狀態（資料目錄環境變數、設定鎖、SQLite 檔）。探測 workflow `full-lib-test-probe.yml` 已刪除。探測共 5 輪：第 1 輪 `migrate_data_dir` 複製進自身的堆疊溢位（`a029f460`）；第 2 輪 `mappings_continued` 過時與單帳號 429 無限迴圈（`c29014f0`、`b6cca13b`）；第 4 輪 45 項（`964c16b5`、`68b3feccf`、`2662e0e2`、`fc208e23`、`7046f7e9`）；第 5 輪 3 項：OpenAI 最新 assistant 輪的首個 functionCall 未繼承上一輪會話簽名（真 bug，會把真實簽名換成 sentinel，修復 `bc917609`）與 `task_reload_account…` fixture（`reset after 2h` 純文字在 fork 的解析器下算有效延遲）。ROADMAP 對應列已刪除。

**單一行程全跑才出現的跨測試洩漏（2026-11-10，CI run 42820153163）**：`thinking_store::tests::signed_function_call_is_not_mistaken_for_thinking_block` 在分批探測時通過、整個 lib 單一行程跑時失敗。原因是 openai `test_multi_turn_responses_preserves_historical_signature_prefix` 以通用 id `call_1` 呼叫 `SignatureCache::cache_tool_signature`；tool signature 快取以 tool id 為唯一鍵、行程內共用，thinking_store 的測試也用 `call_1`，`finalize` 優先採快取值。該 fixture 簽名本來不是 Gemini 格式，被 `is_likely_gemini_signature` 過濾而無害，改成合法簽名後才顯現。**新增的會話簽名 fallback 不是原因**：它的鍵是 `previous_response_id`／thinking store key，已用 `session_signature_fallback_never_crosses_sessions` 釘住不會取到其他 session 的簽名。修法：兩個測試的 tool id 改成唯一值。產品面仍有同一設計限制（tool id 不唯一的客戶端在不同 session 間可能互取簽名，與上游相同），已列 ROADMAP 中期表。

**後續修復：工具簽名快取改成按會話隔離（2026-11-10，fork commit `417d16c5`）**：上一段所列「產品面仍有同一設計限制」已修，ROADMAP 中期表該列已刪除。做法：`SignatureCache::cache_tool_signature`／`get_tool_signature` 多一個 `session_key: Option<&str>`，記憶體鍵與 SQLite 主鍵都是（session_key, tool_id）；`session_key` 缺漏或空白時寫入不做、讀取回 `None`，沒有「只按 tool id」的後備。會話鍵一律用請求的 ThinkingStore `store_key`（`SessionScope::store_key`），呼叫端逐一核對過寫入與讀取用的是同一把：Gemini 原生（`handlers/gemini.rs` 的 `session_id`＝`store_key`，串流與非串流皆是）、Claude（`handlers/claude.rs` 的 `session_id_str`＝`store_key`，經 `transform_claude_request_in_timed` 與 `StreamingState.session_id`）、OpenAI Chat（`openai_req.session_id`＝`store_key`，`transform_openai_request` 的 `thinking_store_key`）、OpenAI Responses（`routing_session_id` 與 `previous_response_id` 是回應鏈 id，不能當工具簽名的鍵；`transform_openai_response_with_tool_scope`／`create_openai_sse_stream_with_tool_scope` 另外收 `store_key`，Codex／Legacy 串流本來就以 `store_key` 為 `session_id`）；`TurnAccumulator` 新增 `with_session_key`／`set_session_key`，`finalize_gemini_contents_thinking_for_session` 取代舊的無會話入口（舊入口保留，但不再回填工具簽名）。沒有會話鍵的呼叫路徑：`transform_openai_response`／`create_openai_sse_stream_with_anchor` 這兩個預設入口與 `finalize_gemini_contents_thinking(_with_model)` 不快取、不回填，走既有哨兵；監控頁簡要回應（`middleware/monitor.rs`）只拿得到客戶端側 session id（沒有租戶前綴的 `store_key`），因此不再按 tool id 補簽名，思考片段與會話簽名回退保留。遷移：新表 `tool_signatures_v2`，舊 `tool_signatures` 不刪、不讀（舊行沒有會話歸屬可補），`init_db` 重複執行無副作用；保留期清理與「清空思考資料」兩處同時處理新舊兩表。測試：`signature_cache` 的跨會話同 id 不互讀（記憶體與重啟後的 SQLite）、同會話取回、無會話鍵不回填；`proxy_db` 的按會話隔離、空白鍵、舊 schema 資料保留且不被讀取、遷移重複執行；`thinking_store` 的 finalize 對他會話與無鍵回哨兵、累積器按會話寫入；openai request 的跨會話對照。**刻意的 fork 差異**：上游仍是只以 tool id 為鍵；同步上游時這是合併衝突熱點（`signature_cache.rs`、`proxy_db.rs`、`thinking_store.rs` 與各 mapper 的呼叫端），已記入 `FORK.md` 差異表。先紅後綠：把 `signature_cache.rs` 原檔與 `proxy_db.rs` 的工具簽名段原樣切進獨立測試 crate；把會話參數拿掉（舊的只按 tool id 行為）時 14 項中 6 項紅（跨會話同 id 互讀、無會話鍵仍回填、空白鍵寫入、舊資料被讀到、SQLite 重啟後互讀等），同會話取回仍綠；套用修正後 14 項全綠（`--test-threads=1`）。本機驗證限制同上，而且更嚴：完整 crate 無法編譯（`boring-sys2` 缺 cmake 之外還缺 NASM，後者要執行下載的二進位檔，沒有採用），所以 mapper、handler、`thinking_store` 的呼叫端與新增測試沒有在本機編譯或執行；它們只過 rustfmt 與 `rust-analyzer analysis-stats`（停用 proc macro 與 build script）的型別推斷統計（錯誤型別運算式 `!ty`：修改前 HEAD 為 0、修改後為 0、故意注入兩處呼叫錯誤的副本為 1；`??ty`／`?ty` 兩者相同）。這是弱訊號，抓不到 trait 與借用檢查錯誤，真正的編譯與測試要推送後由 CI 的 `Test whole lib` 實跑。

### 36. 獨立覆核（Codex）對 `725e5de3..4ba7b3de` 的三項發現與修復（2026-11-11）

覆核報告由另一個 AI 獨立完成（唯讀、抽取原始方法在獨立 probe 執行，未編譯整個 crate）；三項發現都先自行對照原始碼再修，各自獨立 commit。

- **F1（高）最新 assistant fallback 仍能取到別的 session／tenant 的簽名**：`get_session_signature` 除精準比對外還允許不含租戶的雙向後綴比對，Responses handler 又把客戶端的 `previous_response_id` 直接當 `signature_read_key`。租戶 B 帶租戶 A 的裸 session id（`X-Session-Id` 回應標頭就會回顯它）即可把 A 的簽名附到自己的 functionCall。修復 `9550c30c`：移除後綴比對，只剩精準鍵；`http_session_store` 的節點記下產生該回應時簽名所存放的 `store_key`（`SessionParent::signature_key`），handler 只在該鍵與請求同租戶時才用它（`trusted_parent_signature_key`），否則不查任何父層會話簽名。為了讓回應鏈在精準鍵之下仍能運作，非串流與強制串流 Responses 改以 `store_key` 寫會話簽名（原本寫在 `previous_response_id`／回應 id 下），L3 摘要也改讀 `store_key`。覆核過程中額外發現：Gemini／Claude／OpenAI 三個「思考簽名錯誤」清理路徑 `delete_session_signature(&client_session_id)` 刪的是裸 id，實際快取在 `store_key` 下，等於沒刪，一併改為刪 `store_key`。測試：`session_signature_lookup_is_exact_and_never_crosses_tenants`（同尾碼不同租戶互不可讀，兩個方向）、`trusted_parent_signature_key_needs_a_server_record_in_the_same_tenant`、`parent_exposes_only_the_signature_key_the_server_recorded`、`responses_parent_id_naming_another_tenants_session_never_fills_the_signature`（mapper 層）。先紅後綠：`signature_cache.rs` 與 `http_session_store.rs` 原檔切進獨立 crate，把 `get_session_signature` 還原成 HEAD 的後綴比對時 `session_signature_lookup_is_exact_and_never_crosses_tenants` 紅，修復後 28 項全綠。
- **F2（中）監控日誌回填另一個 session 的簽名**：`lookup_signature_by_thought_snippet` 以思考前 32 bytes 對全域最新 50 筆有簽名紀錄搜尋，沒有會話條件；`lookup_latest_thinking_signature` 另有 SQL `LIKE '%:id'` 後綴比對。修復 `51d0cd66`：兩個查詢都改成帶完整 `store_key` 的 `session_key = ?` 精準條件，空白鍵回 `None`；monitor 以認證層蓋上的租戶戳（見下方 M1）加回顯的 `X-Session-Id` 重建 `store_key`（`tenant_for_headers`＋`SessionScope::store_key_for_client_id`），沒有就保持空簽名。測試：`thought_snippet_lookup_never_takes_a_signature_from_another_session`（兩個會話以相同開頭起筆、B 較新）、`latest_thinking_signature_lookup_is_exact_and_not_a_suffix_match`、monitor 層 `condensed_response_backfills_a_signature_only_from_its_own_session`、`store_key_for_client_id_matches_the_handler_scope_and_keeps_tenants_apart`。先紅後綠：把查詢的會話條件改成恆真時兩個 proxy_db 新測試紅、其餘仍綠；修復後 harness 30 項全綠。
- **F3（中，條件式）資料目錄遷移的路徑判定**：`resolve_existing_path` 把所有 `canonicalize` 錯誤當成「不存在」，巢狀判定只比 canonical 字串。修復 `40176234`：只有 NotFound／NotADirectory 才往祖先找，其他錯誤回傳並拒絕遷移（動手前）；`relate_data_dirs` 在字串比對之外，用 `same-file` 的目錄實體身分比對目的地的既有祖先與來源；`copy_dir_recursive` 拒絕複製到自身，工作函式保留來源目錄鏈，目的地等於鏈中任一目錄或來源子目錄是自己的祖先時停止。**這次實測重現了覆核報告「未完成實機重現」的部分**：本機 `\\localhost\C$\...` 可存取，同一個資料夾兩種拼法的字串鍵不同（`c:/users/...` 對 `//localhost/c$/users/...`），舊的字串比對看不出巢狀，新的身分比對得到 Same／Inside，`test_loopback_share_alias_is_the_same_directory`（Windows，共用不可達時跳過）釘住。測試另有 `test_path_resolution_only_treats_not_found_as_missing`、`test_copy_dir_recursive_refuses_when_the_destination_cannot_be_resolved`、`test_copy_dir_recursive_refuses_to_copy_a_directory_onto_itself`、`test_copy_worker_stops_when_the_destination_is_a_directory_being_copied`、`test_directory_identity_sees_through_a_second_spelling`。先紅後綠：還原成「吞掉所有錯誤＋只比字串」時 9 項中 5 項紅，修復後 9 項全綠。**限制**：沒有重現真正的權限不足（需要受限的 SMB 祖先），以內嵌 NUL 的無效名稱代表「非 NotFound 的 canonicalize 錯誤」；開啟祖先目錄身分失敗一律拒絕遷移，在祖先目錄可穿越但不可列出的罕見權限配置下會誤拒，需換目的地。
- **新相依**：`same-file = "1"`（作者 BurntSushi，ripgrep／walkdir 同一作者；Cargo.lock 中本來就有同一個 1.0.6 條目，是 `walkdir` 的相依，這次只新增 `antigravity-tools` 到它的邊；`cargo metadata --locked --offline` 通過）。
- **本機驗證限制**（同第 35 節）：完整 crate 因缺 cmake／NASM 無法編譯，handler、mapper、monitor、`thinking_store` 的呼叫端改動與其測試沒有在本機編譯執行，只過 rustfmt；`signature_cache`、`http_session_store`、`proxy_db`、`account` 的路徑函式以原檔切進獨立測試 crate 執行（`--test-threads=1`）。真正的編譯與完整測試靠推送後 CI 的 `Test whole lib`。
- **推送前獨立審查的追加修復**（`c0be64aa`、`dee4b84c`）：
  - **M1（高）租戶推導與認證層不一致**：`tenant_from_headers` 自己解析 Authorization／x-api-key／x-goog-api-key，Authorization 存在就不往下找；認證中介層 `extract_api_key` 則對空的 `Bearer ` 會往下找 x-api-key，還接受 Gemini 的 `?key=`。結果 `Bearer ` 加不同 x-api-key 的請求全落在 `hash("")` 租戶、只用 `?key=` 的請求全落在 `hash("anon")` 租戶，送相同內容就算出同一個 `store_key`。修復：只剩一個憑證解析器（`credential_from_parts`／`credential_from_headers`），認證中介層對每個請求蓋上它實際採用的憑證的租戶（標頭 `x-antigravity-tenant`，客戶端送的同名標頭一律先移除；代理層與管理層都蓋），`SessionScope` 與監控都讀這個戳；沒有戳時才用同一個解析器處理標頭（不含 URL），監控沒有戳就不回填。這是用請求標頭承載而不是 request extensions：所有 handler 本來就拿 `HeaderMap` 建 `SessionScope`，改 extensions 要動每個 handler 的簽名，而本機無法編譯整個 crate。測試：空 `Bearer ` 加 x-api-key A／B 是不同租戶、`?key=A`／`?key=B` 不同且不同於匿名、Bearer 大小寫與前後空白同租戶、戳會蓋掉偽造值、管理路徑不採用 URL 憑證。先紅後綠：還原成舊的標頭解析且不蓋戳時，3 項中 2 項紅（空 Bearer 的租戶測試、戳覆寫測試），修復後全綠。上一段 F1／F2 寫的「同租戶」「租戶隔離」都以這個戳為準，在此之前的敘述高估了隔離強度。
  - **M2（中）`http_session_store` 不分租戶**：知道回應 id（會出現在日誌）就能取走他人的完整 input 歷史與 `routing_session_id`。節點現在記下建立者的租戶（取自存檔時的 `store_key`），`get_session`／`get_session_with_parent` 多一個請求者租戶參數，別的租戶、未知 id、沒有租戶記錄的舊式條目都回 `None`。測試 `a_response_is_only_served_to_the_tenant_that_created_it`；停用租戶比對時該項紅。
  - **`call_openai_gemini_sync` 參數錯位**：背景摘要呼叫把 `bg_sid_*` 假會話字串當成 `transform_openai_request` 的第三個參數（mapped model），模型相關的思考判斷從來看不到真正的模型；改傳 `model`。
  - **F3 附註**：目錄身分改用 `FILE_READ_ATTRIBUTES`＋`FILE_FLAG_BACKUP_SEMANTICS` 開啟再 `Handle::from_file`（`same-file` 的 `from_path` 在 Windows 要 GENERIC_READ，祖先可穿越但不可列出時會誤拒無關遷移）；`copy_dir_checked` 先比對既有目的地的身分、再建立目錄；兩個需要連結／共用的測試無法執行時印出 `SKIPPED …（本次未驗證）` 而不是靜默通過（GitHub 的 Windows runner 預期可達本機管理共用而會實跑，但沒有查證）；專案沒有 `rust-version`、CI 用 `dtolnay/rust-toolchain@stable`，`ErrorKind::NotADirectory`（1.83）可用。
  - **撤回先前的「未處理觀察」**：(a)「OpenAI Chat 用內容推導的裸 id」不成立——`openai_req.session_id` 在 handler 已設為 `store_key`，`extract_openai_session_id` 會優先回傳（清理後的）該值，內容推導只在 session_id 為空時才用；以 `sanitize_session_id` 逐字保留 `<hex>:sess-<hex>` 驗證。(b) `http_session_store` 不分租戶已由 M2 修復。

### 37. Dependency freshness：main CI 紅燈的三項 REVIEW UPDATE（2026-11-11）

`tools/check_dependency_freshness.py --strict` 在 main 報 REVIEW UPDATE。本輪逐項讀 release notes 並對照 fork 實際用法，結論如下；修改前後都以該檢查的實際輸出為準。

| 項目 | 判定 | 證據與依據 | commit |
| --- | --- | --- | --- |
| `postcss-selector-parser` `7.1.7`→`7.2.0`（devDependency 與 `overrides` 同步） | 採用 | 7.2.0 的 changelog 只有新增選項、文件與小幅修正；lock 只變版本與 integrity，並移除 7.2.0 不再宣告的 `cssesc`。`npm run build`、`test:tailwind-regressions`、`test:security-dependencies` 通過。 | `9c4c689d` |
| `i18next` `^26.7.1`→`^27.1.1` 與 `react-i18next` `^17.1.12`→`^18.0.1` | 採用，無程式碼變更 | v27.0.0 是 major，改了多項預設值；逐項對照：`fallbackLng` 已明寫 `en`；locales 無空字串（`returnEmptyString` 預設改變不影響）；locales 無 HTML 實體（`Trans` 解碼改變不影響）；未用 dotted-language store 呼叫、`*Escaped` 選項、`hydrate`、`returnObjects`、`cleanCode`。`tsc --noEmit` 通過。以 26.7.1 與 27.1.1 對 `src` 內 1020 個字面 `t()` key 在 en／zh-TW／ja 比對解析結果，除下列一項外完全相同。react-i18next 18 的 `Trans` 以 `components` 渲染的標記與 26 相同。 | `e2e05ccb` |
| `rusqlite` `0.41.1`→`0.42.0`（本輪另外出現，不在 main 紅燈的 3 項內） | 延後（登記於 `.github/dependency-deferrals.json`，`deferredLatest: 0.42.0`） | 0.42.0 於 2026-11-11 發布，內建 SQLite 升到 3.54.1、SQLCipher 到 4.20.0，並新增 `RawValue`；fork 的 db、proxy_db、token_stats、security_db、user_token_db 等模組都在 0.41 的 `fallible_uint` u64 行為上運作。本機無 cmake／MSVC，無法編譯；應在 CI 建置的分支上連同資料庫測試一起升級。 | 本節 commit |

**i18next 26→27 的唯一可觀察差異**：`proxy.config.thinking_budget` 是物件型 key，`AccountDetailsDialog.tsx:146` 以 `t(key, 'Thinking Budget')` 呼叫。26 會回傳「key … returned an object instead of string」這句警告；27 依 release notes 改回傳傳入的預設值。這是 27 的改善，不是回歸。

**驗證（本機，Windows）**：`npm run build` 綠；`tools\dev_check.ps1` 前九步全綠（security dependency、build、tailwind、lightweight window 3/3、compileall、upstream checker unittest 82/82、fork 文件連結、zh-TW locale key 1471/1471）；最後一步 `check_upstream_updates.py --strict` 紅燈，原因是上游積壓未分流：PR 自 `#3899` 起有 5 筆新項、Issue 自 `#3897` 起有 10 筆新項（例如 #3904、#3912、#3913、#3914），與本輪依賴改動無關，本輪未處理，須另開分流；`check_dependency_freshness.py --strict` exit 0；Rust 部分未編譯（本機缺 cmake）。

**未驗證**：實機切換語言、帳號詳情對話框與設定頁的視覺結果；本輪只做了 Node 層的解析與 SSR 標記比對。升級後請在 Windows 實機確認語言切換與 `Trans` 內的程式碼標記顯示。

### 38. CodeQL `rust/unsafe-deserialization` 三筆告警分流（#33–#35，2026-11-21）

三筆都在 2026-11-20 出現，觸發的 commit 只改了工具檔。原因已查證是 CodeQL 版本更新：Rust 分析 `2176768000`（`1ece0165`，CodeQL 2.27.4，28 條規則）結果 0；分析 `2216637364`（`eab1c41b`，CodeQL 2.27.5，29 條規則）起結果 3。被標的三行自 `123a6ad2`（2026-09-27）起未變，上游 `lbjlaq/Antigravity-Manager` `9b6dfc10` 有相同寫法（`claude.rs:897`、`openai.rs:2251`、`openai.rs:4471`）。SARIF 的 source 全部是 `server.rs` 的路由註冊（`:600`、`:604`、`:608`、`:611`、`:614`、`:629`），也就是 axum `Json<Value>` 抽取的客戶端請求本文；沒有一條來自上游回應。

| 告警 | 位置 | 資料流 | 判定 | 處理 |
| --- | --- | --- | --- | --- |
| #35 | `src-tauri/src/proxy/handlers/claude.rs:541` | `/v1/messages`（`server.rs:629`）→ `handle_messages` 的 `Json(body): Json<Value>`（`claude.rs:490`）→ `serde_json::from_value::<ClaudeRequest>(body.clone())` | 誤報 | GitHub dismiss（false positive） |
| #33 | `src-tauri/src/proxy/handlers/openai.rs:1880` | `/v1/chat/completions`（`server.rs:600`）→ `handle_chat_completions` 的 `Json(mut body)`（`openai.rs:1791`）→ `from_value::<OpenAIRequest>(body)` | 誤報 | GitHub dismiss（false positive） |
| #34 | `src-tauri/src/proxy/handlers/openai.rs:3803` | `/v1/completions`、`/v1/responses`、`/responses`、`/responses/compact`（`server.rs:604–614`）→ `handle_completions` 的 `Json(mut body)`（`openai.rs:3111`）→ `from_value::<OpenAIRequest>(body)` | 誤報 | GitHub dismiss（false positive） |

**為什麼是誤報**（CWE-502 的風險是攻擊者選擇要建構的型別或觸發 gadget；這三處都不成立）：

1. **目標是固定型別。** `ClaudeRequest`（`mappers/claude/models.rs:7-8`）與 `OpenAIRequest`（`mappers/openai/models.rs:6-7`）都是 `#[derive(Deserialize)]`，兩個檔案沒有 `deserialize_with` 或手寫 `impl Deserialize`。serde 不會依輸入選型別，也沒有反序列化時執行的程式碼。
2. **輸入在被標的那一行之前已經解析並設限。** `from_value` 的輸入是已經解析好的 `serde_json::Value`，不是原始位元組。axum 0.7.9 的 `Json::from_bytes` 用 `serde_json::Deserializer::from_slice`（`axum-0.7.9/src/json.rs:158`），保留 serde_json 預設的巢狀深度上限 128（`serde_json-1.0.151/src/de.rs:63`）。`src-tauri/src` 沒有呼叫 `disable_recursion_limit`。依賴圖裡的 `unbounded_depth` feature 只來自 build 期的 `cargo_metadata`，而且只開放這個函式，不改預設值。
3. **大小有上限，但記憶體用量是本文的數十倍（2026-11-22 更正）。** `DefaultBodyLimit::max(max_body_size)` 套在全部路由；預設 100 MB，可由 `ABV_MAX_BODY_SIZE` 調整。原文寫「`from_value` 的成本與已解析的 `Value` 成正比，沒有放大」，這句不成立：`serde_json::Value` 的節點遠大於它對應的本文位元組，量測見第 40 節（10 MB 數字陣列解析成 `Value` 佔 576 MB，57.6 倍）；修正前監控中介層先完整解析一次只為取 `model`，Claude handler 再 `clone` 兩次。WebSocket 路徑（`GET /v1/responses`）不受 `DefaultBodyLimit` 管，當時用的是 tungstenite 預設的 64 MiB。這是 CWE-400／CWE-770（資源耗盡），不是本節判定的 CWE-502；已在第 40 節處理。
4. **誰能送到這裡（2026-11-22 更正）。** 預設只綁 `127.0.0.1`（`config.rs:975`、`:1012-1018`）。原文寫「proxy 路由經 `auth_middleware`」，容易讀成有認證把關，實際上預設沒有：`auth_mode` 預設 `Auto`，LAN 存取關閉時等同 `Off`（`security.rs:25-33`），`auth_middleware` 在 `Off` 時全部放行（`auth.rs:187-211`）。加上當時 CORS 是 `allow_origin(Any)`，使用者瀏覽的任何網頁都能對 `http://127.0.0.1:8045` 送出請求並讀回應；WebSocket 升級沒有 `Origin` 檢查。回送位址擋得住別台機器，擋不住本機瀏覽器裡的網頁。已在第 40 節處理。

**刻意不改**：100 MB 上限是 fork 與上游一致的既有設計，用於帶圖片與長上下文的請求。把它調低會改變功能，也不是這條規則要的修正。若要收緊，應另立項目並先量測實際請求大小。

**處理**：三筆以 `dismissed_reason=false positive` dismiss，附上本節的 file:line 證據；ROADMAP 近期表的分流列刪除。沒有改程式碼，所以沒有新增測試。

**更正（2026-11-22）**：誤報判定只對 CWE-502（反序列化 gadget／由輸入選型別）成立，維持 dismiss。第 3、4 點原本的「沒有放大」與「loopback＋auth」兩個說法是錯的，已改寫如上；三筆告警的 dismiss 說明也同步改掉這兩句（狀態仍為 dismissed）。對應的強化在第 40 節。

### 39. 上游 v5.0.4 正式版審查：commit `0144b0f2..9b6dfc10`（188 筆）、PR #3902–#4016、Issue #3900–#4013（2026-11-21）

來源：`git fetch upstream`、`git log 0144b0f2..v5.0.4`（188 筆，156 筆非 merge；`v5.0.4` = `upstream/main` = `9b6dfc107df6076f114ad2bb516ba54c69aea784`，2026-11-20 發布）、`gh pr list`／`gh issue list --search "created:>=2026-11-09"`（PR 51 筆、Issue 65 筆）、`gh pr diff`、`gh issue view`。

**涵蓋範圍（誠實說明）**：這一輪不是逐筆逐行審查。逐筆讀過 diff 並對照 fork 原始碼的是下表「個別判定」的項目（安全／憑證／網路端點／Windows 相關，共 17 筆 commit 與對應 PR／Issue）。其餘以兩種客觀訊號分組判定：(1) 每筆 commit 動到的 `src-tauri/src` 檔案在 fork HEAD 是否存在（156 筆中：65 筆所動 Rust 檔全部存在、37 筆部分不存在、5 筆全部不存在、49 筆沒動 Rust），(2) commit 標題與 PR 描述所屬的功能類別。分組判定的項目若之後要移植，必須重新逐筆讀 diff，不能把本節當成已審查完畢的證據。

**diff 全文掃描（拒收準則）**：對 `git diff 0144b0f2 v5.0.4` 新增行掃 `eval(`、`new Function(`、`child_process`、長度 ≥200 的 base64 片段、新增的 URL 主機：沒有 eval／動態程式碼、沒有長 base64。新增主機只有 Google 官方 API（`cloudcode-pa`、`daily-cloudcode-pa`、`oauth2`、`accounts.google.com`）、`github.com`／`api.github.com`／`raw.githubusercontent.com`（Termux 安裝腳本），以及兩個 Google 表單連結（`forms.gle` 短網址、`docs.google.com/forms`，見下表 `f877c95d`）。`Command::new("security")` 只出現在 macOS keychain 測試護欄（`c27353bb`），Windows 不編譯。

#### 個別判定

| 項目 | 判定 | 實際 delta、fork 對照與後續 |
| --- | --- | --- |
| `9bc35068`（PR #3996，Issue #3993） | **adopted（fork commit `b45bc176`）** | Windows 從輕量模式還原主視窗時 UI 凍結：window-state plugin 在 `on_window_ready`（`WebviewWindow::build` 期間）就 `restore_state`，`SetWindowPos` 同步回派 `WM_WINDOWPOSCHANGED`，重入仍被持有的 Tauri 非可重入 RwLock。fork 有同一缺陷：`lib.rs` 沒有 `skip_initial_state`，`lightweight.rs` 在 build 後同步 `restore_state`，`tray.rs` 的選單 `show`、左鍵點擊與 `single_instance` 回呼都在 UI 執行緒內直接呼叫 `exit_lightweight_mode`。移植：`skip_initial_state("main")`；在 `setup` 與 `ensure_main_window` 於 build 後還原；Windows 上這些路徑一律經 `defer_on_main_thread`（工作執行緒→`run_on_main_thread`）排入事件迴圈。fork 的托盤沒有上游的 mini 視窗分支，只移植對應的三條路徑。先紅後綠：`tools/check_lightweight_window.test.mjs` 新增四項原始碼層檢查（plugin 跳過 main 初始還原、setup 延後還原、`ensure_main_window` 不在回呼內還原、托盤與單例回呼不直接呼叫 `exit_lightweight_mode`），修改前 4 項紅、修改後 7/7 綠。`tauri-plugin-window-state` 2.4.1 已有 `skip_initial_state`（registry 原始碼 `lib.rs:369`）。**未驗證**：Rust 沒有在本機編譯；凍結本身沒有實機重現，請維護者在 Windows 實機切換輕量模式後由托盤還原一次。 |
| `90241980` 的 `src-tauri/src/utils/fs.rs` 部分（Issue #3881） | **adopted（fork commit `90b99031`，測試時序修正見其後一筆 commit）** | `write_atomic`（帳號索引、帳號檔、設定檔都經過它）遇到 `MoveFileExW` 的 `ERROR_ACCESS_DENIED`(5)／`ERROR_SHARING_VIOLATION`(32) 直接失敗；防毒、索引器或同時讀取者短暫鎖檔就會讓存檔失敗。移植為對這兩個錯誤碼最多重試 5 次、5→80 ms 退避（合計 155 ms），其他錯誤照舊立即失敗並刪除暫存檔。先紅後綠：新增兩項 Windows 測試（以 `share_mode(0)` 獨占開啟目標檔模擬鎖），40 ms 後釋放的鎖在修改前以 os error 5 失敗、修改後成功；永不釋放的鎖仍在 2 秒內失敗、保留舊內容、不留 `.tmp.` 檔。以 `#[path]` 引入原檔的獨立 crate 執行（4/4 綠）。首版測試在連跑 11 次中失敗一次：暫時鎖測試以固定 40 ms 釋放、殘留檢查立即執行，會與重試時窗及防毒掃描競爭；後續 commit `45683ff2` 改為持鎖執行緒以 channel 回報已持鎖後 20 ms 釋放、殘留檢查最多輪詢 500 ms，之後連跑 30 次全綠，獨立覆核 80 次未重現。同 commit 的 pedal 模式前端（`usePedalModeStore.ts`、`Layout.tsx`）fork 沒有，不移植。 |
| `f4a83aca` 的 `build.rs`（Common-Controls 6.0 清單） | not-applicable（fork 已修） | fork `build.rs` 已用 `CARGO_CFG_TARGET_OS`／`CARGO_CFG_TARGET_ENV` 判斷目標平台並以 `cargo:rustc-link-arg` 加入清單相依，涵蓋 lib 單元測試執行檔；上游寫法用 `#[cfg(target_os)]` 判斷的是建置主機，fork 版本較正確。同 commit 其餘為上游 pipeline 測試對齊，fork 沒有對應元件。 |
| `066cbedd`／`e08311aa`（PR #3978，Issue #3974） | defer | 在 OAuth 授權網址加 `https://www.googleapis.com/auth/aicode` scope，解 AGY CLI 1.5.x 的「Sign-in update needed」。這會擴大使用者授與的權限；fork `modules/oauth.rs:338-342` 目前是 `cloud-platform`、`userinfo.email`、`userinfo.profile`、`cclog`、`experimentsandconfigs`。觸發條件：維護者在 Windows 實機遇到「Sign-in update needed」或 1.5.x 功能被拒；屆時先確認 Google 官方客戶端確實要求此 scope 再移植，並附上游的 scope 測試。Issue #3974 仍 open。 |
| `6dca685c`（Antigravity IDE 無感熱切號與條款聲明免彈窗） | **reject** | 切號時直接寫 IDE 狀態資料庫 `ItemTable` 的 `agy.onboarding.lastLoginUsername`／`lastLoginIsGcpTos`、`jetski.onboarding.*`，目的是讓 IDE 不再顯示「Security Notice & Data Use」條款確認卡。這是替使用者靜默確認條款與資料使用聲明，不採用；fork 的切號流程維持讓 IDE 自行顯示。 |
| `f877c95d`、`fe5bdd5c`、`b71d046a`（403 一鍵恢復與申訴表單，Issue #3995、PR #4010） | reject（申訴連結）／defer（恢復流程） | 在沒有驗證網址的 `TOS_VIOLATION` 403 時，前後端都寫死 `https://forms.gle/hGzM9MEUv2azZsrb9` 短網址當「Google 官方申訴表單」。短網址的實際目的地無法從程式碼驗證，fork 不寫死；上游測試 fixture 另有 `docs.google.com/forms/...` 也只是上游錯誤訊息樣本。位置 403 防鎖死與一鍵清除 403 依賴上游的帳號狀態模型（`fc45775c`、`9850f750` 系列），併入既有 ROADMAP「403 治理」列。 |
| `7d2e3382`（PR #3959，Issue #3956）、`de4ced1c`（PR #3949） | defer | 調整 Hub 版本與 User-Agent 指紋（2.32.1／CL 1021296516）並把平坦請求本文包成官方信封，宣稱可避免上游 TOS 封號。這是模仿官方客戶端的網路指紋，判斷依據只有上游的經驗；fork 沒有 `pipeline/official_alignment_tests.rs`，`hub_version.rs` 的版本對齊邏輯不同。不在沒有證據的情況下改出站指紋；觸發條件：維護者帳號出現與 #3956 相同的封號模式。`de4ced1c` 同時新增 `gemini-pro-orchestrator-g1-pro` 模型，隨模型目錄整批處理。 |
| `508c86a6`（PR #3988，Issue #3987） | defer | 上游前提是推理端點已移除 Prod、且 `EndpointHealthTracker` 會把 Prod 排到 Sandbox 前面，導致額度在 100%／0% 跳動。fork 的推理端點仍含 Prod（`upstream/client.rs:74` 三個），`modules/quota.rs:7-18` 是固定順序 Sandbox→Daily→Prod，Prod 只在最後備援。前提不成立；觸發條件：fork 使用者回報額度在 100%／0% 間跳動。 |
| `886e4469`（PR #3989） | not-applicable | 上游把缺少 `remainingFraction` 的 `quotaInfo` 從「未知」改成 0。fork `modules/quota.rs:389-392` 本來就 `unwrap_or(0)`，已耗盡模型不會顯示 100%。 |
| `c27353bb`、`df89c603`、`5429245c`（ACP 整合與 macOS keychain） | defer（維持 §34 對 PR #3844 的監看） | `security` 指令只在 macOS 測試護欄使用；ACP 切號依賴上游 `integration.rs` 的 ACP 路徑，fork 沒有。 |
| `104cea6f`、`76696070`（Termux Android ARM64） | reject | README 新增 `curl -sSL https://raw.githubusercontent.com/.../install-termux.sh \| bash` 安裝方式與 Android release 資產。fork 只支援 Windows 原生，且不採用遠端腳本直管執行的安裝方式。 |
| `70f95cd6`、`b463b45b`（Docker HEALTHCHECK 與 tini） | defer | fork 保留 `docker/` 但沒有在 Windows 驗證容器；觸發條件：有人用 fork 的 Docker 映像回報容器假死 503。 |
| PR #3926（closed，未合併）／Issue #3911 | not-applicable | OpenAIChat 串流 EOF 前沒沖刷尾端緩衝。改的是 `pipeline/stream_lifecycle.rs`，fork 沒有；fork `mappers/openai/streaming.rs:376-386` 已在 EOF 沖刷剩餘緩衝（`[FIX #1732]`）。 |
| Issue #3985（open，副螢幕切換視窗座標錯亂） | monitored | 與 window-state 還原有關，但無重現步驟與修正；`9bc35068` 移植後還原時機改變，維護者有多螢幕時順便確認。 |

#### 分組判定

| 群組 | 筆數（約） | 判定 | 理由與後續 |
| --- | --- | --- | --- |
| 版本號與 changelog（`chore(release)` beta.0–beta.19、v5.0.4；`docs(changelog)`；merge commit） | 31 commit、PR #3950／#3957／#3966、#4016（已合併至 beta，5.0.4-beta.20 版本號，只改版本與 changelog） | reject | fork 獨立維護版本號與繁中日誌（同 §35 對 #3890、#3891 的處理）。 |
| 配額調度、熔斷、CacheFirst 黏性、終態與重試（`d4a4632a`、`9838da8e`、`b93fbd25`、`e7a4dbfc`、`c2ab3ecd`、`89f7d995`、`ca41e5df`、`49ea6861`、`32eb0785`、`3439f2af`、`04151263`、`2126854c`、`c0a45649`、`c9d8eb94`、`a65b64e5`、`ad583086` 等；PR #3906、#3935、#3942、#3943） | 約 25 | defer（併入 ROADMAP 中期表「評估上游配額調度、首字預算、熔斷解耦與 403 治理」列） | 多數依賴 fork 沒有的 `qos_guardian.rs`、`pipeline/rotation.rs`、`pipeline/terminal.rs`、`pipeline/stream_lifecycle.rs`、`pipeline/qos.rs`（§35 已 grep 確認）。該列觸發條件已因 v5.0.4 發布成立，仍需逐筆移植。 |
| 帳號狀態、403／封禁判定、測活與背景刷新（`03c83b10`、`32735f92`、`2677d8c6`、`8232798c`、`fb32517a`、`1fcfe4af`、`3010f9e8`、`a079bdf9`、`fc45775c`、`9850f750`、`f6d5ef1f`、`e454cd80`、`99a3c5f5`、`6e95f47d`、`2e98e47f`、`d4a17cf3`、`8fc9c59a`；PR #3964、#4010） | 約 18 | defer（同上列與「整批審上游 v5.0.3 之後的 defer 項目」列） | 互相依賴的系列修正，建立在上游重寫的帳號狀態優先級模型上，單筆移植會與 fork 現有語意衝突。`6e95f47d`「升級正式出站報文」改出站格式，同 `7d2e3382` 的指紋理由一併延後。Issue #4009（批量預熱有封號疑慮）列入這一列評估。 |
| 提示詞淨化與 WAF 偽 429 規則（`ca3b11e0`、`c5546457`、`b8eca358`、`59388d45`、`34fcc204`、`fb987bde`、`57e84c1f`、`e4597542`、`d455ddc5`、`d2593dd5`、`676eb8ce`、`499e719e`、`a5496f7d`、`cbf4fc46`–`2b57ece9`、`acf6557c`、`ffd7eb38`、`64bf9e8d`；PR #3902、#3905、#3913、#3967、#3986；Issue #3901、#3904、#3908、#3912、#3914、#3915、#3940、#3965、#3969、#3972、#3975、#3981–#3983） | 約 30 | defer | 針對特定客戶端提示詞的字面規則（OpenCode、Pi agent、WorkBuddy、DSH、Codex）與「隱匿式系統提示側載」，上游預設開啟改寫（`34fcc204`）。fork 的 `prompt_sanitizer.rs` 沒有上游的分軌架構（§35 #3889）。這類規則會改寫使用者送出的內容，需要個別評估；觸發條件：fork 使用者回報同類偽 429，或維護者決定同步上游淨化器。 |
| 模型目錄與 Gemini 4（`4e615c5c`、`718a7059`、`ba6e7326`、`ac7fcf33`、`f715fb96`、`de4ced1c` 模型部分、`7906be09`、`17bb4a22`、`9a95310b`、`c80a21ff`；PR #3933、#3936、#3938、#3992、#4005、#4007；Issue #3900、#3922、#3930、#3932、#3937、#3971、#3984、#3991、#3997、#4006、#4008） | 約 20 | defer（併入「整批審上游 v5.0.3 之後的 defer 項目」列） | 新模型與思考等級依賴上游動態目錄（`official_models.json`、`variant_mapping`）；fork 等維護者帳號實際可用新模型時一起評估（同 §35 對 #3896 的處理）。 |
| 串流與協定修正（`ef2ee1bd`、`0edbb497`、`64218311`、`90f3a8c6`、`edbfabce`、`f0839ff8`、`098a2032`、`5bdc2678`／`72e43d5e`、`0c2110bf`、`5742aebf`／`0f165ce0`；PR #3944、#3945、#3953–#3955、#3980；Issue #3951、#3952、#3961、#3979） | 約 14 | defer（`ef2ee1bd`／`0edbb497`／`64218311` 已在 ROADMAP 配額調度列，其餘併入整批 defer 列） | fork 有對應的 mapper 檔，但修正多建立在 `stream_lifecycle`、`context_blocks`、`auto_heal` 等 fork 沒有的元件；`: ping` 心跳（#3952）在 fork 的 Gemini 串流路徑是否存在需另查（fork 的 `: ping` 只出現在 Claude 與 OpenAI mapper）。 |
| 前端 UI（帳號操作膠囊按鈕、標籤編輯、模型族優先級、token 統計分組、Neon 配額 UI、預熱確認；`8c468d67`–`a0de7019`、`c8b233d6`、`dc64fd25`、`5ec6f056`、`95b9ca4c`、`b31ecf6c`、`8c8f0818`、`36c10b7a`、`65131677` 等；PR #3963、#4011） | 約 20 | defer（併入整批 defer 列） | 功能性 UI，與 fork 的 zh-TW 單語系及帳號頁差異大，沒有缺陷修正。`4b0b3a58` 為上游計畫文件，reject。 |
| GCP PAYGO 與專案 ID（`ec4ba1a8`／`9ec2c4b4`，PR #3970，Issue #3960） | 2 | defer（併入整批 defer 列的 GCP 專案管理 #3823） | 新增付費層級轉發，fork 沒有使用者需求。 |
| 治理（`07bc3476` CODEOWNERS） | 1 | reject | 同 §35 #3888。 |
| CI（`3c3f2ba6`、`ee9a352a`，macOS universal） | 2 | not-applicable | fork 不發 macOS universal 包。 |
| 其他 Issue（#3903、#3907、#3910、#3917、#3918、#3919、#3920、#3929、#3931、#3934、#3947、#3948、#3956、#3962、#3968、#3973、#3990、#3994、#3995、#3998、#3999、#4000–#4004、#4012、#4013） | 31 | reject／monitored | 封號求助、使用問題、討論與公告（#3947、#3948、#3962、#3968、#4003、#4013）無程式變更：reject。#3917（WSL）與 fork 的 Windows 原生定位無關：reject。#3973（Homebrew）not-applicable。仍 open 且與已延後列相關者（#3910、#3990、#3995、#4004、#4012）monitored，跟隨對應 ROADMAP 列；#4014（open PR，修 #4012 的 `thinkingBudget=-1`）同。#4015（open PR，token 快取命中率溢位）monitored。 |

**水位**：`reviewed_release` v5.0.3 → v5.0.4，`reviewed_through` `0144b0f2` → `9b6dfc10`，`reviewed_pr_through` 3899 → 4016，`reviewed_issue_through` 3897 → 4013，`reviewed_date` 2026-11-21。commit 軸推到 v5.0.4 是因為 188 筆都已有上表的判定；其中標「defer」的群組沒有逐行審查，移植前要重讀 diff。

**本機驗證**：`node --test tools/check_lightweight_window.test.mjs` 7/7；`fs.rs` 獨立 harness 4/4（連跑 30 次）；`rustfmt --check` 通過（三個改動的 Rust 檔與 `fs.rs`）；完整 crate 仍無法在本機編譯（缺 cmake／NASM，同 §35），`lib.rs`、`lightweight.rs`、`tray.rs` 的改動沒有經過型別檢查，要推送後由 CI 的 `Check Rust Code` 驗證。

### 40. 本機代理的跨來源濫用與記憶體耗盡強化（2026-11-22）

來源：2026-11-22 一份以攻擊者視角做的獨立覆核。動手前逐條對照原始碼重新查證，全部成立：

| 發現 | 查證（修正前的 `783fa470`） |
| --- | --- |
| 預設不需憑證 | `auth_mode` 預設 `Auto`（`proxy/config.rs:370-374`）；LAN 存取關閉時 `effective_auth_mode()` 回 `Off`（`proxy/security.rs:25-33`）；`auth_middleware` 在 `Off` 時直接 `next.run`（`middleware/auth.rs:187-211`），`OPTIONS` 一律放行（`auth.rs:177`）。 |
| 任何來源都能讀回應 | `cors_layer()` 是 `allow_origin(Any)`＋`allow_headers(Any)`（`middleware/cors.rs:7-18`）。 |
| WebSocket 沒有來源檢查 | `GET /v1/responses`（`server.rs:609`）→ `handle_responses_websocket`（`handlers/openai.rs:6235`）直接 `ws.on_upgrade`；WebSocket 握手不受 CORS 管。 |
| 本文被重複整份解析與複製 | `middleware/monitor.rs:810` 為了取 `model` 把整個本文解析成 `Value`；handler 再解析一次；`handlers/claude.rs:510`、`:541` 各 `clone` 一次。上限註解寫 50MB、實際 100MB（`server.rs:986-990`）。 |
| WebSocket 訊息大小沒設定 | `ws.on_upgrade` 前沒有 `max_message_size`／`max_frame_size`，用 tungstenite 0.24 預設（訊息 64 MiB、frame 16 MiB），與 `ABV_MAX_BODY_SIZE` 無關。 |
| 沒有併發上限 | proxy 路由沒有任何限制同時處理中本文總量的層；代理與 Tauri 主行程同一個行程。 |

**威脅模型**：使用者瀏覽的任一網頁。瀏覽器會先送出請求再套用 CORS，所以「簡單請求」（例如 `Content-Type: text/plain` 的 POST）不需要預檢就會被處理、扣使用者的帳號額度；CORS 是 `Any` 時回應還讀得到。WebSocket 完全不受 CORS 管。

**修法**

1. **來源檢查（HTTP 與 WebSocket）**：新模組 `src-tauri/src/proxy/middleware/origin.rs`。`origin_guard_middleware`（`:169`）掛在 proxy 路由、`auth` 之外（`server.rs:696-699`）：有效認證模式為 `Off` 且請求帶 `Origin` 時，來源必須是回送位址或桌面應用自己的來源，否則回 403 `origin_not_allowed`。沒有 `Origin` 的請求（Claude Code、Codex、curl、SDK）照舊通過。WebSocket 升級在這一層還是一般 GET，同一個檢查就涵蓋。認證開啟時這一層不動作，憑證才是閘門。
   - 允許的來源（`is_local_app_origin`，`origin.rs:72`）：`http(s)://localhost`、`*.localhost`、`127.0.0.0/8`、`[::1]`（任意埠），以及 `tauri://localhost`。桌面前端的實際來源查自 `src-tauri/tauri.conf.json`：沒有設 `useHttpsScheme`，所以 Windows 是 `http://tauri.localhost`、macOS／Linux 是 `tauri://localhost`、`tauri dev` 是 `http://localhost:1420`（`build.devUrl`）；三者都在允許範圍。另外，桌面前端的 CSP 是 `connect-src ipc: http://ipc.localhost`，本來就不會用 HTTP 打 8045，走的是 IPC。
   - `null`（沙箱 iframe、`data:`、本機檔案）一律拒絕，因為任何網頁都做得出這個值。多個 `Origin` 標頭必須全部可信。
   - 例外出口：環境變數 `ABV_ALLOWED_ORIGINS`（逗號分隔的完整來源，精確比對；`*` 與 `null` 會被忽略）。
2. **CORS 改成允許清單**：`cors_layer(security)`（`middleware/cors.rs:24`）改用 `AllowOrigin::predicate`。認證開啟時任何來源都允許（行為同前；回應標頭由 `*` 變成回顯請求的來源，對不帶憑證的 CORS 等效）；認證關閉時只允許上面的來源，所以其他來源過不了預檢也讀不到回應。管理 API（`/api/...`）永遠需要憑證，CORS 維持任何來源。
3. **拿掉多餘的整份複製**
   - 監控：新模組 `middleware/model_peek.rs`，`top_level_model`（`:106`）用串流方式只讀頂層 `model` 字串，其餘就地略過；`monitor.rs:812` 改呼叫它。
   - Claude：`handlers/claude.rs:512` 由 `body.clone()` 改成移動（`let original_body = body;`），`:543` 由 `from_value(body.clone())` 改成 `Deserialize::deserialize(&original_body)`。`Value` 由三份變一份。
   - OpenAI：`handlers/openai.rs:1880` 與 `:3803` 本來就是 `from_value(body)`（移動，不是複製）；`:3111`–`:3803` 之間只有 `existing_input.clone()`（`:3209`、`:3215`，Responses 要存回 session 的 input，功能需要），沒有整份本文的複製，所以沒改。
4. **WebSocket 大小上限**：`handlers/openai.rs:6240-6244` 以 `limit_websocket_messages`（`middleware/body_budget.rs:39`）把 `max_message_size` 與 `max_frame_size` 都設成 `max_request_body_bytes()`（`ABV_MAX_BODY_SIZE`，預設 100 MB），與 HTTP 同一個數字。
5. **同時處理中的大本文總量上限**：`middleware/body_budget.rs` 的 `body_budget_middleware`（`:138`）掛在 `auth` 與 `monitor` 之間（`server.rs:686-689`；monitor 是第一個讀本文的層，所以排隊中的請求只佔一條連線、不佔緩衝）。依 `Content-Length` 計費，小於 1 MiB 不計；總量預設等於單一請求上限（100 MB，可用 `ABV_MAX_INFLIGHT_BODY_BYTES` 調整），也就是同時只處理一個最大本文，或加總不超過它的多個較小本文；等超過 60 秒回 503＋`Retry-After`。沒有 `Content-Length`（chunked）的本文不知道大小，以單一請求上限的四分之一計（全額計費會讓固定用 chunked 上傳的客戶端一次只能跑一個請求），所以 chunked 本文最多同時四個，各自仍受單一請求上限限制。
6. **註解**：`server.rs` 原本「默认 50MB」的註解已隨那段程式移除；讀取處改為 `max_request_body_bytes()`（`server.rs:596-597`），註解寫 100MB。

**測試（全部在 CI 的 `Test whole lib` 內）**

- `proxy::middleware::origin::tests::task_*` 7 筆：允許／拒絕的來源表（含 `localhost.evil.example`、`127.0.0.1.evil.example`、`null`、`http://localhost@evil.example` 等相似字串）；認證關閉時惡意來源的 HTTP POST 回 403 且沒有 `Access-Control-Allow-Origin`、預檢不給過；沒有 `Origin` 通過；`tauri://localhost`、`http://tauri.localhost`、`http://localhost:1420` 通過；認證開啟時跨來源行為不變；**真實 TCP 握手**的 WebSocket 升級：惡意來源 403，沒有 `Origin` 與 Tauri 來源 101。
- `proxy::middleware::cors::tests::task_open_proxy_does_not_expose_responses_to_other_origins`；`middleware/internal.rs` 兩筆既有 CORS 測試改為期待回顯的來源（原本期待 `*`）。
- `proxy::middleware::model_peek::tests::task_*` 2 筆：29 種輸入（重複鍵、巢狀 `model`、非字串、非物件、壞 JSON、尾端雜訊）逐一與原本的完整解析結果比對。
- `proxy::handlers::claude::borrowed_body_parse_tests::task_typed_request_from_borrowed_body_equals_parse_of_a_clone`：借用解析與複製後解析的結果與錯誤訊息逐一相同（錯誤訊息會回給客戶端）。
- `proxy::middleware::body_budget::tests::task_*` 6 筆：計費規則；8 個 8 MB 請求對 20 MB 預算，同時處理量不超過預算（對照組：預算夠大時 64 MB 全部同時進行）；預算用完時小請求不排隊、大請求逾時回 503、釋放後恢復；WebSocket 超過上限的 frame 只送標頭就被拒絕，20 MiB frame 在 32 MiB 上限下通過（證明生效的是設定值，不是 tungstenite 的 16 MiB 預設）。

**先紅後綠**：本機無法編譯完整 crate（`boring-sys2` 缺 cmake／NASM，同第 35 節），所以用獨立 crate 以 `#[path]` 引入 repo 的原檔（`security.rs`、`middleware/origin.rs`、`cors.rs`、`body_budget.rs`、`model_peek.rs`、`mappers/claude/models.rs`），依賴版本取自 repo 的 `Cargo.lock`（axum 0.7.9、tower-http 0.5.2、tungstenite 0.24.0）。把三處改回修正前的行為（來源檢查不擋、CORS 一律允許、WebSocket 不設上限）時 4 筆紅：`left: Some("https://evil.example") right: None`、`left: 200 right: 403`、`got "HTTP/1.1 101 Switching Protocols"`、`left: [] right: [Err(())]`；原檔 19 筆全綠。`server.rs`、`monitor.rs`、`claude.rs`、`openai.rs`、`internal.rs` 的改動本機沒有編譯過，以 CI 為準。

**量測**（同一個獨立 crate，release 建置，計數配置器，本文 10 MB）：

| 步驟 | 修正前 | 修正後 |
| --- | --- | --- |
| 監控取 `model`（本文是 10 MB 數字陣列） | 峰值多 576.0 MB（本文的 57.6 倍） | 多 1 byte（只有 `model` 字串） |
| Claude handler 由已解析的本文建出型別化請求（本文是大量小 content block） | 在已解析本文之上再多 362.9 MB（36.3 倍） | 再多 191.8 MB（19.2 倍，就是型別化請求本身） |

axum 抽取出的那一份 `Value`（上例 175.6 MB）不在這次修改範圍。所以單一請求的峰值仍是本文的數十倍；這次拿掉的是重複的部分，併發總量則由第 5 點限制。量測的是配置器層的位元組數，不是整個應用在真實請求下的常駐記憶體；沒有對執行中的應用做端對端量測。

**刻意的 fork 差異**：上游 `9b6dfc10` 仍是 `allow_origin(Any)`、沒有來源檢查。已記入 `FORK.md` 差異表。

**行為改變（升級須知）**：認證關閉時，從非回送來源的網頁（例如別的網域上的網頁版聊天介面、`Origin: null` 的本機 HTML、來源是自訂 scheme 的瀏覽器擴充功能或桌面應用）呼叫代理會得到 403。解法是開啟 API key 認證（開啟後任何來源帶 key 都可用，與之前相同），或把來源列進 `ABV_ALLOWED_ORIGINS`。

**沒做，已列入 `ROADMAP.md` 中期表**：監控仍把整份本文複製成字串存進請求日誌（上限 100 MB）；WebSocket 訊息不計入併發預算；預算在回應標頭送出時釋放，串流回應期間不再佔用；沒有檢查 `Host` 標頭（DNS rebinding 下的同源 GET 讀得到 `/v1/models` 這類不耗額度的唯讀端點，POST 與 WebSocket 因為一定帶 `Origin` 已被擋）。

修復 commit：`8c75f37f`（2026-11-22）。

### 41. 2026-12-19 Windows 切號與上游 v5.0.5 至 v5.0.7

**本 fork 修復紀錄**　2026-12-19，`ec3631bb7239340d19597bd2bf806984afb7e375`（以下採用項目）。同步修正舊 Windows 憑證先刪再寫的失敗風險，並讓 Gemini 兩處開關判斷一致，避免用戶端的 `thinking_budget: -1` 被固定預算覆蓋。Windows 本機通過 37 項 Rust 測試、格式檢查、Clippy（有警告）及完整門禁。尚未用真實 Desktop 帳號驗收。

正式版範圍 `9b6dfc10..811ab836`，共 201 筆。下表依決定列出各非合併提交，合併提交隨其內容處理。另從 `8416c064` 取出兩項 beta 修正，不把整個 beta 計入正式版水位。上游提交號僅用於追溯。

- 採用 #4315（`62a381cf`，含 #4280 的格式處理）。更新既有 Windows 統一憑證，保留未知欄位及 JSON／Base64 格式，寫後回讀。標記存在且版本 ≥ 2.40 或未知時，缺憑證即停止。測試使用記憶體替身。
- 採用 #4285（`4c42e12d`）的 Classic 完整重啟。fork 原本僅 IDE 熱切換，補上回歸測試。關閉前驗證統一憑證，退出後再寫以免舊程序覆蓋。
- 不採用跨 WSL 寫入。#4251 的隔離僅適用檔案，#4315 仍要求 agy 更新共用系統憑證。

| 決定與理由 | 上游提交 |
|---|---|
| 採用 #4014，保留動態思考並尊重明確關閉 | `217b78b1` |
| 採用 #4089 的連線快取上限，沿用 fork 的跨租戶隔離 | `bc85bba2` |
| 採用 #4182、#4183，補表單標籤與檢視狀態 | `61f6f5ff`、`83c5116b` |
| 部分採用 #4251，Windows agy 寫專屬檔，不跨 WSL 散布憑證 | `d013b91d` |
| 已有更嚴格行為，Classic 一律完整重啟 | `cfbb4b08` |
| 不採用，保留 fork 的版本、簽章、CI、文件、繁中介面與發行渠道，不加贊助或 Pages | `5eee1564`、`84b9f2ea`、`7c866526`、`67a24784`、`14d1b4cb`、`b3e0a418`、`811ab836`、`28c64889`、`c6e10444`、`7cc18658`、`3b09ad65`、`13da850d`、`07c74381`、`9f68a4a6`、`6bc1b900`、`5a21764d`、`250bd4aa`、`06e99876`、`dd99f59b`、`225ce6bf`、`14883851`、`68336e6c`、`3a02aa28`、`b612258b`、`a11d41f6`、`205f5780`、`63b28cdb`、`64d5336a`、`8db116ef`、`c4468142`、`a042a972`、`8ede4f95`、`dba8d9ae`、`1bab85c7`、`e3c1f38b`、`4a102cc6`、`cc8ee548`、`f66d9097`、`b5a9822a`、`74937de1`、`c339d742`、`bef1b5d0` |
| 不採用，Windows 原生版不擴大到 WSL、macOS 鑰匙圈或 Unix 工作控制 | `cd791f70`、`1fcb1c8f`、`0f970544`、`577f63f6`、`2b23c7a4`、`b57ba43d`、`8e468cae`、`eb3efe38`、`bb0c7fa3`、`418052be`、`12fb00a8`、`c77c3d2f`、`42b28016` |
| 延後，須另驗本 fork 的 OAuth 回呼、檔案權限、來源檢查及遮罩，不能直接取代 §36、§40 | `060e0bf8`、`143fc3b3`、`98ba15fb`、`70d98684`、`f1edf5ee`、`a9a46a2d`、`19cece96`、`14c8f2d5`、`ba28e6da`、`4b1cd56b` |
| 延後，涉及上游模型目錄、帳號狀態、封禁探測或配額排序，需獨立回歸資料 | `f52097df`、`582d04ba`、`e0431140`、`1e3f8940`、`69ce4b0e`、`2e31ed83`、`8278182a`、`1d429343`、`0720e1d4`、`399ad199`、`4deb60b6`、`68aa0517`、`3e2c7c72`、`caee1cc9`、`8f763348`、`2ba614db`、`c24a0adf`、`bce5db8a`、`8d611dbc`、`ff31bf53`、`5b3f3bb0`、`79042f8f` |
| 延後，變更代理或管理端介面、權限與設定，需 GUI 及無介面模式一起驗收 | `ff3ebc6e`、`ee109234`、`3204d3fc`、`6992812e`、`b137d3a2`、`4653fa4d`、`27c06e81`、`13399831`、`3f83cee8`、`c45b3e59`、`e40190de`、`9977e399`、`8974caff`、`bcc3b43c`、`8a23eab2`、`33c3a47f`、`6dfb9bce`、`aae8ed6c`、`5ff0eb6f` |
| 延後，需另測跨協定串流、提示轉換、工具與重試，保留現行管線 | `02597b4f`、`c8e4b218`、`f4585590`、`96e09593`、`9f9f9a3f`、`d8108764`、`8be18d3b`、`4c8cfc8c`、`8603cab7`、`21ab25b8`、`49f644a5`、`04829f7f`、`6b3ade2e`、`af3235ba`、`4ee0527a`、`54e5ac70`、`145eb8dd`、`3b58a28f`、`5cebe45a`、`b878385f`、`5d93c66d`、`13a59f7f`、`cb38a0fe` |
| 延後，統計分桶與監控顯示需用相同歷史資料校對 | `6fdb43dc`、`a12c38bd`、`e279cdb3`、`64bcfdb9`、`5aeee2c6` |
| 延後，需獨立驗收桌面視窗、安裝路徑、程序偵測與資料寫入，不自動接受條款或增寫 Hub 憑證 | `c38dfce8`、`e9c3078a`、`546f6d31`、`bcc98fc1`、`d511122d`、`d4ad6076`、`09e83abc`、`66168ceb`、`61140708`、`17bc4a8e`、`e171ddd9`、`48f0a380`、`2b7d5f6a`、`57751baf`、`cd73cbf0` |
| 延後，需與 fork 的帳號頁、元件版本及繁中翻譯一併驗收 | `9fc9954a`、`c7785c27`、`f2e73281`、`49154f30`、`87e6ae1e`、`66319613`、`28ca2244`、`8ec5fe42`、`c35d187d`、`bb8b92cb`、`bf96b301`、`794faf8c`、`b36384dc`、`d1685f59` |

**PR 與 issue 分流**（依上游清單標題及正式版歸屬，非逐件重現）。PR #4016 之後 221 筆，issue #4013 之後 101 筆。已入正式版者以上表為準。其餘按下列範圍處理，未把未合併提案視為已修復。

- PR 切號、快取及無障礙相關，採用範圍見上文：#4028、#4041、#4089、#4182、#4183、#4251、#4280、#4285、#4315。
- PR 其餘項目依正式版表決定；不在正式版且非指定切號修正者先監看，等正式版或 fork 重現：#4017、#4021、#4023、#4025、#4027、#4034、#4035、#4036、#4037、#4038、#4039、#4040、#4042、#4045、#4046、#4047、#4050、#4051、#4052、#4053、#4056、#4059、#4060、#4062、#4065、#4066、#4067、#4068、#4069、#4070、#4072、#4074、#4075、#4076、#4079、#4080、#4081、#4085、#4086、#4087、#4088、#4090、#4091、#4092、#4094、#4095、#4096、#4097、#4099、#4100、#4101、#4105、#4109、#4110、#4111、#4112、#4114、#4116、#4119、#4120、#4122、#4123、#4124、#4125、#4126、#4127、#4128、#4129、#4131、#4132、#4133、#4134、#4135、#4136、#4138、#4139、#4140、#4142、#4143、#4144、#4145、#4146、#4148、#4150、#4151、#4152、#4153、#4154、#4156、#4158、#4159、#4161、#4162、#4163、#4167、#4168、#4169、#4170、#4172、#4175、#4176、#4179、#4181、#4184、#4187、#4188、#4189、#4190、#4191、#4192、#4194、#4196、#4197、#4198、#4199、#4202、#4203、#4204、#4205、#4208、#4209、#4210、#4211、#4212、#4213、#4214、#4215、#4216、#4217、#4218、#4219、#4220、#4221、#4222、#4225、#4227、#4228、#4229、#4230、#4232、#4233、#4235、#4237、#4241、#4243、#4244、#4246、#4247、#4248、#4249、#4253、#4254、#4255、#4259、#4260、#4262、#4265、#4266、#4267、#4268、#4273、#4274、#4275、#4277、#4278、#4282、#4284、#4288、#4289、#4290、#4291、#4292、#4293、#4294、#4295、#4296、#4298、#4299、#4300、#4301、#4302、#4304、#4305、#4306、#4307、#4308、#4309、#4310、#4311、#4313、#4314、#4316、#4317、#4318、#4320、#4321、#4322、#4323、#4324、#4325、#4326、#4327、#4328、#4329、#4336、#4337、#4338、#4339、#4340、#4342、#4344、#4347。
- Issue 切號、快取及無障礙相關，採用範圍見上文：#4026、#4054、#4240、#4269、#4283、#4312、#4346。
- Issue 其餘項目依正式版表決定；不在正式版且非指定切號修正者先監看，等正式版或 fork 重現：#4018、#4019、#4020、#4022、#4024、#4029、#4030、#4031、#4032、#4033、#4043、#4044、#4048、#4049、#4055、#4057、#4058、#4061、#4063、#4064、#4071、#4073、#4077、#4083、#4084、#4093、#4098、#4103、#4104、#4106、#4107、#4108、#4113、#4118、#4121、#4130、#4137、#4141、#4147、#4149、#4155、#4157、#4160、#4164、#4165、#4166、#4171、#4173、#4174、#4177、#4178、#4180、#4185、#4186、#4193、#4195、#4200、#4201、#4206、#4224、#4226、#4231、#4234、#4236、#4238、#4239、#4242、#4245、#4250、#4252、#4256、#4257、#4258、#4261、#4263、#4264、#4270、#4271、#4272、#4276、#4279、#4281、#4297、#4303、#4319、#4330、#4331、#4332、#4333、#4334、#4335、#4341、#4343、#4345。

### 42. 2026-12-25 上游 v5.0.8

**本 fork 修復紀錄**　2026-12-25，與本節同一個提交。正式版範圍 `811ab836..0d7ccaf6`，非合併提交 146 筆，依標題、改動檔案與本 fork 現況分流，未逐件重現。上游提交號僅用於追溯。

採用六項：

- `a43389b7`（#4304）：沒有明確開啟除錯記錄時，不把請求內容寫到磁碟。
- `c4f86c26`：沒有新記錄時不重建日誌資料庫，保留期清理只掃索引。
- `e17d92e2`（#4292）：同步 OpenCode 設定時，`null` 的模型與選項欄位先補成空物件。
- `f58cabdc`（#4347）：代理網址裡的帳號密碼先做百分號解碼再送出。本 fork 另抽成 `decode_url_credential` 並補測試。
- `b1cbdc29`（#4300）：帳號索引檔開頭同時有 BOM 與空白時仍能讀取，不會遺失目前選定的帳號。
- `de09dd59`（#4229）：代理啟動成功才儲存「自動啟動」。

| 決定與理由 | 上游提交 |
|---|---|
| 已於 §41 採用（#4315、#4285） | `ebd71b50`、`744fd6ff`、`4c42e12d` |
| 不採用：發版、文件、贊助、上游測試與 CI、純格式 | `0d7ccaf6`、`1e606de7`、`8c2cf7ab`、`05724a84`、`452e2d8b`、`8416c064`、`4e466a76`、`768b1eef`、`b394a312`、`dc71f49e`、`3e833856`、`a580f544`、`cf6f1ec5`、`385df34f`、`b0819e83`、`f34d129c`、`0794b7a1`、`4fbaa6af`、`0b8721ca`、`ba89a5b5`、`3e9d2f79`、`843ea437`、`846575ad`、`b4b261da`、`98f65112`、`bbfa8320`、`1da31035`、`9397cc1d`、`c174ed81`、`84db87cc`、`a2044ff4`、`41d02946`、`54099104`、`4e47b0c1`、`6cb2240d`、`8aa26388`、`7c0f1aae`、`20640ed4`、`8bb4bf42`、`73a7b018` |
| 不採用：macOS、Linux 或跨 WSL 的行為，本 fork 只維護 Windows | `d44996e0`、`01eee044`、`e394d33d`、`d9405cdc`、`5d4bc252`、`960a2587`、`edd1fd18`、`a5a6cbf7`、`4359439b`、`aa67e475` |
| 延後：除錯檔案的格式、清理與用量介面是一整組功能，需與 fork 的記錄設定一起驗收；更新通道判斷同理 | `a8429587`、`4e4e12de`、`5c9ca230`、`526cea07`、`be5efb41`、`f19d71e5`、`77db64c4`、`7a354f46`、`5d3e90f2`、`00d44a3e`、`ea46023a`、`b75b9505` |
| 延後：統計重構與圖表，需用相同歷史資料校對 | `a1d30048`、`d966b65a`、`e1682f4e`、`0a1ae455`、`94e1ec11`、`8a97e22a`、`d9418b71`、`a84360c9`、`72213371` |
| 延後：自動切號與命令列工具偵測，會關閉或啟動使用者的程式，需真機驗收 | `23d75e19`、`2a7d8c32`、`c1ba8bb4`、`82c04e6a`、`ce84399f`、`d254c63c`、`9220da31`、`f8230f13` |
| 延後：介面、翻譯與無障礙標籤，需與 fork 的繁中介面一起驗收 | `75d997ef`、`47909e2b`、`875786f7`、`9fa28a9d`、`22ab04d2`、`8ab9443e`、`1382b900`、`c0efcba6`、`934d4130`、`1127fd3d`、`b8b1b274`、`7db56b78`、`43ebac09`、`4f2bebe3`、`3fc2ae99`、`09992681`、`acb11dd7`、`c9b8b953` |
| 延後：配額、封禁判斷、模型目錄與預熱，需真實帳號資料回歸；其中 Helium 路由與 `a2528bf7`、`d3e6afba` 與 fork 現行程式衝突 | `570ff65b`、`1d8eba27`、`cc46f79b`、`c81a4df2`、`401c191e`、`b20e010b`、`9832f8a5`、`d3e6afba`、`1420d573`、`559b4da0`、`a2528bf7`、`0c9cfe3a`、`861ef037`、`24352fda`、`7f7ba8da`、`fc490fce`、`e047a093`、`1666de7a`、`5af7e75d`、`2a678b62`、`f06007c2`、`2a7ec834`、`82a5507e`、`5695e0b9`、`3d14878a`、`c5b4b22e`、`4067e1bf`、`13603655` |
| 延後：代理串流、請求格式、連線池與設定寫入，需跨協定測試；`afe4c336`、`92117a92`、`1bbd5130` 與 fork 現行程式衝突 | `afe4c336`、`867b16c8`、`92117a92`、`3b05af0d`、`1301e057`、`e7a749f2`、`ae6ee7c9`、`ba167f87`、`1bbd5130`、`5dd2d3cd`、`0416e636`、`1b3348d6` |

**PR 與 issue 分流**（v5.0.8 發布前開啟者）

- PR #4348、#4349、#4352、#4353、#4355、#4359 隨正式版表的決定處理；#4350 是未合併的授權流程改動，不採用。
- Issue #4361（5.0.7 經典版切號無效）：本 fork 已在 §41 採用 #4315。#4354 的 Windows 憑證前綴錯誤：本 fork 缺憑證就停止、不重建，沒有這個問題。
- Issue #4351 僅 macOS；#4356、#4358、#4360 是功能提案；#4357 隨延後的配額項目處理。
- #4362 之後的項目在 v5.0.8 之後開啟，留到下一個正式版（`ticket_cutoff: release`）。

**額外修正：單元測試會改到開發者的正式資料**

- 起因：許多測試結束時呼叫 `remove_var("ABV_DATA_DIR")`，之後開資料庫的測試就退回真正的 `~/.antigravity_tools`。本機跑完整測試後，正式的 `user_tokens.db` 多出測試權杖、`thinking_store.db` 多出測試紀錄，`security.db` 的黑名單、白名單與存取紀錄被測試的清理程式清空。12-19 起的幾次本機測試也留下同樣的測試權杖。
- 修正：測試版的 `data_home_dir()` 改用每次執行各自獨立的暫存資料夾，預設資料夾與位置指標都從這裡推導。正式版行為不變。
- 驗證：新增 `unit_tests_never_fall_back_to_the_real_home`；完整測試前後比對正式資料夾的檔案大小與時間，沒有變動。
- 完整測試 1096 項通過 1095 項。`test_scenario_performance_impact` 要求每次檢查低於 5 毫秒，本機量到 15.6 毫秒；相關程式本次沒有修改，`4dda470c` 的 CI 通過這一項。

**本機可以編譯完整 crate**：先前各節寫的「本機缺 cmake／NASM」已不成立。需要三樣：Visual Studio Build Tools 內附的 cmake、NASM，以及 `LIBCLANG_PATH` 指到 `libclang.dll`（可用 `pip install libclang` 裝在獨立虛擬環境取得）。

### 43. 2026-12-25 額度顯示與實際不符

**本 fork 修復紀錄**　2026-12-25，與本節同一個提交。維護者回報帳號剩餘額度不符，實機對照後修正。

| 問題 | 原因 | 修正 |
|---|---|---|
| PRO 帳號顯示 Gemini 5 小時剩 95%、每週剩 63%，實際是 0% 與 45% | 2026-12-21 起，雲端 `retrieveUserQuotaSummary` 對 PRO 帳號不再回傳「Gemini Models」這一組；`update_quota` 一直沿用最後一次的舊值 | 缺這一組時，改向本機已登入同一帳號的官方 Antigravity 讀取（`modules/local_quota.rs`）。讀不到就不顯示，不再沿用舊值；仍在等重置的耗盡額度例外，因為熔斷判斷要用 |
| 系統匣選單的 Gemini High、Claude 固定顯示 0% | 寫死已下架的模型名稱 | 改列各額度組的 5 小時與每週剩餘 |
| 儀表板的 Gemini 可用配額顯示 0% | 只找 Pro 模型，帳號清單已沒有 | 找不到時改用 Flash，兩者共用同一組額度 |
| 沒釘選的繪圖模型一定會出現；目前帳號卡片與迷你視窗不理會釘選設定 | `ensurePinnedImageSelector` 強制補上；兩個畫面各自寫死類別 | 移除強制補上，兩個畫面都照釘選清單顯示。預設改為 Helium、Neon、Carbon、Claude Opus 5.5 與 3.8 Flash |

- 對照測試：同一個 PRO 帳號，分別更換用戶端版本與 `X-Aicode-Account-Track: consumer` 標頭，四種組合都不回傳 Gemini 組，因此不是上游 `cc46f79b`（#4357）的問題。上游改用官方 Hub 的識別字串；本 fork 維持先前決定（`c7293de1`、`250559d9`），不冒充官方用戶端。
- 限制：只有官方 Antigravity 開著、而且登入同一個帳號時，才補得到 PRO 的 Gemini 額度。
- `proto3` 省略零值時按 0 處理，做法參考上游 `8d611dbc`（#4048）的 `parse_quota_summary_bucket`。
- `getModelDisplayName` 已無人使用，連同四項早已失敗的測試一起移除。
- 驗證：完整後端測試 1100 項通過 1099 項，未過的 `test_scenario_performance_impact` 與第 42 節記錄的本機速度限制相同。`live_app_reports_the_gemini_group` 對執行中的官方 Antigravity 實測讀到每週與 5 小時兩個數值（預設略過，需手動執行）。
- v5.0.3 補修：安裝 5.0.2 後實機核對，儀表板「Claude 可用配額」顯示 0%，但三個免費帳號的 Claude 額度組都是 100%。原因是免費帳號的模型清單沒有 Claude，`get5hQuota` 只看模型清單。改為先讀額度組的 5 小時桶，再讀模型，最後讀每週桶；讀取函式與 `BestAccounts` 共用（`getGroupWindowPercentage`）。免費帳號實際能否呼叫 Claude 未測試，數字以雲端回報為準。
- v5.0.4 補修：維護者在 Antigravity 內換到免費帳號後，儀表板已跟著換，迷你視窗仍顯示先前的 PRO 帳號（實機看到），系統匣選單是同樣寫法。兩者原本讀 `current_account_id`，它只在本工具切換帳號時更新。改用儀表板既有的實際登入偵測（`detect_active_clients_status`），偵測不到才退回紀錄。
- v5.0.5 補修：安裝 5.0.4 後，畫面一致顯示 PRO 帳號，但執行中的 Antigravity 回報登入的是免費帳號，也正因免費帳號額度用完而收到 429。`detect_active_clients_status` 只讀系統憑證或紀錄，與執行中的程式不同步；為何不同步沒有查出。新增 `active_clients_status`，先問執行中的程式（`local_quota::signed_in_email`），問不到才用原本的偵測；儀表板、迷你視窗、系統匣與管理 API 都改用它。
- v5.0.6 更正：維護者確認免費帳號沒有 Claude 額度。v5.0.3、v5.0.4 把雲端回報的「Claude and GPT models」100% 當成可用額度是錯的；免費帳號的模型清單本來就沒有 Claude。改在後端存檔前移除這種額度組（`drop_unusable_third_party`），所有畫面一起生效；儀表板平均不計入沒有該類額度的帳號。
- v5.0.7 補修：讀出實際的系統匣選單後發現它停在舊資料（免費帳號顯示 Gemini 70%、Claude/GPT 100%，存檔是 23% 且沒有 Claude 額度組）。更新全部帳號的路徑只發出 `accounts://refreshed`，沒有重畫選單；系統匣改為監聽這個事件，管理 API 與預熱完成後的更新也補發同一事件。
- v5.0.8 補修：維護者回報兩個免費帳號顯示 1%，但 Antigravity 已不能用。雲端回報 `gemini-weekly` 剩 0.0117 與 0.0115，同時 Antigravity 紀錄 429「Individual quota reached」，重置時間與該帳號的每週重置一致。改在存檔前把低於 1.5% 的每週額度視為 0；門檻只依這兩個帳號的數值訂定，Google 沒有公布。之後其中一個帳號又降到 0.0051，極小的請求可能仍會放行。5 小時額度沒有觀察到同樣情形，不處理。

### 44. 2026-12-27 比對上游四個安全修正

逐項對照上游 #4039、#4065、#4086、#4091 與本 fork 現行程式。修了三項，與本節同一個提交：

| 問題 | 後果 | 修正 |
|---|---|---|
| `/auth/callback` 不核對 `state`（#4039） | 不需要登入的位址。任何網頁都能把瀏覽器導過來，替使用者加進別人的帳號 | 只接受本程式發起、`state` 相符的登入，每次登入只能用一次；不相符時不影響進行中的登入。錯誤頁的文字一律跳脫 |
| 來源 IP 直接採信 `X-Forwarded-For`、`X-Real-IP`（#4065） | 區網用戶端自填標頭就能躲過黑名單、冒充白名單，紀錄也會寫錯 | 只有連線來自本機（反向代理或通道在同一台）時採信；監控紀錄改用同一套判斷 |
| 圖片、音訊、影片來源可填本機路徑（#4065） | 開放區網或通道時，遠端用戶端能叫代理讀這台電腦的檔案再送往上游 | 只有直接來自本機、沒有轉送標頭的請求可以；其他一律拒絕，WebSocket 沿用連線當下的判斷 |

行為改變：反向代理架在**另一台**電腦時，看到的會是那台代理的 IP，不再是原始用戶端的。

已有防護或不採用：

- 靜態副檔名繞過驗證（#4039）：本 fork 沒有這條放行規則。
- 網址中的 `?key=` 遮罩（#4039）：已有 `redact_query_secret`。
- `/api` 套用 IP 名單（#4065）：管理介面一律要密碼，加上名單可能把自己鎖在外面，不採用。
- 固定時間比對金鑰（#4065）：要能從網路時間差猜出金鑰，本機與區網用途不成立，不採用。
- 移除 `http_api`（#4086）：本 fork 用它做本機帳號切換，預設關閉。檔案權限部分只對 Unix 有效。
- 命令列設定寫入與引號處理（#4091）：主要是 WSL 與 Unix shell；要改寫使用者的設定檔，等實際遇到寫壞再採用。

### 45. 2026-12-28 配額、首包與 v5.0.3 後暫緩項目覆核

基底 `a7a9b66d7`。感謝 [lbjlaq/Antigravity-Manager](https://github.com/lbjlaq/Antigravity-Manager) 與各 PR 作者。依 [CC BY-NC-SA 4.0](LICENSE) 保留原授權，沿用 §29–35 的來源連結。以下把適用邏輯改寫到本 fork 的現有管線，未整批移植帳號調度或另建一套串流生命週期。提交 `fdd14c60`、`ffeb4a22b2`。不變動發行版審查水位。

| 來源 | Windows 決定與重查條件 |
| --- | --- |
| #3812、#3814 | Claude／GPT 缺少 `remainingFraction` 時略過該筆，保留明確的 0 和 Gemini 的既有規則。維持預設 15 分鐘刷新，待有過期比例與額外流量的量測再調整。 |
| #3817、#3821、#3775、`7227d249` | Claude、OpenAI 三處與 Gemini 的首包等待共用 45 秒上限。迴圈沿用同一截止時間，心跳不能重置。逾時記為 504，其他串流失敗保留 502 路徑。不改 HTTP 建連及後續閒置時間，也不引入整套重放與監測。 |
| #3845、#3838、#3840、#3852、#3879 | 關閉熔斷時仍記錄明確的 `QuotaExhausted`，暫時限流不套用。合成案例只驗證現有過濾器排除已試帳號。帳號排序、跨模型重置與自動輪換沿用現況，待有同一請求誤選帳號的匿名案例再改。 |
| #3866、#3867 | 只折入工具呼叫與回執間的純文字 model／assistant 輪，保留順序。思考、媒體、其他呼叫及附加欄位均不移動。 |
| #3863、#3869、#3875 | 沿用現有驗證鎖。配額查詢成功或未知探測不解除已確認的封鎖，健康探測仍須具權威性。離線回歸涵蓋並行寫入及手動停用。 |
| #3865、#3873、#3853、#3872、#3871 | 不另做封鎖分類與啟動全量刷新。通知層已有 `z-[100]`，帳號工具列為 `z-10`。若實機仍有遮擋，先確認父層堆疊再改樣式。 |
| #3805、#3868、#3820 | 現有 OAuth 回呼比對 state，保留失配即拒絕的做法。不新增失敗時自動切換憑證，也不擅改開機時的視窗偏好。 |
| #3830、#3864、#3787、#3860 | 保留既有影像對應和模型門禁。未證明多圖計費與日誌遮罩等價，待有不含個資的多圖計數及遮罩案例再移植。不全面開放 256K。 |
| #3823、#3761、#3800 | 跳過需付費的雲端或新供應商整合，不模擬額外客戶端識別。 |
| #3765、#3773、#3774、#3767、`aeb64597` | 尚無 Windows 快取瓶頸、上傳或生圖逾時樣本。保留 SQLite 快取、請求層時限與空圖處理，依實測再決定是否引入上游特例。 |

Windows 離線驗證使用 Visual Studio 隨附 CMake、NASM 和暫存 libclang。`cargo clippy --offline --locked --all-targets --all-features` 通過，仍有既有警告。`cargo test --offline --locked --lib` 分批執行配額、首包、折疊與熔斷 8 項和帳號狀態 8 項，均通過。移除未使用的方法後再編譯並跑首包測試通過。`tools/dev_check.ps1` 通過，含前端建置與 7 項視窗復原回歸。完整 lib 由 Windows CI 執行。未使用真實帳號、付費服務或實機切號。

### 46. 2026-12-30 Windows 前端離線驗收

- `dea1a93d` 初驗確認前端能建置。`fd5d8535` 新增離線操作測試，`4690c1a57e` 加入五頁、帳號詳情、設定寫入和網路隔離檢查。第一次開發檢查缺少本機依賴；用鎖檔補齊後 `pwsh -NoProfile -File tools/dev_check.ps1 -Quick` 通過。
- 以正式建置的 `dist` 在無頭 Chrome 執行 `python tools/check_frontend_offline_ui.py`，12 項斷言通過。涵蓋儀表板、帳號、設定、代理與監控頁；合成帳號詳情能顯示 `Thinking Budget: 4096`（見 §37）。中、英、日切換、深淺主題、設定寫入順序和 GitHub 圖示均符合預期。
- 只讀取打包的靜態資源，所有模擬資料皆在獨立瀏覽器環境中提供。未處理的請求、頁面及主控台錯誤均為 0。反例以測試網頁發出跨來源請求、未知 API 與帳號刪除請求，三者全部遭阻擋且腳本回傳 1。
- `2a051bc5fb` 以兩份合成的舊格式 SQLite 檔驗證 SQLite 相容性。原始八欄 `request_logs` 的兩筆日誌在兩次啟動後仍可查明細，各有一筆成功及失敗。用量原始表和每小時統計表補上快取欄位後，舊資料的快取量為 0，總量保持 18。追加一筆後，依模型與依小時查詢的總計同為 27，快取量均為 2。
- Windows 在 `src-tauri` 執行 `cargo test --locked --lib legacy_database_keeps_ -- --test-threads=1`，2 項通過。另通過 `cargo fmt -- --check` 與 `cargo clippy --locked --all-targets --all-features`。測試沿用 `TestDataDir`，以單執行緒隔離資料目錄。
- 沒有開啟使用者的資料庫或連接帳號服務，合成檔只涵蓋上述兩種已知格式。原生 WebView2 的補測見 §47。

### 47. 2026-12-30 Windows WebView2 五頁版面與操作

測試基底 `6fb373ae44`。將同一份前端正式建置輸出載入隱藏的 Windows WebView2 159.0.4402.78。臨時測試程式使用 `src-tauri/Cargo.lock` 對應的 Wry 0.55.1 與 Tao 0.35.3，透過自訂通訊協定提供本機靜態檔與合成回應。未啟動帳號服務、開啟除錯連接埠或載入使用者設定檔。

- 以 CSS 像素量測，視區為 1440 × 940。儀表板、帳號、設定、代理和監控頁的 `main` 均為 1440 × 840，文件水平溢出量皆為 0。監控頁成功讀取合成日誌。
- 帳號詳情顯示 `Thinking Budget: 4096`，關於頁的 GitHub 圖示有可見尺寸。合成設定共寫入六次，依序為繁中淺色、英文淺色、英文深色、英文淺色、日文淺色及繁中淺色。
- 暫存設定檔已清除。這次量測涵蓋單一視區的 DOM 尺寸與互動。完整桌面程式的像素呈現、托盤喚回首幀、聚焦和三秒保底仍需目視驗收。

### 48. 2026-12-30 Windows 的 Classic、IDE 與語言服務行程

`69781c2af4` 增加 Windows 限定的行程選取測試。三組父子行程分別模擬 Classic、IDE 和無關程式，各有一個語言服務。測試以暫存設定檔運作，僅用這六個行程的快照，逐組確認執行檔名稱與父子關係。兩種目標都精確選中一個主程式和對應的語言服務，另一版本與無關程式均未入選。

初次只複製測試執行檔，Windows 載入器在進入測試前回傳 `0xc0000139`。補上對應的 `.exe.manifest` 後，Common Controls v6 可正常載入。測試結束時以檔案通知子行程結束，檢查每個子行程正常退出及暫存目錄可移除。異常清理僅操作直接建立的子行程控制代碼，讀到的 PID 只用於辨識。

Windows 開發檢查通過，含 104 項上游檢查工具測試與 7 項視窗回歸。Rust 格式、指定的 Windows 行程測試及全部目標與功能的 Clippy 均通過，編譯器仍有既有警告。這次測試未呼叫正式程式的關閉或重啟功能。實際的 Classic、IDE、未儲存視窗及語言服務重啟情形仍列在路線圖。

本機操作限於已隔離且已存檔的測試實例。這次無法確認兩項條件，因此未關閉 Classic、IDE 或重啟語言服務。

### 49. 2026-12-30 本機帳號切換服務

維護者確認日常使用需要[本機帳號切換 API](docs/LOCAL_ACCOUNT_API.md)，待有隔離測試帳號再驗收。服務只綁定回送位址，本機程式仍可免憑證切號並引發桌面程式重啟。維持預設關閉，本輪未更動設定、啟用服務或切換帳號。

先前 `eb2a4617` 的 11 項 API 測試和 5 項設定測試通過。實機仍需在隔離環境核對切換後的帳號、桌面狀態與派工方接入，步驟保留在[路線圖](ROADMAP.md)。
