# di-codex

**简体中文** · [English](README.en.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [繁體中文](README.zh-TW.md)

版本变更记录见 **[CHANGELOG.md](CHANGELOG.md)**。

暗黑破坏神：不朽 **图鉴 + 木桩训练场** 桌面端 —— Rust + egui 原生 GUI，单文件可执行、离线运行、无需任何运行库。

## 功能

**图鉴**：绿色套装 / 传奇装备 / 传奇宝石 / 宠物 / 符文 / 职业 的本地浏览与检索。

**木桩训练场**：伤害模拟引擎。所有输入取自客户端实读数据（`hero.db` 的 `hero_stat` 表、
`monster_level_rate_trial` 怪物基准），公式里每个系数都标注来源——
`[实测]` 客户端真实字段、`[推导]` 由已知字段组合、`[假设]` 游戏未公开的可调默认值，
界面上会把 `[假设]` 标出来，避免把模拟结果当成游戏内精确值。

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
| `src/data/` | 图鉴数据装载与种子数据 |
| `src/sim/` | 木桩训练场伤害模拟引擎 |
| `src/ui/` | egui 界面：主题、字体、控件、木桩场地 |
| `proto/` | 界面原型（HTML 预览 + 版式图） |
| `tools/` | 构建与工具链脚本 |

## 数据

首次运行在可执行文件同级生成 `data/codex.db`（SQLite），保证绿色版「复制即用」。
数据库文件与构建产物均不入版本库。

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
| [di-immortal-codex](https://gitee.com/paddy235/di-immortal-codex) | 数据服务（Go，私有） |
