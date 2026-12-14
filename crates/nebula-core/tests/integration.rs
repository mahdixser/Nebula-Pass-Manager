

use nebula_core::{auth::VaultAuth, backup::BackupManager, db::VaultDb, models::*};
use std::sync::{Arc, Mutex};

static LOCK: Mutex<()> = Mutex::new(());

fn fresh_xdg() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    
    std::env::set_var("XDG_CONFIG_HOME", dir.path());
    dir
}

fn unlocked(username: &str, password: &str) -> Arc<nebula_core::Session> {
    if VaultAuth::exists() {
        Arc::new(VaultAuth::unlock(username, password).expect("unlock"))
    } else {
        Arc::new(VaultAuth::register(username, password).expect("register"))
    }
}

#[test]
fn full_flow_backup_wipe_import() {
    let _g = LOCK.lock().unwrap();
    let _xdg = fresh_xdg();
    assert!(!VaultAuth::exists());

    let s = unlocked("alice", "alicepw123");
    let dom = VaultDb::add_domain(&DomainInput {
        name: "github.com".into(),
        url: Some("https://github.com".into()),
        color: Some("#6e5494".into()),
        icon: None,
    })
    .expect("add_domain");
    let _e1 = VaultDb::add_entry(
        s.key(),
        &EntryInput {
            domain_id: Some(dom.id.clone()),
            title: "GitHub".into(),
            category: Category::Login,
            username: "alice".into(),
            password: "S3cur3!pw".into(),
            notes: "main account".into(),
            totp_secret: String::new(),
            custom_fields: vec![],
            favorite: true,
        },
    )
    .expect("add_entry 1");
    let _e2 = VaultDb::add_entry(
        s.key(),
        &EntryInput {
            domain_id: None,
            title: "Email 2FA".into(),
            category: Category::TwoFa,
            username: String::new(),
            password: String::new(),
            notes: String::new(),
            totp_secret: "JBSWY3DPEHPK3PXP".into(),
            custom_fields: vec![],
            favorite: false,
        },
    )
    .expect("add_entry 2");

    let list = VaultDb::list_entries(
        s.key(),
        SortKey::CreatedAt,
        SortDir::Asc,
        None,
        None,
    )
    .expect("list");
    assert_eq!(list.len(), 2);

    let backup_path = _xdg
        .path()
        .parent()
        .unwrap()
        .join("nebula-backup-test.nbkp");
    BackupManager::export_to(&backup_path, &s).expect("export");
    assert!(backup_path.exists());

    VaultDb::add_entry(
        s.key(),
        &EntryInput {
            domain_id: None,
            title: "Will be wiped".into(),
            category: Category::Note,
            username: String::new(),
            password: String::new(),
            notes: "temp".into(),
            totp_secret: String::new(),
            custom_fields: vec![],
            favorite: false,
        },
    )
    .expect("add_entry 3");
    let before = VaultDb::list_entries(s.key(), SortKey::CreatedAt, SortDir::Asc, None, None).unwrap();
    assert_eq!(before.len(), 3);

    let count = BackupManager::import_from(
        backup_path.to_str().unwrap(),
        "alice",
        "alicepw123",
        &s,
    )
    .expect("import");
    assert_eq!(count, 2);

    let after = VaultDb::list_entries(s.key(), SortKey::CreatedAt, SortDir::Asc, None, None).unwrap();
    assert_eq!(after.len(), 2, "third entry must be gone after import");
    assert!(
        after.iter().all(|e| e.title != "Will be wiped"),
        "wiped entry must not survive import"
    );
    
    let gh = after.iter().find(|e| e.title == "GitHub").unwrap();
    assert_eq!(gh.username, "alice");
    assert_eq!(gh.password, "S3cur3!pw");
    assert_eq!(gh.totp_secret, "");
    assert!(gh.favorite);
    let t = after.iter().find(|e| e.title == "Email 2FA").unwrap();
    assert_eq!(t.totp_secret, "JBSWY3DPEHPK3PXP");

    let err = BackupManager::import_from(
        backup_path.to_str().unwrap(),
        "alice",
        "wrong-password",
        &s,
    )
    .unwrap_err();
    assert!(
        matches!(err, nebula_core::CoreError::BackupDecryptFailed),
        "wrong password must fail decryption, got {err:?}"
    );

    let err = BackupManager::import_from(
        backup_path.to_str().unwrap(),
        "bob",
        "alicepw123",
        &s,
    )
    .unwrap_err();
    assert!(
        matches!(err, nebula_core::CoreError::BackupDecryptFailed | nebula_core::CoreError::InvalidCredentials),
        "wrong username must fail, got {err:?}"
    );
}

#[test]
fn totp_codes_are_6_digits() {
    let _g = LOCK.lock().unwrap();
    let _xdg = fresh_xdg();
    let s = unlocked("carol", "carolpw123");
    let e = VaultDb::add_entry(
        s.key(),
        &EntryInput {
            domain_id: None,
            title: "TOTP".into(),
            category: Category::TwoFa,
            username: String::new(),
            password: String::new(),
            notes: String::new(),
            totp_secret: "JBSWY3DPEHPK3PXP".into(),
            custom_fields: vec![],
            favorite: false,
        },
    )
    .unwrap();
    let de = VaultDb::get_entry(s.key(), &e.id).unwrap();
    let totp = nebula_core::Totp::from_base32(&de.totp_secret).unwrap();
    let code = totp.now().unwrap();
    assert_eq!(code.len(), 6);
    assert!(code.chars().all(|c| c.is_ascii_digit()));
}
