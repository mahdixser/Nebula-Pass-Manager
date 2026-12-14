

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration as StdDuration;

use crate::auth::Session;
use crate::backup::BackupManager;
use crate::error::Result;
use crate::path as apppath;

pub const TICK_SECS: u64 = 30;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ScheduleUnit {
    Minutes,
    Hours,
    Days,
    Weeks,
    Months,
}

impl ScheduleUnit {
    pub fn label(self) -> &'static str {
        match self {
            ScheduleUnit::Minutes => "minutes",
            ScheduleUnit::Hours => "hours",
            ScheduleUnit::Days => "days",
            ScheduleUnit::Weeks => "weeks",
            ScheduleUnit::Months => "months",
        }
    }
    pub fn all() -> [ScheduleUnit; 5] {
        [
            ScheduleUnit::Minutes,
            ScheduleUnit::Hours,
            ScheduleUnit::Days,
            ScheduleUnit::Weeks,
            ScheduleUnit::Months,
        ]
    }
    pub fn seconds(self, n: u32) -> i64 {
        let m = match self {
            ScheduleUnit::Minutes => 60,
            ScheduleUnit::Hours => 3600,
            ScheduleUnit::Days => 86400,
            ScheduleUnit::Weeks => 86400 * 7,
            ScheduleUnit::Months => 86400 * 30, 
        };
        (m as i64) * (n as i64)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BackupSchedule {
    pub enabled: bool,
    pub every: u32,
    pub unit: ScheduleUnit,
    pub last_run: Option<DateTime<Utc>>,
}

impl Default for BackupSchedule {
    fn default() -> Self {
        BackupSchedule {
            enabled: false,
            every: 24,
            unit: ScheduleUnit::Hours,
            last_run: None,
        }
    }
}

impl BackupSchedule {

    pub fn is_due(&self, now: DateTime<Utc>) -> bool {
        if !self.enabled || self.every == 0 {
            return false;
        }
        match self.last_run {
            None => true,
            Some(last) => now - last >= Duration::seconds(self.unit.seconds(self.every)),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub schema_version: u32,
    pub schedule: BackupSchedule,
    
    pub autolock_secs: u64,
    
    pub max_backups: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            schema_version: 1,
            schedule: BackupSchedule::default(),
            autolock_secs: 0,
            max_backups: 25,
        }
    }
}

fn settings_path() -> PathBuf {
    apppath::app_data_dir().join("settings.json")
}

impl Settings {
    pub fn load() -> Self {
        match fs::read_to_string(settings_path()) {
            Ok(s) => serde_json::from_str(&s).unwrap_or_default(),
            Err(_) => Settings::default(),
        }
    }

    pub fn save(&self) -> Result<()> {
        let dir = apppath::app_data_dir();
        fs::create_dir_all(&dir)?;
        let s = serde_json::to_string_pretty(self)?;
        fs::write(settings_path(), s)?;
        Ok(())
    }
}

pub type SessionProvider = Arc<dyn Fn() -> Option<Arc<Session>> + Send + Sync>;

pub struct Scheduler {
    stop: Arc<AtomicBool>,

    #[allow(dead_code)]
    handle: Option<thread::JoinHandle<()>>,
}

impl Scheduler {

    pub fn spawn(provider: SessionProvider) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stop_clone = stop.clone();
        let handle = thread::Builder::new()
            .name("nebula-backup-scheduler".into())
            .spawn(move || run_loop(provider, stop_clone))
            .ok();
        Scheduler { stop, handle }
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

impl Drop for Scheduler {
    fn drop(&mut self) {
        self.stop();
    }
}

fn run_loop(provider: SessionProvider, stop: Arc<AtomicBool>) {
    while !stop.load(Ordering::SeqCst) {
        
        for _ in 0..TICK_SECS {
            if stop.load(Ordering::SeqCst) {
                return;
            }
            thread::sleep(StdDuration::from_secs(1));
        }
        let settings = Settings::load();
        let now = Utc::now();
        if !settings.schedule.is_due(now) {
            continue;
        }
        let session = match provider() {
            Some(s) => s,
            None => continue, 
        };
        match BackupManager::export_default(&session) {
            Ok(_) => {
                let mut s = settings;
                s.schedule.last_run = Some(now);
                let _ = s.save();
                prune_old_backups(s.max_backups);
            }
            Err(e) => {
                log::error!("automatic backup failed: {e}");
            }
        }
    }
}

fn prune_old_backups(keep: usize) {
    if keep == 0 {
        return;
    }
    let backups = match BackupManager::list_backups() {
        Ok(b) => b,
        Err(_) => return,
    };
    if backups.len() <= keep {
        return;
    }
    for old in backups.into_iter().skip(keep) {
        let _ = crate::backup::BackupManager::delete_backup(&old.path);
    }
}

pub fn tick(provider: &SessionProvider) {
    let settings = Settings::load();
    let now = Utc::now();
    if !settings.schedule.is_due(now) {
        return;
    }
    if let Some(session) = provider() {
        if BackupManager::export_default(&session).is_ok() {
            let mut s = settings;
            s.schedule.last_run = Some(now);
            let _ = s.save();
        }
    }
}

pub type SharedSession = Arc<Mutex<Option<Arc<Session>>>>;

pub fn provider_from_shared(shared: SharedSession) -> SessionProvider {
    Arc::new(move || shared.lock().ok().and_then(|g| g.clone()))
}
