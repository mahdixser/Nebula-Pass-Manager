

use aes_gcm::{
    aead::{Aead, KeyInit, OsRng as AeadOsRng, Payload},
    Aes256Gcm, Nonce,
};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::Engine;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use zeroize::Zeroize;

use crate::error::{CoreError, Result};

pub const VERIFIER_MAGIC: &[u8] = b"NEBULA_VERIFY_v1";

pub const DEFAULT_KDF: KdfParams = KdfParams {
    m_cost: 256 * 1024, 
    t_cost: 3,
    p_cost: 4,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KdfParams {
    pub m_cost: u32,
    pub t_cost: u32,
    pub p_cost: u32,
}

impl Default for KdfParams {
    fn default() -> Self {
        DEFAULT_KDF
    }
}

impl KdfParams {

    pub fn backup() -> Self {
        KdfParams {
            m_cost: 128 * 1024,
            t_cost: 3,
            p_cost: 4,
        }
    }
}

#[derive(Clone)]
pub struct MasterKey(Box<[u8; 32]>);

impl MasterKey {
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl Drop for MasterKey {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl std::fmt::Debug for MasterKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("MasterKey(<redacted>)")
    }
}

pub struct CryptoService;

impl CryptoService {

    pub fn derive_key(
        username: &str,
        password: &str,
        salt: &[u8],
        kdf: &KdfParams,
    ) -> Result<MasterKey> {

        let mut full_salt = Vec::with_capacity(salt.len() + username.len());
        full_salt.extend_from_slice(salt);
        full_salt.extend_from_slice(username.as_bytes());

        let params = Params::new(kdf.m_cost, kdf.t_cost, kdf.p_cost, Some(32))
            .map_err(|e| CoreError::Crypto(format!("argon2 params: {e}")))?;
        let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

        let mut out = Box::new([0u8; 32]);
        argon
            .hash_password_into(password.as_bytes(), &full_salt, out.as_mut_slice())
            .map_err(|_| CoreError::InvalidCredentials)?;
        full_salt.zeroize();
        Ok(MasterKey(out))
    }

    pub fn encrypt(key: &MasterKey, plaintext: &[u8], aad: &[u8]) -> Result<Vec<u8>> {
        let cipher = Aes256Gcm::new(key.as_bytes().into());
        let mut nonce_bytes = [0u8; 12];
        AeadOsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        let ct = cipher
            .encrypt(
                nonce,
                Payload {
                    msg: plaintext,
                    aad,
                },
            )
            .map_err(|_| CoreError::Crypto("encryption failed".into()))?;
        let mut out = Vec::with_capacity(12 + ct.len());
        out.extend_from_slice(&nonce_bytes);
        out.extend_from_slice(&ct);
        Ok(out)
    }

    pub fn decrypt(key: &MasterKey, blob: &[u8], aad: &[u8]) -> Result<Vec<u8>> {
        if blob.len() < 12 {
            return Err(CoreError::Crypto("ciphertext too short".into()));
        }
        let (nonce_bytes, ct) = blob.split_at(12);
        let cipher = Aes256Gcm::new(key.as_bytes().into());
        cipher
            .decrypt(
                Nonce::from_slice(nonce_bytes),
                Payload { msg: ct, aad },
            )
            .map_err(|_| CoreError::InvalidCredentials)
    }

    pub fn encrypt_field(key: &MasterKey, value: &str, aad: &[u8]) -> Result<String> {
        let ct = Self::encrypt(key, value.as_bytes(), aad)?;
        Ok(base64::engine::general_purpose::STANDARD.encode(&ct))
    }

    pub fn decrypt_field(key: &MasterKey, stored: &str, aad: &[u8]) -> Result<String> {
        let ct = base64::engine::general_purpose::STANDARD.decode(stored)?;
        let pt = Self::decrypt(key, &ct, aad)?;
        String::from_utf8(pt).map_err(|e| CoreError::Crypto(format!("utf8: {e}")))
    }

    pub fn random_bytes(n: usize) -> Vec<u8> {
        let mut v = vec![0u8; n];
        rand::thread_rng().fill_bytes(&mut v);
        v
    }

    pub fn row_aad(row_id: &str, field: &str) -> Vec<u8> {
        let mut a = Vec::with_capacity(row_id.len() + field.len() + 1);
        a.extend_from_slice(row_id.as_bytes());
        a.push(b'|');
        a.extend_from_slice(field.as_bytes());
        a
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_field() {
        let k = CryptoService::derive_key("alice", "hunter2", &[0u8; 16], &DEFAULT_KDF).unwrap();
        let aad = CryptoService::row_aad("r1", "password");
        let ct = CryptoService::encrypt_field(&k, "p@ssw0rd!", &aad).unwrap();
        assert_ne!(ct, "p@ssw0rd!");
        let pt = CryptoService::decrypt_field(&k, &ct, &aad).unwrap();
        assert_eq!(pt, "p@ssw0rd!");
    }

    #[test]
    fn wrong_password_fails() {
        let aad = CryptoService::row_aad("r1", "v");
        let k = CryptoService::derive_key("alice", "right", &[0u8; 16], &DEFAULT_KDF).unwrap();
        let ct = CryptoService::encrypt_field(&k, "secret", &aad).unwrap();
        let bad = CryptoService::derive_key("alice", "wrong", &[0u8; 16], &DEFAULT_KDF).unwrap();
        assert!(CryptoService::decrypt_field(&bad, &ct, &aad).is_err());
    }

    #[test]
    fn wrong_username_fails() {
        let aad = CryptoService::row_aad("r1", "v");
        let k = CryptoService::derive_key("alice", "pw", &[0u8; 16], &DEFAULT_KDF).unwrap();
        let ct = CryptoService::encrypt_field(&k, "secret", &aad).unwrap();
        let other =
            CryptoService::derive_key("bob", "pw", &[0u8; 16], &DEFAULT_KDF).unwrap();
        assert!(CryptoService::decrypt_field(&other, &ct, &aad).is_err());
    }

    #[test]
    fn aad_tamper_detected() {
        let k = CryptoService::derive_key("alice", "pw", &[0u8; 16], &DEFAULT_KDF).unwrap();
        let ct = CryptoService::encrypt_field(&k, "secret", &CryptoService::row_aad("r1", "f")).unwrap();
        assert!(CryptoService::decrypt_field(&k, &ct, &CryptoService::row_aad("r2", "f")).is_err());
    }
}
