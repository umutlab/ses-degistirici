//! Kullanıcı ayarları: `%APPDATA%\SesDegistirici\settings.json` (v0.1 dosyasıyla uyumlu).
//!
//! Bozuk ya da eski dosya programı düşürmez: geçersiz her alan tek başına varsayılanına döner.

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::engine::presets::Mode;

const MAX_FILE_BYTES: u64 = 64 * 1024;
const MAX_NAME_CHARS: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Tr,
    En,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Settings {
    pub mode: Mode,
    pub intensity: f32,
    pub input_id: Option<String>,
    pub input_name: Option<String>,
    pub output_id: Option<String>,
    pub output_name: Option<String>,
    /// Kullanıcı "Çıkış yok" seçti (yalnızca kayıt / kendini duyma).
    pub output_off: bool,
    pub monitor_id: Option<String>,
    pub monitor_name: Option<String>,
    pub monitor_on: bool,
    pub language: Language,
    pub first_run_done: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            mode: Mode::Girl,
            intensity: 0.7,
            input_id: None,
            input_name: None,
            output_id: None,
            output_name: None,
            output_off: false,
            monitor_id: None,
            monitor_name: None,
            monitor_on: false,
            language: Language::Tr,
            first_run_done: false,
        }
    }
}

pub fn default_path() -> PathBuf {
    let base = std::env::var_os("APPDATA").map_or_else(std::env::temp_dir, PathBuf::from);
    base.join("SesDegistirici").join("settings.json")
}

/// Dosyayı okur; okunamıyorsa varsayılanları verir.
pub fn load(path: &Path) -> Settings {
    try_load(path).unwrap_or_default()
}

/// Dosya yoksa varsayılanlar; var ama okunamıyorsa hata.
fn try_load(path: &Path) -> io::Result<Settings> {
    let mut text = String::new();
    match fs::File::open(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Settings::default()),
        file => file?.take(MAX_FILE_BYTES).read_to_string(&mut text)?,
    };
    // Not Defteri gibi düzenleyiciler dosyanın başına BOM koyabilir.
    let raw: Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))?;
    if raw.is_object() { Ok(parse(&raw)) } else { Err(io::ErrorKind::InvalidData.into()) }
}

/// [`load`] gibi; ama okunamayan dosyayı, üzerine yazılmadan önce yedek adıyla kenara koyar.
/// İkinci değer böyle bir dosyanın yeni yeridir.
pub fn load_keeping_damaged(path: &Path) -> (Settings, Option<PathBuf>) {
    match try_load(path) {
        Ok(settings) => (settings, None),
        Err(_) => {
            let backup = path.with_extension("bozuk.json");
            let moved = fs::rename(path, &backup).is_ok();
            (Settings::default(), Some(if moved { backup } else { path.into() }))
        }
    }
}

fn parse(raw: &Value) -> Settings {
    let d = Settings::default();
    let intensity = field::<f32>(raw, "intensity").filter(|v| v.is_finite());
    Settings {
        mode: field(raw, "mode").unwrap_or(d.mode),
        intensity: intensity.unwrap_or(d.intensity).clamp(0.0, 1.0),
        input_id: text_field(raw, "input_id"),
        input_name: text_field(raw, "input_name"),
        output_id: text_field(raw, "output_id"),
        output_name: text_field(raw, "output_name"),
        output_off: field(raw, "output_off").unwrap_or(d.output_off),
        monitor_id: text_field(raw, "monitor_id"),
        monitor_name: text_field(raw, "monitor_name"),
        monitor_on: field(raw, "monitor_on").unwrap_or(d.monitor_on),
        language: field(raw, "language").unwrap_or(d.language),
        first_run_done: field(raw, "first_run_done").unwrap_or(d.first_run_done),
    }
}

fn field<T: DeserializeOwned>(raw: &Value, key: &str) -> Option<T> {
    T::deserialize(raw.get(key)?).ok()
}

fn text_field(raw: &Value, key: &str) -> Option<String> {
    field::<String>(raw, key).filter(|s| s.chars().count() <= MAX_NAME_CHARS)
}

/// Önce benzersiz geçici dosyaya yazar, sonra yerine taşır: yarım dosya kalmaz.
pub fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    let folder = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(folder)?;
    let mut temp = tempfile::NamedTempFile::new_in(folder)?;
    serde_json::to_writer_pretty(&mut temp, settings)?;
    temp.flush()?;
    temp.as_file().sync_all()?; // elektrik kesilirse boş dosya kalmasın
    temp.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Settings {
        super::parse(&serde_json::from_str(text).unwrap())
    }

    fn load_text(text: &str) -> (Settings, bool, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        fs::write(&path, text).unwrap();
        let (settings, backup) = load_keeping_damaged(&path);
        if let Some(backup) = &backup {
            assert_eq!(fs::read_to_string(backup).unwrap(), text);
            assert!(!path.exists());
        }
        (settings, backup.is_some(), dir)
    }

    #[test]
    fn round_trip_leaves_no_temp_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("alt").join("settings.json");
        let settings = Settings {
            mode: Mode::Man,
            intensity: 0.25,
            input_name: Some("Mikrofon (ğüşiöç)".into()),
            output_off: true,
            language: Language::En,
            ..Settings::default()
        };
        save(&path, &settings).unwrap();
        save(&path, &settings).unwrap();
        assert_eq!(load(&path), settings);
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
    }

    #[test]
    fn reads_the_v0_1_file() {
        let s = parse(
            r#"{"mode":"DEEP","intensity":0.4,"input_name":"Mik","output_name":"CABLE Input",
                "monitor_name":null,"monitor_on":true,"language":"en","first_run_done":true}"#,
        );
        assert_eq!((s.mode, s.language, s.monitor_on, s.first_run_done), (Mode::Deep, Language::En, true, true));
        assert_eq!(s.input_name.as_deref(), Some("Mik"));
    }

    #[test]
    fn bad_fields_fall_back_one_by_one() {
        let s = parse(r#"{"mode":"YOK","intensity":"çok","language":"en","monitor_on":"evet","input_name":5}"#);
        assert_eq!(s, Settings { language: Language::En, ..Settings::default() });
        assert_eq!(parse(r#"{"intensity":5}"#).intensity, 1.0);
        assert_eq!(parse(r#"{"intensity":1e39}"#).intensity, Settings::default().intensity);
        let long = format!(r#"{{"input_name":"{}"}}"#, "x".repeat(5000));
        assert_eq!(parse(&long).input_name, None);
    }

    #[test]
    fn garbage_gives_defaults() {
        for text in ["", "{bozuk", "[]", "null", &"[".repeat(50_000)] {
            let (settings, damaged, _dir) = load_text(text);
            assert_eq!((settings, damaged), (Settings::default(), true));
        }
        assert_eq!(load_keeping_damaged(Path::new("olmayan/dosya.json")), (Settings::default(), None));
    }

    #[test]
    fn a_file_saved_by_notepad_still_loads() {
        let (settings, damaged, _dir) = load_text("\u{feff}{\"language\":\"en\"}");
        assert_eq!((settings.language, damaged), (Language::En, false));
    }
}
