//! Pure-Rust TL binary codec & Eitaa `eitaaObject` transport wrapper (`layer = 135`, `flags = 128`).
#![allow(dead_code)]

use flate2::read::GzDecoder;
use std::collections::HashMap;
use std::io::Read;

pub const EITAA_API_ID: i32 = 1_025_907;
pub const EITAA_API_HASH: &str = "452b0359b988148995f22ff0f4229750";
pub const EITAA_LAYER: i32 = 135;
pub const EITAA_FLAGS: i32 = 128;

// Exact TL constructor IDs extracted from web.eitaa.com/mtproto.worker-*.js
pub const TL_EITAA_OBJECT: i32 = 2_059_302_893;
pub const TL_EITAA_REFRESH_TOKEN: i32 = -599_448_727;
pub const TL_EITAA_APP_INFO: i32 = 1_635_347_945;
pub const TL_AUTH_SEND_CODE: i32 = -1_502_141_361;
pub const TL_AUTH_SIGN_IN: i32 = -1_126_886_015;
pub const TL_CODE_SETTINGS: i32 = -557_924_733;
pub const TL_MESSAGES_GET_DIALOGS: i32 = -1_594_569_905;
pub const TL_MESSAGES_GET_HISTORY: i32 = 1_143_203_525;
pub const TL_MESSAGES_SEND_MESSAGE: i32 = 1_376_532_592;
pub const TL_INPUT_PEER_EMPTY: i32 = 0x7f3b_18ea_u32 as i32;
pub const TL_INPUT_PEER_USER: i32 = -571_955_892;
pub const TL_INPUT_PEER_CHAT: i32 = 900_291_769;
pub const TL_INPUT_PEER_CHANNEL: i32 = 666_680_316;
pub const TL_PEER_USER: i32 = 1_498_486_562;
pub const TL_PEER_CHAT: i32 = 918_946_202;
pub const TL_PEER_CHANNEL: i32 = -1_566_230_754;
pub const TL_AUTH_SENT_CODE: i32 = 0x5e00_2502_u32 as i32;
pub const TL_RPC_ERROR: i32 = 0x2144_ca19_u32 as i32;
pub const TL_GZIP_PACKED: i32 = 0x3072_cfa1_u32 as i32;
pub const TL_VECTOR: i32 = 0x1cb5_c415_u32 as i32;
pub const TL_MESSAGES_DIALOGS: i32 = 364_538_944;
pub const TL_MESSAGES_DIALOGS_SLICE: i32 = 1_910_543_603;
pub const TL_MESSAGES_MESSAGES: i32 = -1_938_715_001;
pub const TL_MESSAGES_MESSAGES_SLICE: i32 = 978_610_270;
pub const TL_MESSAGES_CHANNEL_MESSAGES: i32 = 1_682_413_576;
pub const TL_DIALOG: i32 = 739_712_882;
pub const TL_MESSAGE: i32 = -2_049_520_670;
pub const TL_USER: i32 = -321_753_653;
pub const TL_CHAT: i32 = 1_103_884_886;
pub const TL_CHANNEL: i32 = -2_107_528_095;

#[derive(Default)]
pub struct TlWriter {
    buf: Vec<u8>,
}

impl TlWriter {
    pub fn new() -> Self {
        Self { buf: Vec::new() }
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }

    pub fn write_i32(&mut self, v: i32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_i64(&mut self, v: i64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_bytes(&mut self, data: &[u8]) {
        let len = data.len();
        if len <= 253 {
            self.buf.push(len as u8);
            self.buf.extend_from_slice(data);
            let total = 1 + len;
            let pad = (4 - (total % 4)) % 4;
            self.buf.extend(std::iter::repeat_n(0u8, pad));
        } else {
            self.buf.push(254);
            self.buf.push((len & 0xff) as u8);
            self.buf.push(((len >> 8) & 0xff) as u8);
            self.buf.push(((len >> 16) & 0xff) as u8);
            self.buf.extend_from_slice(data);
            let total = 4 + len;
            let pad = (4 - (total % 4)) % 4;
            self.buf.extend(std::iter::repeat_n(0u8, pad));
        }
    }

    pub fn write_string(&mut self, s: &str) {
        self.write_bytes(s.as_bytes());
    }
}

pub struct TlReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> TlReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub fn pos(&self) -> usize {
        self.pos
    }

    pub fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    pub fn read_i32(&mut self) -> Result<i32, String> {
        if self.pos + 4 > self.data.len() {
            return Err("TL EOF reading i32".to_string());
        }
        let v = i32::from_le_bytes(self.data[self.pos..self.pos + 4].try_into().unwrap());
        self.pos += 4;
        Ok(v)
    }

    pub fn read_i64(&mut self) -> Result<i64, String> {
        if self.pos + 8 > self.data.len() {
            return Err("TL EOF reading i64".to_string());
        }
        let v = i64::from_le_bytes(self.data[self.pos..self.pos + 8].try_into().unwrap());
        self.pos += 8;
        Ok(v)
    }

    pub fn read_bytes(&mut self) -> Result<Vec<u8>, String> {
        if self.pos >= self.data.len() {
            return Err("TL EOF reading bytes len".to_string());
        }
        let first = self.data[self.pos];
        let (len, header_len) = if first <= 253 {
            self.pos += 1;
            (first as usize, 1usize)
        } else {
            if self.pos + 4 > self.data.len() {
                return Err("TL EOF reading long bytes len".to_string());
            }
            let l = (self.data[self.pos + 1] as usize)
                | ((self.data[self.pos + 2] as usize) << 8)
                | ((self.data[self.pos + 3] as usize) << 16);
            self.pos += 4;
            (l, 4usize)
        };
        if self.pos + len > self.data.len() {
            return Err("TL EOF reading bytes body".to_string());
        }
        let slice = self.data[self.pos..self.pos + len].to_vec();
        self.pos += len;
        let pad = (4 - ((header_len + len) % 4)) % 4;
        self.pos = (self.pos + pad).min(self.data.len());
        Ok(slice)
    }

    pub fn read_string(&mut self) -> Result<String, String> {
        let b = self.read_bytes()?;
        Ok(String::from_utf8_lossy(&b).to_string())
    }
}

pub fn unwrap_gzip_if_needed(bytes: &[u8]) -> Vec<u8> {
    if bytes.len() >= 4 {
        let ctor = i32::from_le_bytes(bytes[0..4].try_into().unwrap());
        if ctor == TL_GZIP_PACKED {
            let mut r = TlReader::new(&bytes[4..]);
            if let Ok(packed) = r.read_bytes() {
                let mut dec = GzDecoder::new(&packed[..]);
                let mut out = Vec::new();
                if dec.read_to_end(&mut out).is_ok() {
                    return out;
                }
            }
        }
    }
    bytes.to_vec()
}

pub fn wrap_eitaa_object(token: &str, imei: &str, packed_data: &[u8]) -> Vec<u8> {
    let mut w = TlWriter::new();
    w.write_i32(TL_EITAA_OBJECT);
    w.write_string(token);
    w.write_string(imei);
    w.write_bytes(packed_data);
    w.write_i32(EITAA_LAYER);
    w.write_i32(EITAA_FLAGS);
    w.into_bytes()
}

pub fn encode_auth_send_code(phone_number: &str) -> Vec<u8> {
    let mut w = TlWriter::new();
    w.write_i32(TL_AUTH_SEND_CODE);
    w.write_string(phone_number);
    w.write_i32(EITAA_API_ID);
    w.write_string(EITAA_API_HASH);
    w.write_i32(TL_CODE_SETTINGS);
    w.write_i32(0);
    w.into_bytes()
}

pub fn encode_auth_sign_in(phone_number: &str, phone_code_hash: &str, phone_code: &str) -> Vec<u8> {
    let mut w = TlWriter::new();
    w.write_i32(TL_AUTH_SIGN_IN);
    w.write_string(phone_number);
    w.write_string(phone_code_hash);
    w.write_string(phone_code);
    w.into_bytes()
}

pub fn encode_refresh_token(app_version: &str, device_model: &str) -> Vec<u8> {
    let mut w = TlWriter::new();
    w.write_i32(TL_EITAA_REFRESH_TOKEN);
    w.write_i32(TL_EITAA_APP_INFO);
    w.write_i32(EITAA_API_ID);
    w.write_string(device_model);
    w.write_string("Linux Desktop");
    w.write_string(app_version);
    w.write_string("fa");
    w.write_string("");
    w.into_bytes()
}

pub fn write_input_peer(w: &mut TlWriter, kind: &str, id: i64, access_hash: i64) {
    match kind {
        "user" => {
            w.write_i32(TL_INPUT_PEER_USER);
            w.write_i64(id);
            w.write_i64(access_hash);
        }
        "chat" => {
            w.write_i32(TL_INPUT_PEER_CHAT);
            w.write_i64(id);
        }
        "channel" => {
            w.write_i32(TL_INPUT_PEER_CHANNEL);
            w.write_i64(id);
            w.write_i64(access_hash);
        }
        _ => w.write_i32(TL_INPUT_PEER_EMPTY),
    }
}

pub fn encode_get_dialogs(limit: i32) -> Vec<u8> {
    let mut w = TlWriter::new();
    w.write_i32(TL_MESSAGES_GET_DIALOGS);
    w.write_i32(0);
    w.write_i32(0);
    w.write_i32(0);
    w.write_i32(TL_INPUT_PEER_EMPTY);
    w.write_i32(limit);
    w.write_i64(0);
    w.into_bytes()
}

pub fn encode_get_history(kind: &str, id: i64, access_hash: i64, limit: i32) -> Vec<u8> {
    let mut w = TlWriter::new();
    w.write_i32(TL_MESSAGES_GET_HISTORY);
    write_input_peer(&mut w, kind, id, access_hash);
    w.write_i32(0); // offset_id
    w.write_i32(0); // offset_date
    w.write_i32(0); // add_offset
    w.write_i32(limit);
    w.write_i32(0); // max_id
    w.write_i32(0); // min_id
    w.write_i64(0); // hash
    w.into_bytes()
}

pub fn encode_send_message(kind: &str, id: i64, access_hash: i64, message: &str, random_id: i64) -> Vec<u8> {
    let mut w = TlWriter::new();
    w.write_i32(TL_MESSAGES_SEND_MESSAGE);
    w.write_i32(0); // flags
    write_input_peer(&mut w, kind, id, access_hash);
    w.write_string(message);
    w.write_i64(random_id);
    w.into_bytes()
}

#[derive(Debug)]
pub enum EitaaTlResponse {
    RpcError { code: i32, message: String },
    SentCode { phone_code_hash: String },
    TokenOrRaw { constructor: i32, raw: Vec<u8> },
}

pub fn decode_response(raw_bytes: &[u8]) -> Result<EitaaTlResponse, String> {
    let bytes = unwrap_gzip_if_needed(raw_bytes);
    if bytes.len() < 4 {
        return Err("Empty TL response".to_string());
    }
    let mut r = TlReader::new(&bytes);
    let ctor = r.read_i32()?;
    match ctor {
        TL_RPC_ERROR => {
            let code = r.read_i32().unwrap_or(500);
            let msg = r.read_string().unwrap_or_else(|_| "RPC_ERROR".to_string());
            Ok(EitaaTlResponse::RpcError { code, message: msg })
        }
        TL_AUTH_SENT_CODE => {
            let _flags = r.read_i32().unwrap_or(0);
            let _type_ctor = r.read_i32().unwrap_or(0);
            let _len = r.read_i32().unwrap_or(6);
            let hash = r.read_string().unwrap_or_default();
            Ok(EitaaTlResponse::SentCode {
                phone_code_hash: hash,
            })
        }
        other => Ok(EitaaTlResponse::TokenOrRaw {
            constructor: other,
            raw: bytes,
        }),
    }
}

#[derive(Debug, Clone)]
pub struct ParsedTlPeer {
    pub kind: String,
    pub id: i64,
    pub access_hash: i64,
    pub title: String,
    pub verified: bool,
    pub is_broadcast: bool,
}

#[derive(Debug, Clone)]
pub struct ParsedTlMsg {
    pub id: i32,
    pub out: bool,
    pub peer_kind: String,
    pub peer_id: i64,
    pub sender_id: i64,
    pub date: i32,
    pub text: String,
    pub views: Option<i32>,
}

/// Scans an unwrapped TL response (`messages.dialogs` / `messages.messages`) for embedded `User`, `Chat`, `Channel`, and `Message` constructors.
pub fn scan_tl_entities_and_messages(raw_bytes: &[u8]) -> (HashMap<(String, i64), ParsedTlPeer>, Vec<ParsedTlMsg>) {
    let bytes = unwrap_gzip_if_needed(raw_bytes);
    let mut peers: HashMap<(String, i64), ParsedTlPeer> = HashMap::new();
    let mut msgs: Vec<ParsedTlMsg> = Vec::new();

    let mut pos = 0usize;
    while pos + 4 <= bytes.len() {
        let ctor = i32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap());
        if ctor == TL_USER {
            if let Some(p) = try_parse_user(&bytes[pos..]) {
                peers.insert(("user".to_string(), p.id), p);
            }
        } else if ctor == TL_CHAT {
            if let Some(p) = try_parse_chat(&bytes[pos..]) {
                peers.insert(("chat".to_string(), p.id), p);
            }
        } else if ctor == TL_CHANNEL {
            if let Some(p) = try_parse_channel(&bytes[pos..]) {
                peers.insert(("channel".to_string(), p.id), p);
            }
        } else if ctor == TL_MESSAGE {
            if let Some(m) = try_parse_message(&bytes[pos..]) {
                msgs.push(m);
            }
        }
        pos += 4;
    }

    (peers, msgs)
}

fn read_peer(r: &mut TlReader<'_>) -> Option<(String, i64)> {
    let ctor = r.read_i32().ok()?;
    match ctor {
        TL_PEER_USER => Some(("user".to_string(), r.read_i64().ok()?)),
        TL_PEER_CHAT => Some(("chat".to_string(), r.read_i64().ok()?)),
        TL_PEER_CHANNEL => Some(("channel".to_string(), r.read_i64().ok()?)),
        _ => None,
    }
}

fn try_parse_user(slice: &[u8]) -> Option<ParsedTlPeer> {
    let mut r = TlReader::new(slice);
    if r.read_i32().ok()? != TL_USER {
        return None;
    }
    let flags = r.read_i32().ok()? as u32;
    let _flags2 = r.read_i32().ok()?;
    let _eflags = r.read_i32().ok()?;
    let id = r.read_i64().ok()?;
    let access_hash = if flags & 1 != 0 { r.read_i64().ok()? } else { 0 };
    let first = if flags & 2 != 0 { r.read_string().ok()? } else { String::new() };
    let last = if flags & 4 != 0 { r.read_string().ok()? } else { String::new() };
    let title = format!("{first} {last}").trim().to_string();
    Some(ParsedTlPeer {
        kind: "user".to_string(),
        id,
        access_hash,
        title: if title.is_empty() { format!("کاربر {id}") } else { title },
        verified: (flags & (1 << 17)) != 0,
        is_broadcast: false,
    })
}

fn try_parse_chat(slice: &[u8]) -> Option<ParsedTlPeer> {
    let mut r = TlReader::new(slice);
    if r.read_i32().ok()? != TL_CHAT {
        return None;
    }
    let _flags = r.read_i32().ok()?;
    let id = r.read_i64().ok()?;
    let title = r.read_string().ok()?;
    Some(ParsedTlPeer {
        kind: "chat".to_string(),
        id,
        access_hash: 0,
        title,
        verified: false,
        is_broadcast: false,
    })
}

fn try_parse_channel(slice: &[u8]) -> Option<ParsedTlPeer> {
    let mut r = TlReader::new(slice);
    if r.read_i32().ok()? != TL_CHANNEL {
        return None;
    }
    let flags = r.read_i32().ok()? as u32;
    let id = r.read_i64().ok()?;
    let access_hash = if flags & (1 << 13) != 0 { r.read_i64().ok()? } else { 0 };
    let title = r.read_string().ok()?;
    Some(ParsedTlPeer {
        kind: "channel".to_string(),
        id,
        access_hash,
        title,
        verified: (flags & (1 << 7)) != 0,
        is_broadcast: (flags & (1 << 5)) != 0,
    })
}

fn try_parse_message(slice: &[u8]) -> Option<ParsedTlMsg> {
    let mut r = TlReader::new(slice);
    if r.read_i32().ok()? != TL_MESSAGE {
        return None;
    }
    let flags = r.read_i32().ok()? as u32;
    let id = r.read_i32().ok()?;
    if id <= 0 {
        return None;
    }
    let sender_id = if flags & (1 << 8) != 0 {
        read_peer(&mut r)?.1
    } else {
        0
    };
    let (peer_kind, peer_id) = read_peer(&mut r)?;
    if flags & (1 << 2) != 0 {
        // Skip fwd_from header safely only if not present; complex nested structs abort cleanly
        return None;
    }
    if flags & (1 << 11) != 0 {
        let _ = r.read_i64().ok()?;
    }
    if flags & (1 << 3) != 0 {
        return None;
    }
    let date = r.read_i32().ok()?;
    let text = r.read_string().ok()?;
    Some(ParsedTlMsg {
        id,
        out: (flags & (1 << 1)) != 0,
        peer_kind,
        peer_id,
        sender_id,
        date,
        text: if text.is_empty() { "[رسانه]".to_string() } else { text },
        views: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tl_string_padding_and_eitaa_object_wrap() {
        let inner = encode_auth_send_code("989123456789");
        let wrapped = wrap_eitaa_object("", "anon__web", &inner);
        let mut r = TlReader::new(&wrapped);
        assert_eq!(r.read_i32().unwrap(), TL_EITAA_OBJECT);
        assert_eq!(r.read_string().unwrap(), "");
        assert_eq!(r.read_string().unwrap(), "anon__web");
        assert_eq!(r.read_bytes().unwrap(), inner);
        assert_eq!(r.read_i32().unwrap(), EITAA_LAYER);
        assert_eq!(r.read_i32().unwrap(), EITAA_FLAGS);
        assert_eq!(r.remaining(), 0);
    }

    #[test]
    fn decode_rpc_error_works() {
        let mut w = TlWriter::new();
        w.write_i32(TL_RPC_ERROR);
        w.write_i32(400);
        w.write_string("PHONE_NUMBER_INVALID");
        match decode_response(&w.into_bytes()).unwrap() {
            EitaaTlResponse::RpcError { code, message } => {
                assert_eq!(code, 400);
                assert_eq!(message, "PHONE_NUMBER_INVALID");
            }
            _ => panic!("expected RpcError"),
        }
    }

    #[test]
    fn scan_tl_message_extracts_peer_and_text() {
        let mut w = TlWriter::new();
        w.write_i32(TL_MESSAGE);
        w.write_i32(0b10); // out=true
        w.write_i32(42);
        w.write_i32(TL_PEER_USER);
        w.write_i64(999);
        w.write_i32(1_700_000_000);
        w.write_string("سلام ایتا");
        let (_, msgs) = scan_tl_entities_and_messages(&w.into_bytes());
        assert_eq!(msgs.len(), 1);
        assert_eq!(msgs[0].text, "سلام ایتا");
        assert_eq!(msgs[0].peer_id, 999);
        assert!(msgs[0].out);
    }
}
