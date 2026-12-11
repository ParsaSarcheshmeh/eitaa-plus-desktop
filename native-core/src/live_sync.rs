//! Live Eitaa TL client (`messages.getDialogs`, `messages.getHistory`, `messages.sendMessage`).

use crate::auth::AuthState;
use crate::eitaa_tl::{
    encode_get_dialogs, encode_get_history, encode_send_message, scan_tl_entities_and_messages,
    wrap_eitaa_object,
};
use crate::{Dialog, Message};
use chrono::{Local, TimeZone};
use reqwest::blocking::Client;
use std::collections::HashMap;
use std::time::Duration;

const EITAA_ENDPOINTS: &[&str] = &[
    "https://armita.eitaa.com/eitaa/index.php",
    "https://alborz.eitaa.com/eitaa/index.php",
    "https://hossein.eitaa.com/eitaa/index.php",
    "https://mostafa.eitaa.com/eitaa/index.php",
];

fn post_tl_authed(auth: &AuthState, inner_tl: Vec<u8>) -> Result<Vec<u8>, String> {
    let token = auth.jwt_token.as_deref().unwrap_or("");
    let imei = auth.api_url.as_deref().unwrap_or("web_eitaa");
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(18))
        .build()
        .map_err(|e| format!("خطا در ساخت کلاینت ایتا: {e}"))?;
    let payload = wrap_eitaa_object(token, imei, &inner_tl);
    let mut last_err = "هیچ سرور ایتا پاسخ نداد.".to_string();
    for ep in EITAA_ENDPOINTS {
        match client
            .post(*ep)
            .header("Content-Type", "application/octet-stream")
            .header("Content-Length", payload.len().to_string())
            .header("Origin", "https://web.eitaa.com")
            .header("Referer", "https://web.eitaa.com/")
            .body(payload.clone())
            .send()
        {
            Ok(resp) if resp.status().is_success() => {
                if let Ok(b) = resp.bytes() {
                    return Ok(b.to_vec());
                }
            }
            Ok(r) => last_err = format!("HTTP {} از سرور ایتا", r.status()),
            Err(e) => last_err = format!("خطا در اتصال به ایتا: {e}"),
        }
    }
    Err(last_err)
}

fn format_ts(ts: i32) -> String {
    if ts <= 0 {
        return "اکنون".into();
    }
    Local
        .timestamp_opt(ts as i64, 0)
        .single()
        .map(|dt| dt.format("%H:%M").to_string())
        .unwrap_or_else(|| "اکنون".into())
}

fn initials(title: &str) -> String {
    let chars: Vec<char> = title.chars().filter(|c| !c.is_whitespace()).collect();
    if chars.is_empty() { "ا".into() } else { chars.into_iter().take(2).collect() }
}

pub fn sync_dialogs(auth: &AuthState) -> Result<Vec<Dialog>, String> {
    let resp = post_tl_authed(auth, encode_get_dialogs(60))?;
    let (peers, msgs) = scan_tl_entities_and_messages(&resp);
    let mut latest_by_peer: HashMap<(String, i64), (i32, String)> = HashMap::new();
    for m in msgs {
        let key = (m.peer_kind.clone(), m.peer_id);
        let entry = latest_by_peer.entry(key).or_insert((0, String::new()));
        if m.date >= entry.0 {
            *entry = (m.date, m.text);
        }
    }
    let mut out = Vec::new();
    let colors = ["#F97316", "#0EA5E9", "#10B981", "#6366F1", "#EC4899"];
    for (idx, ((kind, id), peer)) in peers.into_iter().enumerate() {
        let title = if peer.title.is_empty() {
            format!("گفتگو {id}")
        } else {
            peer.title.clone()
        };
        let category = match kind.as_str() {
            "channel" => "channel",
            "chat" => "group",
            _ => "private",
        };
        let (ts, last_txt) = latest_by_peer
            .get(&(kind.clone(), id))
            .cloned()
            .unwrap_or((0, "پیام".into()));
        out.push(Dialog {
            id: format!("{kind}:{id}:{}", peer.access_hash),
            title: title.clone(),
            subtitle: match category {
                "channel" => "کانال ایتا".into(),
                "group" => "گروه ایتا".into(),
                _ => "گفتگوی خصوصی ایتا".into(),
            },
            category: category.into(),
            handle: peer.username.unwrap_or_default(),
            avatar_initials: initials(&title),
            avatar_hex: colors[idx % colors.len()].into(),
            last_message: if last_txt.is_empty() { "پیام".into() } else { last_txt },
            last_time: format_ts(ts),
            unread: 0,
            pinned: false,
            favorite: false,
            muted: false,
            verified: peer.verified,
            online: false,
            local_note: String::new(),
            messages: Vec::new(),
            deleted_archive: Vec::new(),
            ..Default::default()
        });
    }
    Ok(out)
}

fn parse_eitaa_id(chat_id: &str) -> Result<(String, i64, i64), String> {
    let parts: Vec<&str> = chat_id.split(':').collect();
    if parts.len() != 3 {
        return Err("شناسه گفتگو برای ایتا معتبر نیست.".into());
    }
    let id = parts[1].parse::<i64>().map_err(|_| "id نامعتبر".to_string())?;
    let hash = parts[2].parse::<i64>().map_err(|_| "hash نامعتبر".to_string())?;
    Ok((parts[0].to_string(), id, hash))
}

pub fn load_history(auth: &AuthState, chat_id: &str) -> Result<Vec<Message>, String> {
    let (kind, id, hash) = parse_eitaa_id(chat_id)?;
    let resp = post_tl_authed(auth, encode_get_history(&kind, id, hash, 50))?;
    let (_, mut msgs) = scan_tl_entities_and_messages(&resp);
    msgs.sort_by_key(|m| m.date);
    Ok(msgs
        .into_iter()
        .map(|m| Message {
            id: format!("eitaa-{}", m.id),
            sender: if m.out { "شما".into() } else { "مخاطب".into() },
            text: if m.text.is_empty() { "📎 فایل / رسانه".into() } else { m.text },
            time: format_ts(m.date),
            outgoing: m.out,
            read: true,
            reply_to: None,
            reactions: vec![],
            bookmarked: false,
            edited_previous: None,
            views: None,
            ..Default::default()
        })
        .collect())
}

pub fn send_text(auth: &AuthState, chat_id: &str, text: &str) -> Result<(), String> {
    let (kind, id, hash) = parse_eitaa_id(chat_id)?;
    let rid: i64 = chrono::Utc::now().timestamp_millis() * 1000 + (rand::random::<u16>() as i64);
    let _ = post_tl_authed(auth, encode_send_message(&kind, id, hash, text, rid))?;
    Ok(())
}
