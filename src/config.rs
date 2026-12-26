use crate::{data, display::Size, log, wide};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    ptr::{null, null_mut},
};
use windows_sys::{
    Win32::{Foundation::*, System::Registry::*},
    core::w,
};

pub const LANGUAGES: [&str; 4] = ["en", "hu", "ja", "ru"];
pub const STRINGS: &str = include_str!("../ui/strings.json");
pub fn translated(key: &str, language: &str) -> &'static str {
    static TABLE: std::sync::OnceLock<BTreeMap<String, [String; 4]>> = std::sync::OnceLock::new();
    let rows = TABLE.get_or_init(|| serde_json::from_str(STRINGS).expect("invalid translations"));
    let column = LANGUAGES.iter().position(|&s| s == language).unwrap_or(0);
    &rows[key][column]
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Profile {
    pub native: Size,
    pub stretch: Size,
    pub key: String,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            native: [1920, 1080],
            stretch: [1440, 1080],
            key: "F6".into(),
        }
    }
}
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Config {
    pub favorites: Vec<Size>,
    pub display: String,
    pub custom: Vec<Size>,
    pub profiles: BTreeMap<String, Profile>,
    pub dark: bool,
    pub language: String,
    pub motion: String,
    pub effects: bool,
    pub refocus: bool,
    pub delay: u64,
    pub startup: bool,
    pub tray: bool,
    pub minimize: bool,
    pub auto: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            favorites: vec![],
            display: String::new(),
            custom: vec![],
            profiles: BTreeMap::new(),
            dark: false,
            language: "en".into(),
            motion: "smooth".into(),
            effects: true,
            refocus: true,
            delay: 180,
            startup: false,
            tray: false,
            minimize: false,
            auto: false,
        }
    }
}
pub fn keys() -> BTreeMap<String, u32> {
    serde_json::from_str(include_str!("../assets/keys.json")).unwrap()
}
pub fn presets() -> Vec<Size> {
    serde_json::from_str(include_str!("../assets/presets.json")).unwrap()
}
impl Config {
    pub fn load() -> Self {
        let path = data().join("settings.json");
        match fs::read(&path) {
            Ok(raw) => serde_json::from_slice::<Self>(&raw)
                .map(|mut cfg| {
                    if !LANGUAGES.contains(&cfg.language.as_str()) {
                        cfg.language = "en".into();
                    }
                    cfg
                })
                .unwrap_or_else(|_| {
                    log("Invalid settings. Using defaults.");
                    let _ = fs::copy(path, data().join("settings.invalid.json"));
                    Self::default()
                }),
            Err(_) => Self::default(),
        }
    }
    pub fn save(&self) -> Result<()> {
        let path = data().join("settings.tmp");
        fs::write(&path, serde_json::to_vec_pretty(&self)?)?;
        fs::rename(path, data().join("settings.json"))?;
        Ok(())
    }
    pub fn preferences(&mut self, new: Config) -> Result<()> {
        ensure!(
            LANGUAGES.contains(&new.language.as_str())
                && matches!(new.motion.as_str(), "smooth" | "fast" | "off")
                && (80..=600).contains(&new.delay),
            "Invalid preferences."
        );
        let changed = new.startup != self.startup;
        let next = Config {
            favorites: self.favorites.clone(),
            display: self.display.clone(),
            custom: self.custom.clone(),
            profiles: self.profiles.clone(),
            ..new
        };
        if changed {
            startup(next.startup)?
        }
        if let Err(err) = next.save() {
            if changed {
                let _ = startup(self.startup);
            }
            return Err(err);
        }
        *self = next;
        Ok(())
    }
}
fn startup(enable: bool) -> Result<()> {
    let cmd = wide(&format!("\"{}\"", std::env::current_exe()?.display()));
    unsafe {
        let mut key = null_mut();
        let code = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
            0,
            null(),
            0,
            KEY_SET_VALUE,
            null(),
            &mut key,
            null_mut(),
        );
        ensure!(
            code == ERROR_SUCCESS,
            "Windows login settings are unavailable."
        );
        let code = if enable {
            RegSetValueExW(
                key,
                w!("PINKPEEK"),
                0,
                REG_SZ,
                cmd.as_ptr().cast(),
                (cmd.len() * 2) as u32,
            )
        } else {
            RegDeleteValueW(key, w!("PINKPEEK"))
        };
        RegCloseKey(key);
        ensure!(
            code == ERROR_SUCCESS || (!enable && code == ERROR_FILE_NOT_FOUND),
            "Could not change login settings."
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn languages_cover_the_window_and_tray() {
        let rows: BTreeMap<String, [String; 4]> = serde_json::from_str(STRINGS).unwrap();
        for lang in LANGUAGES {
            for key in rows.keys() {
                let phrase = translated(key, lang);
                assert!(
                    !phrase.is_empty() && !phrase.contains(['·', '–', '—', '・']),
                    "{key} {lang}"
                );
            }
            let cfg = Config {
                language: lang.into(),
                ..Default::default()
            };
            let stored: Config =
                serde_json::from_slice(&serde_json::to_vec(&cfg).unwrap()).unwrap();
            assert_eq!(stored.language, lang);
        }
        assert_eq!(translated("trayOpen", "hu"), "PINKPEEK megnyitása");
        assert_eq!(translated("exit", "ja"), "終了");
    }
    #[test]
    fn quickres_assets() {
        assert_eq!(presets().len(), 14);
        assert_eq!(keys()["F6"], 0x75);
        assert!(presets().contains(&Profile::default().stretch));
    }
    #[test]
    fn roundtrip() {
        let mut cfg = Config::default();
        cfg.profiles.insert("display".into(), Profile::default());
        let next: Config = serde_json::from_str(&serde_json::to_string(&cfg).unwrap()).unwrap();
        assert_eq!(next.profiles["display"].stretch, [1440, 1080]);
        assert!(next.refocus && !next.startup);
    }
}
