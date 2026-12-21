# di-codex

[简体中文](README.md) · [English](README.en.md) · **日本語** · [한국어](README.ko.md) · [繁體中文](README.zh-TW.md)

バージョン履歴は **[CHANGELOG.md](CHANGELOG.md)** を参照してください。

ディアブロ イモータル**図鑑＋かかし訓練場**デスクトップアプリ — Rust + egui ネイティブ GUI、単一実行ファイル、オフライン動作、ランタイム不要。

## 機能

**図鑑**：グリーンセット／レジェンダリー装備／レジェンダリー宝石／ペット／ルーン／クラスのローカル閲覧と検索。

**かかし訓練場**：ダメージシミュレーションエンジン。入力はすべてクライアント実データ（`hero.db` の `hero_stat` テーブル、`monster_level_rate_trial` のモンスター基準値）に由来し、式中の各係数には出所を付記しています — `[実測]` クライアントの実フィールド、`[導出]` 既知フィールドの組み合わせ、`[仮定]` ゲーム未公開の調整可能な既定値。`[仮定]` は UI 上で明示されるため、シミュレーション結果をゲーム内の正確な値と誤認しません。

## ビルド

Rust ツールチェーンが必要です。ターゲットは `x86_64-pc-windows-gnu`（CRT を静的リンクするため VC++ ランタイム不要）。

```powershell
cargo build --release
```

成果物は `target/release/di-codex.exe`。任意の Windows マシンにコピーして実行できます。

### C コンパイラ（rusqlite `bundled` が必要とする）

`bundled` フィーチャは SQLite の C ソースをコンパイルするため、C コンパイラが要ります。どちらかを選んでください：

| 方法 | 手順 |
|---|---|
| **zig**（推奨・インストール不要） | [zig](https://ziglang.org/download/) を入手し、`zig.exe` を PATH に置くか `ZIG_PATH` で指定 |
| **MinGW-w64** | MSYS2 / MinGW を導入し、`gcc.exe` を PATH に通す |

`.\tools\build.ps1` は `ZIG_PATH` → PATH → 既定ディレクトリの順にコンパイラを探し、
`tools/gccshim.rs` で `gcc.exe` の転送シムを生成します。cc-rs が必ず
`--target=x86_64-pc-windows-gnu` を渡す一方、zig cc は `pc` セグメントを受け付けないためです。

```powershell
.\tools\build.ps1              # release
.\tools\build.ps1 -Debug       # コンソールウィンドウ付き（ログ確認用）
.\tools\build.ps1 -Clean       # 先にクリーン
```

ビルド成果物は `dist/`（`dist/di-codex.exe` + `dist/data/`）にまとまり、解凍すればすぐ使えます。

### Rust 環境がない場合

```powershell
.\tools\bootstrap-rust.ps1
```

管理者権限なしでポータブルな MinGW-w64 + rustup を取得します（中国国内は清華ミラーを使用）。
既定の出力先は `%LOCALAPPDATA%\rust-bootstrap`、`RUST_BOOTSTRAP_DIR` で変更できます。
プロキシが必要な場合は `HTTPS_PROXY=socks5h://127.0.0.1:1080` を設定してください。

## ディレクトリ

| パス | 説明 |
|---|---|
| `src/main.rs` | エントリポイント、ウィンドウ生成 |
| `src/data/` | 図鑑データの読み込みとシードデータ |
| `src/sim/` | かかし訓練場のダメージシミュレーション |
| `src/ui/` | egui UI：テーマ、フォント、ウィジェット、訓練場 |
| `proto/` | UI プロトタイプ（HTML プレビュー＋レイアウト画像）|
| `tools/` | ビルド・ツールチェーンスクリプト |

## データ

初回実行時に実行ファイルと同じ階層へ `data/codex.db`（SQLite）を生成し、
グリーン版の「コピーするだけで使える」を保ちます。データベースとビルド成果物はバージョン管理に含めません。

## ライセンス

MIT

## スポンサー

本プロジェクトがお役に立ちましたら、自発的なご支援を歓迎します → **[SPONSOR.md](SPONSOR.md)**

## 関連リポジトリ

| リポジトリ | 説明 |
|---|---|
| [di-re](https://gitee.com/paddy235/di-re) | クライアントプロトコル解析、キャラクターデータ抽出、各ラウンドの証拠（プライベート）|
| [di-immortal-codex](https://gitee.com/paddy235/di-immortal-codex) | データサービス（Go、プライベート）|
