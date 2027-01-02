use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Values {
    pub dark_mode: bool,
    /// The folder of the image opened last time.
    pub last_dir: Option<PathBuf>,
}

impl Default for Values {
    fn default() -> Self {
        Self {
            dark_mode: true,
            last_dir: None,
        }
    }
}

pub struct Settings {
    path: PathBuf,
    values: Mutex<Values>,
}

impl Settings {
    pub fn load(app: &AppHandle) -> tauri::Result<Self> {
        Ok(Self::from_file(
            app.path().app_config_dir()?.join("settings.json"),
        ))
    }

    fn from_file(path: PathBuf) -> Self {
        let values = fs::read(&path)
            .ok()
            .and_then(|json| serde_json::from_slice(&json).ok())
            .unwrap_or_default();
        Self {
            path,
            values: Mutex::new(values),
        }
    }

    pub fn get(&self) -> Values {
        self.values.lock().unwrap().clone()
    }

    pub fn update(&self, change: impl FnOnce(&mut Values)) {
        let mut values = self.values.lock().unwrap();
        let before = values.clone();
        change(&mut values);

        if *values != before
            && let Err(err) = write(&self.path, &values)
        {
            eprintln!("{}: {err}", self.path.display());
        }
    }
}

fn write(path: &Path, values: &Values) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, serde_json::to_vec_pretty(values)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_values_and_survives_broken_files() {
        let dir = std::env::temp_dir().join(format!("leafview-settings-{}", std::process::id()));
        let path = dir.join("settings.json");

        let settings = Settings::from_file(path.clone());
        assert!(settings.get().dark_mode);
        settings.update(|values| values.dark_mode = false);
        assert!(!Settings::from_file(path.clone()).get().dark_mode);

        fs::write(&path, "{").unwrap();
        assert_eq!(Settings::from_file(path).get(), Values::default());
        fs::remove_dir_all(&dir).unwrap();
    }
}
