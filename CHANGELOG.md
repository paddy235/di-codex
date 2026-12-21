# 变更记录 · Changelog

[简体中文](#zh-cn) · [English](#en) · [返回首页](README.md) · [赞助](SPONSOR.md)

版本号取自 `Cargo.toml` 的 `version` 字段。

> 本文件只记录**已完成并进入版本库**的内容。工作区里的未提交改动不计入。

---

<a id="zh-cn"></a>

## 简体中文

### 版本索引

| 版本 | 日期 | 里程碑 | 详情 |
|---|---|---|---|
| `0.1.0` | 2026-12-19 | 养成系统接入 Demo（宝石/符文/附魔/洗练） | [Demo 阶段](#demo-阶段) |
| `0.1.0` | 2026-12-19 | 木桩训练场 Demo：模拟游戏训练场，可玩 | [Demo 阶段](#demo-阶段) |
| `0.1.0` | 2026-12-19 | 脱离客户端的木桩 DPS 计算器（公式逆向 + 实测标定） | [DPS 计算器](#dps-计算器) |
| `0.1.0` | 2026-12-18 | 修复编译失败（egui 0.29→0.32）；新增木桩场地 UI | [可用性修复](#可用性修复) |
| `0.1.0` | 2026-12-18 | 仓库初始化：图鉴 Rust + egui 源码 | [初始版本](#初始版本) |

> 所有提交当前都是 `0.1.0` —— 尚未打 tag，也未正式发布。
> 索引里的日期是**提交日期**，不是版本发布日期。

---

<a id="demo-阶段"></a>

### Demo 阶段

**2026-12-19**

**养成系统接入**：宝石 / 符文 / 附魔 / 洗练四个维度全部可调，
接在木桩 Demo 上做增量演算。新增 `web/demo-cultivation.js` 等。

**木桩训练场 Demo**：在浏览器里复刻游戏训练场的观感与操作，可玩。
这一版是纯前端 Demo，用来快速验证交互与数值手感，不必等 Rust 端重新编译。

> 为什么先做 Web Demo：改一个系数要重新 `cargo build --release`（含 SQLite C 源码编译），
> 迭代太慢；Web Demo 改完刷新即见，调稳了再回填到 Rust 端。

---

<a id="dps-计算器"></a>

### DPS 计算器

**2026-12-19**

脱离游戏客户端的木桩 DPS 计算器落地：`src/sim/` 下的公式引擎 + `src/ui/calc.rs` 界面。

- 公式来源：`di-re` 的伤害公式链逆向（见其第 63 轮记录），每个系数标注 `[实测]`/`[推导]`/`[假设]`
- 标定数据：`data/calibration.json`、`data/sim_config.json`、`data/skills_full.json`
- 界面上会把 `[假设]` 显式标出，避免把模拟结果当成游戏内精确值

---

<a id="可用性修复"></a>

### 可用性修复

**2026-12-18**

- 修复编译失败：依赖 `egui 0.29 → 0.32`，补 `active_category` 字段
- 新增木桩场地 UI（`src/ui/dummy_ground.rs`）与 `tools/bootstrap-rust.ps1` 免环境引导

---

<a id="初始版本"></a>

### 初始版本

**2026-12-18**

仓库初始化：图鉴（绿装套装 / 传奇装备 / 传奇宝石 / 宠物 / 符文 / 职业）的
Rust + egui 原生 GUI 源码，附 `proto/` 界面原型。

---

<a id="en"></a>

## English

### Version index

| Version | Date | Milestone | Details |
|---|---|---|---|
| `0.1.0` | 2026-12-19 | Cultivation systems in the demo (gems / runes / enchants / rerolls) | [Demo stage](#demo-stage) |
| `0.1.0` | 2026-12-19 | Training-dummy demo: a playable replica of the in-game arena | [Demo stage](#demo-stage) |
| `0.1.0` | 2026-12-19 | Client-free dummy DPS calculator (formula RE + measured calibration) | [DPS calculator](#dps-calculator) |
| `0.1.0` | 2026-12-18 | Fixed the build (egui 0.29→0.32); added dummy-ground UI | [Usability fixes](#usability-fixes) |
| `0.1.0` | 2026-12-18 | Repository initialised: codex Rust + egui sources | [Initial](#initial) |

> Every commit is currently `0.1.0` — no tags, no formal release yet.
> Dates in the index are **commit dates**, not release dates.

Version numbers come from the `version` field in `Cargo.toml`.

> This file only records work that is **committed and in the repository**. Uncommitted local changes are excluded.

---

<a id="demo-stage"></a>

### Demo stage

**2026-12-19**

**Cultivation systems**: gems / runes / enchants / rerolls are all adjustable and feed incremental
calculations on top of the dummy demo. Added `web/demo-cultivation.js` and friends.

**Training-dummy demo**: replicates the look and interaction of the in-game arena in the browser.
A pure front-end demo for fast iteration on interaction and numerical feel.

> Why a web demo first: changing one coefficient meant a full `cargo build --release`
> (including compiling SQLite from C), which made iteration slow. The web demo updates on refresh;
> values are back-ported to the Rust side once settled.

---

<a id="dps-calculator"></a>

### DPS calculator

**2026-12-19**

A dummy DPS calculator that runs without the game client: formula engine under `src/sim/`,
UI in `src/ui/calc.rs`.

- Formulas come from the damage-formula chain reversed in `di-re` (its round 63 record);
  every coefficient is tagged `[measured]` / `[derived]` / `[assumed]`
- Calibration data: `data/calibration.json`, `data/sim_config.json`, `data/skills_full.json`
- `[assumed]` values are shown explicitly in the UI so simulation output is not mistaken for exact in-game numbers

---

<a id="usability-fixes"></a>

### Usability fixes

**2026-12-18**

- Fixed the build: `egui 0.29 → 0.32`, added the missing `active_category` field
- Added the dummy-ground UI (`src/ui/dummy_ground.rs`) and `tools/bootstrap-rust.ps1`

---

<a id="initial"></a>

### Initial

**2026-12-18**

Repository initialised: codex (green sets / legendary gear / legendary gems / pets / runes / classes)
as a Rust + egui native GUI, with UI prototypes under `proto/`.
