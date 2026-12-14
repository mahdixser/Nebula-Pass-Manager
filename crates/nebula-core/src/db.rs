

use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;

use crate::crypto::{CryptoService, MasterKey};
use crate::error::{CoreError, Result};
use crate::models::*;
use crate::path;

pub struct VaultDb;

impl VaultDb {
    
    fn conn() -> Result<Connection> {
        let dir = path::app_data_dir();
        fs::create_dir_all(&dir)?;
        let conn = Connection::open(path::db_path())?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS domains (
                 id          TEXT PRIMARY KEY,
                 name        TEXT NOT NULL,
                 url         TEXT,
                 color       TEXT,
                 icon        TEXT,
                 created_at  TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS entries (
                 id                TEXT PRIMARY KEY,
                 domain_id         TEXT REFERENCES domains(id) ON DELETE SET NULL,
                 title             TEXT NOT NULL,
                 category          TEXT NOT NULL,
                 username_enc      TEXT NOT NULL DEFAULT '',
                 password_enc      TEXT NOT NULL DEFAULT '',
                 notes_enc         TEXT NOT NULL DEFAULT '',
                 totp_secret_enc   TEXT NOT NULL DEFAULT '',
                 custom_fields_enc TEXT NOT NULL DEFAULT '',
                 favorite          INTEGER NOT NULL DEFAULT 0,
                 created_at        TEXT NOT NULL,
                 updated_at        TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_entries_domain ON entries(domain_id);
             CREATE INDEX IF NOT EXISTS idx_entries_cat ON entries(category);
             CREATE INDEX IF NOT EXISTS idx_entries_fav ON entries(favorite);",
        )?;
        Ok(conn)
    }

    pub fn init() -> Result<()> {
        Self::conn()?;
        Ok(())
    }

    pub fn add_domain(input: &DomainInput) -> Result<Domain> {
        let d = Domain {
            id: uuid::Uuid::new_v4().to_string(),
            name: input.name.trim().to_string(),
            url: input.url.clone(),
            color: input.color.clone(),
            icon: input.icon.clone(),
            created_at: Utc::now(),
        };
        let conn = Self::conn()?;
        conn.execute(
            "INSERT INTO domains (id,name,url,color,icon,created_at) VALUES (?,?,?,?,?,?)",
            params![d.id, d.name, d.url, d.color, d.icon, d.created_at.to_rfc3339()],
        )?;
        Ok(d)
    }

    pub fn update_domain(id: &str, input: &DomainInput) -> Result<Domain> {
        let conn = Self::conn()?;
        let changed = conn.execute(
            "UPDATE domains SET name=?, url=?, color=?, icon=? WHERE id=?",
            params![input.name.trim(), input.url, input.color, input.icon, id],
        )?;
        if changed == 0 {
            return Err(CoreError::NotFound("domain".into()));
        }
        Self::get_domain(&conn, id)
    }

    pub fn delete_domain(id: &str) -> Result<()> {
        let conn = Self::conn()?;
        
        conn.execute("DELETE FROM domains WHERE id=?", params![id])?;
        Ok(())
    }

    pub fn list_domains() -> Result<Vec<Domain>> {
        let conn = Self::conn()?;
        let mut stmt =
            conn.prepare("SELECT id,name,url,color,icon,created_at FROM domains ORDER BY name COLLATE NOCASE")?;
        let rows = stmt.query_map([], row_to_domain)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    fn get_domain(conn: &Connection, id: &str) -> Result<Domain> {
        let mut stmt =
            conn.prepare("SELECT id,name,url,color,icon,created_at FROM domains WHERE id=?")?;
        let d = stmt.query_row(params![id], row_to_domain)?;
        Ok(d)
    }

    pub fn add_entry(session_key: &MasterKey, input: &EntryInput) -> Result<DecryptedEntry> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = Utc::now();
        let (u, p, n, t, cf) = encrypt_fields(session_key, &id, input)?;
        let conn = Self::conn()?;
        conn.execute(
            "INSERT INTO entries (id,domain_id,title,category,username_enc,password_enc,notes_enc,totp_secret_enc,custom_fields_enc,favorite,created_at,updated_at)
             VALUES (?,?,?,?,?,?,?,?,?,?,?,?)",
            params![
                id,
                input.domain_id,
                input.title.trim(),
                input.category.as_str(),
                u, p, n, t, cf,
                input.favorite as i32,
                now.to_rfc3339(),
                now.to_rfc3339(),
            ],
        )?;
        load_entry_row(&conn, session_key, &id)
    }

    pub fn update_entry(session_key: &MasterKey, id: &str, input: &EntryInput) -> Result<DecryptedEntry> {
        let now = Utc::now();
        let (u, p, n, t, cf) = encrypt_fields(session_key, id, input)?;
        let conn = Self::conn()?;
        let changed = conn.execute(
            "UPDATE entries SET domain_id=?, title=?, category=?, username_enc=?, password_enc=?, notes_enc=?, totp_secret_enc=?, custom_fields_enc=?, favorite=?, updated_at=? WHERE id=?",
            params![
                input.domain_id,
                input.title.trim(),
                input.category.as_str(),
                u, p, n, t, cf,
                input.favorite as i32,
                now.to_rfc3339(),
                id,
            ],
        )?;
        if changed == 0 {
            return Err(CoreError::NotFound("entry".into()));
        }
        load_entry_row(&conn, session_key, id)
    }

    pub fn delete_entry(id: &str) -> Result<()> {
        let conn = Self::conn()?;
        conn.execute("DELETE FROM entries WHERE id=?", params![id])?;
        Ok(())
    }

    pub fn toggle_favorite(id: &str) -> Result<()> {
        let conn = Self::conn()?;
        conn.execute(
            "UPDATE entries SET favorite = 1 - favorite, updated_at=? WHERE id=?",
            params![Utc::now().to_rfc3339(), id],
        )?;
        Ok(())
    }

    pub fn get_entry(session_key: &MasterKey, id: &str) -> Result<DecryptedEntry> {
        let conn = Self::conn()?;
        load_entry_row(&conn, session_key, id)
    }

    pub fn list_entries(
        session_key: &MasterKey,
        sort: SortKey,
        dir: SortDir,
        category: Option<&Category>,
        domain_id: Option<&str>,
    ) -> Result<Vec<DecryptedEntry>> {
        let conn = Self::conn()?;
        let order = match (sort, dir) {
            (SortKey::Title, SortDir::Asc) => "title COLLATE NOCASE ASC",
            (SortKey::Title, SortDir::Desc) => "title COLLATE NOCASE DESC",
            (SortKey::Domain, SortDir::Asc) => "COALESCE(domain_id,'') ASC",
            (SortKey::Domain, SortDir::Desc) => "COALESCE(domain_id,'') DESC",
            (SortKey::Category, SortDir::Asc) => "category ASC",
            (SortKey::Category, SortDir::Desc) => "category DESC",
            (SortKey::CreatedAt, SortDir::Asc) => "created_at ASC",
            (SortKey::CreatedAt, SortDir::Desc) => "created_at DESC",
            (SortKey::UpdatedAt, SortDir::Asc) => "updated_at ASC",
            (SortKey::UpdatedAt, SortDir::Desc) => "updated_at DESC",
            (SortKey::Favorite, SortDir::Asc) => "favorite ASC",
            (SortKey::Favorite, SortDir::Desc) => "favorite DESC",
        };

        let mut sql = String::from(
            "SELECT id,domain_id,title,category,username_enc,password_enc,notes_enc,totp_secret_enc,custom_fields_enc,favorite,created_at,updated_at FROM entries",
        );
        let mut conds: Vec<String> = Vec::new();
        let mut params_vec: Vec<String> = Vec::new();
        if let Some(c) = category {
            conds.push("category=?".to_string());
            params_vec.push(c.as_str().to_string());
        }
        if let Some(d) = domain_id {
            conds.push("domain_id=?".to_string());
            params_vec.push(d.to_string());
        }
        if !conds.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&conds.join(" AND "));
        }
        sql.push_str(&format!(" ORDER BY {}", order));

        let mut stmt = conn.prepare(&sql)?;
        let mut bind_params: Vec<&dyn rusqlite::ToSql> = Vec::new();
        let p_refs: Vec<String> = params_vec.clone();
        for p in &p_refs {
            bind_params.push(p);
        }
        let rows = stmt.query_map(bind_params.as_slice(), |r| raw_row(r))?;
        let mut out = Vec::new();
        for r in rows {
            let raw = r?;
            out.push(decrypt_row(session_key, raw)?);
        }
        Ok(out)
    }

    pub fn search(session_key: &MasterKey, query: &str) -> Result<Vec<DecryptedEntry>> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Self::list_entries(session_key, SortKey::UpdatedAt, SortDir::Desc, None, None);
        }
        let conn = Self::conn()?;
        let mut stmt = conn.prepare(
            "SELECT e.id,e.domain_id,e.title,e.category,e.username_enc,e.password_enc,e.notes_enc,e.totp_secret_enc,e.custom_fields_enc,e.favorite,e.created_at,e.updated_at
             FROM entries e LEFT JOIN domains d ON e.domain_id = d.id
             WHERE lower(e.title) LIKE ?1 OR lower(COALESCE(d.name,'')) LIKE ?1",
        )?;
        let pat = format!("%{}%", q);
        let rows = stmt.query_map(params![pat], |r| raw_row(r))?;
        let mut out: Vec<DecryptedEntry> = Vec::new();
        for r in rows {
            let raw = r?;
            let de = decrypt_row(session_key, raw)?;
            let haystacks = [
                de.username.to_lowercase(),
                de.notes.to_lowercase(),
                de.title.to_lowercase(),
            ];
            if haystacks.iter().any(|h| h.contains(&q)) || de.title.to_lowercase().contains(&q) {
                out.push(de);
            }
        }
        
        Ok(out)
    }

    pub fn stats(session_key: &MasterKey) -> Result<VaultStats> {
        let all = Self::list_entries(session_key, SortKey::CreatedAt, SortDir::Asc, None, None)?;
        let domains = Self::list_domains()?;
        let mut by_category: HashMap<String, usize> = HashMap::new();
        let mut favorites = 0;
        let mut two_fa = 0;
        let mut weak = 0;
        for e in &all {
            *by_category.entry(e.category.as_str().to_string()).or_default() += 1;
            if e.favorite {
                favorites += 1;
            }
            if e.category == Category::TwoFa || !e.totp_secret.is_empty() {
                two_fa += 1;
            }
            if !e.password.is_empty() && crate::auth::password_strength(&e.password) < 2 {
                weak += 1;
            }
        }
        Ok(VaultStats {
            total_entries: all.len(),
            total_domains: domains.len(),
            by_category,
            favorites,
            two_fa_count: two_fa,
            weak_passwords: weak,
        })
    }

    pub fn rekey(old_key: &MasterKey, new_key: &MasterKey) -> Result<()> {
        let conn = Self::conn()?;
        let tx = conn.unchecked_transaction()?;
        let mut stmt = tx.prepare(
            "SELECT id,username_enc,password_enc,notes_enc,totp_secret_enc,custom_fields_enc FROM entries",
        )?;
        let rows: Vec<(String, String, String, String, String, String)> = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        drop(stmt);
        for (id, u, p, n, t, cf) in rows {
            let new_u = reencrypt_field(old_key, new_key, &id, "username", &u)?;
            let new_p = reencrypt_field(old_key, new_key, &id, "password", &p)?;
            let new_n = reencrypt_field(old_key, new_key, &id, "notes", &n)?;
            let new_t = reencrypt_field(old_key, new_key, &id, "totp", &t)?;
            let new_cf = reencrypt_field(old_key, new_key, &id, "cf", &cf)?;
            tx.execute(
                "UPDATE entries SET username_enc=?, password_enc=?, notes_enc=?, totp_secret_enc=?, custom_fields_enc=? WHERE id=?",
                params![new_u, new_p, new_n, new_t, new_cf, id],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn wipe() -> Result<()> {
        let conn = Self::conn()?;
        let tx = conn.unchecked_transaction()?;
        tx.execute("DELETE FROM entries", [])?;
        tx.execute("DELETE FROM domains", [])?;
        tx.commit()?;
        Ok(())
    }

    pub fn import(session_key: &MasterKey, data: &BackupPayload) -> Result<()> {
        let conn = Self::conn()?;
        let tx = conn.unchecked_transaction()?;

        let mut id_map: HashMap<String, String> = HashMap::new();
        for d in &data.domains {
            let new_id = uuid::Uuid::new_v4().to_string();
            id_map.insert(d.id.clone(), new_id.clone());
            tx.execute(
                "INSERT INTO domains (id,name,url,color,icon,created_at) VALUES (?,?,?,?,?,?)",
                params![new_id, d.name, d.url, d.color, d.icon, d.created_at.to_rfc3339()],
            )?;
        }
        for e in &data.entries {
            let new_id = uuid::Uuid::new_v4().to_string();
            let new_domain_id = e.domain_id.as_ref().and_then(|did| id_map.get(did).cloned());
            let input = EntryInput {
                domain_id: new_domain_id.clone(),
                title: e.title.clone(),
                category: e.category.clone(),
                username: e.username.clone(),
                password: e.password.clone(),
                notes: e.notes.clone(),
                totp_secret: e.totp_secret.clone(),
                custom_fields: e.custom_fields.clone(),
                favorite: e.favorite,
            };
            let (u, p, n, t, cf) = encrypt_fields(session_key, &new_id, &input)?;
            tx.execute(
                "INSERT INTO entries (id,domain_id,title,category,username_enc,password_enc,notes_enc,totp_secret_enc,custom_fields_enc,favorite,created_at,updated_at)
                 VALUES (?,?,?,?,?,?,?,?,?,?,?,?)",
                params![
                    new_id,
                    new_domain_id,
                    e.title.trim(),
                    e.category.as_str(),
                    u, p, n, t, cf,
                    e.favorite as i32,
                    e.created_at.to_rfc3339(),
                    e.updated_at.to_rfc3339(),
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BackupPayload {
    pub schema_version: u32,
    pub exported_at: DateTime<Utc>,
    pub domains: Vec<Domain>,
    pub entries: Vec<DecryptedEntry>,
}

fn encrypt_fields(
    key: &MasterKey,
    id: &str,
    input: &EntryInput,
) -> Result<(String, String, String, String, String)> {
    let u = if input.username.is_empty() && input.password.is_empty() && input.category == Category::TwoFa {
        
        "".to_string()
    } else {
        CryptoService::encrypt_field(key, &input.username, &CryptoService::row_aad(id, "username"))?
    };
    let p = if input.password.is_empty() {
        "".to_string()
    } else {
        CryptoService::encrypt_field(key, &input.password, &CryptoService::row_aad(id, "password"))?
    };
    let n = CryptoService::encrypt_field(key, &input.notes, &CryptoService::row_aad(id, "notes"))?;
    let t = if input.totp_secret.is_empty() {
        "".to_string()
    } else {
        CryptoService::encrypt_field(key, &input.totp_secret, &CryptoService::row_aad(id, "totp"))?
    };
    let cf_json = serde_json::to_string(&input.custom_fields)?;
    let cf = CryptoService::encrypt_field(key, &cf_json, &CryptoService::row_aad(id, "cf"))?;
    Ok((u, p, n, t, cf))
}

struct RawRow {
    id: String,
    domain_id: Option<String>,
    title: String,
    category: String,
    username_enc: String,
    password_enc: String,
    notes_enc: String,
    totp_secret_enc: String,
    custom_fields_enc: String,
    favorite: bool,
    created_at: String,
    updated_at: String,
}

fn raw_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<RawRow> {
    Ok(RawRow {
        id: r.get(0)?,
        domain_id: r.get(1)?,
        title: r.get(2)?,
        category: r.get(3)?,
        username_enc: r.get(4)?,
        password_enc: r.get(5)?,
        notes_enc: r.get(6)?,
        totp_secret_enc: r.get(7)?,
        custom_fields_enc: r.get(8)?,
        favorite: r.get::<_, i32>(9)? != 0,
        created_at: r.get(10)?,
        updated_at: r.get(11)?,
    })
}

fn decrypt_row(key: &MasterKey, raw: RawRow) -> Result<DecryptedEntry> {
    let username = if raw.username_enc.is_empty() {
        String::new()
    } else {
        CryptoService::decrypt_field(key, &raw.username_enc, &CryptoService::row_aad(&raw.id, "username"))?
    };
    let password = if raw.password_enc.is_empty() {
        String::new()
    } else {
        CryptoService::decrypt_field(key, &raw.password_enc, &CryptoService::row_aad(&raw.id, "password"))?
    };
    let notes = if raw.notes_enc.is_empty() {
        String::new()
    } else {
        CryptoService::decrypt_field(key, &raw.notes_enc, &CryptoService::row_aad(&raw.id, "notes"))?
    };
    let totp_secret = if raw.totp_secret_enc.is_empty() {
        String::new()
    } else {
        CryptoService::decrypt_field(key, &raw.totp_secret_enc, &CryptoService::row_aad(&raw.id, "totp"))?
    };
    let custom_fields: Vec<CustomField> = if raw.custom_fields_enc.is_empty() {
        Vec::new()
    } else {
        let cf_json = CryptoService::decrypt_field(
            key,
            &raw.custom_fields_enc,
            &CryptoService::row_aad(&raw.id, "cf"),
        )?;
        if cf_json.is_empty() {
            Vec::new()
        } else {
            serde_json::from_str(&cf_json)?
        }
    };
    let created_at = parse_ts(&raw.created_at);
    let updated_at = parse_ts(&raw.updated_at);
    Ok(DecryptedEntry {
        id: raw.id,
        domain_id: raw.domain_id,
        title: raw.title,
        category: Category::from_str(&raw.category),
        username,
        password,
        notes,
        totp_secret,
        custom_fields,
        favorite: raw.favorite,
        created_at,
        updated_at,
    })
}

fn parse_ts(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

fn load_entry_row(
    conn: &Connection,
    key: &MasterKey,
    id: &str,
) -> Result<DecryptedEntry> {
    let mut stmt = conn.prepare(
        "SELECT id,domain_id,title,category,username_enc,password_enc,notes_enc,totp_secret_enc,custom_fields_enc,favorite,created_at,updated_at FROM entries WHERE id=?",
    )?;
    let raw = stmt.query_row(params![id], |r| raw_row(r))?;
    decrypt_row(key, raw)
}

fn reencrypt_field(
    old_key: &MasterKey,
    new_key: &MasterKey,
    id: &str,
    field: &str,
    stored: &str,
) -> Result<String> {
    if stored.is_empty() {
        return Ok(String::new());
    }
    let pt = CryptoService::decrypt_field(old_key, stored, &CryptoService::row_aad(id, field))?;
    CryptoService::encrypt_field(new_key, &pt, &CryptoService::row_aad(id, field))
}

fn row_to_domain(r: &rusqlite::Row<'_>) -> rusqlite::Result<Domain> {
    let created: String = r.get(5)?;
    Ok(Domain {
        id: r.get(0)?,
        name: r.get(1)?,
        url: r.get(2)?,
        color: r.get(3)?,
        icon: r.get(4)?,
        created_at: parse_ts(&created),
    })
}
