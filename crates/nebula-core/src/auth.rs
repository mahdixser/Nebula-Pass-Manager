

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::sync::Mutex;
use zeroize::Zeroize;

use base64::Engine;
use crate::crypto::{CryptoService, KdfParams, MasterKey, VERIFIER_MAGIC};
use crate::error::{CoreError, Result};
use crate::path;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VaultConfig {
    pub schema_version: u32,
    pub created_at: DateTime<Utc>,
    
    pub vault_salt: String, 
    pub kdf: KdfParams,
    
    pub verifier_nonce: String,
    
    pub verifier: String,

    pub display_name: Option<String>,
}

impl VaultConfig {
    pub fn load() -> Result<Option<Self>> {
        let p = path::config_path();
        if !p.exists() {
            return Ok(None);
        }
        let s = fs::read_to_string(&p)?;
        let cfg: VaultConfig = serde_json::from_str(&s)?;
        Ok(Some(cfg))
    }

    pub fn save(&self) -> Result<()> {
        let dir = path::app_data_dir();
        fs::create_dir_all(&dir)?;
        let s = serde_json::to_string_pretty(self)?;
        fs::write(path::config_path(), s)?;
        Ok(())
    }
}

pub struct Session {
    config: VaultConfig,
    key: MasterKey,
    username: String,
    
    lock_at: Mutex<u64>,
}

impl Session {
    pub fn key(&self) -> &MasterKey {
        &self.key
    }

    pub fn config(&self) -> &VaultConfig {
        &self.config
    }

    pub fn username(&self) -> &str {
        &self.username
    }

    pub fn set_autolock(&self, secs: u64) {
        let deadline = if secs == 0 {
            0
        } else {
            now_secs() + secs
        };
        *self.lock_at.lock().unwrap() = deadline;
    }

    pub fn is_locked(&self) -> bool {
        let d = *self.lock_at.lock().unwrap();
        d != 0 && now_secs() >= d
    }

    pub fn touch(&self) {
        
        let d = self.lock_at.lock().unwrap();
        if *d != 0 {

        }
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub struct VaultAuth;

impl VaultAuth {
    
    pub fn exists() -> bool {
        path::vault_exists()
    }

    pub fn register(username: &str, password: &str) -> Result<Session> {
        if Self::exists() {
            return Err(CoreError::VaultExists);
        }
        validate_credentials(username, password)?;

        let salt = CryptoService::random_bytes(16);
        let kdf = KdfParams::default();
        let key =
            CryptoService::derive_key(username, password, &salt, &kdf)?;
        let verifier_blob = CryptoService::encrypt(&key, VERIFIER_MAGIC, &[])?;
        let (nonce, ct) = verifier_blob.split_at(12);

        let cfg = VaultConfig {
            schema_version: 1,
            created_at: Utc::now(),
            vault_salt: base64::engine::general_purpose::STANDARD.encode(&salt),
            kdf,
            verifier_nonce: base64::engine::general_purpose::STANDARD.encode(nonce),
            verifier: base64::engine::general_purpose::STANDARD.encode(ct),
            display_name: Some(username.to_string()),
        };
        cfg.save()?;

        crate::db::VaultDb::init()?;

        Ok(Session {
            config: cfg,
            key,
            username: username.to_string(),
            lock_at: Mutex::new(0),
        })
    }

    pub fn unlock(username: &str, password: &str) -> Result<Session> {
        let cfg = VaultConfig::load()?.ok_or(CoreError::NoVault)?;
        let salt = base64::engine::general_purpose::STANDARD
            .decode(&cfg.vault_salt)
            .map_err(|_| CoreError::BadBackup("bad salt".into()))?;
        let key =
            CryptoService::derive_key(username, password, &salt, &cfg.kdf)?;
        let nonce = base64::engine::general_purpose::STANDARD
            .decode(&cfg.verifier_nonce)
            .map_err(|_| CoreError::BadBackup("bad nonce".into()))?;
        let ct = base64::engine::general_purpose::STANDARD
            .decode(&cfg.verifier)
            .map_err(|_| CoreError::BadBackup("bad verifier".into()))?;

        let mut blob = Vec::with_capacity(nonce.len() + ct.len());
        blob.extend_from_slice(&nonce);
        blob.extend_from_slice(&ct);
        let pt = CryptoService::decrypt(&key, &blob, &[])?;
        if pt != VERIFIER_MAGIC {
            return Err(CoreError::InvalidCredentials);
        }
        Ok(Session {
            config: cfg,
            key,
            username: username.to_string(),
            lock_at: Mutex::new(0),
        })
    }

    pub fn change_password(
        session: &Session,
        new_password: &str,
    ) -> Result<Session> {
        validate_credentials(&session.username, new_password)?;
        let new_salt = CryptoService::random_bytes(16);
        let new_kdf = KdfParams::default();
        let new_key = CryptoService::derive_key(
            &session.username,
            new_password,
            &new_salt,
            &new_kdf,
        )?;
        
        crate::db::VaultDb::rekey(session.key(), &new_key)?;

        let verifier_blob = CryptoService::encrypt(&new_key, VERIFIER_MAGIC, &[])?;
        let (nonce, ct) = verifier_blob.split_at(12);
        let mut cfg = session.config().clone();
        cfg.vault_salt = base64::engine::general_purpose::STANDARD.encode(&new_salt);
        cfg.kdf = new_kdf;
        cfg.verifier_nonce = base64::engine::general_purpose::STANDARD.encode(nonce);
        cfg.verifier = base64::engine::general_purpose::STANDARD.encode(ct);
        cfg.save()?;
        Ok(Session {
            config: cfg,
            key: new_key,
            username: session.username.clone(),
            lock_at: Mutex::new(0),
        })
    }
}

fn validate_credentials(username: &str, password: &str) -> Result<()> {
    let u = username.trim();
    if u.len() < 3 {
        return Err(CoreError::Invalid(
            "username must be at least 3 characters".into(),
        ));
    }
    if password.len() < 6 {
        return Err(CoreError::Invalid(
            "password must be at least 6 characters".into(),
        ));
    }
    Ok(())
}

pub fn password_strength(pw: &str) -> u8 {
    let len = pw.len();
    let mut classes = 0;
    if pw.chars().any(|c| c.is_ascii_lowercase()) {
        classes += 1;
    }
    if pw.chars().any(|c| c.is_ascii_uppercase()) {
        classes += 1;
    }
    if pw.chars().any(|c| c.is_ascii_digit()) {
        classes += 1;
    }
    if pw.chars().any(|c| !c.is_ascii_alphanumeric()) {
        classes += 1;
    }
    let score = match (len, classes) {
        (0..=4, _) => 0,
        (5..=7, c) => c.min(2) as u8,
        (8..=11, c) => ((c as u8) + 1).min(3),
        (_, c) => ((c as u8) + 1).min(4),
    };
    score
}

pub fn wipe(s: &mut String) {
    s.zeroize();
}
