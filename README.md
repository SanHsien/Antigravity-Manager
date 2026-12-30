# Antigravity Tools 🚀
> 專業級 AI 帳號管理與協議代理系統 (v5.0.9)

<div align="center">
  <img src="public/icon.png" width="100" height="100" alt="Antigravity Tools Logo">
  <h3>Antigravity Tools</h3>
  <p>Windows 原生 AI 帳號管理與多帳號矩陣排程控制檯</p>

  <p>
    <a href="https://github.com/SanHsien/Antigravity-Manager/releases">
      <img src="https://img.shields.io/github/v/release/SanHsien/Antigravity-Manager?color=blue&style=flat-square" alt="GitHub release">
    </a>
    <a href="https://github.com/SanHsien/Antigravity-Manager">
      <img src="https://img.shields.io/badge/Version-5.0.9-blue?style=flat-square" alt="Version">
    </a>
    <img src="https://img.shields.io/badge/Frontend-React-61DAFB?style=flat-square" alt="React">
    <img src="https://img.shields.io/badge/License-CC--BY--NC--SA--4.0-lightgrey?style=flat-square" alt="License">
  </p>

  <p>
    <a href="#-核心功能">核心功能</a> • 
    <a href="#-介面導覽">介面導覽</a> • 
    <a href="#-技術架構">技術架構</a> • 
    <a href="#-安裝指南">安裝指南</a> • 
    <a href="#-快速接入">快速接入</a>
  </p>

  <p>
    <strong>繁體中文</strong> | 
    <a href="./README_EN.md">English</a>
  </p>
</div>

---

**Antigravity Tools** 是一個專為開發者和 AI 愛好者設計的全功能桌面應用。它將多帳號管理、協議轉換和智慧請求排程完美結合，為您提供一個穩定、極速且成本低廉的 **本地 AI 中轉站**。

透過本應用，您可以將常見的 Web 端 Session (Google/Anthropic) 轉化為標準化的 API 介面，消除不同廠商間的協議鴻溝。

## 🌟 深度功能解析 (Detailed Features)

### 1. 🎛️ 智慧帳號儀表盤 (Smart Dashboard)
*   **全域性實時監控**: 一眼洞察所有帳號的健康狀況，包括 Gemini Pro、Gemini Flash、Claude 以及 Gemini 繪圖的 **平均剩餘配額**。
*   **最佳帳號推薦 (Smart Recommendation)**: 系統會根據當前所有帳號的配額冗餘度，實時演算法篩選並推薦“最佳帳號”，支援 **一鍵切換**。
*   **活躍帳號快照**: 直觀顯示當前活躍帳號的具體配額百分比及最後同步時間。

### 2. 🔐 強大的帳號管家 (Account Management)
*   **OAuth 2.0 授權（自動/手動）**: 新增帳號時會提前生成可複製的授權連結，支援在任意瀏覽器完成授權；回撥成功後應用會自動完成並儲存（必要時可點選“我已授權，繼續”手動收尾）。
*   **多維度匯入**: 支援單條 Token 錄入、JSON 批次匯入（如來自其他工具的備份），以及從 V1 舊版本資料庫自動熱遷移。
*   **閘道器級檢視**: 支援“列表”與“網格”雙檢視切換。提供 403 封禁檢測，自動標註並跳過權限異常的帳號。

### 3. 🔌 協議轉換與中繼 (API Proxy)
*   **全協議適配 (Multi-Sink)**:
    *   **OpenAI 格式**: 提供 `/v1/chat/completions` 端點，相容 99% 的現有 AI 應用。
    *   **Anthropic 格式**: 提供原生 `/v1/messages` 介面，支援 **Claude Code CLI** 的全功能（如思思維鏈、系統提示詞）。
    *   **Gemini 格式**: 支援 Google 官方 SDK 直接呼叫。
*   **智慧狀態自愈**: 當請求遇到 `429 (Too Many Requests)` 或 `401 (Expire)` 時，後端會毫秒級觸發 **自動重試與靜默輪換**，確保業務不中斷。

### 4. 🔀 模型路由中心 (Model Router)
*   **系列化對映**: 您可以將複雜的原始模型 ID 歸類到“規格家族”（如將所有 GPT-4 請求統一路由到 `gemini-3-pro-high`）。
*   **專家級重定向**: 支援自定義正規表示式級模型對映，精準控制每一個請求的落地模型。
*   **智慧分級路由 (Tiered Routing)**: [新] 系統根據帳號型別（Ultra/Pro/Free）和配額重置頻率自動優先順序排序，優先消耗高速重置帳號，確保高頻呼叫下的服務穩定性。
*   **後臺任務靜默降級**: [新] 自動識別 Claude CLI 等工具生成的後臺請求（如標題生成），智慧重定向至 Flash 模型，保護高階模型配額不被浪費。

### 5. 🎨 多模態與 Imagen 3 支援
*   **高階畫質控制**: 支援透過 OpenAI `size` (如 `1024x1024`, `16:9`) 引數自動對映到 Imagen 3 的相應規格。
*   **超強 Body 支援**: 後端支援高達 **100MB** (可配置) 的 Payload，處理 4K 高畫質圖識別綽綽有餘。

## 📸 介面導覽 (GUI Overview)

| | |
| :---: | :---: |
| ![儀表盤 - 全域性配額監控與一鍵切換](docs/images/dashboard-light.png) <br> 儀表盤 | ![帳號列表 - 高密度配額展示與 403 智慧標註](docs/images/accounts-light.png) <br> 帳號列表 |
| ![關於頁面 - 關於 Antigravity Tools](docs/images/about-dark.png) <br> 關於頁面 | ![API 反代 - 服務控制](docs/images/v3/proxy-settings.png) <br> API 反代 |
| ![系統設定 - 通用配置](docs/images/settings-dark.png) <br> 系統設定 | |

### 💡 使用案例 (Usage Examples)

| | |
| :---: | :---: |
| ![Claude Code 聯網搜尋 - 結構化來源與引文顯示](docs/images/usage/claude-code-search.png) <br> Claude Code 聯網搜尋 | ![Cherry Studio 深度整合 - 原生回顯搜尋引文與來源連結](docs/images/usage/cherry-studio-citations.png) <br> Cherry Studio 深度整合 |
| ![Imagen 3 高階繪圖 - 完美還原 Prompt 意境與細節](docs/images/usage/image-gen-nebula.png) <br> Imagen 3 高階繪圖 | ![Kilo Code 接入 - 多帳號極速輪換與模型穿透](docs/images/usage/kilo-code-integration.png) <br> Kilo Code 接入 |

## 🏗️ 技術架構 (Architecture)

```mermaid
graph TD
    Client([外部應用: Claude Code/NextChat]) -->|OpenAI/Anthropic| Gateway[Antigravity Axum Server]
    Gateway --> Middleware[中介軟體: 鑑權/限流/日誌]
    Middleware --> Router[Model Router: ID 對映]
    Router --> Dispatcher[帳號分發器: 輪詢/權重]
    Dispatcher --> Mapper[協議轉換器: Request Mapper]
    Mapper --> Upstream[上游請求: Google/Anthropic API]
    Upstream --> ResponseMapper[響應轉換器: Response Mapper]
    ResponseMapper --> Client
```

##  安裝指南 (Installation)

### 選項 A: 終端安裝 (推薦)

**Windows (PowerShell):**
```powershell
irm https://raw.githubusercontent.com/SanHsien/Antigravity-Manager/main/install.ps1 | iex
```

### 選項 B: 手動下載
前往 [GitHub Releases](https://github.com/SanHsien/Antigravity-Manager/releases) 下載 Windows 安裝包：
*   **Windows**: `.exe` (NSIS 安裝包) 或 `.msi`


## 🔌 快速接入示例

### 🔐 OAuth 授權流程（新增帳號）
1. 開啟“Accounts / 帳號” → “新增帳號” → “OAuth”。
2. 彈窗會在點選按鈕前預生成授權連結；點選連結即可複製到系統剪貼簿，然後用你希望的瀏覽器開啟並完成授權。
3. 授權完成後瀏覽器會開啟本地回撥頁並顯示“✅ 授權成功!”。
4. 應用會自動繼續完成授權並儲存帳號；如未自動完成，可點選“我已授權，繼續”手動完成。

> 提示：授權連結包含一次性回撥埠，請始終使用彈窗裡生成的最新連結；如果授權時應用未執行或彈窗已關閉，瀏覽器可能會提示 `localhost refused connection`。

### 如何接入 Claude Code CLI?
1.  啟動 Antigravity，並在“API 反代”頁面開啟服務。
2.  在終端執行：
```bash
export ANTHROPIC_API_KEY="sk-antigravity"
export ANTHROPIC_BASE_URL="http://127.0.0.1:8045"
claude
```

### 如何接入 OpenCode?
1.  進入 **API 反代**頁面 → **外部 Providers** → 點選 **OpenCode Sync** 卡片。
2.  點選 **Sync** 按鈕，將自動生成 `~/.config/opencode/opencode.json` 配置檔案：
    - 建立獨立 provider `antigravity-manager`（不覆蓋 google/anthropic 原生配置）
    - 可選：勾選 **Sync accounts** 匯出 `antigravity-accounts.json`（plugin-compatible v3 格式），供 OpenCode 外掛直接匯入
3.  點選 **Clear Config** 可一鍵清除 Manager 配置並清理 legacy 殘留；點選 **Restore** 可從備份恢復。
4.  Windows 使用者路徑為 `C:\Users\<使用者名稱>\.config\opencode\`（與 `~/.config/opencode` 規則一致）。

**快速驗證命令：**
```bash
# 測試 antigravity-manager provider（支援 --variant）
opencode run "test" --model antigravity-manager/claude-sonnet-4-5-thinking --variant high

# 若已安裝 opencode-antigravity-auth 外掛，驗證 google provider 仍可獨立工作
opencode run "test" --model google/antigravity-claude-sonnet-4-5-thinking --variant max
```

### 如何接入 Kilo Code?
1.  **協議選擇**: 建議優先使用 **Gemini 協議**。
2.  **Base URL**: 填寫 `http://127.0.0.1:8045`。
3.  **注意**: 
    - **OpenAI 協議限制**: Kilo Code 在使用 OpenAI 模式時，其請求路徑會疊加產生 `/v1/chat/completions/responses` 這種非標準路徑，導致 Antigravity 返回 404。因此請務必填入 Base URL 後選擇 Gemini 模式。
    - **模型對映**: Kilo Code 中的模型名稱可能與 Antigravity 預設設定不一致，如遇到無法連線，請在“模型對映”頁面設定自定義對映，並檢視**日誌檔案**進行除錯。

### 如何在 Python 中使用?
```python
import openai

client = openai.OpenAI(
    api_key="sk-antigravity",
    base_url="http://127.0.0.1:8045/v1"
)

response = client.chat.completions.create(
    model="gemini-3-flash",
    messages=[{"role": "user", "content": "你好，請自我介紹"}]
)
print(response.choices[0].message.content)
```

### 如何使用圖片生成 (Imagen 3)?

#### 方式一：OpenAI Images API (推薦)
```python
import openai

client = openai.OpenAI(
    api_key="sk-antigravity",
    base_url="http://127.0.0.1:8045/v1"
)

# 生成圖片
response = client.images.generate(
    model="gemini-3-pro-image",
    prompt="一座未來主義風格的城市，賽博朋克，霓虹燈",
    size="1920x1080",      # 支援任意 WIDTHxHEIGHT 格式，自動計算寬高比
    quality="hd",          # "standard" | "hd" | "medium"
    n=1,
    response_format="b64_json"
)

# 儲存圖片
import base64
image_data = base64.b64decode(response.data[0].b64_json)
with open("output.png", "wb") as f:
    f.write(image_data)
```

**支援的引數**：
- **`size`**: 任意 `WIDTHxHEIGHT` 格式（如 `1280x720`, `1024x1024`, `1920x1080`），自動計算並對映到標準寬高比（21:9, 16:9, 9:16, 4:3, 3:4, 1:1）
- **`quality`**: 
  - `"hd"` → 4K 解析度（高質量）
  - `"medium"` → 2K 解析度（中等質量）
  - `"standard"` → 預設解析度（標準質量）
- **`n`**: 生成圖片數量（1-10）
- **`response_format`**: `"b64_json"` 或 `"url"`（Data URI）

<details>
<summary><b>🎨 展開檢視更多圖片呼叫方式與引數對映規則 (Chat API / 模型字尾 / Cherry Studio)</b></summary>

#### 方式二：Chat API + 引數設定 (✨ 新增)

**所有協議**（OpenAI、Claude）的 Chat API 現在都支援直接傳遞 `size` 和 `quality` 引數：

```python
# OpenAI Chat API
response = client.chat.completions.create(
    model="gemini-3-pro-image",
    size="1920x1080",      # ✅ 支援任意 WIDTHxHEIGHT 格式
    quality="hd",          # ✅ "standard" | "hd" | "medium"
    messages=[{"role": "user", "content": "一座未來主義風格的城市"}]
)
```

```bash
# Claude Messages API
curl -X POST http://127.0.0.1:8045/v1/messages \
  -H "Content-Type: application/json" \
  -H "x-api-key: sk-antigravity" \
  -d '{
    "model": "gemini-3-pro-image",
    "size": "1280x720",
    "quality": "hd",
    "messages": [{"role": "user", "content": "一隻可愛的貓咪"}]
  }'
```

**引數優先順序**: `imageSize` 引數 > `quality` 引數 > 模型字尾

**✨ 新增 `imageSize` 引數支援**:

除了 `quality` 引數外，現在還支援直接使用 Gemini 原生的 `imageSize` 引數:

```python
# 使用 imageSize 引數(最高優先順序)
response = client.chat.completions.create(
    model="gemini-3-pro-image",
    size="16:9",           # 寬高比
    imageSize="4K",        # ✨ 直接指定解析度: "1K" | "2K" | "4K"
    messages=[{"role": "user", "content": "一座未來主義風格的城市"}]
)
```

```bash
# Claude Messages API 也支援 imageSize
curl -X POST http://127.0.0.1:8045/v1/messages \
  -H "Content-Type: application/json" \
  -H "x-api-key: sk-antigravity" \
  -d '{
    "model": "gemini-3-pro-image",
    "size": "1280x720",
    "imageSize": "4K",
    "messages": [{"role": "user", "content": "一隻可愛的貓咪"}]
  }'
```

**引數說明**:
- **`imageSize`**: 直接指定解析度 (`"1K"` / `"2K"` / `"4K"`)
- **`quality`**: 透過質量等級推斷解析度 (`"standard"` → 1K, `"medium"` → 2K, `"hd"` → 4K)
- **優先順序**: 如果同時指定 `imageSize` 和 `quality`, 系統會優先使用 `imageSize`

#### 方式三：Chat 介面 + 模型字尾
```python
response = client.chat.completions.create(
    model="gemini-3-pro-image-16-9-4k",  # 格式：gemini-3-pro-image-[比例]-[質量]
    messages=[{"role": "user", "content": "一座未來主義風格的城市"}]
)
```

**模型字尾說明**：
- **寬高比**: `-16-9`, `-9-16`, `-4-3`, `-3-4`, `-21-9`, `-1-1`
- **質量**: `-4k` (4K), `-2k` (2K), 不加字尾（標準）
- **示例**: `gemini-3-pro-image-16-9-4k` → 16:9 比例 + 4K 解析度

#### 方式四：Cherry Studio 等客戶端設定
在支援 OpenAI 協議的客戶端（如 Cherry Studio）中，可以透過**模型設定**頁面配置圖片生成引數：

1. **進入模型設定**：選擇 `gemini-3-pro-image` 模型
2. **配置引數**：
   - **Size (尺寸)**: 輸入任意 `WIDTHxHEIGHT` 格式（如 `1920x1080`, `1024x1024`）
   - **Quality (質量)**: 選擇 `standard` / `hd` / `medium`
   - **Number (數量)**: 設定生成圖片數量（1-10）
3. **傳送請求**：直接在對話方塊中輸入圖片描述即可

**引數對映規則**：
- `size: "1920x1080"` → 自動計算為 `16:9` 寬高比
- `quality: "hd"` → 對映為 `4K` 解析度
- `quality: "medium"` → 對映為 `2K` 解析度

</details>

## 📝 更新日誌

### v5.0.9

- 加入帳號的回呼頁只接受本程式剛發起的登入，且只能用一次；之前任何網頁都可能把別人的帳號加進來（REVIEW 第 44 節）。
- 只有本機的反向代理或通道送來的轉送標頭才採信；區網用戶端不能再自填標頭躲過黑白名單。反向代理架在另一台電腦時，紀錄看到的會是那台的 IP。
- 只有直接來自本機的請求可以用本機路徑當圖片、音訊、影片來源；遠端請求一律拒絕。

### v5.0.2–v5.0.8

- 目前帳號、迷你視窗與系統匣以 Antigravity 實際登入的帳號為準，額度更新後選單一起更新。
- 修正 PRO 帳號的 Gemini 額度停在舊數字、免費帳號誤列 Claude 額度，以及每週額度只剩約 1% 時應顯示 0%。
- 顯示的模型改照「釘選模型」設定，並採用上游 v5.0.8 的六項修正。詳見 [CHANGELOG](CHANGELOG.md)。

### v5.0.1

- 修正 429 延遲、驗證封鎖恢復、Gemini `?key=` 認證與日誌去敏、會話指紋、Claude 工具呼叫與 OpenAI Chat 串流收尾（REVIEW 00.2）。
- 修正 Web 模式設定儲存與熱更新、壞圖 400 自癒（正常圖片也可能被一併省略，詳見 CHANGELOG；REVIEW 00.3–00.4）。
- 加強帳號／模型路徑與工具 schema 邊界、Base64 日誌去敏；代理憑證解密失敗不外送密文；輕量模式重建加入繪製後顯示與 3 秒保底（REVIEW 00.2、25、27）。
- 本機帳號切換 API 預設關閉，僅綁 `127.0.0.1:19527`；啟用後本機程式可列出帳號並切換，設定儲存後須重啟。見 [使用說明](docs/LOCAL_ACCOUNT_API.md)。

各項 fork commit 與限制見 [完整發版說明](CHANGELOG.md)。此節只涵蓋已合併至 main 的變更；輕量模式視覺與帳號切換的 Windows 實機驗收仍見 [ROADMAP](ROADMAP.md)。

> 最新版本 **v5.0.0**（2026-10-16）：重大架構變更與安全淨化。全面移除中國資本中轉站服務（APIKEY.FUN、z.ai/GLM 轉發與專屬 MCP 工具）與非 Windows 跨平台支援；完全淨化 11 國語系檔殘留鍵值；建置與發布管線全面收斂至 Windows 原生（`windows-2025`、NSIS/MSI），更新端點遷移至 SanHsien 倉庫。

👉 **[檢視完整更新日誌 CHANGELOG.md →](CHANGELOG.md)**

<details>
<summary><b>👥 核心貢獻者 (Contributors) - 點選展開</b></summary>

感謝所有為本專案付出汗水與智慧的開發者，完整名單請見上游倉庫的 [Contributors 頁面](https://github.com/lbjlaq/Antigravity-Manager/graphs/contributors)。

</details>

<details>
<summary><b>🤝 鳴謝專案 (Special Thanks) - 點選展開</b></summary>

本專案在開發過程中參考或借鑑了以下優秀開源專案的思路或程式碼，排名不分先後：

*   [learn-claude-code](https://github.com/shareAI-lab/learn-claude-code)
*   [Practical-Guide-to-Context-Engineering](https://github.com/WakeUp-Jin/Practical-Guide-to-Context-Engineering)
*   [CLIProxyAPI](https://github.com/router-for-me/CLIProxyAPI)
*   [OmniRoute](https://github.com/diegosouzapw/OmniRoute)
*   [antigravity-claude-proxy](https://github.com/badrisnarayanan/antigravity-claude-proxy)
*   [aistudio-gemini-proxy](https://github.com/zhongruichen/aistudio-gemini-proxy)
*   [gcli2api](https://github.com/su-kaka/gcli2api)
*   [agent-vibes](https://github.com/funny-vibes/agent-vibes)

</details>

*   **版權許可**: 基於 **CC BY-NC-SA 4.0** 許可，**嚴禁任何形式的商業行為**。
*   **安全聲明**: 本應用所有帳號資料加密儲存於本地 SQLite 資料庫，除非開啟同步功能，否則資料絕不離開您的裝置。

---

<div align="center">
  <p>本專案 fork 自 <a href="https://github.com/lbjlaq/Antigravity-Manager">lbjlaq/Antigravity-Manager</a>，依 CC BY-NC-SA 4.0 授權。</p>
</div>

## 前端離線驗收

Windows 開發者可用已安裝的 Google Chrome、Node.js 和 Python 3.10 以上版本測試五個主要頁面。請從專案根目錄執行。安裝依賴可能需要連網，建置完成後的驗收使用本機靜態檔與合成帳號，不啟動真實服務。

```powershell
npm ci --ignore-scripts
npm run build
python -m pip install "playwright>=1.51"
python tools/check_frontend_offline_ui.py
```

成功時輸出 `passed` 並回傳 0。結果預設寫入 `%TEMP%\antigravity-manager-offline-ui.json`。可用 `--dist <目錄>` 指定建置目錄，用 `--evidence <檔案>` 另存報告。找不到 `index.html` 時請先建置，找不到 Chrome 時請確認桌面版已安裝。未預期的請求、頁面錯誤或設定寫入順序不同都會讓檢查失敗。這個指令只測 Chrome。Windows WebView2 的獨立量測見[覆核紀錄](REVIEW.md) §47。完整程式的視覺呈現、托盤與現有資料庫仍需另驗。

可在 `src-tauri` 目錄另跑 `cargo test --locked --lib legacy_database_keeps_ -- --test-threads=1`，驗證舊格式日誌和統計在重複升級後仍能讀寫。測試自建暫存資料庫，不需要提供個人檔案。

## 多 Agent 流水線

本 repo 是 [agent-relay](https://github.com/SanHsien/agent-relay) 多 Agent 派工與驗收流水線的一環（角色：Antigravity 帳號切換）。與 agent-relay 的整合規劃中（Phase 2）。協定規格與所有相關 repo 的總目錄見 agent-relay。

---

[![Support me on Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/SanHsien) [![台灣贊助（綠界 ECPay）](https://img.shields.io/badge/%E5%8F%B0%E7%81%A3%E8%B4%8A%E5%8A%A9-%E7%B6%A0%E7%95%8C%20ECPay-2EA44F?style=for-the-badge)](https://p.ecpay.com.tw/C93537C)
