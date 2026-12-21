# di-codex

[简体中文](README.md) · **English** · [日本語](README.ja.md) · [한국어](README.ko.md) · [繁體中文](README.zh-TW.md)

Release history: **[CHANGELOG.md](CHANGELOG.md)**

Diablo Immortal **codex + training dummy arena** desktop app — Rust + egui native GUI, single executable, offline, no runtime dependencies.

## Features

**Codex**: browse and search green sets / legendary gear / legendary gems / pets / runes / classes locally.

**Training dummy arena**: a damage simulation engine. All inputs come from real client data (the `hero_stat` table in `hero.db`, monster baselines from `monster_level_rate_trial`). Every coefficient in the formulas is tagged by source — `[measured]` real client field, `[derived]` combined from known fields, `[assumed]` tunable default not published by the game. `[assumed]` values are marked in the UI so simulation output is never mistaken for exact in-game numbers.

## Build

Requires a Rust toolchain targeting `x86_64-pc-windows-gnu` (statically linked CRT, no VC++ runtime needed).

```powershell
cargo build --release
```

Output is `target/release/di-codex.exe`, copyable to any Windows machine.

### C compiler (needed by rusqlite `bundled`)

The `bundled` feature compiles SQLite from C source, so a C compiler is required. Pick one:

| Option | How |
|---|---|
| **zig** (recommended, no install) | Download [zig](https://ziglang.org/download/), put `zig.exe` on PATH or point `ZIG_PATH` at it |
| **MinGW-w64** | Install MSYS2 / MinGW and make sure `gcc.exe` is on PATH |

`.\tools\build.ps1` looks for a compiler in the order `ZIG_PATH` → PATH → common locations, and uses `tools/gccshim.rs` to generate a `gcc.exe` forwarder — because cc-rs always passes `--target=x86_64-pc-windows-gnu`, and zig cc rejects the `pc` segment.

```powershell
.\tools\build.ps1              # release
.\tools\build.ps1 -Debug       # with console window for logs
.\tools\build.ps1 -Clean       # clean first
```

The build assembles into `dist/` (`dist/di-codex.exe` + `dist/data/`) — unzip and run.

### No Rust environment

```powershell
.\tools\bootstrap-rust.ps1
```

Pulls a portable MinGW-w64 + rustup without admin rights (uses Tsinghua mirror in China). Defaults to `%LOCALAPPDATA%\rust-bootstrap`; override with `RUST_BOOTSTRAP_DIR`. Behind a proxy set `HTTPS_PROXY=socks5h://127.0.0.1:1080`.

## Layout

| Path | Description |
|---|---|
| `src/main.rs` | Entry point, window creation |
| `src/data/` | Codex data loading and seed data |
| `src/sim/` | Training dummy damage simulation engine |
| `src/ui/` | egui UI: theme, fonts, widgets, arena |
| `proto/` | UI prototypes (HTML preview + layout images) |
| `tools/` | Build and toolchain scripts |

## Data

On first run a `data/codex.db` (SQLite) is created next to the executable, keeping the portable "copy and run" promise. Neither the database nor build artifacts are committed.

## License

MIT

## Sponsor

If this project helps you, voluntary support is welcome → **[SPONSOR.md](SPONSOR.md)**

## Related repositories

| Repo | Description |
|---|---|
| [di-re](https://gitee.com/paddy235/di-re) | Client protocol RE, character data extraction, per-round evidence (private) |
| [di-immortal-codex](https://gitee.com/paddy235/di-immortal-codex) | Data service (Go, private) |
