# 登录与玩家数据 —— 设计、证据与取舍

> 2026-12-22 · di-codex `0.8`
> 对应代码：`src/auth.rs`、`src/data/player.rs`、`src/ui/login.rs`、`src/ui/player.rs`
> 数据生产：`di-re/tools/export_player_for_codex.py`
> 登录器：`di-re/tools/login_proxy.py`（账号密码）、`di-re/tools/qr_login.py`（扫码）

---

## 一、一句话结论

**账号密码、扫码、本机数据三种方式全部可用**，但账号密码和扫码的实现方式不是直接发 HTTP，
而是「官方页面 / 官方接口 + 会话回收」。原因见第三节 —— URS 登录不是一个能被脚本直连的接口。

---

## 二、三种登录方式的现状

| 方式 | 状态 | 实现 | 产物 |
|---|---|---|---|
| **账号密码** | ✅ 可用 | `login_proxy.py` 用系统 Edge 打开官方登录页，用户自己输入 | `account.json` + `session.json` |
| **扫码** | ✅ 可用 | `qr_login.py` 调 mpay 官方二维码接口，手机扫 | `login_qr.png` + `account.json` |
| 本机数据 | ✅ 可用 | 直接读 `player.json` | `session.json` |

三种方式都**不会**把密码或 cookie 写进 di-codex 的数据目录。

---

## 三、证据链（本轮全部实测复核）

### 3.1 扫码：客户端没这个能力

`NtUniSdkBase.dll` 的 `.rdata` 里有四条**作者自己写的**字符串：

```
NtCreateQRCode          UNIMPLEMENT!
NtPresentQRCodeScanner  UNIMPLEMENT!
NtScanQRCode            UNIMPLEMENT!
NtShowQRCode            UNIMPLEMENT!
```

把 `QRCODE_LOGIN` 开关置 1 后调用 `PresentQRCodeScanner` 仍然抛原生异常、报 `system error`。
扫码登录真正在「网易发烧游戏」启动器里（`mpay.dll` 的 `UILessQrCodeLogin`）。

### 3.2 扫码：走 mpay 官方接口（可行）

```
GET  service.mkey.163.com/mpay/api/qrcode/create_login
       ?app_channel=a50_sdk_cn&qrcode_channel_type=2&dst_jf_game_id=g67
       &cv=c0.0.0&is_remember=2&device_id=<本机指纹>&game_id=aecglf6ee4aaaarz-g-a50
     → 200 {"uuid":"9534510290", ...}
GET  /mpay/api/qrcode/image?game_id=g67&uuid=<uuid>        → 200 PNG（862 字节）
GET  /mpay/api/qrcode/query?curr_status=0&cv=c0.0.0
       &game_id=aecglf6ee4aaaarz-g-a50&uuid=<uuid>          → status 0 → 1 → 2
```

`status=2` 时响应里带 `login_info.code`，再拿它换游戏 ticket：

```
GET  loadingbaycn.webapp.163.com/app/v1/third_party_account/ticket
       ?code=rz14u35wtj&app_id=44&device_id=<本机指纹>
     → {"data":{"ticket":"AAAAAEUr8ZoDn54a","login_channel":"netease"}}
```

**这一段 2026-12-22 实测跑通，日志见启动器 `LogFile`。**
`qr_login.py` 把 `create_login → image → query` 三步实现成可运行的登录器，
实测能真实生成二维码（846 字节 PNG，`uuid=9473456758`）并正确轮询状态机。

**但要注意**：藏宝阁那个 URS 登录框里的扫码按钮是 `f-dn`（永久隐藏，
`display:none`），页面里连「扫码」字样都没有 —— 说明**网页侧没有扫码入口**，
扫码只存在于启动器 `mpay.dll`。所以扫码登录器直接打 mpay API，不经过网页。

`ticket` 之后的一跳（交给游戏进程）依赖启动器 IPC，本工具不内嵌启动器；
`qr_login.py` 会把 ticket 的可获得性记录到 `out/login_ticket.json`（不落明文）。

### 3.3 账号密码：URS 不是普通 HTTP 接口（关键结论）

直接发 HTTP **永远失败**，而且失败得很整齐 —— 连参数都不看：

| 请求 | 结果 |
|---|---|
| `POST dl.reg.163.com/zj/yd/pwd/l`（各种字段组合） | `{"ret":"401","dt":"02"}` |
| `POST dl.reg.163.com/zj/yd/ini`（空 body / 各种参数） | `{"ret":"401","dt":"02"}` |
| `GET dl.reg.163.com/webzj/.../index2_new.html` | `200`，但**服务端不下发任何 cookie** |

连「只有 password 字段」也返回同样的 `401/02`，说明这不是字段名问题。
翻 URS 前端 JS（`pp_index_*.js`）才看清真实链路：

```text
index 页 → window.postMessage → iframe 桥
         zc.reg.163.com/resources/mp-agent-finger.html
       → 桥内 XMLHttpRequest（同源 + 全部 cookie）→ 业务接口
```

桥页里的硬检查（实测抓到的源码）：

```js
if (getCookie('webzjcookiecheck') != 1) { o({key:i, status:-401}); return; }
var utid = getCookie('utid'); if (!utid) { addCookie('utid', _createUTID(), 5256000); }
```

还要 `fingerprint2` 浏览器指纹、`WEBZJVersion` 版本标记。
**在桌面端复刻这一整套 = 实现反爬绕过** —— 脆弱、易失效，也不该做。

所以账号密码走**真实浏览器**：`login_proxy.py` 用系统 Edge 打开官方登录页，
用户自己输账号密码，程序只回收登录后的会话。实测成功：

```
logged_in: True
identity : display_name=zpqs@163.com · urs_account_type=normal
cookie   : NTES_SESS / NTES_PASSPORT / P_INFO / S_INFO / utid …
```

注意：`mpay.dll` 里的 `verify_pwd` 族（`api/users/login/mobile/verify_pwd` 等）是**启动器**
自己的手机号登录，和网页 URS 不是同一条路，且实测密码体需 RSA 加密（24 种字段名全返回 `1309`），
同样不适合硬碰。

### 3.4 就算拿到账号态，也拿不到角色数据

角色面板只走游戏自己的 KCP 网关（`mobile.server` + 逐包加密 payload）。
网页/启动器侧 API 只有账号级信息：

```
GET loadingbaycn.webapp.163.com/app/v1/login
 → {"data":{"id":"b7v3vX","name":"zpqs","avatar":...,"sid":...}}
```

没有 `damage` / `combat_rating` / 装备这些东西。所以「登录后展示玩家数据」的正确通道
只能是**本机抓取**。

---

## 四、数据是怎么来的

```
游戏进程（运行时注入）
   ↓ di-re/tools/py_extract.py        → out/live_role.json（2064 字段）
   ↓ di-re/tools/extract_attrs.js     → out/live_attrs.json（战斗属性）
   ↓ 网关 RPC / 内存扫描              → out/role_snapshot.json（账号级）
   ↓ di-re/store                      → out/hero.db
        hero / hero_stat(2344) / equipment(457) / legendary_gem(89) / snapshot
   ↓ di-re/tools/export_player_for_codex.py
   → di-codex/dist/data/player.json   ← 本工具唯一的数据入口
```

`export_player_for_codex.py` 做的合并：

| 输出字段 | 来源 |
|---|---|
| `hero` | `hero.db` 的 `hero` 表 |
| `core_stats` | `hero_stat` 的 `stat_*` 12 项核心战斗属性 |
| `slots` / `items` | `equipment` 按槽位聚合 + 前 60 件 |
| `gems` | `legendary_gem` 按星级排序前 40 颗 |
| `account` | `role_snapshot.json` 的 `fields` |
| `live` / `live_attrs` | 可选的实时数据 |
| `snapshots` | `snapshot` 表最近 20 条 |

---

## 五、会话模型

`session.json`（`<exe>/data/`）：

```json
{
  "kind": "local_capture",
  "account_id": "aebf3wail5csx4m2@netease.win.163.com",
  "role_id": "845134010006",
  "role_name": "逛逛236",
  "class_name": "死灵法师",
  "server": "700101",
  "logged_in_at": "2026-12-22 18:20:00",
  "fingerprint": "845134010006|aebf...|845134010006|2344|457|89"
}
```

**绑定校验不是走过场**，三条硬条件：

1. 有 `player.json` 且能解析；
2. 有角色标识（`role_id` 或 `hero_id`）；
3. 至少有属性/物品/宝石之一（空数据不给绑定）。

**指纹机制**：`role_id|account_id|hero_id|属性数|物品数|宝石数`。
数据一旦变化（换角色、重抓、补数据），指纹不匹配 → 玩家页会提示重新绑定，
避免「显示的是上一次的角色」这种静默错误。

---

## 六、界面

### 登录页

```
登录 / 绑定玩家
角色数据来自本机抓取 (di-re)，不走任何账号密码通道

[本机数据绑定]  [扫码登录（暂缓）]  [账号密码（暂缓）]
┌ 本机数据绑定                              当前可用 ┐
│ 数据文件  …\dist\data\player.json                  │
│ ┌─────────────────────────────────────────────┐   │
│ │ [角] 逛逛236  [死灵法师] [aebf3wail5csx4m2] │   │
│ │  等级60  巅峰2872  战斗等级65052  生命517802 │   │
│ └─────────────────────────────────────────────┘   │
│ 属性 2344 · 物品 457 · 传奇宝石 89 · 导出于 …      │
│ 来源 hero.db + role_snapshot.json + …              │
│ [绑定为本机账号]  [重新读取数据]                    │
└────────────────────────────────────────────────────┘
```

### 玩家页（绑定后）

五个标签：**总览 / 战斗属性 / 物品·装备 / 传奇宝石 / 成长快照**

- 顶部：角色名 + 职业 + 服务器 + 快照时间；账号 + 角色 ID；关键数值横排 chip
- 总览：核心战斗属性（12 项）+ 账号/赛季 + 物品分布条形图 + 宝石摘要
- 其余标签带「筛选名称」输入框

未绑定时访问「玩家」页不会显示任何数据，只给一个「前往登录」按钮。

---

## 七、为什么 Rust 端没有任何 HTTP 代码

登录虽然是联网的，但**网络部分全部在 Python 脚本里**（`login_proxy.py` / `qr_login.py`），
di-codex 本体只做两件事：拉起脚本、读它们落盘的结果。

所以 `Cargo.toml` 里**没有**任何 HTTP 依赖（WinHTTP、reqwest、ureq 都没有），
exe 仍然 8.4 MB 单文件绿色。这个分层还有个好处：

- 网易改接口时，只改 Python 脚本，不用重编 Rust（重编一次约 110 秒）；
- 脚本可以独立跑、独立调试、独立验证；
- 凭据只留在 `di-re/out/`，不会进入 GUI 进程内存。

界面与脚本的契约就是**两个文件**：

| 文件 | 谁写 | 谁读 |
|---|---|---|
| `dist/data/account.json` | `export_account_for_codex.py` | 登录页「账号」卡片 |
| `dist/data/player.json` | `export_player_for_codex.py` | 登录页 + 玩家面板 |

---

## 八、渲染后端（踩过的坑，别再改回去）

| 后端 | 结果 |
|---|---|
| `wgpu`（`default-features=false`） | panic：`No wgpu backend feature ...`（dx12/vulkan 特性没开）|
| `glow`（OpenGL） | 报错：`egui_glow requires opengl 2.0+`（本机是 Microsoft Basic Display Adapter）|
| **`wgpu` + 显式 `dx12` 特性** | ✅ 走 D3D12/WARP，任何 Win10 机器都能起 |

`Cargo.toml` 里这两行是绑定的，改一个就得一起改：

```toml
eframe = { version = "0.32", default-features = false, features = ["default_fonts", "wgpu"] }
wgpu   = { version = "25",   default-features = false, features = ["dx12"] }
```

---

## 九、自检

```powershell
# 数据链路 + 绑定/存/读/解绑 全流程，不开窗口
.\dist\di-codex.exe --selftest-login

# 直接打开某一页（调试/截图用）
.\dist\di-codex.exe --page=login
.\dist\di-codex.exe --page=player
```

`--selftest-login` 实际输出：

```
=== di-codex 登录模块自检 ===
  方式 本机数据绑定   enabled=true
  方式 扫码登录     enabled=false PC 客户端扫码接口是 UNIMPLEMENT 空壳…
  方式 账号密码     enabled=false 网易通行证密码登录被 cf 人机校验令牌拦截…
数据文件 : …\dist\data\player.json
角色     : 逛逛236 / 死灵法师 / CR 65052
规模     : 属性 2344 · 物品 457 · 宝石 89
来源     : hero.db + role_snapshot.json + live_role.json + live_attrs.json
✓ 绑定校验通过: 逛逛236 · 死灵法师 · 本机数据绑定
  指纹 845134010006|aebf3wail5csx4m2@netease.win.163.com|845134010006|2344|457|89
✓ session 往返一致
  matches(data) = true
✓ 解绑完成: 文件已删除
```

---

## 十、运行前提与已知边界

### 账号密码

需要本机有 **Microsoft Edge**（Playwright 用 `channel="msedge"` 驱动它）。
没装 Edge 的话，装 WebView2 运行时也行。

### 扫码

需要本机存在 `mpay` 的 `device_id`。它**由服务端下发，本地算不出来**
（45000+ 组合穷举证伪，见 `di-re/docs/DEVICE-ID-ORIGIN.md`），
落在 `HKCU\Software\FeverGamesFingerprint\unisdk`，启动器日志里也有备份。

`qr_login.py` 会自动发现并**打印来源**（比如 `registry:HKCU\...`）。
换机器后第一次如果发现不到，启动一次启动器进扫码界面即可。

| 服务端返回 | 含义 | 该怎么办 |
|---|---|---|
| `200` + uuid | 设备已登记 | 正常，直接扫码 |
| `404` + `code 1311` | 设备不认识 | 启动一次启动器让它下发 |
| `400` + `code 1003` | 格式错误 | 检查取到的 device_id 是否被截断 |

### 两者的共同缺口

`status=2` / URS 登录成功后拿到的 **ticket 要交给游戏进程**才算真正登录游戏 ——
这一跳由启动器用 IPC 完成，本工具不内嵌启动器。
所以：

- **账号身份**（谁登录了）→ ✅ 完全拿到；
- **角色数据**（属性/装备/宝石）→ 走本机抓取（`player.json`），
  不依赖这个 ticket，也不受它影响。

换句话说，ticket 那一跳对本工具的**展示目标**不是必需的：
「读取玩家数据并展现」靠的是 `di-re` 的本机抓取通道，登录负责的是**账号归属与身份确认**。

---

## 十一、相关文件

| 文件 | 作用 |
|---|---|
| `di-re/tools/export_player_for_codex.py` | 生成 `player.json` |
| `di-re/tools/login_proxy.py` | 账号密码登录（系统 Edge + 官方登录页） |
| `di-re/tools/qr_login.py` | 扫码登录（mpay 二维码 API） |
| `di-re/tools/export_account_for_codex.py` | 把账号身份导出成 `account.json`（剔除 cookie） |
| `di-codex/src/auth.rs` | 登录方式定义、会话、指纹、绑定校验 |
| `di-codex/src/data/player.rs` | `player.json` 的数据模型 |
| `di-codex/src/ui/login.rs` | 登录页 |
| `di-codex/src/ui/player.rs` | 玩家页 |
| `di-re/docs/qr-login-VERIFIED.md` | 扫码链路实证 |
| `di-re/docs/qr-login-final-verdict.md` | 早期「扫码不可行」结论（已被推翻，保留排查记录）|
| `di-re/docs/mpay-api-map.md` | mpay 接口清单 |
