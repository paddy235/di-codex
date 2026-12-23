# di-codex

**简体中文** · [English](README.en.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [繁體中文](README.zh-TW.md)

版本变更记录见 **[CHANGELOG.md](CHANGELOG.md)**。

暗黑破坏神：不朽 **图鉴 + 木桩训练场** 桌面端 —— Rust + egui 原生 GUI，单文件可执行、离线运行、无需任何运行库。

![图鉴 · 藏宝阁版式](docs/merge-shots/codex.png)

## 功能

**图鉴**：绿色套装 / 传奇装备 / 传奇宝石 / 宠物 / 符文 / 职业 的本地浏览与检索。
版式对齐藏宝阁商品详情：带品质外框的图标格、红竖条分档小标题、左上角星标、悬停浮层预览，
点格子开右侧完整详情（镶孔 / 词条行内混色 / 传奇效果）。

**木桩训练场**：伤害模拟引擎。所有输入取自客户端实读数据（`hero.db` 的 `hero_stat` 表、
`monster_level_rate_trial` 怪物基准），公式里每个系数都标注来源——
`[实测]` 客户端真实字段、`[推导]` 由已知字段组合、`[假设]` 游戏未公开的可调默认值，
界面上会把 `[假设]` 标出来，避免把模拟结果当成游戏内精确值。

**登录 / 玩家面板**：三种登录方式（账号密码 / 扫码 / 本机数据）都可绑定玩家，
登录后展示真实角色面板（属性 / 物品 / 传奇宝石 / 成长快照）。

**自我更新**：程序自己完成「检查 → 下载 → 校验 → 替换 → 重启」。程序本体 / 数据 / 图标资源
三块独立比较版本，只下真正变了的那块；多镜像自动探测（国内优先、GitHub 兜底）；
启动时静默检查，有新版本时左栏图标亮呼吸点，不打断当前操作。

| 方式 | 怎么实现 |
|---|---|
| **账号密码** | 用系统 Edge 打开网易官方登录页，密码只输入在浏览器里，程序只回收会话 |
| **扫码** | 调 mpay 官方二维码接口生成二维码，手机「暗黑不朽」或网易大神扫码确认 |
| 本机数据 | 不需要账号，直接绑定 `player.json` |

> 为什么不直接发 HTTP 登录：网易 URS 登录不是普通接口。
> 直接 `POST https://dl.reg.163.com/zj/yd/pwd/l` 恒返回 `{"ret":"401","dt":"02"}`
> （连只有 password 字段也一样）—— 真实链路是页面内 `postMessage` 到
> `zc.reg.163.com/resources/mp-agent-finger.html` 的 iframe 桥，桥页硬检查
> `webzjcookiecheck=1` + `utid` + 浏览器指纹。桌面端复刻这套 = 反爬绕过，
> 所以让真实浏览器去登录。
>
> 角色属性只走游戏 KCP 网关（逐包加密），网页/启动器侧只有账号级信息，
> 因此「读玩家数据」的通道是本机抓取（`di-re`），登录负责账号归属与身份确认。
>
> 完整证据与取舍见 [`docs/login-and-player-data.md`](docs/login-and-player-data.md)。

## 构建

要求 Rust 工具链，目标 `x86_64-pc-windows-gnu`（静态链接 CRT，产物不依赖 VC++ 运行库）。

```powershell
cargo build --release
```

产物在 `target/release/di-codex.exe`，可直接拷到任意 Windows 机器运行。

### C 编译器（rusqlite bundled 需要）

`rusqlite` 的 `bundled` 特性要编译 SQLite 的 C 源码，需要一个 C 编译器。二选一：

| 方案 | 做法 |
|---|---|
| **zig**（推荐，免安装） | 下载 [zig](https://ziglang.org/download/)，把 `zig.exe` 放到 PATH，或设 `ZIG_PATH` 指向它 |
| **MinGW-w64** | 安装 MSYS2 / MinGW，保证 `gcc.exe` 在 PATH 上 |

`.\tools\build.ps1` 会自动按 `ZIG_PATH` → PATH → 常见目录的顺序找编译器，
并用 `tools/gccshim.rs` 生成一个 `gcc.exe` 转发 shim——因为 cc-rs 会硬塞
`--target=x86_64-pc-windows-gnu`，而 zig cc 不认三段式里的 `pc` 段。

```powershell
.\tools\build.ps1              # release
.\tools\build.ps1 -Debug       # 带控制台窗口，便于看日志
.\tools\build.ps1 -Clean       # 先清理
```

构建产物组装到 `dist/`（`dist/di-codex.exe` + `dist/data/`），解压即用。

### 没有 Rust 环境

```powershell
.\tools\bootstrap-rust.ps1
```

无管理员权限拉取便携 MinGW-w64 + rustup（国内走清华镜像）。产物目录默认
`%LOCALAPPDATA%\rust-bootstrap`，可用环境变量 `RUST_BOOTSTRAP_DIR` 覆盖。
国内网络需要代理时设 `HTTPS_PROXY=socks5h://127.0.0.1:1080`。

## 目录

| 路径 | 说明 |
|---|---|
| `src/main.rs` | 程序入口，创建窗口 |
| `src/auth.rs` | 登录方式、会话、数据指纹与绑定校验 |
| `src/data/` | 图鉴数据装载与种子数据、角色资产模型、藏宝阁数据 |
| `src/sim/` | 木桩训练场伤害模拟引擎 |
| `src/ui/` | egui 界面：藏宝阁版式图鉴、资产页、木桩场地、计算器、登录页、玩家面板 |
| `src/update/` | 自我更新：清单探测、分块下载、SHA-256 校验、解包合并、替换重启 |
| `proto/` | 界面原型（HTML 预览 + 版式图） |
| `tools/` | 构建与工具链脚本、发布与更新包生成 |

## 数据

首次运行在可执行文件同级生成 `data/codex.db`（SQLite），保证绿色版「复制即用」。
数据库文件与构建产物均不入版本库。

玩家数据放在 `data/player.json`，由 `di-re/tools/export_player_for_codex.py` 从
`hero.db` + `role_snapshot.json` 导出。登录状态存 `data/session.json`。

账号身份存 `data/account.json`（由 `di-re/tools/export_account_for_codex.py` 生成，
已剔除 cookie / safe_code 等凭据）。

登录需要配合 `di-re` 里的脚本：

| 脚本 | 作用 |
|---|---|
| `tools/login_proxy.py` | 账号密码登录（系统 Edge + 官方登录页） |
| `tools/qr_login.py` | 扫码登录（mpay 二维码 API） |
| `tools/export_account_for_codex.py` | 导出 `account.json` |

界面会自动在 `dist/` 往上的目录里找 `di-re`，也可以设环境变量 `DI_RE_DIR` 指定。

### 自检

```powershell
.\dist\di-codex.exe --selftest         # 伤害公式自检
.\dist\di-codex.exe --selftest-login   # 登录/绑定/会话自检
.\dist\di-codex.exe --page=player      # 直接打开某一页
.\dist\di-codex.exe --page=login --logintab=qr   # 直接看扫码登录页
```

## 许可证

MIT

## 赞赏支持

如果这个项目对你有帮助，欢迎**自愿、无偿**赞赏支持维护者 —— 不构成购买，不换取任何功能、权限或服务承诺。

<div>
  <img src="assets/sponsor/alipay-qr.png" width="160" alt="支付宝赞赏码">
  <img src="assets/sponsor/wechat-qr.png" width="160" alt="微信赞赏码">
</div>

> **重要**：赞赏属无偿赠与，不支持退款，也不产生合同或服务关系。
> 如需商业支持、定制开发或优先响应，请**不要**通过赞赏码付款，另行联系维护者。

完整说明（含多语言条款）见 **[SPONSOR.md](SPONSOR.md)**。

## 相关仓库

| 仓库 | 说明 |
|---|---|
| [di-re](https://gitee.com/paddy235/di-re) | 客户端协议逆向、角色数据提取、逐轮实验证据（私有） |
