//! Pure-Rust TL binary codec & Eitaa `eitaaObject` transport wrapper (`layer = 135`, `flags = 128`).
#![allow(dead_code)]

use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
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
pub const TL_MESSAGE_SERVICE: i32 = 721_967_202;
pub const TL_MESSAGE_FWD_HEADER: i32 = 1_601_666_510;
pub const TL_MESSAGE_REPLY_HEADER: i32 = -1_495_959_709;
pub const TL_MESSAGE_MEDIA_EMPTY: i32 = 1_038_967_584;
pub const TL_MESSAGE_MEDIA_PHOTO: i32 = 1_766_936_791;
pub const TL_MESSAGE_MEDIA_DOCUMENT: i32 = -1_666_158_377;
pub const TL_MESSAGE_MEDIA_GEO: i32 = 1_457_575_028;
pub const TL_MESSAGE_MEDIA_CONTACT: i32 = 1_882_335_561;
pub const TL_MESSAGE_MEDIA_WEB_PAGE: i32 = -1_557_277_184;
pub const TL_MESSAGE_MEDIA_VENUE: i32 = 784_356_159;
pub const TL_MESSAGE_MEDIA_POLL: i32 = 1_272_375_192;
pub const TL_MESSAGE_MEDIA_DICE: i32 = 1_065_280_907;
pub const TL_PHOTO: i32 = -82_216_347;
pub const TL_PHOTO_SIZE_EMPTY: i32 = 236_446_268;
pub const TL_PHOTO_SIZE: i32 = 1_976_012_384;
pub const TL_PHOTO_SIZE_LEGACY: i32 = 2_009_052_699;
pub const TL_PHOTO_CACHED_SIZE: i32 = 35_527_382;
pub const TL_PHOTO_CACHED_SIZE_LEGACY: i32 = -374_917_894;
pub const TL_PHOTO_STRIPPED_SIZE: i32 = -525_288_402;
pub const TL_PHOTO_SIZE_PROGRESSIVE: i32 = -96_535_659;
pub const TL_DOCUMENT: i32 = 512_177_195;
pub const TL_DOCUMENT_BIG: i32 = -1_881_881_384;
pub const TL_DOCUMENT_LEGACY: i32 = -2_027_738_169;
pub const TL_DOCUMENT_ATTR_IMAGE_SIZE: i32 = 1_815_593_308;
pub const TL_DOCUMENT_ATTR_ANIMATED: i32 = 297_109_817;
pub const TL_DOCUMENT_ATTR_STICKER: i32 = 1_662_637_586;
pub const TL_DOCUMENT_ATTR_VIDEO: i32 = 250_621_158;
pub const TL_DOCUMENT_ATTR_AUDIO: i32 = -1_739_392_570;
pub const TL_DOCUMENT_ATTR_FILENAME: i32 = 358_154_344;
pub const TL_DOCUMENT_ATTR_HAS_STICKERS: i32 = -1_744_710_921;
pub const TL_USER: i32 = -321_753_653;
pub const TL_CHAT: i32 = 1_103_884_886;
pub const TL_CHANNEL: i32 = -2_107_528_095;
pub const TL_USER_PROFILE_PHOTO: i32 = 1_775_479_590;
pub const TL_CHAT_PHOTO: i32 = -770_990_276;
pub const TL_CHAT_PHOTO_EMPTY: i32 = 935_395_612;
pub const TL_FILE_LOCATION: i32 = 1_406_570_614;
pub const TL_FILE_LOCATION_DEPRECATED: i32 = -1_132_476_723;
pub const TL_UPLOAD_GET_FILE: i32 = -1_319_462_148;
pub const TL_UPLOAD_FILE: i32 = 157_948_117;
pub const TL_INPUT_PEER_PHOTO_FILE_LOCATION: i32 = 925_204_121;
pub const TL_INPUT_PHOTO_FILE_LOCATION: i32 = 1_075_322_878;
pub const TL_INPUT_DOCUMENT_FILE_LOCATION: i32 = -1_160_743_548;
pub const TL_GEO_POINT: i32 = -1_297_942_941;
pub const TL_GEO_POINT_84: i32 = 541_710_092;
pub const TL_ACTION_CHAT_CREATE: i32 = -1_119_368_275;
pub const TL_ACTION_CHAT_EDIT_TITLE: i32 = -1_247_687_078;
pub const TL_ACTION_CHAT_EDIT_PHOTO: i32 = 2_144_015_272;
pub const TL_ACTION_PIN_MESSAGE: i32 = -1_799_538_451;
pub const TL_ACTION_PHONE_CALL: i32 = -2_132_731_265; // 0x80e11a7f
pub const TL_ACTION_GROUP_CALL: i32 = 2_047_704_898; // 0x7a0d7f42
pub const TL_ACTION_INVITE_TO_GROUP_CALL: i32 = 1_345_295_095; // 0x502f92f7
pub const TL_DISCARD_MISSED: i32 = -2_048_646_399; // 0x85e42301
pub const TL_DISCARD_DISCONNECT: i32 = -527_056_480; // 0xe095c1a0
pub const TL_DISCARD_HANGUP: i32 = 1_471_006_352; // 0x57adc690
pub const TL_DISCARD_BUSY: i32 = -84_416_311; // 0xfaf7e8c9
pub const TL_PHONE_CREATE_GROUP_CALL: i32 = 1_221_445_336; // 0x48cdc6d8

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

    pub fn read_f64(&mut self) -> Result<f64, String> {
        if self.pos + 8 > self.data.len() {
            return Err("TL EOF reading f64".to_string());
        }
        let v = f64::from_le_bytes(self.data[self.pos..self.pos + 8].try_into().unwrap());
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

pub fn encode_get_history_offset(
    kind: &str,
    id: i64,
    access_hash: i64,
    offset_id: i32,
    limit: i32,
) -> Vec<u8> {
    let mut w = TlWriter::new();
    w.write_i32(TL_MESSAGES_GET_HISTORY);
    write_input_peer(&mut w, kind, id, access_hash);
    w.write_i32(offset_id); // offset_id
    w.write_i32(0); // offset_date
    w.write_i32(0); // add_offset
    w.write_i32(limit);
    w.write_i32(0); // max_id
    w.write_i32(0); // min_id
    w.write_i64(0); // hash
    w.into_bytes()
}

pub fn encode_get_history(kind: &str, id: i64, access_hash: i64, limit: i32) -> Vec<u8> {
    encode_get_history_offset(kind, id, access_hash, 0, limit)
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
    pub username: Option<String>,
    pub verified: bool,
    pub is_bot: bool,
    pub is_broadcast: bool,
    pub avatar_photo_id: Option<i64>,
    pub avatar_dc_id: Option<i32>,
    pub avatar_volume_id: Option<i64>,
    pub avatar_local_id: Option<i32>,
}

#[derive(Debug, Clone)]
pub struct ParsedTlMedia {
    pub kind: String, // "photo" | "video" | "voice" | "audio" | "gif" | "sticker" | "document"
    pub id: i64,
    pub access_hash: i64,
    pub file_ref_b64: String,
    pub dc_id: i32,
    pub size: i64,
    pub file_name: String,
    pub mime_type: String,
    pub thumb_size: String,
    pub thumb_data_url: Option<String>,
    pub duration_secs: Option<i32>,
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
    pub fwd_from_name: Option<String>,
    pub reply_to_msg_id: Option<i32>,
    pub media: Option<ParsedTlMedia>,
    pub views: Option<i32>,
}

pub fn encode_upload_get_photo(
    id: i64,
    access_hash: i64,
    file_reference: &[u8],
    thumb_size: &str,
    offset: i32,
    limit: i32,
) -> Vec<u8> {
    let mut w = TlWriter::new();
    w.write_i32(TL_UPLOAD_GET_FILE);
    w.write_i32(0); // flags
    w.write_i32(TL_INPUT_PHOTO_FILE_LOCATION);
    w.write_i64(id);
    w.write_i64(access_hash);
    w.write_bytes(file_reference);
    w.write_string(thumb_size);
    w.write_i32(offset);
    w.write_i32(limit);
    w.into_bytes()
}

pub fn encode_upload_get_document(
    id: i64,
    access_hash: i64,
    file_reference: &[u8],
    thumb_size: &str,
    offset: i32,
    limit: i32,
) -> Vec<u8> {
    let mut w = TlWriter::new();
    w.write_i32(TL_UPLOAD_GET_FILE);
    w.write_i32(0); // flags
    w.write_i32(TL_INPUT_DOCUMENT_FILE_LOCATION);
    w.write_i64(id);
    w.write_i64(access_hash);
    w.write_bytes(file_reference);
    w.write_string(thumb_size);
    w.write_i32(offset);
    w.write_i32(limit);
    w.into_bytes()
}

pub fn encode_upload_get_avatar(
    peer_kind: &str,
    peer_id: i64,
    peer_hash: i64,
    photo_id: i64,
    volume_id: i64,
    local_id: i32,
    offset: i32,
    limit: i32,
) -> Vec<u8> {
    let mut w = TlWriter::new();
    w.write_i32(TL_UPLOAD_GET_FILE);
    w.write_i32(0); // flags
    w.write_i32(TL_INPUT_PEER_PHOTO_FILE_LOCATION);
    w.write_i32(0); // small avatar
    write_input_peer(&mut w, peer_kind, peer_id, peer_hash);
    w.write_i64(photo_id);
    w.write_i64(volume_id);
    w.write_i32(local_id);
    w.write_i32(offset);
    w.write_i32(limit);
    w.into_bytes()
}

pub fn decode_upload_file_bytes(raw_bytes: &[u8]) -> Result<Vec<u8>, String> {
    let bytes = unwrap_gzip_if_needed(raw_bytes);
    let mut r = TlReader::new(&bytes);
    let ctor = r.read_i32()?;
    if ctor == TL_RPC_ERROR {
        let code = r.read_i32().unwrap_or(500);
        let msg = r.read_string().unwrap_or_else(|_| "RPC_ERROR".to_string());
        return Err(format!("خطای فایل ایتا ({code}): {msg}"));
    }
    if ctor != TL_UPLOAD_FILE {
        return Err(format!("ساختار فایل ایتا نامعتبر ({ctor})"));
    }
    let _file_type_ctor = r.read_i32()?;
    let _mtime = r.read_i32()?;
    r.read_bytes()
}

/// Scans an unwrapped TL response (`messages.dialogs` / `messages.messages`) for embedded `User`, `Chat`, `Channel`, `Message`, and `MessageService` constructors.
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
        } else if ctor == TL_MESSAGE_SERVICE {
            if let Some(m) = try_parse_message_service(&bytes[pos..]) {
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

fn skip_or_read_file_location(r: &mut TlReader<'_>) -> Option<(i32, i64, i32)> {
    let ctor = r.read_i32().ok()?;
    match ctor {
        TL_FILE_LOCATION => {
            let dc_id = r.read_i32().ok()?;
            let vol = r.read_i64().ok()?;
            let local = r.read_i32().ok()?;
            let _secret = r.read_i64().ok()?;
            Some((dc_id, vol, local))
        }
        TL_FILE_LOCATION_DEPRECATED => {
            let vol = r.read_i64().ok()?;
            let local = r.read_i32().ok()?;
            Some((1, vol, local))
        }
        _ => None,
    }
}

fn read_profile_or_chat_photo(r: &mut TlReader<'_>) -> Option<(i64, i32, i64, i32)> {
    let ctor = r.read_i32().ok()?;
    match ctor {
        TL_USER_PROFILE_PHOTO | TL_CHAT_PHOTO => {
            let _flags = r.read_i32().ok()?;
            let photo_id = r.read_i64().ok()?;
            let (_dc_s, vol_s, local_s) = skip_or_read_file_location(r)?;
            let _ = skip_or_read_file_location(r)?; // photo_big
            let dc_id = r.read_i32().ok()?;
            Some((photo_id, dc_id, vol_s, local_s))
        }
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
    let username = if flags & 8 != 0 {
        r.read_string().ok().filter(|s| !s.is_empty())
    } else {
        None
    };
    if flags & 16 != 0 {
        let _phone = r.read_string().ok()?;
    }
    let (avatar_photo_id, avatar_dc_id, avatar_volume_id, avatar_local_id) = if flags & 32 != 0 {
        match read_profile_or_chat_photo(&mut r) {
            Some((pid, dc, vol, loc)) => (Some(pid), Some(dc), Some(vol), Some(loc)),
            None => (None, None, None, None),
        }
    } else {
        (None, None, None, None)
    };
    let title = format!("{first} {last}").trim().to_string();
    Some(ParsedTlPeer {
        kind: "user".to_string(),
        id,
        access_hash,
        title: if title.is_empty() {
            username
                .as_ref()
                .map(|u| format!("@{u}"))
                .unwrap_or_else(|| format!("کاربر {id}"))
        } else {
            title
        },
        username,
        verified: (flags & (1 << 17)) != 0,
        is_bot: (flags & (1 << 14)) != 0,
        is_broadcast: false,
        avatar_photo_id,
        avatar_dc_id,
        avatar_volume_id,
        avatar_local_id,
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
    let (avatar_photo_id, avatar_dc_id, avatar_volume_id, avatar_local_id) =
        match read_profile_or_chat_photo(&mut r) {
            Some((pid, dc, vol, loc)) => (Some(pid), Some(dc), Some(vol), Some(loc)),
            None => (None, None, None, None),
        };
    Some(ParsedTlPeer {
        kind: "chat".to_string(),
        id,
        access_hash: 0,
        title,
        username: None,
        verified: false,
        is_bot: false,
        is_broadcast: false,
        avatar_photo_id,
        avatar_dc_id,
        avatar_volume_id,
        avatar_local_id,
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
    let username = if flags & (1 << 6) != 0 {
        r.read_string().ok().filter(|s| !s.is_empty())
    } else {
        None
    };
    let (avatar_photo_id, avatar_dc_id, avatar_volume_id, avatar_local_id) =
        match read_profile_or_chat_photo(&mut r) {
            Some((pid, dc, vol, loc)) => (Some(pid), Some(dc), Some(vol), Some(loc)),
            None => (None, None, None, None),
        };
    Some(ParsedTlPeer {
        kind: "channel".to_string(),
        id,
        access_hash,
        title,
        username,
        verified: (flags & (1 << 7)) != 0,
        is_bot: false,
        is_broadcast: (flags & (1 << 5)) != 0,
        avatar_photo_id,
        avatar_dc_id,
        avatar_volume_id,
        avatar_local_id,
    })
}

fn skip_fwd_header(r: &mut TlReader<'_>) -> Option<Option<String>> {
    let ctor = r.read_i32().ok()?;
    if ctor != TL_MESSAGE_FWD_HEADER {
        return None;
    }
    let f = r.read_i32().ok()? as u32;
    let from_peer = if f & (1 << 0) != 0 { read_peer(r) } else { None };
    let from_name = if f & (1 << 5) != 0 { r.read_string().ok() } else { None };
    let _date = r.read_i32().ok()?;
    if f & (1 << 2) != 0 {
        let _channel_post = r.read_i32().ok()?;
    }
    if f & (1 << 3) != 0 {
        let _post_author = r.read_string().ok()?;
    }
    if f & (1 << 4) != 0 {
        let _ = read_peer(r)?;
        let _saved_msg_id = r.read_i32().ok()?;
    }
    if f & (1 << 6) != 0 {
        let _psa = r.read_string().ok()?;
    }
    let display = from_name.filter(|s| !s.is_empty()).or_else(|| {
        from_peer.map(|(k, id)| match k.as_str() {
            "channel" => format!("کانال #{id}"),
            _ => format!("کاربر #{id}"),
        })
    });
    Some(display)
}

fn read_reply_header(r: &mut TlReader<'_>) -> Option<i32> {
    let ctor = r.read_i32().ok()?;
    if ctor != TL_MESSAGE_REPLY_HEADER {
        return None;
    }
    let rf = r.read_i32().ok()? as u32;
    let reply_to_msg_id = r.read_i32().ok()?;
    if rf & (1 << 0) != 0 {
        let _ = read_peer(r)?;
    }
    if rf & (1 << 1) != 0 {
        let _top = r.read_i32().ok()?;
    }
    Some(reply_to_msg_id)
}

fn read_photo_sizes(r: &mut TlReader<'_>) -> (Option<String>, String) {
    let mut cached_thumb: Option<String> = None;
    let mut best_type = String::new();
    let vec_ctor = r.read_i32().unwrap_or(0);
    if vec_ctor != TL_VECTOR {
        return (None, best_type);
    }
    let count = r.read_i32().unwrap_or(0).clamp(0, 16) as usize;
    for _ in 0..count {
        let sc = match r.read_i32() {
            Ok(c) => c,
            Err(_) => break,
        };
        match sc {
            TL_PHOTO_SIZE_EMPTY => {
                let _ = r.read_string();
            }
            TL_PHOTO_SIZE => {
                if let Ok(t) = r.read_string() {
                    best_type = t;
                }
                let _w = r.read_i32();
                let _h = r.read_i32();
                let _sz = r.read_i32();
            }
            TL_PHOTO_SIZE_LEGACY => {
                if let Ok(t) = r.read_string() {
                    best_type = t;
                }
                let _ = skip_or_read_file_location(r);
                let _w = r.read_i32();
                let _h = r.read_i32();
                let _sz = r.read_i32();
            }
            TL_PHOTO_CACHED_SIZE => {
                let _ = r.read_string();
                let _w = r.read_i32();
                let _h = r.read_i32();
                if let Ok(bytes) = r.read_bytes() {
                    if !bytes.is_empty() && cached_thumb.is_none() {
                        cached_thumb = Some(format!("data:image/jpeg;base64,{}", B64.encode(&bytes)));
                    }
                }
            }
            TL_PHOTO_CACHED_SIZE_LEGACY => {
                let _ = r.read_string();
                let _ = skip_or_read_file_location(r);
                let _w = r.read_i32();
                let _h = r.read_i32();
                if let Ok(bytes) = r.read_bytes() {
                    if !bytes.is_empty() && cached_thumb.is_none() {
                        cached_thumb = Some(format!("data:image/jpeg;base64,{}", B64.encode(&bytes)));
                    }
                }
            }
            TL_PHOTO_STRIPPED_SIZE => {
                let _ = r.read_string();
                let _ = r.read_bytes();
            }
            TL_PHOTO_SIZE_PROGRESSIVE => {
                if let Ok(t) = r.read_string() {
                    best_type = t;
                }
                let _w = r.read_i32();
                let _h = r.read_i32();
                if r.read_i32().unwrap_or(0) == TL_VECTOR {
                    let n = r.read_i32().unwrap_or(0).clamp(0, 16);
                    for _ in 0..n {
                        let _ = r.read_i32();
                    }
                }
            }
            _ => break,
        }
    }
    (cached_thumb, best_type)
}

fn parse_tl_media(r: &mut TlReader<'_>) -> (Option<ParsedTlMedia>, Option<String>) {
    let Ok(m_ctor) = r.read_i32() else {
        return (None, None);
    };
    match m_ctor {
        TL_MESSAGE_MEDIA_EMPTY => (None, None),
        TL_MESSAGE_MEDIA_PHOTO => {
            let mf = r.read_i32().unwrap_or(0) as u32;
            if mf & 1 == 0 {
                return (None, Some("📷 تصویر".to_string()));
            }
            if r.read_i32().ok() != Some(TL_PHOTO) {
                return (None, Some("📷 تصویر".to_string()));
            }
            let pf = r.read_i32().unwrap_or(0) as u32;
            let Ok(id) = r.read_i64() else {
                return (None, Some("📷 تصویر".to_string()));
            };
            let Ok(access_hash) = r.read_i64() else {
                return (None, Some("📷 تصویر".to_string()));
            };
            let file_ref = r.read_bytes().unwrap_or_default();
            let _date = r.read_i32().unwrap_or(0);
            let (thumb_data_url, best_type) = read_photo_sizes(r);
            if pf & 2 != 0 {
                // video_sizes vector - we only need dc_id afterward if readable; fallback dc 1
                return (
                    Some(ParsedTlMedia {
                        kind: "photo".to_string(),
                        id,
                        access_hash,
                        file_ref_b64: B64.encode(&file_ref),
                        dc_id: 1,
                        size: 0,
                        file_name: format!("photo_{id}.jpg"),
                        mime_type: "image/jpeg".to_string(),
                        thumb_size: if best_type.is_empty() { "x".to_string() } else { best_type },
                        thumb_data_url,
                        duration_secs: None,
                    }),
                    None,
                );
            }
            let dc_id = r.read_i32().unwrap_or(1);
            (
                Some(ParsedTlMedia {
                    kind: "photo".to_string(),
                    id,
                    access_hash,
                    file_ref_b64: B64.encode(&file_ref),
                    dc_id,
                    size: 0,
                    file_name: format!("photo_{id}.jpg"),
                    mime_type: "image/jpeg".to_string(),
                    thumb_size: if best_type.is_empty() { "x".to_string() } else { best_type },
                    thumb_data_url,
                    duration_secs: None,
                }),
                None,
            )
        }
        TL_MESSAGE_MEDIA_DOCUMENT => {
            let mf = r.read_i32().unwrap_or(0) as u32;
            if mf & 1 == 0 {
                return (None, Some("📎 فایل ضمیمه".to_string()));
            }
            let doc_ctor = r.read_i32().unwrap_or(0);
            if doc_ctor != TL_DOCUMENT && doc_ctor != TL_DOCUMENT_BIG && doc_ctor != TL_DOCUMENT_LEGACY {
                return (None, Some("📎 فایل ضمیمه".to_string()));
            }
            let df = if doc_ctor != TL_DOCUMENT_LEGACY {
                r.read_i32().unwrap_or(0) as u32
            } else {
                0
            };
            let Ok(id) = r.read_i64() else {
                return (None, Some("📎 فایل".to_string()));
            };
            let Ok(access_hash) = r.read_i64() else {
                return (None, Some("📎 فایل".to_string()));
            };
            let file_ref = if doc_ctor != TL_DOCUMENT_LEGACY {
                r.read_bytes().unwrap_or_default()
            } else {
                Vec::new()
            };
            let _date = r.read_i32().unwrap_or(0);
            let mime_type = r.read_string().unwrap_or_else(|_| "application/octet-stream".to_string());
            let size = if doc_ctor == TL_DOCUMENT_BIG {
                r.read_i64().unwrap_or(0)
            } else {
                r.read_i32().unwrap_or(0) as i64
            };
            let (thumb_data_url, _) = if df & 1 != 0 && df & 2 == 0 {
                read_photo_sizes(r)
            } else {
                (None, String::new())
            };
            let dc_id = if df & 2 == 0 && doc_ctor != TL_DOCUMENT_LEGACY {
                r.read_i32().unwrap_or(1)
            } else {
                1
            };

            let mut kind = if mime_type.starts_with("video/") {
                "video"
            } else if mime_type.starts_with("audio/") {
                "audio"
            } else if mime_type == "image/gif" {
                "gif"
            } else if mime_type == "image/webp" {
                "sticker"
            } else if mime_type.starts_with("image/") {
                "photo"
            } else {
                "document"
            }
            .to_string();
            let mut file_name = String::new();
            let mut duration_secs: Option<i32> = None;

            if r.read_i32().unwrap_or(0) == TL_VECTOR {
                let attr_count = r.read_i32().unwrap_or(0).clamp(0, 12);
                for _ in 0..attr_count {
                    match r.read_i32().unwrap_or(0) {
                        TL_DOCUMENT_ATTR_IMAGE_SIZE => {
                            let _ = r.read_i32();
                            let _ = r.read_i32();
                        }
                        TL_DOCUMENT_ATTR_ANIMATED => {
                            kind = "gif".to_string();
                        }
                        TL_DOCUMENT_ATTR_HAS_STICKERS => {}
                        TL_DOCUMENT_ATTR_FILENAME => {
                            if let Ok(fname) = r.read_string() {
                                file_name = fname;
                            }
                        }
                        TL_DOCUMENT_ATTR_VIDEO => {
                            let _vf = r.read_i32().unwrap_or(0);
                            if let Ok(d) = r.read_i32() {
                                duration_secs = Some(d);
                            }
                            let _ = r.read_i32();
                            let _ = r.read_i32();
                            if kind != "gif" {
                                kind = "video".to_string();
                            }
                        }
                        TL_DOCUMENT_ATTR_AUDIO => {
                            let af = r.read_i32().unwrap_or(0) as u32;
                            if let Ok(d) = r.read_i32() {
                                duration_secs = Some(d);
                            }
                            if af & 1 != 0 {
                                let _ = r.read_string();
                            }
                            if af & 2 != 0 {
                                let _ = r.read_string();
                            }
                            if af & 4 != 0 {
                                let _ = r.read_bytes();
                            }
                            kind = if af & (1 << 10) != 0 {
                                "voice".to_string()
                            } else {
                                "audio".to_string()
                            };
                        }
                        TL_DOCUMENT_ATTR_STICKER => {
                            let sf = r.read_i32().unwrap_or(0) as u32;
                            let alt = r.read_string().unwrap_or_default();
                            if file_name.is_empty() && !alt.is_empty() {
                                file_name = format!("استیکر {alt}.webp");
                            }
                            kind = "sticker".to_string();
                            if sf & 1 != 0 {
                                break;
                            }
                            break;
                        }
                        _ => break,
                    }
                }
            }

            if file_name.is_empty() {
                let ext = match kind.as_str() {
                    "video" => "mp4",
                    "voice" => "ogg",
                    "audio" => "mp3",
                    "gif" => "mp4",
                    "sticker" => "webp",
                    "photo" => "jpg",
                    _ => "bin",
                };
                file_name = format!("{kind}_{id}.{ext}");
            }

            (
                Some(ParsedTlMedia {
                    kind,
                    id,
                    access_hash,
                    file_ref_b64: B64.encode(&file_ref),
                    dc_id,
                    size,
                    file_name,
                    mime_type,
                    thumb_size: String::new(),
                    thumb_data_url,
                    duration_secs,
                }),
                None,
            )
        }
        TL_MESSAGE_MEDIA_GEO | TL_MESSAGE_MEDIA_VENUE => {
            if let Ok(gc) = r.read_i32() {
                if gc == TL_GEO_POINT {
                    let _gf = r.read_i32();
                    if let (Ok(lon), Ok(lat)) = (r.read_f64(), r.read_f64()) {
                        return (None, Some(format!("📍 موقعیت مکانی ({lat:.5}, {lon:.5})")));
                    }
                } else if gc == TL_GEO_POINT_84 {
                    if let (Ok(lon), Ok(lat)) = (r.read_f64(), r.read_f64()) {
                        return (None, Some(format!("📍 موقعیت مکانی ({lat:.5}, {lon:.5})")));
                    }
                }
            }
            (None, Some("📍 موقعیت مکانی".to_string()))
        }
        TL_MESSAGE_MEDIA_CONTACT => {
            let phone = r.read_string().unwrap_or_default();
            let first = r.read_string().unwrap_or_default();
            let last = r.read_string().unwrap_or_default();
            let name = format!("{first} {last}").trim().to_string();
            (
                None,
                Some(match (name.is_empty(), phone.is_empty()) {
                    (false, false) => format!("👤 مخاطب: {name} ({phone})"),
                    (false, true) => format!("👤 مخاطب: {name}"),
                    (true, false) => format!("👤 مخاطب: {phone}"),
                    _ => "👤 مخاطب".to_string(),
                }),
            )
        }
        TL_MESSAGE_MEDIA_POLL => {
            let _pid = r.read_i64().unwrap_or(0);
            let _pf = r.read_i32().unwrap_or(0);
            let q = r.read_string().unwrap_or_default();
            (
                None,
                Some(if q.trim().is_empty() {
                    "📊 نظرسنجی".to_string()
                } else {
                    format!("📊 نظرسنجی: {}", q.trim())
                }),
            )
        }
        TL_MESSAGE_MEDIA_DICE => {
            let val = r.read_i32().unwrap_or(0);
            let emo = r.read_string().unwrap_or_else(|_| "🎲".to_string());
            (None, Some(format!("{emo} ({val})")))
        }
        TL_MESSAGE_MEDIA_WEB_PAGE => (None, Some("🔗 پیش‌نمایش لینک".to_string())),
        _ => (None, Some("📎 رسانه".to_string())),
    }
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
    let fwd_from_name = if flags & (1 << 2) != 0 {
        skip_fwd_header(&mut r)?
    } else {
        None
    };
    if flags & (1 << 11) != 0 {
        let _ = r.read_i64().ok()?;
    }
    let reply_to_msg_id = if flags & (1 << 3) != 0 {
        Some(read_reply_header(&mut r)?)
    } else {
        None
    };
    let date = r.read_i32().ok()?;
    let raw_text = r.read_string().ok()?;
    let (media, fallback_label) = if flags & (1 << 9) != 0 {
        parse_tl_media(&mut r)
    } else {
        (None, None)
    };

    let text = if !raw_text.trim().is_empty() {
        raw_text
    } else if media.is_some() {
        String::new()
    } else {
        fallback_label.unwrap_or_else(|| "💬 پیام".to_string())
    };

    Some(ParsedTlMsg {
        id,
        out: (flags & (1 << 1)) != 0,
        peer_kind,
        peer_id,
        sender_id,
        date,
        text,
        fwd_from_name,
        reply_to_msg_id,
        media,
        views: None,
    })
}

fn try_parse_message_service(slice: &[u8]) -> Option<ParsedTlMsg> {
    let mut r = TlReader::new(slice);
    if r.read_i32().ok()? != TL_MESSAGE_SERVICE {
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
    let reply_to_msg_id = if flags & (1 << 3) != 0 {
        Some(read_reply_header(&mut r)?)
    } else {
        None
    };
    let date = r.read_i32().ok()?;
    let action_ctor = r.read_i32().ok()?;
    let text = match action_ctor {
        TL_ACTION_CHAT_CREATE => {
            let t = r.read_string().unwrap_or_default();
            format!("ℹ️ گروه «{t}» ایجاد شد")
        }
        TL_ACTION_CHAT_EDIT_TITLE => {
            let t = r.read_string().unwrap_or_default();
            format!("✏️ نام گفتگو به «{t}» تغییر یافت")
        }
        TL_ACTION_CHAT_EDIT_PHOTO => "🖼️ تصویر گفتگو به‌روزرسانی شد".to_string(),
        TL_ACTION_PIN_MESSAGE => "📌 یک پیام سنجاق شد".to_string(),
        TL_ACTION_PHONE_CALL => {
            let aflags = r.read_i32().unwrap_or(0);
            let _call_id = r.read_i64().unwrap_or(0);
            let is_video = (aflags & 4) != 0;
            let kind = if is_video { "📹 تماس تصویری" } else { "📞 تماس صوتی" };
            let reason = if (aflags & 1) != 0 {
                match r.read_i32().unwrap_or(0) {
                    TL_DISCARD_MISSED => " بی‌پاسخ",
                    TL_DISCARD_BUSY => " (مشغول)",
                    TL_DISCARD_DISCONNECT => " (قطع ارتباط)",
                    _ => "",
                }
            } else {
                ""
            };
            let dur = if (aflags & 2) != 0 {
                let secs = r.read_i32().unwrap_or(0);
                if secs > 0 {
                    format!(" ({}:{:02})", secs / 60, secs % 60)
                } else {
                    String::new()
                }
            } else {
                String::new()
            };
            format!("{kind}{reason}{dur}")
        }
        TL_ACTION_GROUP_CALL => {
            let aflags = r.read_i32().unwrap_or(0);
            if (aflags & 1) != 0 {
                "🎙️ پایان گفتگوی صوتی گروه".to_string()
            } else {
                "🎙️ شروع گفتگوی صوتی زنده".to_string()
            }
        }
        TL_ACTION_INVITE_TO_GROUP_CALL => "🎙️ دعوت به گفتگوی صوتی گروه".to_string(),
        _ => "ℹ️ رویداد گفتگو".to_string(),
    };
    Some(ParsedTlMsg {
        id,
        out: (flags & (1 << 1)) != 0,
        peer_kind,
        peer_id,
        sender_id,
        date,
        text,
        fwd_from_name: None,
        reply_to_msg_id,
        media: None,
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

    #[test]
    fn scan_tl_forwarded_and_reply_message_decodes_cleanly() {
        let mut w = TlWriter::new();
        w.write_i32(TL_MESSAGE);
        // out (1<<1) | fwd_from (1<<2) | reply_to (1<<3)
        w.write_i32((1 << 1) | (1 << 2) | (1 << 3));
        w.write_i32(101);
        w.write_i32(TL_PEER_CHANNEL);
        w.write_i64(555);
        // MessageFwdHeader with from_name (1<<5)
        w.write_i32(TL_MESSAGE_FWD_HEADER);
        w.write_i32(1 << 5);
        w.write_string("کانال خبر");
        w.write_i32(1_700_000_000);
        // MessageReplyHeader
        w.write_i32(TL_MESSAGE_REPLY_HEADER);
        w.write_i32(0);
        w.write_i32(99);
        w.write_i32(1_700_000_010);
        w.write_string("پاسخ به خبر فوروارد شده");

        let (_, msgs) = scan_tl_entities_and_messages(&w.into_bytes());
        assert_eq!(msgs.len(), 1);
        assert_eq!(msgs[0].fwd_from_name.as_deref(), Some("کانال خبر"));
        assert_eq!(msgs[0].reply_to_msg_id, Some(99));
        assert_eq!(msgs[0].text, "پاسخ به خبر فوروارد شده");
    }

    #[test]
    fn scan_tl_phone_call_service_message_decodes_cleanly() {
        let mut w = TlWriter::new();
        w.write_i32(TL_MESSAGE_SERVICE);
        w.write_i32(0);
        w.write_i32(202);
        w.write_i32(TL_PEER_USER);
        w.write_i64(888);
        w.write_i32(1_700_000_050);
        w.write_i32(TL_ACTION_PHONE_CALL);
        w.write_i32(1 | 2 | 4); // reason | duration | video
        w.write_i64(123456);
        w.write_i32(TL_DISCARD_HANGUP);
        w.write_i32(92);

        let (_, msgs) = scan_tl_entities_and_messages(&w.into_bytes());
        assert_eq!(msgs.len(), 1);
        assert!(msgs[0].text.contains("تماس تصویری"));
        assert!(msgs[0].text.contains("1:32"));
    }
}

pub fn encode_phone_create_group_call(
    peer_kind: &str,
    peer_id: i64,
    access_hash: i64,
    random_id: i32,
    title: &str,
) -> Vec<u8> {
    let mut w = TlWriter::new();
    w.write_i32(TL_PHONE_CREATE_GROUP_CALL);
    let flags = if !title.trim().is_empty() { 1 << 1 } else { 0 };
    w.write_i32(flags);
    match peer_kind {
        "channel" => {
            w.write_i32(TL_INPUT_PEER_CHANNEL);
            w.write_i64(peer_id);
            w.write_i64(access_hash);
        }
        "chat" => {
            w.write_i32(TL_INPUT_PEER_CHAT);
            w.write_i64(peer_id);
        }
        _ => {
            w.write_i32(TL_INPUT_PEER_USER);
            w.write_i64(peer_id);
            w.write_i64(access_hash);
        }
    }
    w.write_i32(random_id);
    if !title.trim().is_empty() {
        w.write_string(title.trim());
    }
    w.into_bytes()
}
