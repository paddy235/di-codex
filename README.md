# 暗黑不朽图鉴 · di-codex

《暗黑破坏神：不朽》的离线图鉴工具：**绿装套装、传奇装备、传奇宝石、宠物、符文、职业、人物角色**，
带属性数值的 SQLite 数据库与图标化界面。

**Rust + egui 原生 GUI，单个 exe 复制即用，不装任何运行库。**

![界面截图](docs/screenshot.png)

---

## 特性

- **原生窗口**，不套浏览器、不需要 .NET/VC++ 运行库，双击即开。
- **离线全功能**：所有数据在本地 SQLite（`data/codex.db`），断网可用。
- **真实游戏图标**：737 张图标从客户端资源中解码提取（非示意图）——
  574 张装备/技能图标、83 张传奇宝石图标、80 张职业头像（10 职业 × 男女 × 4 造型）。
- **无显卡也能跑**：渲染走 wgpu 的 DX12 后端，没有独显/驱动异常时自动回落到
  Windows 自带的 WARP 软件光栅化（`d3d10warp.dll`），零额外 DLL。
- **四栏布局**：顶栏搜索 / 左侧分类 / 中间卡片网格 / 右侧属性详情。
- **属性数值入库**：每个条目带主属性、词条、插槽、套装分档效果（2/4/6 件）。
- **数据与代码分离**：条目来自 `data/seed.json`，替换数据不用改代码。

## 界面说明

| 区域 | 内容 |
|---|---|
| 顶栏 | 品牌、全局搜索（名称/副标题/标签）、页签（图鉴 / 套装搭配 / 属性对比 / 收藏） |
| 左导航 | 7 个分类带实时计数；工具区（数据来源 / 更新日志） |
| 筛选条 | 当前筛选胶囊、总数、排序、每页数量；**宝石页额外提供「最高五星 / 最高二星 / 最高一星」三档过滤** |
| 卡片网格 | 真实图标 + 星级 + 稀有度角标 + 前 3 条属性；高度随属性条数自适应 |
| 右详情 | 真实大图、属性数值（主属性高亮）、套装效果（已生效/未生效分色）、说明、获取途径、标签 |
| 状态栏 | 数据库路径、条目/属性计数、运行时信息 |

稀有度配色：绿=套装、橙=传奇、红=传奇宝石、紫=宠物、青=符文。

## 版本记录

### v0.3.0

- **传奇宝石 81 颗全部接入**：真实图标 + 中文名 + 游戏内轶事描述 + 最高星级分档。
  - 五星 19 / 二星 44 / 一星 18，筛选条可切换。
  - 名字与描述取自**游戏运行时实时数据**（`icon` / `name` / `legendStr` 字段），
    最高星级取自客户端公示文本 + 玩家实测星级下限。
- **职业 20 条**：10 个职业 × 男/女，各带真实角色头像。
- **修复图标色彩**：BC7 解码输出为 BGRA 字节序，此前按 RGBA 读取导致整批偏蓝；
  现已交换 R/B 通道并做反预乘 + alpha 二值化，透明区不再有白边。
- 图标目录改为多目录查找（`icons/`、`gems2/`、`classface/`）。

### v0.2.0

- 574 张真实游戏图标接入，按「职业 + 部位」关键词匹配。

### v0.1.0

- 四栏布局演示版。

## 快速开始

### 直接运行

```
dist\di-codex.exe
```

首次运行会在 exe 同级生成 `data\codex.db` 并灌入种子数据。

### 从源码构建

前置：Rust 工具链；一个 C 编译器（编译内置 SQLite 用）。

```powershell
.\tools\build.ps1
```

产物：`dist\di-codex.exe`（约 6.6 MB，静态链接）。

## 数据库结构

```
category    分类（code/name/glyph/sort_order）
entry       条目（分类/名称/副标题/图标/稀有度/星级/职业/套装名/描述/来源/标签）
entry_stat  属性数值（entry_id/名称/数值/是否主属性/排序）
set_bonus   套装分档效果（set_name/件数/文案）
class       职业（code/name/role）
```

查询示例：

```sql
-- 某套装的全部件数与属性
SELECT e.name, s.name, s.value
FROM entry e JOIN entry_stat s ON s.entry_id = e.id
WHERE e.set_name = '不灭意志' ORDER BY e.id, s.sort_order;

-- 各分类条目数
SELECT category, COUNT(*) FROM entry GROUP BY category ORDER BY 2 DESC;
```

## 数据来源与现状

当前 `data/seed.json` 是**结构化演示数据**（44 条目 / 130 条属性），用于确认界面与数据结构。
字段设计已按最终形态预留（职业限定、套装分档、主属性、插槽、获取途径、标签），
后续接入客户端解包数据时只需替换 JSON 或改写导入器。

### 图标来源

`assets/icons/` 中的 574 张图标**来自本地暗黑不朽客户端的资源包**，为真实游戏素材，
由本项目自行解码提取，处理链如下：

1. 解析 `Package/*/*.mpkinfo` 资源索引（759,732 条）。
2. 纹理为 `Package/XX/<guid>.6`，容器格式：`csize(u32) + "ZZZ4" + declared(u32) + LZ4`，
   每个 mip 级一个块；块尾 16 字节是下一块的头部，需剔除后再解压。
3. 像素格式为 **BC7**（枚举比对确认：BC1/BC3/ETC1/ETC2 解出均为噪声）。
4. 名字到 GUID 的映射来自 `LocalData/Patch/resource.repository`
   （`CCCC+ZZZ4` 容器，LZ4，尾部 20 字节需剔除），记录布局为
   `名字 + 11 字节标记 + GUID(16B)`。
5. 图集坐标来自 `Package/UIScript/*_ui.plist`（Cocos2d 格式，含 `frame` 矩形与 `rotated` 标志）。
6. 按 plist 矩形裁切 → PNG。

图标文件名保留游戏内语义名（如 `gui_img_crusader_tui_s05_002.png` = 圣教军腿甲），
程序按「职业关键词 + 部位关键词」匹配，匹配不到则退回稀有度渐变占位。

> 客户端资源版权归暴雪娱乐所有，此处仅作个人离线查表用途。

## 项目结构

```
di-codex/
├── Cargo.toml
├── data/seed.json          种子数据（条目/属性/套装效果/职业/分类）
├── src/
│   ├── main.rs             入口 + wgpu/WARP 渲染配置
│   ├── data/
│   │   ├── mod.rs          数据库访问、条目查询
│   │   └── seed.rs         建表 + JSON 灌库
│   └── ui/
│       ├── mod.rs          四栏布局与交互
│       ├── widgets.rs      卡片/图标/属性行等全部自绘组件
│       ├── theme.rs        配色与全局样式
│       └── fonts.rs        中文字体加载
└── tools/
    ├── build.ps1           一键构建
    ├── cc-shim.rs          gcc 包装器（转发 zig cc）
    ├── ar-shim.rs          ar 包装器（转发 zig ar）
    └── dlltool-shim.rs     dlltool 包装器（转发 zig llvm-dlltool）
```

## 构建环境说明

本机没有 MSVC 也没有完整 mingw，构建链是这样拼起来的（`tools/build.ps1` 已全部自动化）：

- **链接**：Rust 自带 `rust-lld` + toolchain 的 `self-contained` mingw 库，静态链接。
- **C 编译器**（编译 SQLite）：用 `zig cc`，由 `cc-shim.rs` 转发并把 Rust 三元组
  `x86_64-pc-windows-gnu` 映射成 zig 认的 `x86_64-windows-gnu`。
- **ar**：`ar-shim.rs` 转发给 `zig ar`（LLVM Archiver）。
- **dlltool**：`dlltool-shim.rs` 转发给 `zig dlltool`（llvm-dlltool）；
  rustup 自带的 dlltool 缺 GNU `as` 依赖，不可直接用。
- **路径必须纯 ASCII**：GNU dlltool 用 ANSI 处理路径，含中文的目录会报
  `Can't create .lib file`。

需要 Zig 时设置环境变量 `DI_ZIG` 指向 `zig.exe`（默认 `D:\work\rust\zig\zig-x86_64-windows-0.17.1\zig.exe`）。

## 路线图

- [x] 四栏布局 + 卡片网格 + 属性详情
- [x] SQLite 属性库 + JSON 种子
- [x] 分类切换 / 搜索
- [ ] 套装搭配页：选 6 件自动算套装效果与属性合计
- [ ] 属性对比页：多条目并排对比
- [ ] 收藏（本地持久化）
- [ ] 真实图标资源（当前用字形色块占位）
- [ ] 导入客户端解包数据

## 许可

MIT
