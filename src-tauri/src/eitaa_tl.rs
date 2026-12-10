//! Pure-Rust TL binary codec & Eitaa `eitaaObject` transport wrapper (`layer = 135`, `flags = 128`).
#![allow(dead_code)]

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
pub const TL_INPUT_PEER_EMPTY: i32 = 0x7f3b_18ea_u32 as i32;
pub const TL_AUTH_SENT_CODE: i32 = 0x5e00_2502_u32 as i32;
pub const TL_RPC_ERROR: i32 = 0x2144_ca19_u32 as i32;
pub const TL_GZIP_PACKED: i32 = 0x3072_cfa1_u32 as i32;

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

/// Wraps an inner TL RPC payload into Eitaa's `eitaaObject` outer envelope.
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
    // CodeSettings { flags: 0 }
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

pub fn encode_get_dialogs(limit: i32) -> Vec<u8> {
    let mut w = TlWriter::new();
    w.write_i32(TL_MESSAGES_GET_DIALOGS);
    w.write_i32(0); // flags
    w.write_i32(0); // offset_date
    w.write_i32(0); // offset_id
    w.write_i32(TL_INPUT_PEER_EMPTY);
    w.write_i32(limit);
    w.write_i64(0); // hash
    w.into_bytes()
}

#[derive(Debug)]
pub enum EitaaTlResponse {
    RpcError { code: i32, message: String },
    SentCode { phone_code_hash: String },
    TokenOrRaw { constructor: i32, raw: Vec<u8> },
}

pub fn decode_response(bytes: &[u8]) -> Result<EitaaTlResponse, String> {
    if bytes.len() < 4 {
        return Err("Empty TL response".to_string());
    }
    let mut r = TlReader::new(bytes);
    let ctor = r.read_i32()?;
    match ctor {
        TL_RPC_ERROR => {
            let code = r.read_i32().unwrap_or(500);
            let msg = r.read_string().unwrap_or_else(|_| "RPC_ERROR".to_string());
            Ok(EitaaTlResponse::RpcError { code, message: msg })
        }
        TL_AUTH_SENT_CODE => {
            let _flags = r.read_i32().unwrap_or(0);
            // Skip sentCodeType ctor + optional length
            let _type_ctor = r.read_i32().unwrap_or(0);
            let _len = r.read_i32().unwrap_or(6);
            let hash = r.read_string().unwrap_or_default();
            Ok(EitaaTlResponse::SentCode {
                phone_code_hash: hash,
            })
        }
        other => Ok(EitaaTlResponse::TokenOrRaw {
            constructor: other,
            raw: bytes.to_vec(),
        }),
    }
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
}
