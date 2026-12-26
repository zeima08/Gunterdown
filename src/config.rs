//! Configuration utilisateur et écriture atomique des fichiers UTF-8.
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

use crate::themes;

pub const DATA_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/data");
pub const LANGUAGES: [&str; 5] = ["fr", "en", "ja", "zh", "ko"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct UiSettings {
    pub theme: String,
    pub tree_width: u32,
    pub show_line_numbers: bool,
    pub show_hidden_files: bool,
    pub tab_size: u32,
    pub language: String,
    pub tree_sort: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct EditorSettings {
    pub auto_indent: bool,
    pub soft_wrap: bool,
    pub default_lang: String,
    pub autocompletion: bool,
    pub autocompletion_threshold: u32,
    pub auto_save_interval: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct TemplateSettings {
    pub auto_insert: String,
    pub path: String,
    pub author: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub ui: UiSettings,
    pub editor: EditorSettings,
    pub template: TemplateSettings,
    pub recent: Vec<String>,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            tree_width: 30,
            show_line_numbers: true,
            show_hidden_files: false,
            tab_size: 4,
            language: "fr".into(),
            tree_sort: "alpha".into(),
        }
    }
}

impl Default for EditorSettings {
    fn default() -> Self {
        Self {
            auto_indent: true,
            soft_wrap: true,
            default_lang: "fr".into(),
            autocompletion: true,
            autocompletion_threshold: 3,
            auto_save_interval: 0,
        }
    }
}

impl Default for TemplateSettings {
    fn default() -> Self {
        Self {
            auto_insert: "ask".into(),
            path: String::new(),
            author: "Zeima".into(),
        }
    }
}

/// Nettoie la section `recent` après désérialisation.
fn validate(settings: &Settings) -> Result<(), String> {
    if !["fr", "en", "ja", "zh", "ko"].contains(&settings.ui.language.as_str()) {
        return Err("ui.language doit être fr, en, ja, zh ou ko".into());
    }
    if !["fr", "en", "ja", "zh", "ko"].contains(&settings.editor.default_lang.as_str()) {
        return Err("editor.default_lang invalide".into());
    }
    if !(10..=60).contains(&settings.ui.tree_width) {
        return Err("ui.tree_width : entier de 10 à 60 attendu".into());
    }
    if !(1..=16).contains(&settings.ui.tab_size) {
        return Err("ui.tab_size : entier de 1 à 16 attendu".into());
    }
    if !(1..=100).contains(&settings.editor.autocompletion_threshold) {
        return Err("editor.autocompletion_threshold : entier de 1 à 100 attendu".into());
    }
    if settings.editor.auto_save_interval > 86400 {
        return Err("editor.auto_save_interval : entier de 0 à 86400 attendu".into());
    }
    if !["ask", "always", "never"].contains(&settings.template.auto_insert.as_str()) {
        return Err("template.auto_insert doit être ask, always ou never".into());
    }
    Ok(())
}

/// Charge, fusionne et valide les réglages sans créer de fichier.
pub fn load() -> Result<Settings, String> {
    let path = config_home().join("config.json");
    let settings: Settings = if path.exists() {
        let raw = fs::read_to_string(&path).map_err(|error| error.to_string())?;
        serde_json::from_str(&raw).map_err(|error| format!("config.json invalide : {error}"))?
    } else {
        Settings::default()
    };
    validate(&settings)?;
    themes::load(&settings.ui.theme, &config_home().join("themes"))?;
    Ok(settings)
}

/// Enregistre les réglages atomiquement.
pub fn save(settings: &Settings) -> Result<(), String> {
    let home = config_home();
    fs::create_dir_all(&home).map_err(|error| error.to_string())?;
    let mut text = serde_json::to_string_pretty(settings).map_err(|error| error.to_string())?;
    text.push('\n');
    atomic_write(&home.join("config.json"), text.as_bytes()).map_err(|error| error.to_string())
}

/// Répertoire des réglages, journaux et copies de récupération.
pub fn config_home() -> PathBuf {
    match env::var("GUNTERDOWN_HOME") {
        Ok(value) if !value.is_empty() => expand_user(&value),
        _ => home_dir().join(".config").join("gunterdown"),
    }
}

/// Développe un `~` initial sans dépendre du shell.
pub fn expand_user(value: &str) -> PathBuf {
    if value == "~" {
        return home_dir();
    }
    if let Some(rest) = value.strip_prefix("~/") {
        return home_dir().join(rest);
    }
    PathBuf::from(value)
}

fn home_dir() -> PathBuf {
    env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}

/// Rend un chemin absolu sans résoudre les liens symboliques du dernier élément.
pub fn absolute(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}

/// Remplace un fichier UTF-8 atomiquement en conservant ses permissions.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let target = resolve_target(path)?;
    let existing = fs::symlink_metadata(&target).ok();
    if let Some(meta) = &existing {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if meta.permissions().mode() & 0o222 == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    format!("Lecture seule : {}", target.display()),
                ));
            }
        }
    }
    let parent = target
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Chemin sans dossier parent"))?;
    fs::create_dir_all(parent)?;
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let temporary;
    let mut file;
    let mut attempts = 0;
    loop {
        let suffix = COUNTER.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(".{}.{}.{}.tmp", name, std::process::id(), suffix));
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(stream) => {
                temporary = candidate;
                file = stream;
                break;
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists && attempts < 100 => {
                attempts += 1;
            }
            Err(error) => return Err(error),
        }
    }
    let result = (|| -> io::Result<()> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = existing
                .as_ref()
                .map(|meta| meta.permissions().mode())
                .unwrap_or(0o600);
            fs::set_permissions(&temporary, fs::Permissions::from_mode(mode))?;
        }
        file.write_all(bytes)?;
        file.flush()?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, &target)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

/// Résout les liens symboliques du fichier cible, ou de son dossier parent.
fn resolve_target(path: &Path) -> io::Result<PathBuf> {
    match fs::canonicalize(path) {
        Ok(resolved) => Ok(resolved),
        Err(_) => {
            let name = path.file_name().ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "Nom de fichier absent")
            })?;
            let parent = path.parent().unwrap_or_else(|| Path::new("."));
            let resolved_parent = fs::canonicalize(parent)?;
            Ok(resolved_parent.join(name))
        }
    }
}
