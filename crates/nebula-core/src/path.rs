

use std::path::PathBuf;

pub const APP_DIR: &str = ".nebulapass";

pub fn os_app_data_root() -> PathBuf {
    if let Some(p) = dirs::config_dir() {
        return p;
    }
    
    if let Some(home) = dirs::home_dir() {
        return home.join(".config");
    }
    PathBuf::from(".")
}

pub fn app_data_dir() -> PathBuf {
    os_app_data_root().join(APP_DIR)
}

pub fn config_path() -> PathBuf {
    app_data_dir().join("config.json")
}

pub fn db_path() -> PathBuf {
    app_data_dir().join("vault.db")
}

pub fn backups_dir() -> std::io::Result<PathBuf> {
    let p = app_data_dir().join("backups");
    std::fs::create_dir_all(&p)?;
    Ok(p)
}

pub fn vault_exists() -> bool {
    config_path().exists()
}
