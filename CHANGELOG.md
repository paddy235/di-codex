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
| `0.10.9` | 2026-12-25 | 符文属性归位（业火系属洗炼石，符文实为固定词条+57条随机池）；资产页改读 player.json 真实数据 | [符文属性归位](#符文属性归位) |
| `0.10.8` | 2026-12-24 | 符文详情加「查看全部词条」折叠区（206 条去重文本），默认收起 | [全部词条折叠区](#全部词条折叠区) |
| `0.10.7` | 2026-12-24 | 词条池措辞更正：这套词条属「灾厄装备洗炼」体系（洗炼石 50101），符文鉴定借用同一套 | [词条池措辞更正](#词条池措辞更正) |
| `0.10.6` | 2026-12-24 | 符文详情列出真实突破属性词条池（14 条文本），不再只说「未提供」 | [符文词条池](#符文词条池) |
| `0.10.5` | 2026-12-24 | 多角色快照可选；删除「人物角色」分类；符文详情改为诚实的空态说明 | [多角色与内容调整](#多角色与内容调整) |
| `0.10.4` | 2026-12-24 | 扫码换票后自动写 account.json（修「点我已登录没反应」）；登录后新增角色确认卡 | [登录闭环修复](#登录闭环修复) |
| `0.10.3` | 2026-12-24 | 修发布包登录四点：去掉重复入口、账号密码改用系统浏览器、扫码补齐换票、引导不再指向 Python | [登录可用性修复](#登录可用性修复) |
| `0.10.2` | 2026-12-23 | 登录入口合并为唯一；图鉴为唯一公开页；扫码改纯 Rust；资产/计算器/木桩全部改用登录角色真实数据 | [登录与数据统一](#登录与数据统一) |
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

<a id="符文属性归位"></a>

### 符文属性归位 + 资产页真实数据

**2026-12-25**（`0.10.9`）

#### 1. 符文属性（k245）—— 连续修错三次，这次找到了真答案

之前 0.10.6 / 0.10.7 把**洗炼石**的词条体系挂在了符文下面，是错的。

**业火 / 地裂 / 震颤 / 戒律 / 屏障 / 破坏** 这 6 个系列属于
「灾厄装备洗炼」（洗炼石，道具 `50101`），**与符文无关**。

符文真正的属性结构：

| 类别 | 内容 |
|---|---|
| **固定词条（1 条）** | `+[值]%本装备的基础属性`（`RuneInnate_1`，id 2080/2081） |
| **随机池（57 条）** | 普攻伤害、对控制类敌人伤害、技能伤害、暴击伤害、护甲… |

来源：客户端 `data.inventory_innate_data` 里 `innateTypes == [2]` 的 84 行，
去重后 58 条（另剔除 10 条 `[调试]` GM 行）。

**4/4 实证自洽**：玩家实际符文「瑞【32】」显示的 4 条属性全部命中该池 ——
这既验证了池子正确，也说明「每个符文 = 固定 1 条 + 鉴定随机 3 条」。

客户端**没有**「符文 N → 固定属性」的映射（抽哪 3 条由服务端决定），
所以文案如实写「鉴定后随机」，不再写「未提供」。

#### 2. 我的资产（k249）—— 从假 mock 改成真实玩家数据

根因：`adopt_session()` 调 `mock_assets()`（写死假角色/假金币/假装备），
`player.json` **从未参与**资产页。

改为直接读 `data/player.json`：

- 角色名 / 职业 / 等级 / 巅峰 / 战斗等级 / 区服 / role_id 全来自 `hero`
- 属性取 `core_stats` 12 条真值
- 装备 8 件真名、宝石按星级分桶、材料按真实条数
- **没抓到的字段明确标注「未抓取」**，不再填假数字

顺手修掉两个 bug：
- 区服原显示账号库 hostnum（`700101`），改为玩家看到的 `10003`
- `adopt_session` 吞掉 `--assets=tab=N`，导致自检截图永远停第一页

<a id="全部词条折叠区"></a>

### 全部词条折叠区

**2026-12-24**（`0.10.8`）

0.10.6/0.10.7 只列出了池 2 的 14 条，用户看不到全貌。新增可折叠区：

```
▶ 查看全部词条（206 条）
```

- 数据取 `data/rune_affix_pools.json` 里 **全部 256 条文本**，排序去重后为 **206 条**
- 默认收起，避免刷屏；展开后限高 320px 可滚动
- 用 `egui::CollapsingHeader` + `id_salt`，不需要额外状态字段

新增 `rune_pools::all_texts()`（`OnceLock` 缓存，只读一次文件）。

<a id="词条池措辞更正"></a>

### 词条池措辞更正

**2026-12-24**（`0.10.7`）

用户（k239）指出：这批词条**实际上是「灾厄对装备的洗炼」**，用洗炼石，不是符文的专属突破属性。
上一版（0.10.6）把它们标题写成「鉴定可能抽到的属性」，措辞容易让人以为这些是符文自带的。

**客户端的定义**（`data.props_data` 道具 `50101`）：

| 字段 | 值 |
|---|---|
| `name` | 灾厄洗炼石 |
| `desc` | 遗落的灾厄之石，可以用来改变灾厄装备蕴含的力量。 |
| `icon` | `gui_img_item_reforgestone_zuzhou.png` |

而 `di-re/docs/rune-system.md` §5 写的是「鉴定随机出一条突破属性（**与装备洗炼同一套词条体系**）」——
两者是**共用同一套词条**，不是符文独有的池子。

**改法**：
- 标题「鉴定可能抽到的属性」→「**灾厄洗炼 / 鉴定词条池**」
- 小节标题「突破属性词条池」→「**符文系列词条池**」
- 说明文字改为：
  > 这套词条属于「灾厄装备洗炼」体系（用灾厄洗炼石，道具 50101：
  > 遗落的灾厄之石，可以用来改变灾厄装备蕴含的力量）。
  > 符文「鉴定」借用同一套词条，抽哪一条由服务端随机决定；
  > 客户端只保存词条池，不保存「符文 N → 固定属性」的对应关系。

只改措辞，数据与布局不变。

<a id="符文词条池"></a>

### 符文词条池

**2026-12-24**（`0.10.6`）

用户（k222）指出：游戏里符文鉴定后明明有属性，图鉴里却显示「客户端未提供」。
上一版（0.10.5）的结论说得太绝对。

**实际情况**：客户端确实不保存「符文 N → 固定属性」的映射（`di-re/docs/rune-system.md` §5 已确认），
但它**保存了完整的突破属性词条文本池**——就在 `di-re/out/affix_export.result.json`。

**修法**：导出词条池到 `data/rune_affix_pools.json`（256 条文本 / 42 个池），
符文详情新增「鉴定可能抽到的属性」一栏，列出池 2 的 14 条真实文本：

```
· +1.0%装备基础伤害
· 你的每个队友使你的伤害提高2.0%
· +1.0%急速
· 对恶魔造成的伤害提高5.0%
· 对野兽造成的伤害提高5.0%
· 对亡灵造成的伤害提高5.0%
· 对生命低于30%的敌人伤害提高10.0%
· 对未受过伤的敌人伤害提高10.0%
· +1.0%命中率
· 对控制类状态下的敌人伤害提高10.0%
· 普攻使目标受到的治疗效果降低5.0%
· 普攻30.0%使目标移速和攻速3秒内降低20%
· 对精英敌人造成的伤害提高50.0%
· 对有护盾的目标造成的伤害提高6.0%
```

并补充说明：
> 以上是客户端里的完整词条文本。具体某个符文鉴定出哪一条由服务端随机决定，
> 客户端不保存「符文 N → 固定属性」的对应关系，所以无法提前列出。

新增 `src/data/rune_pools.rs`（读池 + 缓存），`data/rune_affix_pools.json` 随发布包分发。

<a id="多角色与内容调整"></a>

### 多角色与内容调整

**2026-12-24**（`0.10.5`）

#### 1. 多角色可选（k193）

登录页的「角色确认」卡现在列出 `data/` 下**所有** `player*.json` 快照供选：

```
角色确认                          数据来自本机快照
本机角色  [逛逛236（player.json）]  逛逛236（player_逛逛236.json）  草莓的塔姆（player_草莓的塔姆.json）  [重新扫描]
```

点任一快照即切换数据源并重新绑定。支持命名：

| 文件 | 说明 |
|---|---|
| `player.json` | 当前默认 |
| `player_<角色名>.json` | 多快照（推荐） |
| `player-<角色名>.json` | 同上，连字符变体 |

**为什么不做「从服务器拉角色列表」**：服务器 `/get_role_list` 需要 `X-Client-Sign` 签名，尚未攻破；
客户端虽可通过 GM 命令 `gmSelectRole` 切换角色，但要求游戏正在运行且停在选人界面。
详见 `di-re/docs/2026-12-17-patch-codex.md` 的「角色列表与切换」一节。
换角色请重新抓取该角色的 `player.json`。

#### 2. 删除图鉴「人物角色」分类（k205）

`src/data/mod.rs` 新增 `HIDDEN_CATEGORIES = ["char", "role"]`，**只在读取时过滤**，
`data/seed.json` 与库里的行都不删，随时可恢复。

状态栏条目数同步排除，避免「分类只剩 6 个、总数却还含着 4 条 char」的自相矛盾。
实测：左侧分类从 7 → 6，条目数 2234 → 2230。

#### 3. 符文详情改为诚实的空态说明（k203）

客户端**不存在**「符文 N → 固定词条」的映射 —— 符文不携带固定数值词条，
效果来自**鉴定**时随机产出的「突破属性」，绑定关系在服务端运行时随机。

所以不再复用空框，而是明确说明：

```
魔法属性                              鉴定随机产出
  该符文暂无魔法属性数据（客户端未提供）
  符文·奥德 不携带固定词条：拿到后需「鉴定」，随机获得 1 条突破属性。

突破属性词条池                        6 系列 × 5 条
  [业火] [地裂] [震颤] [戒律] [屏障] [破坏]
  每个系列 5 条词条。鉴定从全部系列等概率随机出一条；集齐 3 条同系列可激活套装属性。
```

词条池部分有客户端原文证据（`UI[46864]`、`UI[52135]`）。
保留了 `if !e.stats.is_empty()` 兜底：将来若补上数据会自动变成正常属性表。

新增通用 `widgets::empty_hint()`，供后续空态复用。

<a id="登录闭环修复"></a>

### 登录闭环修复

**2026-12-24**（`0.10.4`）

#### 1. 扫码成功后点「我已登录」没反应

**这是 0.10.3 引入的回归。** `finish_login()` 读 `data/account.json`，
但全项目**没有任何 Rust 代码写它** —— 一直由 `di-re/tools/login_proxy.py` 生成。
0.10.3 把账号密码登录改成系统浏览器后，那个脚本不再运行，就没人写 account.json 了。

修法：扫码换到 ticket 的那一刻就地构造账号记录并落盘。

```rust
// 新增 AccountInfo::from_qr_ticket() + AccountInfo::save()
if let Some(t) = self.qr.ticket.clone() {
    let acc = auth::AccountInfo::from_qr_ticket(&t);
    acc.save()?;          // 写 data/account.json
    self.account = Some(acc);
}
```

`AccountInfo` 补了 `Serialize`。

#### 2. 登录后没有角色确认界面

**现状说明**：本工具的角色数据来自本机 `player.json` 快照，**没有服务器角色列表**。
`player.json` 里 `hero` 是单个对象而非数组；di-re 的 `capture_role.py` 也写明
「扫码由人完成，工具只负责登录之后的取证，等游戏进程出现 → 附加 → 挂探针 → 抓取」。

所以做的是**角色确认卡**（不是选择器）：

```
角色确认                          数据来自本机快照
逛逛236   死灵法师   区服 203
[等级 60] [巅峰 2872] [战斗等级 65052] [属性 12 项] [物品 60 件] [宝石 40 颗]
确认无误后，点左侧「我的资产」「玩家」等菜单查看详细数据。
本工具暂不支持多角色切换：角色数据是登录后从游戏里抓的本机快照，
不是服务器下发的角色列表。换角色请重新抓取 player.json。
```

登录成功的提示也改成明确的下一步（指向顶栏账号按钮与左侧菜单）。

<a id="登录可用性修复"></a>

### 登录可用性修复

**2026-12-24**（`0.10.3`）

用户装了 v0.10.2 后报四个问题，全部修复。

#### 1. 顶栏有两个「登录」

`tabs` 里有一个「登录」页签，顶栏右侧又有一个红色「登录」按钮。
删掉页签（数组 8→7），登录入口只保留顶栏按钮。

顺带修了按钮判断登录态的 bug：原来读 `assets.logged_in`（模拟布尔），
改成读 `login.session`（真实会话），现在未登录显示「登录」、登录后显示角色名。

#### 2. 账号密码登录报「找不到 di-re 目录」

原来拉起 `di-re/tools/login_proxy.py`（Python + Playwright）。
但发布包是 single-exe，**根本没带 di-re**，所以必然报错。

`login_proxy.py` 自己论证过：URS 登录走 iframe 桥 + `webzjcookiecheck` + `utid`
+ 浏览器指纹，HTTP 直连全部 `401 dt:02`，必须用真实浏览器 —— 所以不能纯 Rust 重写。

改为 **Rust 直接调系统默认浏览器**打开官方登录页：
`https://di.cbg.163.com/cgi/mweb/show_login`。
**不需要 Python，不需要 di-re，开箱即用。**

#### 3. 扫码确认后卡在「正在换取登录票据」

原来只实现了 `create_login` / `image` / `query` 三步，
`status=2` 时只改了提示文字、**没有任何后续动作**。

补上漏掉的第四步 —— 用 `code` 换游戏 ticket：

```
GET loadingbaycn.webapp.163.com/app/v1/third_party_account/ticket
    ?code=<code>&app_id=44&device_id=<本机指纹>
→ {"data":{"ticket":"AAAA..."}}
```

换到票后文案变为「扫码登录成功：已换到游戏票据。点「我已登录」绑定角色数据」。

#### 4. 「本机数据」引导去跑 Python 脚本

原文案：`还没有玩家数据：先跑 di-re/tools/export_player_for_codex.py`
—— 指向用户手上没有的脚本，且要跑 Python。

改为：「本机还没有角色数据。请先用「账号密码」或「扫码」登录，
登录后本工具会自动读取你的角色资料。」
占位符也从「（未找到 player.json）」改为「（本机还没有角色数据）」。

<a id="登录与数据统一"></a>

### 登录与数据统一

**2026-12-23**（`0.10.2`）

这一版把「登录」和「各页面数据来源」彻底理顺，修掉 5 个问题。

#### 1. 登录入口只保留一个

原来有两处登录：`登录` 页（本机数据 / 扫码 / 账号密码），以及 `我的资产` 里的
「登录藏宝阁」弹窗（要输商品号）。后者已整块删除（`login_window()` 123 行），
点「我的资产」时若未登录直接跳 `登录` 页。全应用现在**只有一处登录入口**。

#### 2. 图鉴是唯一公开页

未登录时左侧导航**只渲染「图鉴」和「登录」两个页签**，其余页签不出现（不是灰按钮）。
另外在页面分发前加了兜底，挡住 `--page=assets` 这类启动参数绕过门禁。

#### 3. 我的资产去掉商品号

删掉了整条「藏宝阁数据源」工具栏（区服输入框 + 商品号输入框 + 拉取按钮）。
资产数据改为直接取登录会话，不再走藏宝阁 CDN。

#### 4. 扫码登录改为纯 Rust

之前是拉起 `di-re/tools/qr_login.py` 子进程 + 弹出终端窗口。
现在 `src/ui/qr_login.rs` 直接用 WinHTTP 调 mpay 三个接口：

| 步骤 | 接口 | 返回 |
|---|---|---|
| 1 | `create_login` | `{"uuid":"..."}` |
| 2 | `image` | PNG 390×390 |
| 3 | `query` | `{"qrcode":{"status":0/1/2}}` |

**二维码由服务端直接返回 PNG**，本地不用生成，也就不需要 `qrcode` 之类依赖。
拿到图后转 `egui` 纹理，直接在界面里 260×260 显示，状态实时更新。
不依赖 Python、不弹终端。

> 顺带一个坑：注册表里的 `device_id` 是 Qt 写的 **base64 包装的 `@ByteArray(...)`**，
> 解出来才是 `amawtsyaaxojduge-d`。已内置最小 base64 解码器。

#### 5. 资产 / 伤害计算器 / 木桩全部改用登录角色真实数据

| 页面 | 改前 | 改后 |
|---|---|---|
| 我的资产 | 只认一个模拟布尔，登录成功也显示未登录 | 从 `auth::Session` 构建 |
| 伤害计算器 | `formula::Panel` 写死「死灵法师 逛逛236」的实读值 | `from_player()` 取 `core_stats` 实际值 |
| 木桩训练场 | `sim::Panel` 写死同一套 | `from_player()` 同上 |

实测：面板伤害从硬编码 `36840.09` 变为当前角色的 **65052**（= 魔法攻击强度），
增伤 74.5%、护甲穿透 5598、暴击率 19.0%、PvP 暴击率 54.0%、PvP 暴伤 48.5% 全部对得上。
`core_stats` 里没有的字段（如「护甲」）保留原默认值，不会把面板拉到 0。

#### 附带修复

检查更新窗口的「关闭」按钮点了没反应 —— 根因是函数末尾 `up.open = open;`
无条件覆盖了按钮设的 `up.open = false`。改用标记变量把「用户点了关闭」带出闭包再合并。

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
| `0.10.9` | 2026-12-25 | Rune affixes corrected (the 6-element set belongs to the reforge stone; runes use 1 fixed + 57 random pool); assets page now reads real player.json data | [Rune affix correction](#rune-affix-correction) |
| `0.10.8` | 2026-12-24 | Rune details gained a collapsible "view all affixes" section (206 deduplicated texts), collapsed by default | [All-affix collapsible](#all-affix-collapsible) |
| `0.10.7` | 2026-12-24 | Wording fix: these affixes belong to the Calamity equipment reforge system (reforge stone 50101); rune appraisal borrows the same pool | [Affix pool wording fix](#affix-pool-wording-fix) |
| `0.10.6` | 2026-12-24 | Rune details now list the real breakthrough-affix pool (14 texts) instead of only saying "not provided" | [Rune affix pools](#rune-affix-pools) |
| `0.10.5` | 2026-12-24 | Multi-role snapshots selectable; removed the "Characters" category; rune details now show an honest empty-state note | [Multi-role and content changes](#multi-role-and-content-changes) |
| `0.10.4` | 2026-12-24 | Auto-write account.json after QR ticket (fixes "I have logged in" doing nothing); role confirmation card after login | [Login loop fixes](#login-loop-fixes) |
| `0.10.3` | 2026-12-24 | Fixed four login problems in the shipped package: duplicate entry, password login via system browser, QR ticket exchange, no more Python guidance | [Login usability fixes](#login-usability-fixes) |
| `0.10.2` | 2026-12-23 | Single login entry; codex is the only public page; QR login in pure Rust; assets / calculator / dummy all use the logged-in role's real data | [Login and data unification](#login-and-data-unification) |
| `0.10.1` | 2026-12-23 | Dropped the jsDelivr mirror: manifest readable but asset blocks 403, users got stuck downloading | [Mirror cleanup](#mirror-cleanup) |
| `0.10.0` | 2026-12-23 | Mainline merge: self-update + CBG codex + dummy / login / player panels | [Mainline merge](#mainline-merge) |
| `0.1.0` | 2026-12-19 | Cultivation systems in the demo (gems / runes / enchants / rerolls) | [Demo stage](#demo-stage) |
| `0.1.0` | 2026-12-19 | Training-dummy demo: a playable replica of the in-game arena | [Demo stage](#demo-stage) |
| `0.1.0` | 2026-12-19 | Client-free dummy DPS calculator (formula RE + measured calibration) | [DPS calculator](#dps-calculator) |
| `0.1.0` | 2026-12-18 | Fixed the build (egui 0.29→0.32); added dummy-ground UI | [Usability fixes](#usability-fixes) |
| `0.1.0` | 2026-12-18 | Repository initialised: codex Rust + egui sources | [Initial](#initial) |

> From `0.10.0` on, the version tracks `Cargo.toml` and each release is tagged (`v0.10.0`, `v0.10.1`, …).
> Records earlier than `0.10.0` still read `0.1.0`; index dates are **commit dates**.

Version numbers come from the `version` field in `Cargo.toml`.

> This file only records work that is **committed and in the repository**. Uncommitted local changes are excluded.

---

<a id="mainline-merge"></a>

### Mainline merge

**2026-12-23** (`0.10.0`)

Merged di-codex's **two independent histories** into a single mainline. The same Gitee
repository previously carried two unrelated lines:

* `master` — codex demo + dummy ground + damage calculator + login / player panels
* `main` — real codex data + CBG layout + self-update (v0.7.0 → v0.9.1)

They shared no root commit. `master` became the base and all of `main`'s capabilities
were folded in.

**What came over**

| Capability | Source | Notes |
|---|---|---|
| Self-update | `main` v0.9.0 | `src/update/*`: manifest probe → chunked download → SHA-256 check → unpack/merge → replace and restart |
| CBG-style codex | `main` v0.9.1 | `src/ui/{cbgstyle,icons,assets}.rs`: framed grid, red section bars, star marks, hover popovers |
| Full codex data | `main` v0.7.0+ | `data/seed.json`, 2234 entries: legendary 1928 / sets 144 / gems 99 / runes 35 / classes 20 / pets 4 / roles 4 |
| Real icons | `main` | 2367 images (legendgear / setgear / gems2 / classface / gems / runes) |
| "My assets" page | `main` v0.8.0 | nine-tab asset view modelled on a CBG listing |
| Release tooling | `main` | `tools/{make_update,push_update_repo,pack_release}.py` |

**What was kept** (business logic untouched)

Dummy ground (`src/sim/`), damage calculator, the three login methods (`src/auth.rs`),
the player panel, and the two headless self-tests `--selftest` / `--selftest-login`.

---

<a id="mirror-cleanup"></a>

### Mirror cleanup

**2026-12-23** (`0.10.1`)

The update manifest listed a jsDelivr mirror as a fallback source. The manifest itself
was readable over that mirror, but **asset blocks returned 403**, so a user whose
primary source failed would get stuck in the download stage with a manifest that looked
fine. The mirror was removed from the manifest; the primary source plus the remaining
fallback behave normally. Verified end-to-end: manifest 200, asset blocks previously 403
now 200, and no silent fallback to the broken mirror.

---

<a id="rune-affix-correction"></a>

### Rune affix correction + real asset data

**2026-12-25** (`0.10.9`)

#### 1. Rune affixes (k245) — wrong three times, now verified

0.10.6 / 0.10.7 attached the **reforge-stone** affix family to runes, which was wrong.

**Ember / Earthrift / Tremor / Discipline / Barrier / Destruction** belong to
Calamity equipment reforging (stone item `50101`), not to runes.

Real rune structure:

| Kind | Content |
|---|---|
| **Fixed (1)** | `+[value]% base attributes of this item` (`RuneInnate_1`, id 2080/2081) |
| **Random pool (57)** | basic-attack damage, damage to controlled enemies, skill damage, crit damage, armor… |

Source: 84 rows with `innateTypes == [2]` in `data.inventory_innate_data`,
deduplicated to 58 (10 `[debug]` GM rows excluded).

**4/4 cross-check**: the four affixes shown on the player's actual rune all hit this pool,
which both validates the pool and confirms "1 fixed + 3 identified-random" per rune.

There is **no** static `rune → fixed affix` mapping in the client (the 3 picked are
server-side), so the copy now says "random after appraisal" instead of "unavailable".

#### 2. My assets (k249) — fake mocks replaced with real data

Root cause: `adopt_session()` called `mock_assets()` (hardcoded fake character/currency/gear);
`player.json` was never wired into the assets page.

Now reads `data/player.json` directly:

- name / class / level / paragon / combat rating / server / role_id from `hero`
- 12 real attributes from `core_stats`
- 8 real equipment names, gems bucketed by star, materials counted from real rows
- fields that were not captured are **explicitly labelled "not captured"** instead of faked

Also fixed: server shown as account hostnum (`700101` → `10003`), and
`adopt_session` swallowing `--assets=tab=N`.

<a id="all-affix-collapsible"></a>

### All-affix collapsible

**2026-12-24** (`0.10.8`)

0.10.6/0.10.7 only listed the 14 texts of pool 2, so the full picture was invisible.
Added a collapsible section:

```
▶ View all affixes (206)
```

- Takes all **256 texts** from `data/rune_affix_pools.json`; sorted and deduplicated → **206**
- Collapsed by default to avoid flooding; opens into a 320px scrolling area
- Uses `egui::CollapsingHeader` with `id_salt`, so no extra state field is needed

New `rune_pools::all_texts()` (cached in a `OnceLock`, file read once).

<a id="affix-pool-wording-fix"></a>

### Affix pool wording fix

**2026-12-24** (`0.10.7`)

A user (k239) pointed out that these affixes are really the **Calamity equipment reforge**
system (using a reforge stone), not a rune-specific breakthrough affix set. The 0.10.6
heading "possible appraisal results" implied they were innate to runes.

**Client definition** (`data.props_data`, item `50101`):

| Field | Value |
|---|---|
| `name` | 灾厄洗炼石 (Calamity reforge stone) |
| `desc` | 遗落的灾厄之石，可以用来改变灾厄装备蕴含的力量。 |
| `icon` | `gui_img_item_reforgestone_zuzhou.png` |

Meanwhile `di-re/docs/rune-system.md` §5 states appraisal rolls a breakthrough affix
"from the **same affix system as equipment reforging**" — the pool is shared, not rune-only.

**Changes:**
- Heading "possible appraisal results" → "**Calamity reforge / appraisal affix pool**"
- Section title "breakthrough affix pool" → "**Rune series affix pool**"
- Explanatory text now names the reforge stone (item 50101) and says rune appraisal
  borrows the same pool, with the roll decided server-side.

Wording only; data and layout unchanged.

<a id="rune-affix-pools"></a>

### Rune affix pools

**2026-12-24** (`0.10.6`)

A user (k222) pointed out that runes clearly do have properties in-game while the codex
showed "not provided by the client". The 0.10.5 conclusion was too absolute.

**What is actually true:** the client does not store a "rune N → fixed affix" mapping
(confirmed in `di-re/docs/rune-system.md` §5), but it **does** ship the complete
breakthrough-affix text pool — in `di-re/out/affix_export.result.json`.

**Fix:** export that pool to `data/rune_affix_pools.json` (256 texts / 42 pools) and add a
"possible appraisal results" section to rune details, listing the 14 real texts of pool 2.

Added with the note that which one a given rune rolls is decided server-side.

New module `src/data/rune_pools.rs` loads and caches the pool;
`data/rune_affix_pools.json` ships with the release.

<a id="multi-role-and-content-changes"></a>

### Multi-role and content changes

**2026-12-24** (`0.10.5`)

#### 1. Multiple roles selectable (k193)

The role card on the login page now lists **every** `player*.json` snapshot under `data/`:

```
Role confirmation                  data from local snapshot
Local roles  [A（player.json）]  [A（player_A.json）]  [B（player_B.json）]  [Rescan]
```

Clicking a snapshot switches the data source and rebinds.

| File | Meaning |
|---|---|
| `player.json` | current default |
| `player_<role>.json` | multi-snapshot (recommended) |
| `player-<role>.json` | same, hyphen variant |

**Why not fetch the role list from the server:** `/get_role_list` requires an
`X-Client-Sign` signature that has not been broken; the client does expose `gmSelectRole`,
but it requires the game to be running and sitting on the character-select screen.
See the "role list and switching" section of `di-re/docs/2026-12-17-patch-codex.md`.
To switch roles, capture that role's `player.json` again.

#### 2. Removed the "Characters" category (k205)

`src/data/mod.rs` gained `HIDDEN_CATEGORIES = ["char", "role"]`, filtered **on read only** —
`data/seed.json` and the database rows are untouched and reversible.

The status-bar entry count excludes them too, so the header no longer contradicts the list.
Measured: categories 7 → 6, entries 2234 → 2230.

#### 3. Rune details show an honest empty state (k203)

The client has **no** "rune N → fixed affix" mapping — runes carry no fixed numeric affixes;
effects come from **appraisal**, which rolls a random breakthrough property server-side.

So the empty box was replaced with an explicit explanation, plus the part that does exist
(the affix pool, backed by client strings `UI[46864]` and `UI[52135]`).

An `if !e.stats.is_empty()` fallback keeps it forward-compatible: if data ever arrives,
it renders as a normal property table without layout changes.

Added a reusable `widgets::empty_hint()` for future empty states.

<a id="login-loop-fixes"></a>

### Login loop fixes

**2026-12-24** (`0.10.4`)

#### 1. "I have logged in" did nothing after a successful QR scan

**This was a regression introduced in 0.10.3.** `finish_login()` reads `data/account.json`,
but **no Rust code ever writes it** — it was always produced by
`di-re/tools/login_proxy.py`. Once 0.10.3 moved password login to the system browser,
that script stopped running and nothing wrote the file any more.

Fix: build and persist the account record at the moment the QR ticket arrives.

```rust
// new AccountInfo::from_qr_ticket() + AccountInfo::save()
if let Some(t) = self.qr.ticket.clone() {
    let acc = auth::AccountInfo::from_qr_ticket(&t);
    acc.save()?;          // writes data/account.json
    self.account = Some(acc);
}
```

`AccountInfo` gained a `Serialize` derive.

#### 2. No role confirmation screen after login

**Context:** character data comes from a local `player.json` snapshot — there is
**no server-side role list**. `hero` in `player.json` is a single object, not an array,
and di-re's `capture_role.py` states that signing in is done by a human and the tool only
collects evidence afterwards (wait for the game process → attach → install probes → capture).

So what was built is a **role confirmation card**, not a role picker:

```
Role confirmation                 data from local snapshot
逛逛236   Necromancer   Server 203
[Level 60] [Paragon 2872] [CR 65052] [12 stats] [60 items] [40 gems]
Once confirmed, use the left-hand menus ("My assets", "Player", …) for details.
Multi-role switching is not supported: role data is a local snapshot captured after
sign-in, not a server-issued role list. To switch roles, capture player.json again.
```

The post-login message now also states the concrete next step (account button in the top
bar, plus the left-hand menus).

<a id="login-usability-fixes"></a>

### Login usability fixes

**2026-12-24** (`0.10.3`)

Four problems reported after installing v0.10.2 — all fixed.

#### 1. Two "Login" entries in the top bar

The `tabs` array carried a "Login" page tab and the top-right corner had a red
"Login" button as well. The tab was removed (array 8→7); the button is the only entry.

Also fixed how the button decides its state: it read `assets.logged_in` (a mock boolean),
now it reads `login.session` (the real session). It shows "Login" when signed out and the
role name when signed in.

#### 2. Password login failed with "cannot find di-re directory"

It used to spawn `di-re/tools/login_proxy.py` (Python + Playwright). The release is a
single exe and **does not ship di-re**, so this could only ever fail.

`login_proxy.py` itself documents that URS login goes through an iframe bridge plus
`webzjcookiecheck` / `utid` / browser fingerprint, with every direct HTTP attempt
returning `401 dt:02` — a real browser is required, so it cannot be rewritten in pure Rust.

It now **launches the system default browser** at the official page
`https://di.cbg.163.com/cgi/mweb/show_login` via `cmd /C start`.
**No Python, no di-re, works out of the box.**

#### 3. QR flow stalled at "exchanging login ticket"

Only three endpoints were implemented (`create_login` / `image` / `query`); on
`status=2` the code merely changed the hint text and **did nothing else**.

The missing fourth step is now implemented — exchange `code` for a game ticket:

```
GET loadingbaycn.webapp.163.com/app/v1/third_party_account/ticket
    ?code=<code>&app_id=44&device_id=<device fingerprint>
→ {"data":{"ticket":"AAAA..."}}
```

Once a ticket arrives the hint becomes
"QR login succeeded: game ticket obtained. Click 'I have logged in' to bind role data".

#### 4. "Local capture" pointed users at a Python script

The old text said `还没有玩家数据：先跑 di-re/tools/export_player_for_codex.py`
— a script the user does not have, and it required Python.

Now it reads: "No role data on this machine yet. Sign in with password or QR first;
the tool reads your role data automatically once you are signed in."
The placeholder changed from "(player.json not found)" to "(no role data on this machine)".

<a id="login-and-data-unification"></a>

### Login and data unification

**2026-12-23** (`0.10.2`)

This release sorts out "login" and "where each page gets its data", fixing five problems.

#### 1. One login entry only

There used to be two: the `Login` page (local capture / QR / password), and a
"log in to CBG" dialog inside `My assets` that asked for a listing number.
The latter is gone entirely (`login_window()`, 123 lines). With no session,
`My assets` now jumps straight to the `Login` page.

#### 2. The codex is the only public page

When logged out, the left navigation renders **only `Codex` and `Login`** — the other
tabs are absent rather than greyed out. A guard before page dispatch also blocks
bypasses such as `--page=assets`.

#### 3. No more listing numbers in My assets

The whole "CBG data source" toolbar (server field + listing number + fetch button)
was removed. Assets now come from the login session, not the CBG CDN.

#### 4. QR login is pure Rust

It used to spawn `di-re/tools/qr_login.py` in a console window. Now
`src/ui/qr_login.rs` calls the three mpay endpoints over WinHTTP:

| Step | Endpoint | Returns |
|---|---|---|
| 1 | `create_login` | `{"uuid":"..."}` |
| 2 | `image` | PNG 390×390 |
| 3 | `query` | `{"qrcode":{"status":0/1/2}}` |

**The server returns the QR image directly as PNG**, so nothing has to be generated
locally — no `qrcode` dependency. The bytes become an `egui` texture shown at 260×260
with live status, no Python and no console window.

> Gotcha: the `device_id` in the registry is Qt's **base64-wrapped `@ByteArray(...)`**;
> it decodes to `amawtsyaaxojduge-d`. A minimal base64 decoder is built in.

#### 5. Assets / calculator / dummy all use the logged-in role's real data

| Page | Before | After |
|---|---|---|
| My assets | only a mock boolean, showed "logged out" even after login | built from `auth::Session` |
| Damage calculator | `formula::Panel` hard-coded one character's readings | `from_player()` reads `core_stats` |
| Dummy ground | `sim::Panel` hard-coded the same set | `from_player()` likewise |

Measured: panel damage went from a hard-coded `36840.09` to the current role's
**65052** (= magic attack power); hurt increase 74.5%, armor penetration 5598,
crit 19.0%, PvP crit 54.0%, PvP crit damage 48.5% — all matched.
Fields absent from `core_stats` (e.g. `armor`) keep their old defaults rather than
collapsing to zero.

#### Also fixed

The "Close" button in the update dialog did nothing: the function ended with an
unconditional `up.open = open;` that overwrote the `up.open = false` set by the
button. A flag now carries "user clicked close" out of the closure and merges both paths.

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
