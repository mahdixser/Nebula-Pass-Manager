

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::auth::Session;
use crate::crypto::{CryptoService, KdfParams};
use crate::db::{BackupPayload, VaultDb};
use crate::error::{CoreError, Result};
use crate::models::*;
use crate::path as apppath;

pub const MAGIC: &str = "NEBULABKP";
pub const VERSION: u32 = 1;
pub const EXT: &str = "nbkp";

#[derive(Clone, Debug, Serialize, Deserialize)]
struct BackupEnvelope {
    magic: String,
    version: u32,
    kdf: KdfParams,
    vault_salt: String, 
    nonce: String,      
    ciphertext: String, 
    exported_at: DateTime<Utc>,
    entry_count: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BackupMeta {
    pub filename: String,
    pub path: String,
    pub size_bytes: u64,
    pub created_at: DateTime<Utc>,
}

pub struct BackupManager;

impl BackupManager {
    
    fn build_payload(session: &Session) -> Result<BackupPayload> {
        let entries =
            VaultDb::list_entries(session.key(), SortKey::CreatedAt, SortDir::Asc, None, None)?;
        let domains = VaultDb::list_domains()?;
        Ok(BackupPayload {
            schema_version: VERSION,
            exported_at: Utc::now(),
            domains,
            entries,
        })
    }

    pub fn export_to<P: AsRef<Path>>(path: P, session: &Session) -> Result<BackupMeta> {
        let payload = Self::build_payload(session)?;
        let payload_json = serde_json::to_vec(&payload)?;

        let ct = CryptoService::encrypt(session.key(), &payload_json, MAGIC.as_bytes())?;
        let (used_nonce, ciphertext) = ct.split_at(12);
        let cfg = session.config();
        let env = BackupEnvelope {
            magic: MAGIC.to_string(),
            version: VERSION,
            kdf: cfg.kdf.clone(),
            vault_salt: cfg.vault_salt.clone(),
            nonce: B64.encode(used_nonce),
            ciphertext: B64.encode(ciphertext),
            exported_at: payload.exported_at,
            entry_count: payload.entries.len(),
        };

        let s = serde_json::to_string_pretty(&env)?;
        fs::write(path.as_ref(), s)?;

        let meta = file_meta(path.as_ref())?;
        Ok(meta)
    }

    pub fn export_default(session: &Session) -> Result<BackupMeta> {
        let dir = apppath::backups_dir()?;
        let ts = Utc::now().format("%Y%m%d-%H%M%S");
        let stamp = ts.to_string();
        
        let mut name = format!("nebula-pass-{}.{}", stamp, EXT);
        let mut i = 1;
        while dir.join(&name).exists() {
            name = format!("nebula-pass-{}-{}.{}", stamp, i, EXT);
            i += 1;
        }
        Self::export_to(dir.join(name), session)
    }

    pub fn list_backups() -> Result<Vec<BackupMeta>> {
        let dir = apppath::backups_dir()?;
        let mut out = Vec::new();
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) == Some(EXT) {
                if let Ok(m) = file_meta(&p) {
                    out.push(m);
                }
            }
        }
        out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(out)
    }

    pub fn delete_backup(path: &str) -> Result<()> {
        let p = Path::new(path);
        
        let dir = apppath::backups_dir()?;
        let canonical = p.canonicalize().map_err(|_| CoreError::NotFound(path.into()))?;
        let dir_canonical = dir.canonicalize()?;
        if !canonical.starts_with(&dir_canonical) {
            return Err(CoreError::Invalid("refusing to delete file outside backups dir".into()));
        }
        fs::remove_file(&canonical)?;
        Ok(())
    }

    pub fn read_backup(
        path: &str,
        username: &str,
        password: &str,
    ) -> Result<BackupPayload> {
        let s = fs::read_to_string(path)
            .map_err(|e| CoreError::BadBackup(format!("read: {e}")))?;
        let env: BackupEnvelope =
            serde_json::from_str(&s).map_err(|e| CoreError::BadBackup(format!("parse: {e}")))?;
        if env.magic != MAGIC {
            return Err(CoreError::BadBackup("bad magic".into()));
        }
        if env.version > VERSION {
            return Err(CoreError::BackupVersion {
                file: env.version,
                app: VERSION,
            });
        }
        let salt = B64
            .decode(env.vault_salt.as_bytes())
            .map_err(|_| CoreError::BadBackup("bad salt".into()))?;
        let nonce = B64
            .decode(env.nonce.as_bytes())
            .map_err(|_| CoreError::BadBackup("bad nonce".into()))?;
        let ct = B64
            .decode(env.ciphertext.as_bytes())
            .map_err(|_| CoreError::BadBackup("bad ciphertext".into()))?;

        let key = CryptoService::derive_key(username, password, &salt, &env.kdf)?;
        let mut blob = Vec::with_capacity(nonce.len() + ct.len());
        blob.extend_from_slice(&nonce);
        blob.extend_from_slice(&ct);
        let pt = CryptoService::decrypt(&key, &blob, MAGIC.as_bytes())
            .map_err(|_| CoreError::BackupDecryptFailed)?;
        let payload: BackupPayload =
            serde_json::from_slice(&pt).map_err(|e| CoreError::BadBackup(format!("payload: {e}")))?;
        Ok(payload)
    }

    pub fn peek_backup(path: &str) -> Result<BackupPeek> {
        let s = fs::read_to_string(path)
            .map_err(|e| CoreError::BadBackup(format!("read: {e}")))?;
        let env: BackupEnvelope =
            serde_json::from_str(&s).map_err(|e| CoreError::BadBackup(format!("parse: {e}")))?;
        if env.magic != MAGIC {
            return Err(CoreError::BadBackup("bad magic".into()));
        }
        Ok(BackupPeek {
            version: env.version,
            exported_at: env.exported_at,
            entry_count: env.entry_count,
        })
    }

    pub fn import_from(
        path: &str,
        source_username: &str,
        source_password: &str,
        session: &Session,
    ) -> Result<usize> {
        let payload = Self::read_backup(path, source_username, source_password)?;
        let count = payload.entries.len();
        
        VaultDb::wipe()?;
        VaultDb::import(session.key(), &payload)?;
        Ok(count)
    }

    pub fn backups_folder() -> Result<PathBuf> {
        Ok(apppath::backups_dir()?)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BackupPeek {
    pub version: u32,
    pub exported_at: DateTime<Utc>,
    pub entry_count: usize,
}

fn file_meta(p: &Path) -> Result<BackupMeta> {
    let attr = fs::metadata(p)?;
    let created = attr
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| {
            DateTime::<Utc>::from_timestamp(d.as_secs() as i64, 0).unwrap_or_else(Utc::now)
        })
        .unwrap_or_else(Utc::now);
    Ok(BackupMeta {
        filename: p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string(),
        path: p.to_string_lossy().to_string(),
        size_bytes: attr.len(),
        created_at: created,
    })
}
