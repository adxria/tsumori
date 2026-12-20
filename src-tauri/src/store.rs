//! Persistence: one JSON document, written atomically, with daily backups.

use crate::model::Data;
use std::fs;
use std::path::{Path, PathBuf};

const FILE: &str = "tsumori.json";
const KEEP_BACKUPS: usize = 14;

pub struct Store {
    dir: PathBuf,
    pub data: Data,
}

impl Store {
    pub fn load(dir: &Path) -> Store {
        let _ = fs::create_dir_all(dir);
        let path = dir.join(FILE);
        let data = match fs::read_to_string(&path) {
            Ok(text) => match serde_json::from_str::<Data>(&text) {
                Ok(mut d) => {
                    d.sanitize();
                    d
                }
                Err(_) => {
                    // Never overwrite a file we failed to read.
                    let aside = dir.join(format!("tsumori.unreadable-{}.json", stamp()));
                    let _ = fs::rename(&path, aside);
                    Data::default()
                }
            },
            Err(_) => Data::default(),
        };
        let store = Store { dir: dir.to_path_buf(), data };
        store.daily_backup();
        store
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn save(&self) -> Result<(), String> {
        write_atomic(&self.dir.join(FILE), &self.data)
    }

    /// Keeps one snapshot per day in `backups/`, pruning the oldest.
    fn daily_backup(&self) {
        let src = self.dir.join(FILE);
        if !src.exists() {
            return;
        }
        let dir = self.dir.join("backups");
        if fs::create_dir_all(&dir).is_err() {
            return;
        }
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let target = dir.join(format!("tsumori-{today}.json"));
        if !target.exists() {
            let _ = fs::copy(&src, &target);
        }
        let mut daily: Vec<PathBuf> = fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("tsumori-20"))
            })
            .collect();
        daily.sort();
        while daily.len() > KEEP_BACKUPS {
            let _ = fs::remove_file(daily.remove(0));
        }
    }

    /// Writes a copy of the current data next to the backups before it is
    /// replaced by an import.
    pub fn backup_before_import(&self) -> Result<PathBuf, String> {
        let dir = self.dir.join("backups");
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(format!("before-import-{}.json", stamp()));
        write_atomic(&path, &self.data)?;
        Ok(path)
    }
}

pub fn write_atomic(path: &Path, data: &Data) -> Result<(), String> {
    let json = serde_json::to_vec_pretty(data).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| format!("Couldn't save: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("Couldn't save: {e}"))
}

fn stamp() -> String {
    chrono::Local::now().format("%Y%m%d-%H%M%S").to_string()
}
