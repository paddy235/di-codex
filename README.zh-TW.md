# di-codex

[简体中文](README.md) · [English](README.en.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · **繁體中文**

版本變更記錄見 **[CHANGELOG.md](CHANGELOG.md)**。

暗黑破壞神：不朽**圖鑑＋木樁訓練場**桌面端 — Rust + egui 原生 GUI，單一執行檔、離線執行、無需任何執行期函式庫。

## 功能

**圖鑑**：套裝／傳奇裝備／傳奇寶石／寵物／符文／職業的本地瀏覽與檢索。

**木樁訓練場**：傷害模擬引擎。所有輸入取自客戶端實讀資料（`hero.db` 的 `hero_stat` 表、
`monster_level_rate_trial` 怪物基準值），公式中每個係數都標註來源 —
`[實測]` 客戶端真實欄位、`[推導]` 由已知欄位組合、`[假設]` 遊戲未公開的可調預設值。
介面上會把 `[假設]` 標出來，避免把模擬結果當成遊戲內精確值。

## 建置

需要 Rust 工具鏈，目標 `x86_64-pc-windows-gnu`（靜態連結 CRT，產物不依賴 VC++ 執行期）。

```powershell
cargo build --release
```

產物在 `target/release/di-codex.exe`，可直接複製到任意 Windows 機器執行。

### C 編譯器（rusqlite bundled 需要）

`rusqlite` 的 `bundled` 特性需要編譯 SQLite 的 C 原始碼，因此需要 C 編譯器。二選一：

| 方案 | 做法 |
|---|---|
| **zig**（推薦，免安裝） | 下載 [zig](https://ziglang.org/download/)，把 `zig.exe` 放到 PATH，或設 `ZIG_PATH` 指向它 |
| **MinGW-w64** | 安裝 MSYS2 / MinGW，確保 `gcc.exe` 在 PATH 上 |

`.\tools\build.ps1` 會依 `ZIG_PATH` → PATH → 常見目錄的順序尋找編譯器，
並用 `tools/gccshim.rs` 產生 `gcc.exe` 轉發 shim —— 因為 cc-rs 會硬塞
`--target=x86_64-pc-windows-gnu`，而 zig cc 不認三段式裡的 `pc` 段。

```powershell
.\tools\build.ps1              # release
.\tools\build.ps1 -Debug       # 帶主控台視窗，便於看日誌
.\tools\build.ps1 -Clean       # 先清理
```

建置產物組裝到 `dist/`（`dist/di-codex.exe` + `dist/data/`），解壓即用。

### 沒有 Rust 環境

```powershell
.\tools\bootstrap-rust.ps1
```

無管理員權限拉取可攜版 MinGW-w64 + rustup（中國大陸走清華鏡像）。產物目錄預設
`%LOCALAPPDATA%\rust-bootstrap`，可用環境變數 `RUST_BOOTSTRAP_DIR` 覆寫。
需要代理時設 `HTTPS_PROXY=socks5h://127.0.0.1:1080`。

## 目錄

| 路徑 | 說明 |
|---|---|
| `src/main.rs` | 程式入口，建立視窗 |
| `src/data/` | 圖鑑資料裝載與種子資料 |
| `src/sim/` | 木樁訓練場傷害模擬引擎 |
| `src/ui/` | egui 介面：主題、字型、控制項、木樁場地 |
| `proto/` | 介面原型（HTML 預覽 + 版式圖）|
| `tools/` | 建置與工具鏈腳本 |

## 資料

首次執行會在執行檔同層產生 `data/codex.db`（SQLite），確保綠色版「複製即用」。
資料庫檔案與建置產物均不入版本庫。

## 授權

MIT

## 贊助

如果這個專案對你有幫助，歡迎自願贊助支持維護者 → **[SPONSOR.md](SPONSOR.md)**

## 相關倉庫

| 倉庫 | 說明 |
|---|---|
| [di-re](https://gitee.com/paddy235/di-re) | 客戶端協定逆向、角色資料提取、逐輪實驗證據（私有）|
| [di-immortal-codex](https://gitee.com/paddy235/di-immortal-codex) | 資料服務（Go，私有）|
