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
| `0.10.1` | 2026-12-23 | 剔除 jsDelivr 镜像：清单可读但资源块 403，会让用户卡死在下载阶段 | [镜像修复](#镜像修复) |
| `0.10.0` | 2026-12-23 | 合并主干：自更新 + 藏宝阁图鉴 + 木桩/登录/玩家面板 | [合并主干](#合并主干) |
| `0.1.0` | 2026-12-22 | 登录 / 绑定玩家 + 玩家面板（角色数据展示） | [登录与玩家数据](#登录与玩家数据) |
| `0.1.0` | 2026-12-19 | 养成系统接入 Demo（宝石/符文/附魔/洗练） | [Demo 阶段](#demo-阶段) |
| `0.1.0` | 2026-12-19 | 木桩训练场 Demo：模拟游戏训练场，可玩 | [Demo 阶段](#demo-阶段) |
| `0.1.0` | 2026-12-19 | 脱离客户端的木桩 DPS 计算器（公式逆向 + 实测标定） | [DPS 计算器](#dps-计算器) |
| `0.1.0` | 2026-12-18 | 修复编译失败（egui 0.29→0.32）；新增木桩场地 UI | [可用性修复](#可用性修复) |
| `0.1.0` | 2026-12-18 | 仓库初始化：图鉴 Rust + egui 源码 | [初始版本](#初始版本) |

> `0.10.0` 起版本号与 `Cargo.toml` 同步，并打 tag 发布（v0.10.0）。
> 早于 `0.10.0` 的记录仍沿用当时的 `0.1.0`，索引里的日期是**提交日期**。

---

<a id="镜像修复"></a>

### 剔除 jsDelivr 镜像

**2026-12-23**（`0.10.1`）

自更新内置的镜像列表里有一项 `cdn.jsdelivr.net`。它**看起来是好的**：
取 `update.json` 返回 200，清单内容也完整。但这个“可用”是假象 ——
**它只对清单可用，对资源块一律 403**。

实测（2026-12-23）：

```
清单   https://cdn.jsdelivr.net/gh/.../update.json            → 200
资源块 https://cdn.jsdelivr.net/gh/.../assets-cbg_inventory_part4-*.zip
       走 WinHTTP → 403
       同一 URL curl 直取 → 200，且字节完整
```

**后果比“没有这个镜像”更糟。** 探测阶段按清单判断可用，于是选中它；
下载阶段每个块都失败；而当前实现**不会在下载失败后回退到下一个镜像**。
用户看到的是「检查更新正常 → 下载卡住/报错」。

**处理**：从 `DEFAULT_MIRRORS` 移除 jsDelivr，保留主源 Gitee 与
`ghproxy.net`（清单与资源块实测均 200）。源站 `raw.githubusercontent.com` 继续作兜底。

> 教训记在这里：**镜像的“可用性”必须按最重的那个请求测，不能只测清单。**
> 清单是小文件、走文本通道；资源块是大文件、可能触发防盗链/CDN 策略差异。
> 一个只对清单 200 的镜像，在自更新链路里等于陷阱。

**发布**：`v0.10.1`（tag 已打），更新仓库同步到 `0.10.1`；
47 个资源块（`asset_groups`）实测全部下载安装成功。

---

<a id="合并主干"></a>

### 合并主干

**2026-12-23**（`0.10.0`）

把 di-codex 的**两条独立历史**合并成单一主干。此前同一个 Gitee 仓库上有两条互不相关的线：

* `master`：图鉴 demo + 木桩训练场 + 伤害计算器 + 登录/玩家面板
* `main`：真实图鉴数据 + 藏宝阁版式 + 自我更新（v0.7.0 → v0.9.1）

两条线的根提交都不同，功能各自独立。本次以 `master` 为基底，把 `main` 的能力整体并入。

**并入的部分**

| 能力 | 来源 | 说明 |
|---|---|---|
| 自我更新 | `main` v0.9.0 | `src/update/*`：清单探测 → 分块下载 → SHA-256 校验 → 解包合并 → 替换重启 |
| 藏宝阁版式图鉴 | `main` v0.9.1 | `src/ui/{cbgstyle,icons,assets}.rs`：外框图格、红竖条分档、星标、悬停浮层 |
| 全量图鉴数据 | `main` v0.7.0+ | `data/seed.json` 2234 条：传奇 1928 / 套装 144 / 宝石 99 / 符文 35 / 职业 20 / 宠物 4 / 角色 4 |
| 真实图标 | `main` | 2367 张（legendgear / setgear / gems2 / classface / gems / runes） |
| 「我的资产」页 | `main` v0.8.0 | 藏宝阁商品详情同构的 9 页签资产视图 |
| 发布工具链 | `main` | `tools/{make_update,push_update_repo,pack_release}.py` |

**保留的部分**（业务逻辑一行未改）

木桩训练场（`src/sim/`）、伤害计算器、登录三种方式（`src/auth.rs`）、玩家面板、
以及 `--selftest` / `--selftest-login` 两个无窗口自检。

**技术适配**

并入的代码原本基于 egui 0.29，本主干是 0.32，逐处迁移：

`Rounding` → `CornerRadius`（`same` 收 `u8`）、`rect_stroke` 补第 4 参 `StrokeKind`、
`Frame::none()` → `Frame::NONE`、`Margin` 改 `i8`、`.rounding()` → `.corner_radius()`、
`wgpu_setup` 改为 `WgpuSetup::CreateNew`（wgpu 25 的 `DeviceDescriptor` 新增 `trace` 字段）。

**发布与分发**

* `assets/cbg/`（206 MB 藏宝阁 UI 素材）不入代码历史，走自更新的资源块分发
* 更新清单与资源块在独立仓库 [`di-codex-update`](https://gitee.com/paddy235/di-codex-update)：
  v0.10.0 共 47 块、203.1 MB，单块最大 7.9 MB（Gitee raw 匿名限制 10 MB）

**实测**

| 场景 | 结果 |
|---|---|
| 空 `assets/VERSION` + 缺 `runes` 块 | 47 块全量下载完成，`runes` 恢复 36 文件，`assets/VERSION` 逐块写回 |
| 紧接第二次运行 | 只探测镜像、不再下载（幂等） |
| `--selftest` | DPS 8246690（标定后，实测 8,790,915） |
| `--selftest-login` | 三种方式 enabled、绑定校验与 session 往返一致 |
| `data/codex.db` | 2234 条，分类计数与 seed 一致 |

---

<a id="登录与玩家数据"></a>

### 登录与玩家数据

**2026-12-22**

新增「登录 / 绑定玩家」页与「玩家」面板，把 `di-re` 抓到的真实角色数据接进图鉴工具。

**三种登录方式全部可用**（详细证据见 [docs/login-and-player-data.md](docs/login-and-player-data.md)）：

| 方式 | 实现 | 产物 |
|---|---|---|
| **账号密码** | `login_proxy.py` 用系统 Edge 打开网易官方登录页，用户自己输入 | `account.json` |
| **扫码** | `qr_login.py` 调 mpay 官方二维码接口（create_login/image/query） | `login_qr.png` |
| 本机数据 | 直接读 `player.json` | `session.json` |

三种方式都不把密码/cookie 写进 di-codex 的数据目录。

**关键发现**：URS 登录**不是**普通 HTTP 接口。直接 `POST /zj/yd/pwd/l` 恒返回
`{"ret":"401","dt":"02"}`（连只有 password 字段也一样），因为真实链路是
页面内 `postMessage → zc.reg.163.com/resources/mp-agent-finger.html` iframe 桥，
桥页硬检查 `webzjcookiecheck=1` + `utid` + 浏览器指纹。桌面端复刻这套等于反爬绕过，
所以账号密码走真实浏览器、扫码走 mpay 官方接口。

另：藏宝阁 URS 登录框的扫码按钮是 `f-dn`（永久隐藏，页面里无「扫码」字样），
网页侧根本没有扫码入口 —— 这点也在文档里写清了。

**玩家面板**（绑定后可见）：总览 / 战斗属性 / 物品·装备 / 传奇宝石 / 成长快照 五个标签，
顶栏展示角色名、职业、服务器、账号、角色 ID 与关键数值。

**数据链路**：

```
di-re（运行时注入 + 网关 + 内存扫描）→ out/hero.db
  → tools/export_player_for_codex.py → dist/data/player.json → 本工具
```

**会话安全**：`session.json` 带数据指纹（角色/账号/属性数/物品数/宝石数），
数据一变就要求重新绑定，避免显示上一次的角色。

**顺带修掉两个会让工具直接起不来的问题**：

- `wgpu` 后端在 `default-features=false` 时没有 dx12 特性 → panic。补 `wgpu = { features = ["dx12"] }`。
- `glow`(OpenGL) 后端在本机（Microsoft Basic Display Adapter）直接报「requires opengl 2.0+」，不可用。

新增无窗口自检 `--selftest-login`，以及调试用
`--page=login|player|calc|dummy|codex` 和 `--logintab=password|qr|local`。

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
