

use data_encoding::{BASE32_NOPAD, HEXLOWER};
use hmac::{Hmac, Mac};
use sha1::Sha1;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::{CoreError, Result};

type HmacSha1 = Hmac<Sha1>;

pub const DEFAULT_DIGITS: u32 = 6;
pub const DEFAULT_STEP: u64 = 30;

#[derive(Clone, Debug)]
pub struct Totp {
    pub secret: Vec<u8>, 
    pub digits: u32,
    pub step: u64,
}

impl Totp {

    pub fn from_base32(s: &str) -> Result<Self> {
        let cleaned: String = s.chars().filter(|c| !c.is_whitespace() && *c != '-').collect();
        let upper = cleaned.to_uppercase();
        let secret = BASE32_NOPAD
            .decode(upper.as_bytes())
            .map_err(|e| CoreError::Invalid(format!("invalid base32 secret: {e}")))?;
        if secret.is_empty() {
            return Err(CoreError::Invalid("empty TOTP secret".into()));
        }
        Ok(Totp {
            secret,
            digits: DEFAULT_DIGITS,
            step: DEFAULT_STEP,
        })
    }

    pub fn from_otpauth(uri: &str) -> Result<Self> {
        let url = uri.trim();
        if !url.starts_with("otpauth://totp/") {
            return Err(CoreError::Invalid("not an otpauth://totp URI".into()));
        }
        let q = url.split('?').nth(1).unwrap_or("");
        let mut secret_b32: Option<String> = None;
        let mut digits = DEFAULT_DIGITS;
        let mut step = DEFAULT_STEP;
        for pair in q.split('&') {
            let mut it = pair.splitn(2, '=');
            let k = it.next().unwrap_or("");
            let v = it.next().unwrap_or("");
            match k {
                "secret" => secret_b32 = Some(v.to_string()),
                "digits" => digits = v.parse().unwrap_or(DEFAULT_DIGITS),
                "period" => step = v.parse().unwrap_or(DEFAULT_STEP),
                _ => {}
            }
        }
        let s = secret_b32.ok_or_else(|| CoreError::Invalid("otpauth missing secret".into()))?;
        let mut t = Self::from_base32(&s)?;
        t.digits = digits;
        t.step = step;
        Ok(t)
    }

    pub fn base32(&self) -> String {
        BASE32_NOPAD.encode(&self.secret)
    }

    pub fn code_at(&self, unix_secs: u64) -> Result<String> {
        let counter = unix_secs / self.step;
        let mut msg = [0u8; 8];
        for i in 0..8 {
            msg[7 - i] = (counter >> (8 * i)) as u8;
        }
        let mut mac =
            HmacSha1::new_from_slice(&self.secret).map_err(|_| CoreError::Invalid("bad key".into()))?;
        mac.update(&msg);
        let bytes = mac.finalize().into_bytes();
        let offset = (bytes[bytes.len() - 1] & 0x0f) as usize;
        let trunc = ((bytes[offset] as u32 & 0x7f) << 24)
            | ((bytes[offset + 1] as u32) << 16)
            | ((bytes[offset + 2] as u32) << 8)
            | (bytes[offset + 3] as u32);
        let modulus = 10u32.pow(self.digits);
        let code = trunc % modulus;
        Ok(format!("{:0width$}", code, width = self.digits as usize))
    }

    pub fn now(&self) -> Result<String> {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| CoreError::Other("system clock".into()))?
            .as_secs();
        self.code_at(secs)
    }

    pub fn seconds_remaining(&self) -> u64 {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        self.step - (secs % self.step)
    }

    pub fn progress(&self) -> f32 {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let within = (secs % self.step) as f32;
        within / self.step as f32
    }

    #[allow(dead_code)]
    pub fn hex_key(&self) -> String {
        HEXLOWER.encode(&self.secret)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rfc_seed() -> Vec<u8> {
        b"12345678901234567890".to_vec()
    }

    #[test]
    fn rfc6238_vectors() {
        let t = Totp {
            secret: rfc_seed(),
            digits: 8,
            step: 30,
        };
        
        let cases = [
            (59u64, "94287082"),
            (1111111109, "07081804"),
            (1111111111, "14050471"),
            (1234567890, "89005924"),
            (2000000000, "69279037"),
        ];
        for (secs, exp) in cases {
            assert_eq!(t.code_at(secs).unwrap(), exp, "at t={secs}");
        }
    }

    #[test]
    fn base32_roundtrip() {
        let t = Totp::from_base32("JBSWY3DPEHPK3PXP").unwrap();
        assert_eq!(t.base32(), "JBSWY3DPEHPK3PXP");
        
        let code = t.now().unwrap();
        assert_eq!(code.len(), 6);
        assert!(code.chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn otpauth_parse() {
        let uri = "otpauth://totp/Example:alice@example.com?secret=JBSWY3DPEHPK3PXP&issuer=Example&digits=6&period=30";
        let t = Totp::from_otpauth(uri).unwrap();
        assert_eq!(t.digits, 6);
        assert_eq!(t.step, 30);
        assert_eq!(t.base32(), "JBSWY3DPEHPK3PXP");
    }
}
