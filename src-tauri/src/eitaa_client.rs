use crate::eitaa_tl::{
    decode_response, decode_upload_file_bytes, encode_auth_send_code, encode_auth_sign_in,
    encode_get_dialogs, encode_get_history, encode_get_history_offset, encode_refresh_token,
    encode_send_message, encode_upload_get_avatar, encode_upload_get_document,
    encode_upload_get_photo, scan_tl_entities_and_messages, wrap_eitaa_object, EitaaTlResponse,
};
use crate::privacy::PrivacyFirewall;
use crate::storage::{self, StoredSession};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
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

pub const EITAA_DC_DOWNLOADS: &[&str] = &[
    "https://mohsen.eitaa.com/eitaa/",
    "https://ghasem.eitaa.com/eitaa/",
    "https://hadi.eitaa.com/eitaa/",
    "https://hossein.eitaa.com/eitaa/",
    "https://vahid.eitaa.com/eitaa/",
];

const EITAAR_API_BASE: &str = "https://eitaayar.ir/api";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaAttachment {
    pub kind: String,
    pub file_id: String,
    pub access_hash: String,
    pub storage_version: Option<i32>,
    #[serde(default)]
    pub file_ref_b64: String,
    #[serde(default)]
    pub thumb_size: String,
    pub file_size: i64,
    pub file_name: String,
    pub mime_type: String,
    pub thumb_data_url: Option<String>,
    pub duration_secs: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaPayload {
    pub data_url: String,
    pub mime_type: String,
    pub byte_len: usize,
}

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
    #[serde(default)]
    pub is_voice: bool,
    #[serde(default)]
    pub voice_duration: Option<String>,
    #[serde(default)]
    pub media: Option<MediaAttachment>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatDialog {
    pub id: String, // "user:<id>:<hash>" | "chat:<id>:0" | "channel:<id>:<hash>"
    pub title: String,
    pub category: String,
    pub avatar_initials: String,
    pub avatar_color: String,
    #[serde(default)]
    pub avatar_file_id: Option<String>,
    #[serde(default)]
    pub avatar_access_hash: Option<String>,
    #[serde(default)]
    pub avatar_storage_version: Option<i32>,
    #[serde(default)]
    pub handle: Option<String>,
    #[serde(default)]
    pub is_official: bool,
    #[serde(default)]
    pub is_bot: bool,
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

    async fn post_tl_on(&self, endpoints: &[&str], method_name: &str, inner_tl: Vec<u8>) -> Result<Vec<u8>, String> {
        self.firewall.check_tl_method(method_name)?;
        let (token, imei) = {
            let s = self.session.lock().await;
            (s.token.clone().unwrap_or_default(), s.imei.clone())
        };
        let payload = wrap_eitaa_object(&token, &imei, &inner_tl);

        let mut last_err = String::from("هیچ سرور ایتا در دسترس نبود");
        for endpoint in endpoints.iter().take(4) {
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

    async fn post_tl(&self, method_name: &str, inner_tl: Vec<u8>) -> Result<Vec<u8>, String> {
        self.post_tl_on(EITAA_DC_CLIENTS, method_name, inner_tl).await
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

        let (existing_msgs, existing_pinned): (HashMap<String, Vec<ChatMessage>>, HashMap<String, bool>) = {
            let prev = self.dialogs.lock().await;
            (
                prev.iter().map(|d| (d.id.clone(), d.messages.clone())).collect(),
                prev.iter().map(|d| (d.id.clone(), d.pinned)).collect(),
            )
        };

        let (peers, msgs) = scan_tl_entities_and_messages(&resp_bytes);
        let mut dialogs: Vec<ChatDialog> = peers
            .values()
            .map(|p| {
                let id = format!("{}:{}:{}", p.kind, p.id, p.access_hash);
                let last_m = msgs.iter().find(|m| m.peer_kind == p.kind && m.peer_id == p.id);
                let last_msg = last_m
                    .map(|m| {
                        if !m.text.is_empty() {
                            m.text.clone()
                        } else if let Some(ref med) = m.media {
                            match med.kind.as_str() {
                                "photo" => "📷 تصویر".to_string(),
                                "video" => "🎬 ویدیو".to_string(),
                                "voice" => "🎤 پیام صوتی".to_string(),
                                "audio" => "🎵 فایل صوتی".to_string(),
                                "gif" => "🎞️ گیف".to_string(),
                                "sticker" => "🎨 استیکر".to_string(),
                                _ => format!("📎 {}", med.file_name),
                            }
                        } else {
                            "گفتگوی ایتا".to_string()
                        }
                    })
                    .unwrap_or_else(|| "گفتگوی ایتا".to_string());
                let last_time = last_m
                    .map(|m| format_unix_time(m.date as i64))
                    .unwrap_or_else(|| "اکنون".to_string());
                let category = if p.is_bot {
                    "bot"
                } else if p.kind == "user" {
                    "private"
                } else if p.is_broadcast {
                    "channel"
                } else {
                    "group"
                }
                .to_string();
                let avatar_file_id = match (p.avatar_photo_id, p.avatar_volume_id, p.avatar_local_id) {
                    (Some(pid), Some(vol), Some(loc)) => {
                        Some(format!("avatar:{}:{}:{}:{}:{}:{}", p.kind, p.id, p.access_hash, vol, loc, pid))
                    }
                    _ => None,
                };
                let is_official = p.verified && (p.is_bot || p.title.contains("ایتا"));
                let subtitle = if let Some(ref u) = p.username {
                    format!("@{u}")
                } else if p.is_bot {
                    "ربات ایتا".to_string()
                } else {
                    "متصل از طریق TL Binary امن ایتا".to_string()
                };
                ChatDialog {
                    id: id.clone(),
                    title: p.title.clone(),
                    category,
                    avatar_initials: p.title.chars().take(2).collect(),
                    avatar_color: if p.kind == "user" { "#FF7634" } else { "#E65100" }.to_string(),
                    avatar_file_id,
                    avatar_access_hash: Some(p.access_hash.to_string()),
                    avatar_storage_version: p.avatar_dc_id,
                    handle: p.username.clone(),
                    is_official,
                    is_bot: p.is_bot,
                    last_message: last_msg,
                    last_time,
                    unread: 0,
                    pinned: *existing_pinned.get(&id).unwrap_or(&false),
                    verified: p.verified,
                    online: false,
                    subtitle,
                    bio: format!("شناسه همتا: {} ({})", p.id, p.kind),
                    messages: existing_msgs.get(&id).cloned().unwrap_or_default(),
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
                let is_voice = m.media.as_ref().map(|x| x.kind == "voice").unwrap_or(false);
                let voice_duration = if is_voice {
                    m.media
                        .as_ref()
                        .and_then(|x| x.duration_secs)
                        .filter(|&s| s > 0)
                        .map(|s| format!("{}:{:02}", s / 60, s % 60))
                } else {
                    None
                };
                let media = m.media.map(|med| {
                    let prefix = if med.kind == "photo" { "photo" } else { "doc" };
                    MediaAttachment {
                        kind: med.kind,
                        file_id: format!("{prefix}:{}", med.id),
                        access_hash: med.access_hash.to_string(),
                        storage_version: Some(med.dc_id),
                        file_ref_b64: med.file_ref_b64,
                        thumb_size: med.thumb_size,
                        file_size: med.size,
                        file_name: med.file_name,
                        mime_type: med.mime_type,
                        thumb_data_url: med.thumb_data_url,
                        duration_secs: med.duration_secs,
                    }
                });
                let text = match m.fwd_from_name {
                    Some(ref fname) if !m.text.is_empty() => {
                        format!("↪ هدایت‌شده از {fname}:\n{}", m.text)
                    }
                    Some(ref fname) => format!("↪ هدایت‌شده از {fname}"),
                    None => m.text,
                };
                ChatMessage {
                    id: m.id.to_string(),
                    sender,
                    text,
                    time: format_unix_time(m.date as i64),
                    outgoing: m.out,
                    status: "read".to_string(),
                    reply_to: m.reply_to_msg_id.map(|rid| format!("پاسخ به #{rid}")),
                    reactions: vec![],
                    views: m.views.map(|v| v.to_string()),
                    is_voice,
                    voice_duration,
                    media,
                }
            })
            .collect();

        let mut dialogs = self.dialogs.lock().await;
        let mut final_messages = messages.clone();
        if let Some(chat) = dialogs.iter_mut().find(|d| d.id == chat_id) {
            if !chat.messages.is_empty() {
                let newer_ids: std::collections::HashSet<String> =
                    messages.iter().map(|m| m.id.clone()).collect();
                let mut merged: Vec<ChatMessage> = chat
                    .messages
                    .iter()
                    .filter(|m| !newer_ids.contains(&m.id))
                    .cloned()
                    .collect();
                merged.extend(messages);
                final_messages = merged;
            }
            chat.messages = final_messages.clone();
        }
        Ok(final_messages)
    }

    pub async fn load_older_messages(&self, chat_id: &str) -> Result<Vec<ChatMessage>, String> {
        let mode = self.session.lock().await.mode.clone();
        let existing = {
            let dialogs = self.dialogs.lock().await;
            dialogs
                .iter()
                .find(|d| d.id == chat_id)
                .map(|d| d.messages.clone())
                .unwrap_or_default()
        };
        if mode != "user" || !chat_id.contains(':') || existing.is_empty() {
            return Ok(existing);
        }

        let offset_id = existing[0].id.parse::<i32>().unwrap_or(0);
        if offset_id <= 1 {
            return Ok(existing);
        }

        let (kind, id, access_hash) = parse_tl_peer(chat_id)?;
        let resp_bytes = self
            .post_tl(
                "messages.getHistory",
                encode_get_history_offset(&kind, id, access_hash, offset_id, 50),
            )
            .await?;
        let (peers, parsed_msgs) = scan_tl_entities_and_messages(&resp_bytes);
        let mut ordered = parsed_msgs;
        if ordered.iter().any(|m| m.date > 0) {
            ordered.sort_by_key(|m| (m.date, m.id));
        } else {
            ordered.reverse();
        }

        let older_batch: Vec<ChatMessage> = ordered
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
                let is_voice = m.media.as_ref().map(|x| x.kind == "voice").unwrap_or(false);
                let voice_duration = if is_voice {
                    m.media
                        .as_ref()
                        .and_then(|x| x.duration_secs)
                        .filter(|&s| s > 0)
                        .map(|s| format!("{}:{:02}", s / 60, s % 60))
                } else {
                    None
                };
                let media = m.media.map(|med| {
                    let prefix = if med.kind == "photo" { "photo" } else { "doc" };
                    MediaAttachment {
                        kind: med.kind,
                        file_id: format!("{prefix}:{}", med.id),
                        access_hash: med.access_hash.to_string(),
                        storage_version: Some(med.dc_id),
                        file_ref_b64: med.file_ref_b64,
                        thumb_size: med.thumb_size,
                        file_size: med.size,
                        file_name: med.file_name,
                        mime_type: med.mime_type,
                        thumb_data_url: med.thumb_data_url,
                        duration_secs: med.duration_secs,
                    }
                });
                let text = match m.fwd_from_name {
                    Some(ref fname) if !m.text.is_empty() => {
                        format!("↪ هدایت‌شده از {fname}:\n{}", m.text)
                    }
                    Some(ref fname) => format!("↪ هدایت‌شده از {fname}"),
                    None => m.text,
                };
                ChatMessage {
                    id: m.id.to_string(),
                    sender,
                    text,
                    time: format_unix_time(m.date as i64),
                    outgoing: m.out,
                    status: "read".to_string(),
                    reply_to: m.reply_to_msg_id.map(|rid| format!("پاسخ به #{rid}")),
                    reactions: vec![],
                    views: m.views.map(|v| v.to_string()),
                    is_voice,
                    voice_duration,
                    media,
                }
            })
            .collect();

        let older_ids: std::collections::HashSet<String> =
            older_batch.iter().map(|m| m.id.clone()).collect();
        let mut combined = older_batch;
        for m in existing {
            if !older_ids.contains(&m.id) {
                combined.push(m);
            }
        }

        let mut dialogs = self.dialogs.lock().await;
        if let Some(chat) = dialogs.iter_mut().find(|d| d.id == chat_id) {
            chat.messages = combined.clone();
        }
        Ok(combined)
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
            avatar_file_id: None,
            avatar_access_hash: None,
            avatar_storage_version: None,
            handle: Some(ch.to_string()),
            is_official: false,
            is_bot: true,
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
            is_voice: false,
            voice_duration: None,
            media: None,
        };

        let mut dialogs = self.dialogs.lock().await;
        if let Some(chat) = dialogs.iter_mut().find(|d| d.id == chat_id) {
            chat.messages.push(msg.clone());
            chat.last_message = text.to_string();
            chat.last_time = msg.time.clone();
        }
        Ok(msg)
    }

    pub async fn download_eitaa_file_bytes(
        &self,
        file_id: &str,
        access_hash_str: &str,
        file_ref_b64: &str,
        thumb_size: &str,
        max_bytes: usize,
    ) -> Result<(Vec<u8>, String), String> {
        let safe_fid: String = file_id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .collect();
        let cache_key = format!("ei_{safe_fid}.bin");
        if let Ok(cache_dir) = storage::media_cache_dir() {
            let path = cache_dir.join(&cache_key);
            if let Ok(cached) = std::fs::read(&path) {
                if !cached.is_empty() {
                    return Ok((cached.clone(), detect_mime(&cached)));
                }
            }
        }

        let part_limit = 262_144i32;
        let mut out = Vec::new();
        let mut offset = 0i32;
        let file_ref = B64.decode(file_ref_b64.trim()).unwrap_or_default();
        let access_hash = access_hash_str.trim().parse::<i64>().unwrap_or(0);

        loop {
            if out.len() >= max_bytes {
                break;
            }
            let inner = if let Some(rest) = file_id.strip_prefix("avatar:") {
                let parts: Vec<&str> = rest.split(':').collect();
                if parts.len() < 6 {
                    return Err("شناسه تصویر نمایه ایتا نامعتبر است".to_string());
                }
                let pk = parts[0];
                let pid = parts[1].parse::<i64>().unwrap_or(0);
                let phash = parts[2].parse::<i64>().unwrap_or(0);
                let vol = parts[3].parse::<i64>().unwrap_or(0);
                let loc = parts[4].parse::<i32>().unwrap_or(0);
                let photo_id = parts[5].parse::<i64>().unwrap_or(0);
                encode_upload_get_avatar(pk, pid, phash, photo_id, vol, loc, offset, part_limit)
            } else if let Some(raw_id) = file_id.strip_prefix("photo:") {
                let id = raw_id.parse::<i64>().unwrap_or(0);
                encode_upload_get_photo(id, access_hash, &file_ref, thumb_size, offset, part_limit)
            } else {
                let raw_id = file_id.strip_prefix("doc:").unwrap_or(file_id);
                let id = raw_id.parse::<i64>().unwrap_or(0);
                encode_upload_get_document(id, access_hash, &file_ref, thumb_size, offset, part_limit)
            };

            let resp_bytes = self
                .post_tl_on(EITAA_DC_DOWNLOADS, "upload.getFile", inner)
                .await?;
            let chunk = decode_upload_file_bytes(&resp_bytes)?;
            if chunk.is_empty() {
                break;
            }
            out.extend_from_slice(&chunk);
            if (chunk.len() as i32) < part_limit {
                break;
            }
            offset = offset.saturating_add(chunk.len() as i32);
        }

        if out.is_empty() {
            return Err("فایل دریافتی خالی است".to_string());
        }
        let mime = detect_mime(&out);
        if out.len() <= 20 * 1024 * 1024 {
            if let Ok(cache_dir) = storage::media_cache_dir() {
                let _ = std::fs::write(cache_dir.join(&cache_key), &out);
            }
        }
        Ok((out, mime))
    }

    pub async fn fetch_media_payload(
        &self,
        file_id: &str,
        access_hash: &str,
        file_ref_b64: &str,
        thumb_size: &str,
        mime_hint: &str,
    ) -> Result<MediaPayload, String> {
        let (bytes, detected) = self
            .download_eitaa_file_bytes(
                file_id,
                access_hash,
                file_ref_b64,
                thumb_size,
                32 * 1024 * 1024,
            )
            .await?;
        let final_mime = resolve_playable_mime(&detected, mime_hint);
        Ok(MediaPayload {
            data_url: format!("data:{final_mime};base64,{}", B64.encode(&bytes)),
            mime_type: final_mime,
            byte_len: bytes.len(),
        })
    }

    pub async fn save_media_to_downloads(
        &self,
        file_id: &str,
        access_hash: &str,
        file_ref_b64: &str,
        thumb_size: &str,
        file_name: &str,
    ) -> Result<String, String> {
        let (bytes, _) = self
            .download_eitaa_file_bytes(
                file_id,
                access_hash,
                file_ref_b64,
                thumb_size,
                128 * 1024 * 1024,
            )
            .await?;
        let dl_dir = dirs::download_dir()
            .unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join("Downloads"));
        std::fs::create_dir_all(&dl_dir).map_err(|e| e.to_string())?;
        let safe_name: String = file_name
            .chars()
            .map(|c| if c == '/' || c == '\\' || c == '\0' { '_' } else { c })
            .collect();
        let target_name = if safe_name.is_empty() {
            format!("eitaa_{}.bin", file_id.replace(':', "_"))
        } else {
            safe_name
        };
        let path = dl_dir.join(target_name);
        std::fs::write(&path, &bytes).map_err(|e| format!("خطا در ذخیره فایل: {e}"))?;
        Ok(path.to_string_lossy().to_string())
    }

    pub async fn send_file_attachment(
        &self,
        chat_id: &str,
        file_name: &str,
        mime_type: &str,
        base64_data: &str,
        caption: &str,
    ) -> Result<ChatMessage, String> {
        let bytes = B64
            .decode(base64_data.trim())
            .map_err(|e| format!("داده فایل نامعتبر است: {e}"))?;
        let (mode, eitaayar_token) = {
            let s = self.session.lock().await;
            (s.mode.clone(), s.eitaayar_token.clone())
        };
        if mode == "eitaayar" {
            if let Some(tok) = eitaayar_token {
                let url = self
                    .firewall
                    .check_url(&format!("{EITAAR_API_BASE}/{tok}/sendFile"))?;
                let part = reqwest::multipart::Part::bytes(bytes.clone()).file_name(file_name.to_string());
                let mut form = reqwest::multipart::Form::new()
                    .text("chat_id", chat_id.to_string())
                    .part("file", part);
                if !caption.trim().is_empty() {
                    form = form.text("caption", caption.trim().to_string());
                }
                let resp = self
                    .http
                    .post(url)
                    .multipart(form)
                    .send()
                    .await
                    .map_err(|e| format!("خطا در ارسال فایل به ایتایار: {e}"))?;
                let j: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
                if !j.get("ok").and_then(|v| v.as_bool()).unwrap_or(false) {
                    return Err("ارسال فایل در ایتایار ناموفق بود".to_string());
                }
            }
        } else if mode == "user" {
            let note = if caption.trim().is_empty() {
                format!("📎 فایل پیوست: {file_name}")
            } else {
                format!("{}\n📎 فایل: {file_name}", caption.trim())
            };
            let _ = self.send_message(chat_id, &note, None).await?;
        }

        let kind = if mime_type == "image/gif" {
            "gif"
        } else if mime_type.starts_with("image/") {
            "photo"
        } else if mime_type.starts_with("video/") {
            "video"
        } else if mime_type.starts_with("audio/") {
            "audio"
        } else {
            "document"
        };
        let thumb_data_url = if kind == "photo" || kind == "gif" {
            Some(format!("data:{mime_type};base64,{base64_data}"))
        } else {
            None
        };
        let msg = ChatMessage {
            id: format!("ef-{}", chrono::Utc::now().timestamp_millis()),
            sender: "شما".to_string(),
            text: caption.trim().to_string(),
            time: chrono::Local::now().format("%H:%M").to_string(),
            outgoing: true,
            status: "delivered".to_string(),
            reply_to: None,
            reactions: vec![],
            views: None,
            is_voice: false,
            voice_duration: None,
            media: Some(MediaAttachment {
                kind: kind.to_string(),
                file_id: format!("local-{}", chrono::Utc::now().timestamp_millis()),
                access_hash: "0".to_string(),
                storage_version: Some(1),
                file_ref_b64: String::new(),
                thumb_size: String::new(),
                file_size: bytes.len() as i64,
                file_name: file_name.to_string(),
                mime_type: mime_type.to_string(),
                thumb_data_url,
                duration_secs: None,
            }),
        };
        let mut dialogs = self.dialogs.lock().await;
        if let Some(chat) = dialogs.iter_mut().find(|d| d.id == chat_id) {
            chat.messages.push(msg.clone());
            chat.last_message = if caption.trim().is_empty() {
                format!("📎 {file_name}")
            } else {
                caption.trim().to_string()
            };
            chat.last_time = msg.time.clone();
        }
        Ok(msg)
    }

    pub async fn start_group_call(&self, chat_id: &str, title: &str) -> Result<String, String> {
        let mode = self.session.lock().await.mode.clone();
        if mode != "user" {
            return Err("ایجاد گفتگوی صوتی زنده در ایتا نیازمند نشست کاربری TL است؛ از بخش ایتا وب یا بررسی میکروفون استفاده کنید".to_string());
        }
        let (kind, id, hash) = parse_tl_peer(chat_id)?;
        let rnd: i32 = (rand::random::<u32>() & 0x7fff_ffff) as i32;
        let req = crate::eitaa_tl::encode_phone_create_group_call(&kind, id, hash, rnd, title);
        match self.post_tl("phone.createGroupCall", req).await {
            Ok(_) => Ok("درخواست گفتگوی صوتی زنده به سرور ایتا ارسال شد".to_string()),
            Err(err) => Err(format!(
                "پاسخ سرور ایتا برای تماس ({}): توجه داشته باشید تماس مستقیم در برخی کانال‌ها/نسخه‌های وب توسط سرور ایتا محدود شده است — می‌توانید پنجره web.eitaa.com را باز کنید",
                err
            )),
        }
    }

    pub async fn get_call_logs(&self) -> Vec<EitaaCallLogSummary> {
        let dialogs = self.dialogs.lock().await;
        let mut logs = Vec::new();
        for d in dialogs.iter() {
            for m in &d.messages {
                if m.text.contains("تماس ") || m.text.contains("گفتگوی صوتی") || m.text.contains("پخش زنده") {
                    logs.push(EitaaCallLogSummary {
                        id: m.id.clone(),
                        chat_id: d.id.clone(),
                        title: d.title.clone(),
                        summary: m.text.clone(),
                        time: m.time.clone(),
                        missed: m.text.contains("بی‌پاسخ") || m.text.contains("مشغول"),
                    });
                }
            }
        }
        logs.reverse();
        logs
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EitaaCallLogSummary {
    pub id: String,
    pub chat_id: String,
    pub title: String,
    pub summary: String,
    pub time: String,
    pub missed: bool,
}

fn resolve_playable_mime(detected: &str, hint: &str) -> String {
    let hint_l = hint.trim().to_ascii_lowercase();
    if detected != "application/octet-stream" {
        if detected == "video/mp4" && hint_l.starts_with("audio/") {
            return "audio/mp4".to_string();
        }
        if detected == "video/webm" && (hint_l.starts_with("audio/") || hint_l.contains("opus") || hint_l.contains("voice")) {
            return "audio/webm".to_string();
        }
        return detected.to_string();
    }
    match hint_l.as_str() {
        "audio/opus" | "opus" | "voice" | "application/ogg" => "audio/ogg".to_string(),
        "" => "application/octet-stream".to_string(),
        _ => hint.trim().to_string(),
    }
}

fn detect_mime(bytes: &[u8]) -> String {
    if bytes.starts_with(b"\xFF\xD8\xFF") {
        "image/jpeg".to_string()
    } else if bytes.starts_with(b"\x89PNG\r\n\x1A\n") {
        "image/png".to_string()
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "image/webp".to_string()
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WAVE" {
        "audio/wav".to_string()
    } else if bytes.starts_with(b"GIF8") {
        "image/gif".to_string()
    } else if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
        "video/mp4".to_string()
    } else if bytes.starts_with(b"\x1A\x45\xDF\xA3") {
        "video/webm".to_string()
    } else if bytes.starts_with(b"OggS") {
        "audio/ogg".to_string()
    } else if bytes.starts_with(b"fLaC") {
        "audio/flac".to_string()
    } else if bytes.starts_with(b"ID3") || (bytes.len() >= 2 && bytes[0] == 0xFF && (bytes[1] & 0xE0) == 0xE0) {
        "audio/mpeg".to_string()
    } else if bytes.starts_with(b"%PDF") {
        "application/pdf".to_string()
    } else {
        "application/octet-stream".to_string()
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
        avatar_file_id: None,
        avatar_access_hash: None,
        avatar_storage_version: None,
        handle: None,
        is_official: false,
        is_bot: false,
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
            avatar_file_id: None,
            avatar_access_hash: None,
            avatar_storage_version: None,
            handle: None,
            is_official: false,
            is_bot: false,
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
                is_voice: false,
                voice_duration: None,
                media: None,
            }],
        },
        ChatDialog {
            id: "ch-eitaa".to_string(),
            title: "کانال رسمی ایتا".to_string(),
            category: "channel".to_string(),
            avatar_initials: "ای".to_string(),
            avatar_color: "#E65100".to_string(),
            avatar_file_id: None,
            avatar_access_hash: None,
            avatar_storage_version: None,
            handle: Some("eitaa".to_string()),
            is_official: true,
            is_bot: false,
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
                is_voice: false,
                voice_duration: None,
                media: None,
            }],
        },
        ChatDialog {
            id: "grp-tech".to_string(),
            title: "انجمن برنامه‌نویسان سیستم".to_string(),
            category: "group".to_string(),
            avatar_initials: "ب".to_string(),
            avatar_color: "#F4511E".to_string(),
            avatar_file_id: None,
            avatar_access_hash: None,
            avatar_storage_version: None,
            handle: None,
            is_official: false,
            is_bot: false,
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
                is_voice: false,
                voice_duration: None,
                media: None,
            }],
        },
    ]
}
