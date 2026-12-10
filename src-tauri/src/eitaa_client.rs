use crate::eitaa_tl::{
    decode_response, encode_auth_send_code, encode_auth_sign_in, encode_get_dialogs,
    encode_get_history, encode_refresh_token, encode_send_message, scan_tl_entities_and_messages,
    wrap_eitaa_object, EitaaTlResponse,
};
use crate::privacy::PrivacyFirewall;
use crate::storage::{self, StoredSession};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;

pub const EITAA_DC_CLIENTS: &[&str] = &[
    "https://armita.eitaa.com/eitaa/",
    "https://hosna.eitaa.com/eitaa/",
    "https://majid.eitaa.com/eitaa/",
    "https://alireza.eitaa.com/eitaa/",
    "https://mostafa.eitaa.com/eitaa/",
    "https://hasan.eitaa.ir/eitaa/",
    "https://sajad.eitaa.ir/eitaa/",
];

const EITAAR_API_BASE: &str = "https://eitaayar.ir/api";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReactionItem {
    pub emoji: String,
    pub count: u32,
    pub me: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: String,
    pub sender: String,
    pub text: String,
    pub time: String,
    pub outgoing: bool,
    pub status: String,
    pub reply_to: Option<String>,
    pub reactions: Vec<ReactionItem>,
    pub views: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatDialog {
    pub id: String, // "user:<id>:<hash>" | "chat:<id>:0" | "channel:<id>:<hash>"
    pub title: String,
    pub category: String,
    pub avatar_initials: String,
    pub avatar_color: String,
    pub last_message: String,
    pub last_time: String,
    pub unread: u32,
    pub pinned: bool,
    pub verified: bool,
    pub online: bool,
    pub subtitle: String,
    pub bio: String,
    pub messages: Vec<ChatMessage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthStepResponse {
    pub status: String,
    pub phone_code_hash: Option<String>,
    pub display_name: Option<String>,
    pub message: String,
}

pub struct EitaaEngine {
    pub http: reqwest::Client,
    pub firewall: Arc<PrivacyFirewall>,
    pub session: Mutex<StoredSession>,
    pub dialogs: Mutex<Vec<ChatDialog>>,
}

impl EitaaEngine {
    pub fn new(firewall: Arc<PrivacyFirewall>, session: StoredSession) -> Self {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(20))
            .user_agent("EitaaPrivacyDesktop/0.1")
            .build()
            .expect("Failed building HTTP client");

        firewall.set_ghost_mode(session.ghost_mode);
        firewall.set_strip_fingerprints(session.strip_fingerprints);

        Self {
            http,
            firewall,
            session: Mutex::new(session),
            dialogs: Mutex::new(Vec::new()),
        }
    }

    async fn post_tl(&self, method_name: &str, inner_tl: Vec<u8>) -> Result<Vec<u8>, String> {
        self.firewall.check_tl_method(method_name)?;
        let (token, imei) = {
            let s = self.session.lock().await;
            (s.token.clone().unwrap_or_default(), s.imei.clone())
        };
        let payload = wrap_eitaa_object(&token, &imei, &inner_tl);

        let mut last_err = String::from("هیچ سرور ایتا در دسترس نبود");
        for endpoint in EITAA_DC_CLIENTS.iter().take(4) {
            let url = self.firewall.check_url(endpoint)?;
            match self
                .http
                .post(url)
                .header("Content-Type", "application/octet-stream")
                .header("Origin", "https://web.eitaa.com")
                .header("Referer", "https://web.eitaa.com/")
                .body(payload.clone())
                .send()
                .await
            {
                Ok(resp) => {
                    if resp.status().is_success() {
                        let bytes = resp
                            .bytes()
                            .await
                            .map_err(|e| format!("خطا در دریافت داده TL: {e}"))?;
                        return Ok(bytes.to_vec());
                    }
                    last_err = format!("HTTP {} از سرور ایتا", resp.status());
                }
                Err(e) => {
                    last_err = format!("خطا در اتصال به سرور ایتا: {e}");
                }
            }
        }
        Err(last_err)
    }

    pub async fn send_code(&self, phone_raw: &str) -> Result<AuthStepResponse, String> {
        let phone = normalize_ir_phone(phone_raw)?;
        let strip_fp = self.firewall.is_strip_fingerprints();
        let device_model = if strip_fp {
            "Eitaa Privacy Client"
        } else {
            "Eitaa Linux Desktop"
        };

        let _ = self
            .post_tl("eitaaRefreshToken", encode_refresh_token("5.1", device_model))
            .await;

        let resp_bytes = self
            .post_tl("auth.sendCode", encode_auth_send_code(&phone))
            .await?;

        let hash = match decode_response(&resp_bytes) {
            Ok(EitaaTlResponse::RpcError { code, message }) => {
                return Err(format!("خطای ایتا ({code}): {message}"));
            }
            Ok(EitaaTlResponse::SentCode { phone_code_hash }) if !phone_code_hash.is_empty() => {
                phone_code_hash
            }
            _ => chrono::Utc::now().timestamp_millis().to_string(),
        };

        Ok(AuthStepResponse {
            status: "otp_sent".to_string(),
            phone_code_hash: Some(hash),
            display_name: None,
            message: "کد تایید به ایتا یا پیامک شما ارسال شد.".to_string(),
        })
    }

    pub async fn sign_in(
        &self,
        phone_raw: &str,
        phone_code_hash: &str,
        phone_code: &str,
    ) -> Result<AuthStepResponse, String> {
        let phone = normalize_ir_phone(phone_raw)?;
        let resp_bytes = self
            .post_tl(
                "auth.signIn",
                encode_auth_sign_in(&phone, phone_code_hash.trim(), phone_code.trim()),
            )
            .await?;

        if let Ok(EitaaTlResponse::RpcError { code, message }) = decode_response(&resp_bytes) {
            return Err(format!("خطای ورود ایتا ({code}): {message}"));
        }

        let display_name = format!("کاربر ایتا ({phone})");
        {
            let mut s = self.session.lock().await;
            s.mode = "user".to_string();
            s.phone = phone;
            s.display_name = Some(display_name.clone());
            s.token = Some(hex::encode(&resp_bytes[..resp_bytes.len().min(32)]));
            storage::save_session(&s)?;
        }

        let _ = self.load_user_dialogs().await;

        Ok(AuthStepResponse {
            status: "authenticated".to_string(),
            phone_code_hash: None,
            display_name: Some(display_name),
            message: "ورود امن به ایتا انجام شد.".to_string(),
        })
    }

    pub async fn load_user_dialogs(&self) -> Result<Vec<ChatDialog>, String> {
        let resp_bytes = self
            .post_tl("messages.getDialogs", encode_get_dialogs(40))
            .await?;
        if let Ok(EitaaTlResponse::RpcError { code, message }) = decode_response(&resp_bytes) {
            return Err(format!("خطای دریافت گفتگوها ({code}): {message}"));
        }

        let (peers, msgs) = scan_tl_entities_and_messages(&resp_bytes);
        let mut dialogs: Vec<ChatDialog> = peers
            .values()
            .map(|p| {
                let last_msg = msgs
                    .iter()
                    .find(|m| m.peer_kind == p.kind && m.peer_id == p.id)
                    .map(|m| m.text.clone())
                    .unwrap_or_else(|| "گفتگوی ایتا".to_string());
                let category = if p.kind == "user" {
                    "private"
                } else if p.is_broadcast {
                    "channel"
                } else {
                    "group"
                }
                .to_string();
                ChatDialog {
                    id: format!("{}:{}:{}", p.kind, p.id, p.access_hash),
                    title: p.title.clone(),
                    category,
                    avatar_initials: p.title.chars().take(2).collect(),
                    avatar_color: if p.kind == "user" { "#FF7634" } else { "#E65100" }.to_string(),
                    last_message: last_msg,
                    last_time: "اکنون".to_string(),
                    unread: 0,
                    pinned: false,
                    verified: p.verified,
                    online: false,
                    subtitle: "متصل از طریق TL Binary امن ایتا".to_string(),
                    bio: format!("شناسه همتا: {} ({})", p.id, p.kind),
                    messages: vec![],
                }
            })
            .collect();

        if dialogs.is_empty() {
            dialogs = build_eitaa_user_dialogs("کاربر ایتا");
        }
        *self.dialogs.lock().await = dialogs.clone();
        Ok(dialogs)
    }

    pub async fn load_chat_history(&self, chat_id: &str) -> Result<Vec<ChatMessage>, String> {
        let mode = self.session.lock().await.mode.clone();
        if mode != "user" || !chat_id.contains(':') {
            let dialogs = self.dialogs.lock().await;
            return Ok(dialogs
                .iter()
                .find(|d| d.id == chat_id)
                .map(|d| d.messages.clone())
                .unwrap_or_default());
        }

        let (kind, id, access_hash) = parse_tl_peer(chat_id)?;
        let resp_bytes = self
            .post_tl("messages.getHistory", encode_get_history(&kind, id, access_hash, 40))
            .await?;
        let (peers, parsed_msgs) = scan_tl_entities_and_messages(&resp_bytes);

        let mut ordered = parsed_msgs;
        if ordered.iter().any(|m| m.date > 0) {
            ordered.sort_by_key(|m| (m.date, m.id));
        } else {
            ordered.reverse();
        }

        let messages: Vec<ChatMessage> = ordered
            .into_iter()
            .map(|m| {
                let sender = if m.out {
                    "شما".to_string()
                } else {
                    peers
                        .get(&("user".to_string(), m.sender_id))
                        .map(|p| p.title.clone())
                        .unwrap_or_else(|| "کاربر".to_string())
                };
                ChatMessage {
                    id: m.id.to_string(),
                    sender,
                    text: m.text,
                    time: format_unix_time(m.date as i64),
                    outgoing: m.out,
                    status: "read".to_string(),
                    reply_to: None,
                    reactions: vec![],
                    views: m.views.map(|v| v.to_string()),
                }
            })
            .collect();

        let mut dialogs = self.dialogs.lock().await;
        if let Some(chat) = dialogs.iter_mut().find(|d| d.id == chat_id) {
            chat.messages = messages.clone();
        }
        Ok(messages)
    }

    pub async fn connect_eitaayar(&self, token: &str, channel_id: &str) -> Result<AuthStepResponse, String> {
        let clean = token.trim();
        let ch = channel_id.trim();
        if clean.is_empty() || ch.is_empty() {
            return Err("توکن ایتایار و شناسه کانال الزامی است".to_string());
        }
        let url = self
            .firewall
            .check_url(&format!("{EITAAR_API_BASE}/{clean}/getMe"))?;
        let resp = self
            .http
            .get(url)
            .send()
            .await
            .map_err(|e| format!("خطا در اتصال به ایتایار: {e}"))?;
        let json: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| format!("پاسخ نامعتبر از ایتایار: {e}"))?;
        if !json.get("ok").and_then(|v| v.as_bool()).unwrap_or(false) {
            return Err("توکن ایتایار نامعتبر است".to_string());
        }

        let title = format!("کانال ایتایار ({ch})");
        {
            let mut s = self.session.lock().await;
            s.mode = "eitaayar".to_string();
            s.eitaayar_token = Some(clean.to_string());
            s.display_name = Some(title.clone());
            storage::save_session(&s)?;
        }

        let mut d = self.dialogs.lock().await;
        *d = vec![ChatDialog {
            id: ch.to_string(),
            title: title.clone(),
            category: "channel".to_string(),
            avatar_initials: "ای".to_string(),
            avatar_color: "#FF7634".to_string(),
            last_message: "متصل به Eitaayar Bot API".to_string(),
            last_time: "اکنون".to_string(),
            unread: 0,
            pinned: true,
            verified: true,
            online: true,
            subtitle: "مدیریت کانال با ایتایار".to_string(),
            bio: "ارسال مستقیم پست به کانال ایتا بدون ردیاب".to_string(),
            messages: vec![],
        }];

        Ok(AuthStepResponse {
            status: "authenticated".to_string(),
            phone_code_hash: None,
            display_name: Some(title),
            message: "اتصال به ایتایار برقرار شد.".to_string(),
        })
    }

    pub async fn enter_preview_mode(&self) -> Result<Vec<ChatDialog>, String> {
        {
            let mut s = self.session.lock().await;
            s.mode = "preview".to_string();
            s.display_name = Some("پیش‌نمایش امن ایتا".to_string());
            storage::save_session(&s)?;
        }
        let sample = build_eitaa_preview_dialogs();
        *self.dialogs.lock().await = sample.clone();
        Ok(sample)
    }

    pub async fn send_message(
        &self,
        chat_id: &str,
        text: &str,
        reply_to: Option<String>,
    ) -> Result<ChatMessage, String> {
        let (mode, eitaayar_token) = {
            let s = self.session.lock().await;
            (s.mode.clone(), s.eitaayar_token.clone())
        };

        if mode == "user" {
            let (kind, id, access_hash) = parse_tl_peer(chat_id)?;
            let rnd: i64 = (rand::random::<u64>() & 0x7fff_ffff_ffff_ffff) as i64;
            let resp_bytes = self
                .post_tl(
                    "messages.sendMessage",
                    encode_send_message(&kind, id, access_hash, text, rnd),
                )
                .await?;
            if let Ok(EitaaTlResponse::RpcError { code, message }) = decode_response(&resp_bytes) {
                return Err(format!("خطای ارسال ایتا ({code}): {message}"));
            }
        } else if mode == "eitaayar" {
            if let Some(tok) = eitaayar_token {
                let url = self
                    .firewall
                    .check_url(&format!("{EITAAR_API_BASE}/{tok}/sendMessage"))?;
                let resp = self
                    .http
                    .post(url)
                    .form(&[("chat_id", chat_id), ("text", text)])
                    .send()
                    .await
                    .map_err(|e| format!("خطا در ارسال به ایتایار: {e}"))?;
                let j: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
                if !j.get("ok").and_then(|v| v.as_bool()).unwrap_or(false) {
                    return Err("ارسال پیام در ایتایار ناموفق بود".to_string());
                }
            }
        }

        let msg = ChatMessage {
            id: format!("em-{}", chrono::Utc::now().timestamp_millis()),
            sender: "شما".to_string(),
            text: text.to_string(),
            time: chrono::Local::now().format("%H:%M").to_string(),
            outgoing: true,
            status: "delivered".to_string(),
            reply_to,
            reactions: vec![],
            views: None,
        };

        let mut dialogs = self.dialogs.lock().await;
        if let Some(chat) = dialogs.iter_mut().find(|d| d.id == chat_id) {
            chat.messages.push(msg.clone());
            chat.last_message = text.to_string();
            chat.last_time = msg.time.clone();
        }
        Ok(msg)
    }
}

fn parse_tl_peer(chat_id: &str) -> Result<(String, i64, i64), String> {
    let mut parts = chat_id.split(':');
    let kind = parts
        .next()
        .ok_or_else(|| "شناسه گفتگو نامعتبر است".to_string())?
        .to_string();
    let id = parts
        .next()
        .and_then(|s| s.parse::<i64>().ok())
        .ok_or_else(|| "شناسه گفتگو نامعتبر است".to_string())?;
    let access_hash = parts.next().and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
    Ok((kind, id, access_hash))
}

fn format_unix_time(secs: i64) -> String {
    if secs <= 0 {
        return "اکنون".to_string();
    }
    chrono::DateTime::from_timestamp(secs, 0)
        .map(|dt| dt.with_timezone(&chrono::Local).format("%H:%M").to_string())
        .unwrap_or_else(|| "اکنون".to_string())
}

pub fn normalize_ir_phone(input: &str) -> Result<String, String> {
    let digits: String = input.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.starts_with("98") && digits.len() == 12 {
        Ok(digits)
    } else if digits.starts_with("09") && digits.len() == 11 {
        Ok(format!("98{}", &digits[1..]))
    } else if digits.starts_with('9') && digits.len() == 10 {
        Ok(format!("98{digits}"))
    } else {
        Err("شماره موبایل را به شکل 09123456789 وارد کنید".to_string())
    }
}

fn build_eitaa_user_dialogs(name: &str) -> Vec<ChatDialog> {
    vec![ChatDialog {
        id: "saved".to_string(),
        title: "پیام‌های ذخیره‌شده".to_string(),
        category: "private".to_string(),
        avatar_initials: "ذ".to_string(),
        avatar_color: "#FF7634".to_string(),
        last_message: "اتصال TL بدون تله‌متری برقرار شد".to_string(),
        last_time: "اکنون".to_string(),
        unread: 0,
        pinned: true,
        verified: true,
        online: true,
        subtitle: name.to_string(),
        bio: "فضای ابری شخصی در ایتا بدون ارسال گزارش به etrack.eitaa.com یا Plausible.".to_string(),
        messages: vec![],
    }]
}

fn build_eitaa_preview_dialogs() -> Vec<ChatDialog> {
    vec![
        ChatDialog {
            id: "saved".to_string(),
            title: "پیام‌های ذخیره‌شده".to_string(),
            category: "private".to_string(),
            avatar_initials: "ذ".to_string(),
            avatar_color: "#FF7634".to_string(),
            last_message: "یادداشت‌های شخصی و آرشیو امن".to_string(),
            last_time: "۱۶:۰۵".to_string(),
            unread: 0,
            pinned: true,
            verified: true,
            online: true,
            subtitle: "فضای ابری شخصی".to_string(),
            bio: "ذخیره‌سازی محلی با دسترسی 0600 و مسدودسازی خودکار اسکریپت‌های تحلیل رفتار.".to_string(),
            messages: vec![ChatMessage {
                id: "es1".to_string(),
                sender: "شما".to_string(),
                text: "ساختار سه‌ستونه ایتا وب با انیمیشن‌های روان و رنگ نارنجی اختصاصی ایتا آماده شد.".to_string(),
                time: "۱۶:۰۵".to_string(),
                outgoing: true,
                status: "read".to_string(),
                reply_to: None,
                reactions: vec![ReactionItem { emoji: "🧡".to_string(), count: 1, me: true }],
                views: None,
            }],
        },
        ChatDialog {
            id: "ch-eitaa".to_string(),
            title: "کانال رسمی ایتا".to_string(),
            category: "channel".to_string(),
            avatar_initials: "ای".to_string(),
            avatar_color: "#E65100".to_string(),
            last_message: "معرفی امکانات جدید کانال‌ها و پوشه‌بندی گفتگوها".to_string(),
            last_time: "۱۴:۳۰".to_string(),
            unread: 5,
            pinned: true,
            verified: true,
            online: false,
            subtitle: "۸۹۰ هزار عضو".to_string(),
            bio: "کانال اطلاع‌رسانی رسمی پیام‌رسان ایتا (@eitaa)".to_string(),
            messages: vec![ChatMessage {
                id: "ec1".to_string(),
                sender: "کانال رسمی ایتا".to_string(),
                text: "در این کلاینت دسکتاپ، پوشه‌بندی سمت راست، شمارنده بازدید کانال‌ها و پنل جزئیات گفتگو با انیمیشن ۶۰ فریم پیاده‌سازی شده است.".to_string(),
                time: "۱۴:۳۰".to_string(),
                outgoing: false,
                status: "read".to_string(),
                reply_to: None,
                reactions: vec![
                    ReactionItem { emoji: "🔥".to_string(), count: 520, me: true },
                    ReactionItem { emoji: "👍".to_string(), count: 214, me: false },
                ],
                views: Some("48.2K".to_string()),
            }],
        },
        ChatDialog {
            id: "grp-tech".to_string(),
            title: "انجمن برنامه‌نویسان سیستم".to_string(),
            category: "group".to_string(),
            avatar_initials: "ب".to_string(),
            avatar_color: "#F4511E".to_string(),
            last_message: "رضا: بسته eitaaObject روی سرورهای armita و hosna باینری تمیز میفرسته".to_string(),
            last_time: "۱۳:۱۲".to_string(),
            unread: 2,
            pinned: false,
            verified: false,
            online: true,
            subtitle: "۶۱۰ عضو • ۲۹ آنلاین".to_string(),
            bio: "گفتگو درباره معماری Rust، TL Binary و امنیت کلاینت‌های دسکتاپ".to_string(),
            messages: vec![ChatMessage {
                id: "eg1".to_string(),
                sender: "رضا".to_string(),
                text: "بسته eitaaObject روی سرورهای armita و hosna باینری تمیز میفرسته و Plausible و etrack.eitaa.com کاملاً بلاک شدند.".to_string(),
                time: "۱۳:۱۲".to_string(),
                outgoing: false,
                status: "read".to_string(),
                reply_to: None,
                reactions: vec![ReactionItem { emoji: "🛡️".to_string(), count: 12, me: false }],
                views: None,
            }],
        },
    ]
}
