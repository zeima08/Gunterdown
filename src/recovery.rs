//! Copies de récupération après plantage, indexées par chemin absolu du document.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::json;
use sha2::{Digest, Sha256};

use crate::config;
use crate::editor::Buffer;

/// Extension des instantanés de récupération.
const RECOVERY_EXTENSION: &str = ".recover";
/// Nombre de caractères hexadécimaux conservés dans le nom d'un instantané.
const RECOVERY_KEY_LENGTH: usize = 24;
/// Durée de conservation des instantanés (trente jours).
const RETENTION: Duration = Duration::from_secs(30 * 24 * 60 * 60);
/// Taille maximale (en octets) de l'ancien journal conservée avant ajout.
const CRASH_LOG_LIMIT: usize = 500_000;

/// Résout un chemin comme `Path.resolve()` : absolu, liens symboliques résolus
/// lorsque c'est possible, sinon chemin absolu tel quel.
fn resolve_key(path: &Path) -> PathBuf {
    if let Ok(resolved) = fs::canonicalize(path) {
        return resolved;
    }
    let absolute = config::absolute(path);
    if let (Some(parent), Some(name)) = (absolute.parent(), absolute.file_name()) {
        if let Ok(parent) = fs::canonicalize(parent) {
            return parent.join(name);
        }
    }
    absolute
}

/// Retourne un nom d'instantané stable propre au document.
///
/// La clé est le chemin absolu résolu, ou `sans_titre` pour un buffer sans nom.
pub fn recovery_path(path: Option<&Path>) -> PathBuf {
    let key = match path {
        Some(path) => resolve_key(path).to_string_lossy().into_owned(),
        None => "sans_titre".to_string(),
    };
    let digest = Sha256::digest(key.as_bytes());
    let mut hex = String::with_capacity(digest.len() * 2);
    use std::fmt::Write as _;
    for byte in digest {
        let _ = write!(hex, "{byte:02x}");
    }
    config::config_home().join("recover").join(format!(
        "{}{}",
        &hex[..RECOVERY_KEY_LENGTH],
        RECOVERY_EXTENSION
    ))
}

/// Enregistre un buffer modifié sans toucher au fichier d'origine.
///
/// Un buffer non modifié n'a pas d'instantané : un éventuel ancien instantané
/// est laissé en place, comme dans l'implémentation historique.
pub fn snapshot(buffer: &Buffer) -> Result<(), String> {
    if !buffer.modified() {
        return Ok(());
    }
    let target = recovery_path(buffer.path.as_deref());
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs_f64())
        .unwrap_or(0.0);
    let payload = json!({
        "path": buffer
            .path
            .as_ref()
            .map(|path| path.to_string_lossy().into_owned()),
        "text": buffer.text(),
        "timestamp": timestamp,
    });
    let serialized = serde_json::to_string(&payload).map_err(|error| error.to_string())?;
    config::atomic_write(&target, serialized.as_bytes()).map_err(|error| error.to_string())
}

/// Lit un instantané disponible, sans exiger les champs `path` ou `timestamp`.
pub fn restore(path: Option<&Path>) -> Result<Option<String>, String> {
    let file = recovery_path(path);
    let raw = match fs::read_to_string(&file) {
        Ok(raw) => raw,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(format!("Récupération invalide : {}", file.display())),
    };
    let value: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|_| format!("Récupération invalide : {}", file.display()))?;
    match value.get("text").and_then(serde_json::Value::as_str) {
        Some(text) => Ok(Some(text.to_string())),
        None => Err(format!("Récupération invalide : {}", file.display())),
    }
}

/// Supprime l'instantané d'un document ; son absence est tolérée.
pub fn clear(path: Option<&Path>) {
    let _ = fs::remove_file(recovery_path(path));
}

/// Supprime les instantanés vieux de plus de trente jours.
pub fn purge() {
    let directory = config::config_home().join("recover");
    let Ok(entries) = fs::read_dir(&directory) else {
        return;
    };
    let cutoff = SystemTime::now().checked_sub(RETENTION);
    for entry in entries.flatten() {
        let path = entry.path();
        let is_recovery = path
            .file_name()
            .map(|name| name.to_string_lossy().ends_with(RECOVERY_EXTENSION))
            .unwrap_or(false);
        if !is_recovery {
            continue;
        }
        let Ok(metadata) = fs::metadata(&path) else {
            continue;
        };
        let Ok(modified) = metadata.modified() else {
            continue;
        };
        if cutoff.map(|cutoff| modified < cutoff).unwrap_or(false) {
            let _ = fs::remove_file(&path);
        }
    }
}

/// Ajoute au journal d'erreurs l'heure locale et une trace, sans le contenu
/// des documents. L'ancien journal est conservé dans la limite de 500 000
/// octets, sur une frontière UTF-8.
pub fn log_crash() {
    let directory = config::config_home();
    if fs::create_dir_all(&directory).is_err() {
        return;
    }
    let path = directory.join("crash.log");
    let old = fs::read_to_string(&path).unwrap_or_default();
    let mut content = String::new();
    content.push_str(tail_bytes(&old, CRASH_LOG_LIMIT));
    content.push('\n');
    content.push_str(
        &chrono::Local::now()
            .format("%a %b %e %H:%M:%S %Y")
            .to_string(),
    );
    content.push('\n');
    content.push_str(&std::backtrace::Backtrace::force_capture().to_string());
    let _ = config::atomic_write(&path, content.as_bytes());
}

/// Garde au plus `limit` octets de la fin d'un texte, sans couper un caractère.
fn tail_bytes(text: &str, limit: usize) -> &str {
    if text.len() <= limit {
        return text;
    }
    let mut start = text.len() - limit;
    while start < text.len() && !text.is_char_boundary(start) {
        start += 1;
    }
    &text[start..]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Mutex;

    /// `GUNTERDOWN_HOME` est global au processus : sérialise les tests.
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    struct TempEnv {
        home: PathBuf,
        previous: Option<OsString>,
    }

    impl TempEnv {
        fn new(label: &str) -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0);
            let home = std::env::temp_dir().join(format!(
                "gunterdown-recovery-{label}-{}-{id}-{nanos}",
                std::process::id()
            ));
            fs::create_dir_all(&home).unwrap();
            let previous = std::env::var_os("GUNTERDOWN_HOME");
            std::env::set_var("GUNTERDOWN_HOME", &home);
            Self { home, previous }
        }
    }

    impl Drop for TempEnv {
        fn drop(&mut self) {
            match self.previous.take() {
                Some(value) => std::env::set_var("GUNTERDOWN_HOME", value),
                None => std::env::remove_var("GUNTERDOWN_HOME"),
            }
            let _ = fs::remove_dir_all(&self.home);
        }
    }

    #[test]
    fn round_trip_clear_purge_and_unmodified() {
        let _guard = ENV_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let environment = TempEnv::new("roundtrip");
        let document = environment.home.join("documents").join("article.md");
        fs::create_dir_all(document.parent().unwrap()).unwrap();
        fs::write(&document, "disk").unwrap();

        let mut buffer = Buffer::open(&document).unwrap();
        buffer.insert("edited ");
        assert!(buffer.modified());
        snapshot(&buffer).unwrap();

        let expected = buffer.text();
        let recovery = recovery_path(Some(&document));
        let raw = fs::read_to_string(&recovery).unwrap();
        let stored: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(stored["path"], document.to_string_lossy().as_ref());
        assert_eq!(stored["text"], expected.as_str());
        assert!(stored["timestamp"].is_number());
        assert!(stored["timestamp"].as_f64().unwrap() > 0.0);

        assert_eq!(
            restore(buffer.path.as_deref()).unwrap().as_deref(),
            Some(expected.as_str())
        );
        assert_eq!(
            restore(Some(&document)).unwrap().as_deref(),
            Some(expected.as_str())
        );

        clear(Some(&document));
        assert_eq!(restore(Some(&document)).unwrap(), None);
        clear(Some(&document)); // absence tolérée

        let untouched = Buffer::open(&document).unwrap();
        assert!(!untouched.modified());
        snapshot(&untouched).unwrap();
        assert!(!recovery_path(Some(&document)).exists());

        // Buffer sans nom : clé dédiée.
        let mut untitled = Buffer::new("sans fichier");
        untitled.insert("# ");
        snapshot(&untitled).unwrap();
        assert_eq!(
            restore(None).unwrap().as_deref(),
            Some(untitled.text().as_str())
        );
        clear(None);
        assert_eq!(restore(None).unwrap(), None);

        // Un instantané ancien est purgé, un récent est conservé.
        snapshot(&buffer).unwrap();
        let file = fs::OpenOptions::new().write(true).open(&recovery).unwrap();
        file.set_modified(UNIX_EPOCH).unwrap();
        drop(file);
        purge();
        assert!(!recovery.exists());

        snapshot(&buffer).unwrap();
        purge();
        assert!(recovery.exists());
    }

    #[test]
    fn restore_rejects_invalid_snapshots_and_accepts_python_format() {
        let _guard = ENV_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let _environment = TempEnv::new("invalid");
        let file = recovery_path(None);
        fs::create_dir_all(file.parent().unwrap()).unwrap();

        // Format produit par le Python historique (path vaut "None" pour un
        // buffer sans nom) : seuls `text` et sa présence importent.
        fs::write(
            &file,
            r#"{"path": "None", "text": "bonjour", "timestamp": 1.5}"#,
        )
        .unwrap();
        assert_eq!(restore(None).unwrap().as_deref(), Some("bonjour"));

        fs::write(&file, "not json").unwrap();
        let error = restore(None).unwrap_err();
        assert!(error.starts_with("Récupération invalide :"), "{error}");
        assert!(error.contains(file.to_string_lossy().as_ref()), "{error}");

        for invalid in [r#"{"path": "x"}"#, r#"{"text": 42}"#, "[]", "null"] {
            fs::write(&file, invalid).unwrap();
            let error = restore(None).unwrap_err();
            assert!(error.starts_with("Récupération invalide :"), "{error}");
        }

        clear(None);
        assert_eq!(restore(None).unwrap(), None);
    }

    #[test]
    fn crash_log_is_bounded_and_utf8_safe() {
        let _guard = ENV_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let environment = TempEnv::new("crash");
        let log_path = environment.home.join("crash.log");
        let year = chrono::Local::now().format("%Y").to_string();

        log_crash();
        let first = fs::read_to_string(&log_path).unwrap();
        assert!(first.contains(&year), "horodatage absent : {first:?}");
        assert!(first.len() > 100, "trace absente : {first:?}");

        log_crash();
        let second = fs::read_to_string(&log_path).unwrap();
        assert!(second.len() > first.len(), "le journal doit s'allonger");
        assert!(
            second.starts_with(&first),
            "l'ancien journal doit être conservé"
        );

        // Ancien contenu de 600 001 octets dont la coupure à 500 000 tombe au
        // milieu d'un « é » : la troncature doit rester un UTF-8 valide.
        let old = format!("{}a", "é".repeat(300_000));
        assert_eq!(old.len(), 600_001);
        fs::write(&log_path, &old).unwrap();
        log_crash();
        let bounded = fs::read_to_string(&log_path).unwrap();
        assert!(
            bounded.len() < 600_000,
            "journal non tronqué : {} octets",
            bounded.len()
        );
        assert!(bounded.contains(&year));
    }
}
