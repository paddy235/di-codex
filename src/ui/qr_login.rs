//! 扫码登录 —— 纯 Rust 实现，不依赖 Python。
//!
//! 链路（实测自 `di-re/tools/qr_login.py`，见 `di-re/docs/QR-API-FINAL.md`）：
//!
//! ```text
//! 1. GET .../mpay/api/qrcode/create_login?<params>            → {"uuid":"9534510290", ...}
//! 2. GET .../mpay/api/qrcode/image?game_id=g67&uuid=<uuid>    → PNG 390×390
//! 3. GET .../mpay/api/qrcode/query?...&uuid=<uuid>            → {"qrcode":{"status":N}}
//!      status: 0=等待扫码  1=已扫待确认  2=已确认
//! ```
//!
//! 关键点：**二维码图片由服务端直接返回 PNG**，本地不需要生成二维码 ——
//! 所以不用引 `qrcode` 之类依赖，拿到字节直接交给 `egui` 当纹理显示即可。
//!
//! HTTP 走 `crate::update::net`（WinHTTP 封装），与自更新共用一套，
//! 不额外引 reqwest/ureq，发布包也不用带 TLS 库。

use crate::update::net;

/// 服务基址。与 Python 版一致。
const BASE: &str = "https://service.mkey.163.com/mpay/api/qrcode";
/// 游戏 ID（暗黑不朽）。
const GAME_ID: &str = "g67";
/// app_id（Fever 渠道）。
const APP_ID: &str = "aecglf6ee4aaaarz-g-a50";

/// 扫码流程的当前阶段。
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum QrStage {
    /// 还没开始。
    #[default]
    Idle,
    /// 已拿到 uuid 与二维码图，等用户扫。
    Waiting { uuid: String },
    /// 已扫码，等用户在手机上确认。
    Scanned { uuid: String },
    /// 已确认，拿到登录码（ticket 交换需要服务端配合，见下方说明）。
    Confirmed { uuid: String, code: String },
    /// 出错。
    Failed(String),
}

/// 扫码登录状态机。放在 `LoginPage` 里，每帧 `poll()` 一次。
#[derive(Default)]
pub struct QrLogin {
    pub stage: QrStage,
    /// 二维码 PNG 原始字节（服务端返回，390×390）。
    pub png: Option<Vec<u8>>,
    /// 上一次轮询的时间戳（毫秒），用于限速。
    last_poll_ms: u128,
    /// 轮询间隔（毫秒）。服务端没给频率要求，实测 1.5s 稳定。
    interval_ms: u128,
    /// 最近一次错误（不清空 stage，便于界面同时显示图与错）。
    pub last_error: Option<String>,
    /// 扫完后换到的游戏 ticket（None = 还没换到）。
    pub ticket: Option<String>,
    /// 记下启动时的 device_id，poll 里换 ticket 要用。
    device_id: String,
    /// 换票失败时服务端返回的原文（含 code），便于定位。
    pub last_ticket_error: Option<String>,
}

fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// 从 JSON 里抠一个顶层字符串字段（不引 serde 的 Value，省一次分配）。
fn pick_str(json: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = json.find(&pat)?;
    let rest = &json[i + pat.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if !after.starts_with('"') {
        return None;
    }
    let body = &after[1..];
    let end = body.find('"')?;
    Some(body[..end].to_string())
}

/// 从 query 响应里取 `qrcode.status`（嵌套一层）。
fn pick_status(json: &str) -> Option<i32> {
    let i = json.find("\"qrcode\"")?;
    let rest = &json[i..];
    let s = rest.find("\"status\"")?;
    let after = &rest[s + 8..];
    let colon = after.find(':')?;
    let digits: String = after[colon + 1..]
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    digits.parse().ok()
}

impl QrLogin {
    /// 开始一次扫码：拿 uuid → 拉二维码图。
    ///
    /// `device_id` 为 `None` 时会以空值请求 —— 实测服务端在
    /// 未登记设备上返回 1311/404，这里把该错误原样透出，由界面提示用户
    /// 先跑一次启动器（与 `di-re` 的结论一致：device_id 由服务端首次下发并落盘）。
    pub fn start(&mut self, device_id: Option<&str>) {
        self.stage = QrStage::Idle;
        self.png = None;
        self.last_error = None;

        let dev = device_id.unwrap_or("");
        self.device_id = dev.to_string();
        let url = format!(
            "{}/create_login?app_channel=a50_sdk_cn&qrcode_channel_type=2\
             &dst_jf_game_id={}&cv=c0.0.0&is_remember=2&device_id={}&game_id={}",
            BASE, GAME_ID, dev, APP_ID
        );
        let resp = match net::get(&url, 64 * 1024) {
            Ok(r) => r,
            Err(e) => {
                self.stage = QrStage::Failed(format!("create_login 请求失败：{e}"));
                return;
            }
        };
        if resp.status != 200 {
            // di-re 实测的服务端行为（7 组）：
            //   已登记 device_id + 任意 is_remember → 200 + uuid
            //   未登记但长度正确(16+)              → 404 {"code":1311}
            //   长度错误（含空串）                 → 400 {"code":1003}
            let hint = if self.device_id.is_empty() {
                "\n本机没读到 mpay device_id（注册表 HKCU\\Software\\FeverGamesFingerprint\\unisdk 无 device 键）。\n请先启动一次游戏启动器，它会把 device_id 写进注册表，然后再回来点。"
            } else {
                ""
            };
            self.stage = QrStage::Failed(format!(
                "create_login 返回 {}（device_id={}）{}",
                resp.status,
                if self.device_id.is_empty() { "空" } else { "已读到" },
                hint
            ));
            return;
        }
        let body = String::from_utf8_lossy(&resp.body).to_string();
        let Some(uuid) = pick_str(&body, "uuid") else {
            self.stage = QrStage::Failed(format!(
                "create_login 响应里没有 uuid：{}",
                body.chars().take(160).collect::<String>()
            ));
            return;
        };

        // 第二步：拉二维码图（服务端直接给 PNG）
        let img_url = format!("{}/image?game_id={}&uuid={}", BASE, GAME_ID, uuid);
        let img = match net::get(&img_url, 2 * 1024 * 1024) {
            Ok(r) => r,
            Err(e) => {
                self.last_error = Some(format!("二维码图请求失败：{e}"));
                net::HttpResponse { status: 0, body: Vec::new(), content_length: None, content_encoding: None }
            }
        };
        if img.status == 200 && img.body.len() > 100 {
            self.png = Some(img.body);
        } else {
            // 图拿不到不算致命：uuid 已成立，界面可以显示"二维码加载失败"并允许重试
            self.last_error = Some(format!("二维码图返回 {}", img.status));
        }

        self.stage = QrStage::Waiting { uuid };
        self.last_poll_ms = 0;
    }

    /// 拿 code 换游戏 ticket。
    ///
    /// `GET loadingbaycn.webapp.163.com/app/v1/third_party_account/ticket?code=..&app_id=44&device_id=..`
    /// → `{"data":{"ticket":"AAAA..."}}`
    fn fetch_ticket(&mut self, code: &str, _dev: Option<&str>) -> Option<String> {
        let url = format!(
            "https://loadingbaycn.webapp.163.com/app/v1/third_party_account/ticket\
             ?code={}&app_id=44&device_id={}",
            code, self.device_id
        );
        let resp = net::get(&url, 64 * 1024).ok()?;
        let body = String::from_utf8_lossy(&resp.body).to_string();
        // 拿不到 ticket 时把服务端错误码留出来，便于排查
        // （实测用假 code 会返回 {"code":6006,"msg":"Mpay qrcode login request failed..."}）
        match pick_str(&body, "ticket") {
            Some(t) => Some(t),
            None => {
                self.last_ticket_error =
                    Some(body.chars().take(200).collect::<String>());
                None
            }
        }
    }

    /// 轮询状态。内部按 `interval_ms` 限速，可以每帧无脑调用。
    ///
    /// 返回 `true` 表示**状态发生了变化**（界面可据此决定是否重绘提示文字）。
    pub fn poll(&mut self) -> bool {
        let (QrStage::Waiting { uuid } | QrStage::Scanned { uuid }) = &self.stage else {
            return false;
        };
        let uuid = uuid.clone();

        let t = now_ms();
        if t.saturating_sub(self.last_poll_ms) < self.interval_ms {
            return false;
        }
        self.last_poll_ms = t;

        let url = format!(
            "{}/query?curr_status=0&cv=c0.0.0&game_id={}&uuid={}",
            BASE, GAME_ID, uuid
        );
        let resp = match net::get(&url, 64 * 1024) {
            Ok(r) => r,
            Err(e) => {
                self.last_error = Some(format!("query 请求失败：{e}"));
                return false;
            }
        };
        if resp.status != 200 {
            self.last_error = Some(format!("query 返回 {}", resp.status));
            return false;
        }
        let body = String::from_utf8_lossy(&resp.body).to_string();
        let Some(status) = pick_status(&body) else {
            self.last_error = Some("query 响应里没有 qrcode.status".into());
            return false;
        };

        match status {
            1 => {
                if !matches!(self.stage, QrStage::Scanned { .. }) {
                    self.stage = QrStage::Scanned { uuid };
                    return true;
                }
                false
            }
            2 => {
                // 扫码成功，响应里会带 login_info.code；再换一步换成游戏 ticket。
                // （k178 第 3 点：之前只停在这里不动，就是因为没实现换票这步）
                let code = pick_str(&body, "code").unwrap_or_default();
                if !code.is_empty() {
                    match self.fetch_ticket(&code, None) {
                        Some(t) => {
                            self.ticket = Some(t);
                            self.last_error = None;
                        }
                        None => {
                            self.last_error =
                                Some("code 已获取，但换取 ticket 失败".into());
                        }
                    }
                }
                self.stage = QrStage::Confirmed { uuid, code };
                true
            }
            _ => false, // 0 = 继续等
        }
    }

    /// 已经拿到可用的二维码图了吗？
    pub fn has_png(&self) -> bool {
        self.png.is_some()
    }

    /// 当前给用户看的提示文字。
    pub fn hint(&self) -> String {
        match &self.stage {
            QrStage::Idle => "点「生成二维码」开始".into(),
            QrStage::Waiting { .. } => "请用手机「暗黑不朽」或网易大神扫描".into(),
            QrStage::Scanned { .. } => "已扫码，请在手机上点确认".into(),
            QrStage::Confirmed { .. } => {
                if self.ticket.is_some() {
                    "扫码登录成功：已换到游戏票据。点「我已登录」绑定角色数据".into()
                } else {
                    "已确认，正在换取登录票据…".into()
                }
            }
            QrStage::Failed(e) => format!("扫码失败：{e}"),
        }
    }
}
