

use std::sync::{Arc, Mutex};

use nebula_core::{
    auth::{self, password_strength, Session},
    backup::{BackupManager, BackupMeta, BackupPeek},
    crypto::CryptoService,
    db::VaultDb,
    models::*,
    scheduler::{provider_from_shared, Scheduler, Settings as CoreSettings, SharedSession},
    totp::Totp,
    CoreError, Result as CoreResult,
};
use serde::{Deserialize, Serialize};
use tauri::{Manager, State};
use tauri_plugin_shell::ShellExt;

struct AppState {

    session: SharedSession,
    scheduler: Mutex<Option<Scheduler>>,
}

impl AppState {
    fn new() -> Self {
        AppState {
            session: Arc::new(Mutex::new(None)),
            scheduler: Mutex::new(None),
        }
    }

    fn set_session(&self, s: Session) {
        *self.session.lock().unwrap() = Some(Arc::new(s));
    }

    fn clear_session(&self) {
        *self.session.lock().unwrap() = None;
    }

    fn require_session(&self) -> std::result::Result<Arc<Session>, String> {
        self.session
            .lock()
            .unwrap()
            .clone()
            .ok_or_else(|| "Vault is locked. Please unlock first.".to_string())
    }
}

fn map_err<T>(r: CoreResult<T>) -> std::result::Result<T, String> {
    r.map_err(|e| e.to_string())
}

#[tauri::command]
fn vault_exists() -> bool {
    auth::VaultAuth::exists()
}

#[tauri::command]
fn register(state: State<'_, AppState>, username: String, password: String) -> std::result::Result<(), String> {
    let session = map_err(auth::VaultAuth::register(&username, &password))?;
    state.set_session(session);
    Ok(())
}

#[tauri::command]
fn unlock(state: State<'_, AppState>, username: String, password: String) -> std::result::Result<(), String> {
    let session = map_err(auth::VaultAuth::unlock(&username, &password))?;
    state.set_session(session);
    Ok(())
}

#[tauri::command]
fn lock(state: State<'_, AppState>) {
    state.clear_session();
}

#[tauri::command]
fn is_unlocked(state: State<'_, AppState>) -> bool {
    state.session.lock().unwrap().is_some()
}

#[tauri::command]
fn current_username(state: State<'_, AppState>) -> Option<String> {
    state
        .session
        .lock()
        .unwrap()
        .as_ref()
        .map(|s| s.username().to_string())
}

#[tauri::command]
fn change_password(state: State<'_, AppState>, new_password: String) -> std::result::Result<(), String> {
    let s = state.require_session()?;
    let new_session = map_err(auth::VaultAuth::change_password(&s, &new_password))?;
    state.set_session(new_session);
    Ok(())
}

#[tauri::command]
fn add_entry(state: State<'_, AppState>, input: EntryInput) -> std::result::Result<DecryptedEntry, String> {
    let s = state.require_session()?;
    map_err(VaultDb::add_entry(s.key(), &input))
}

#[tauri::command]
fn update_entry(state: State<'_, AppState>, id: String, input: EntryInput) -> std::result::Result<DecryptedEntry, String> {
    let s = state.require_session()?;
    map_err(VaultDb::update_entry(s.key(), &id, &input))
}

#[tauri::command]
fn delete_entry(id: String) -> std::result::Result<(), String> {
    map_err(VaultDb::delete_entry(&id))
}

#[tauri::command]
fn toggle_favorite(id: String) -> std::result::Result<(), String> {
    map_err(VaultDb::toggle_favorite(&id))
}

#[tauri::command]
fn get_entry(state: State<'_, AppState>, id: String) -> std::result::Result<DecryptedEntry, String> {
    let s = state.require_session()?;
    map_err(VaultDb::get_entry(s.key(), &id))
}

#[tauri::command]
fn list_entries(
    state: State<'_, AppState>,
    sort: SortKey,
    dir: SortDir,
    category: Option<Category>,
    domain_id: Option<String>,
) -> std::result::Result<Vec<DecryptedEntry>, String> {
    let s = state.require_session()?;
    map_err(VaultDb::list_entries(s.key(), sort, dir, category.as_ref(), domain_id.as_deref()))
}

#[tauri::command]
fn search_entries(state: State<'_, AppState>, query: String) -> std::result::Result<Vec<DecryptedEntry>, String> {
    let s = state.require_session()?;
    map_err(VaultDb::search(s.key(), &query))
}

#[tauri::command]
fn vault_stats(state: State<'_, AppState>) -> std::result::Result<VaultStats, String> {
    let s = state.require_session()?;
    map_err(VaultDb::stats(s.key()))
}

#[tauri::command]
fn add_domain(input: DomainInput) -> std::result::Result<Domain, String> {
    map_err(VaultDb::add_domain(&input))
}

#[tauri::command]
fn update_domain(id: String, input: DomainInput) -> std::result::Result<Domain, String> {
    map_err(VaultDb::update_domain(&id, &input))
}

#[tauri::command]
fn delete_domain(id: String) -> std::result::Result<(), String> {
    map_err(VaultDb::delete_domain(&id))
}

#[tauri::command]
fn list_domains() -> std::result::Result<Vec<Domain>, String> {
    map_err(VaultDb::list_domains())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct GenOptions {
    length: usize,
    upper: bool,
    lower: bool,
    digits: bool,
    symbols: bool,
    avoid_ambiguous: bool,
}

impl Default for GenOptions {
    fn default() -> Self {
        GenOptions {
            length: 20,
            upper: true,
            lower: true,
            digits: true,
            symbols: true,
            avoid_ambiguous: true,
        }
    }
}

const UPPER: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ";
const LOWER: &str = "abcdefghijkmnpqrstuvwxyz";
const DIGITS: &str = "23456789";
const SYMBOLS: &str = "!@#$%^&*()-_=+[]{};:,.?/";
const AMBIGUOUS: &str = "IlO0o";

fn gen_password(opts: &GenOptions) -> String {
    use rand::seq::SliceRandom;
    let mut pool: Vec<char> = Vec::new();
    if opts.upper {
        pool.extend(UPPER.chars());
    }
    if opts.lower {
        pool.extend(LOWER.chars());
    }
    if opts.digits {
        pool.extend(DIGITS.chars());
    }
    if opts.symbols {
        pool.extend(SYMBOLS.chars());
    }
    if pool.is_empty() {
        pool.extend(LOWER.chars());
    }
    let mut rng = rand::thread_rng();
    let len = opts.length.max(4).min(128);
    let mut out: String = (0..len)
        .map(|_| *pool.choose(&mut rng).unwrap())
        .collect();
    if opts.avoid_ambiguous {
        out = out.chars().filter(|c| !AMBIGUOUS.contains(*c)).collect();
        
        while out.len() < len {
            let c = *pool.choose(&mut rng).unwrap();
            if !AMBIGUOUS.contains(c) {
                out.push(c);
            }
        }
    }
    out
}

#[tauri::command]
fn generate_password(opts: Option<GenOptions>) -> String {
    gen_password(&opts.unwrap_or_default())
}

#[tauri::command]
fn check_password_strength(pw: String) -> u8 {
    password_strength(&pw)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct TotpInfo {
    code: String,
    seconds_remaining: u64,
    progress: f32,
    digits: u32,
    period: u64,
}

#[tauri::command]
fn totp_for_entry(state: State<'_, AppState>, id: String) -> std::result::Result<TotpInfo, String> {
    let s = state.require_session()?;
    let entry = map_err(VaultDb::get_entry(s.key(), &id))?;
    if entry.totp_secret.is_empty() {
        return Err("This entry has no 2FA secret".into());
    }
    let totp = map_err(Totp::from_base32(&entry.totp_secret))?;
    let code = map_err(totp.now())?;
    Ok(TotpInfo {
        code,
        seconds_remaining: totp.seconds_remaining(),
        progress: totp.progress(),
        digits: totp.digits,
        period: totp.step,
    })
}

#[tauri::command]
fn totp_preview(secret: String) -> std::result::Result<TotpInfo, String> {
    let totp = map_err(Totp::from_base32(&secret))?;
    let code = map_err(totp.now())?;
    Ok(TotpInfo {
        code,
        seconds_remaining: totp.seconds_remaining(),
        progress: totp.progress(),
        digits: totp.digits,
        period: totp.step,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ParsedOtpauth {
    base32: String,
    digits: u32,
    period: u64,
    label: String,
    issuer: Option<String>,
}

#[tauri::command]
fn parse_otpauth(uri: String) -> std::result::Result<ParsedOtpauth, String> {
    let totp = map_err(Totp::from_otpauth(&uri))?;
    
    let path = uri.strip_prefix("otpauth://totp/").unwrap_or("");
    let label_raw = path.split('?').next().unwrap_or("");
    let (issuer, label) = match label_raw.split_once(':') {
        Some((iss, rest)) => (Some(iss.to_string()), rest.to_string()),
        None => (None, label_raw.to_string()),
    };
    Ok(ParsedOtpauth {
        base32: totp.base32(),
        digits: totp.digits,
        period: totp.step,
        label: label.trim().to_string(),
        issuer,
    })
}

#[tauri::command]
fn backup_now(state: State<'_, AppState>) -> std::result::Result<BackupMeta, String> {
    let s = state.require_session()?;
    map_err(BackupManager::export_default(&s))
}

#[tauri::command]
fn backup_export_to(state: State<'_, AppState>, path: String) -> std::result::Result<BackupMeta, String> {
    let s = state.require_session()?;
    map_err(BackupManager::export_to(&path, &s))
}

#[tauri::command]
fn backup_list() -> std::result::Result<Vec<BackupMeta>, String> {
    map_err(BackupManager::list_backups())
}

#[tauri::command]
fn backup_delete(path: String) -> std::result::Result<(), String> {
    map_err(BackupManager::delete_backup(&path))
}

#[tauri::command]
fn backup_peek(path: String) -> std::result::Result<BackupPeek, String> {
    map_err(BackupManager::peek_backup(&path))
}

#[tauri::command]
fn backup_import(
    state: State<'_, AppState>,
    path: String,
    source_username: String,
    source_password: String,
) -> std::result::Result<usize, String> {
    let s = state.require_session()?;
    map_err(BackupManager::import_from(&path, &source_username, &source_password, &s))
}

#[tauri::command]
fn open_backups_folder(app: tauri::AppHandle) -> std::result::Result<String, String> {
    let dir = map_err(BackupManager::backups_folder())?;
    let p = dir.to_string_lossy().to_string();
    
    if app.shell().open(&p, None).is_err() {
        
        open_external_fallback(&p).map_err(|e| e.to_string())?;
    }
    Ok(p)
}

#[tauri::command]
fn open_url(app: tauri::AppHandle, url: String) -> std::result::Result<(), String> {
    if app.shell().open(&url, None).is_err() {
        open_external_fallback(&url).map_err(|e| format!("failed to open {url}: {e}"))?;
    }
    Ok(())
}

fn open_external_fallback(target: &str) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", target])
            .spawn()?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(target).spawn()?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open").arg(target).spawn()?;
    }
    Ok(())
}

#[tauri::command]
fn settings_get() -> CoreSettings {
    CoreSettings::load()
}

#[tauri::command]
fn settings_save(settings: CoreSettings) -> std::result::Result<(), String> {
    map_err(settings.save())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .try_init()
        .ok();

    let state = AppState::new();

    let provider = provider_from_shared(state.session.clone());
    let scheduler = Scheduler::spawn(provider);
    *state.scheduler.lock().unwrap() = Some(scheduler);

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            vault_exists,
            register,
            unlock,
            lock,
            is_unlocked,
            current_username,
            change_password,
            add_entry,
            update_entry,
            delete_entry,
            toggle_favorite,
            get_entry,
            list_entries,
            search_entries,
            vault_stats,
            add_domain,
            update_domain,
            delete_domain,
            list_domains,
            generate_password,
            check_password_strength,
            totp_for_entry,
            totp_preview,
            parse_otpauth,
            backup_now,
            backup_export_to,
            backup_list,
            backup_delete,
            backup_peek,
            backup_import,
            open_backups_folder,
            open_url,
            settings_get,
            settings_save,
        ])
        .setup(|_app| {
            
            let _ = nebula_core::app_data_dir();
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Nebula Pass Manager");
}

#[allow(dead_code)]
fn _type_links(_e: CoreError, _c: &CryptoService) {}
