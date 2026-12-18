# di-codex

暗黑破坏神：不朽 **图鉴** 桌面端 —— Rust + egui 原生 GUI，单文件可执行、离线运行、无需任何运行库。

## 功能

绿色套装 / 传奇装备 / 传奇宝石 / 宠物 / 符文 / 职业 的本地图鉴浏览与检索。

## 构建

要求 Rust 工具链（`x86_64-pc-windows-gnu` 目标，静态链接 CRT）。

```powershell
cargo build --release
```

产物位于 `target/release/di-codex.exe`，可直接拷贝到任意 Windows 机器运行，不需要 VC++ 运行库。

一键脚本（含 Rust 工具链自举与 GCC shim）：

```powershell
.\tools\bootstrap-rust.ps1
.\tools\build.ps1
```

## 目录

| 路径 | 说明 |
|---|---|
| `src/main.rs` | 程序入口，创建窗口 |
| `src/data/` | 图鉴数据装载与种子数据 |
| `src/ui/` | egui 界面：主题、字体、控件 |
| `proto/` | 界面原型（HTML 预览 + 版式图） |
| `tools/` | 构建与工具链脚本 |

## 许可证

MIT

## 相关仓库

| 仓库 | 说明 |
|---|---|
| [di-re](https://gitee.com/paddy235/di-re) | 客户端协议逆向、角色数据提取、逐轮实验证据 |
| [di-immortal-codex](https://gitee.com/paddy235/di-immortal-codex) | 数据服务（Go） |
