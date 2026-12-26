//! Menus déclaratifs et raccourcis représentables dans le terminal.
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Clone, Copy, Debug)]
pub struct MenuEntry {
    pub fr: &'static str,
    pub en: &'static str,
    pub key: &'static str,
    pub action: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct Menu {
    pub fr: &'static str,
    pub en: &'static str,
    pub entries: &'static [MenuEntry],
}

pub const MENUS: [Menu; 7] = [
    Menu {
        fr: "Fichier",
        en: "File",
        entries: &[
            MenuEntry {
                fr: "Nouveau",
                en: "New",
                key: "Ctrl+N",
                action: "new",
            },
            MenuEntry {
                fr: "Ouvrir…",
                en: "Open…",
                key: "Ctrl+O",
                action: "open",
            },
            MenuEntry {
                fr: "Récents",
                en: "Recent",
                key: "Ctrl+R",
                action: "recent",
            },
            MenuEntry {
                fr: "Enregistrer",
                en: "Save",
                key: "Ctrl+S",
                action: "save",
            },
            MenuEntry {
                fr: "Enregistrer sous…",
                en: "Save as…",
                key: "Alt+E",
                action: "save_as",
            },
            MenuEntry {
                fr: "Enregistrer tout",
                en: "Save all",
                key: "",
                action: "save_all",
            },
            MenuEntry {
                fr: "Fermer",
                en: "Close",
                key: "Alt+X",
                action: "close",
            },
            MenuEntry {
                fr: "Importer",
                en: "Import",
                key: "",
                action: "import",
            },
            MenuEntry {
                fr: "Exporter",
                en: "Export",
                key: "Ctrl+E",
                action: "export",
            },
            MenuEntry {
                fr: "Imprimer",
                en: "Print",
                key: "F10",
                action: "print",
            },
            MenuEntry {
                fr: "Quitter",
                en: "Quit",
                key: "Ctrl+X",
                action: "quit",
            },
        ],
    },
    Menu {
        fr: "Édition",
        en: "Edit",
        entries: &[
            MenuEntry {
                fr: "Annuler",
                en: "Undo",
                key: "Ctrl+U",
                action: "undo",
            },
            MenuEntry {
                fr: "Rétablir",
                en: "Redo",
                key: "Ctrl+Y",
                action: "redo",
            },
            MenuEntry {
                fr: "Couper",
                en: "Cut",
                key: "Ctrl+K",
                action: "cut",
            },
            MenuEntry {
                fr: "Copier",
                en: "Copy",
                key: "Ctrl+C",
                action: "copy",
            },
            MenuEntry {
                fr: "Coller",
                en: "Paste",
                key: "Ctrl+V",
                action: "paste",
            },
            MenuEntry {
                fr: "Tout sélectionner",
                en: "Select all",
                key: "Ctrl+A",
                action: "select_all",
            },
            MenuEntry {
                fr: "Indenter",
                en: "Indent",
                key: "",
                action: "indent",
            },
            MenuEntry {
                fr: "Désindenter",
                en: "Unindent",
                key: "",
                action: "unindent",
            },
            MenuEntry {
                fr: "Commenter",
                en: "Comment",
                key: "Alt+/",
                action: "comment",
            },
            MenuEntry {
                fr: "Insérer date",
                en: "Insert date",
                key: "F5",
                action: "date",
            },
            MenuEntry {
                fr: "Insérer lien",
                en: "Insert link",
                key: "Ctrl+L",
                action: "link",
            },
            MenuEntry {
                fr: "Insérer image",
                en: "Insert image",
                key: "Alt+I",
                action: "image",
            },
        ],
    },
    Menu {
        fr: "Recherche",
        en: "Search",
        entries: &[
            MenuEntry {
                fr: "Rechercher",
                en: "Find",
                key: "Ctrl+W",
                action: "find",
            },
            MenuEntry {
                fr: "Suivant",
                en: "Next",
                key: "Ctrl+D",
                action: "next",
            },
            MenuEntry {
                fr: "Précédent",
                en: "Previous",
                key: "Ctrl+B",
                action: "previous",
            },
            MenuEntry {
                fr: "Remplacer",
                en: "Replace",
                key: "Ctrl+\\",
                action: "replace",
            },
            MenuEntry {
                fr: "Atteindre ligne",
                en: "Go to line",
                key: "Ctrl+G",
                action: "goto",
            },
            MenuEntry {
                fr: "Aller au titre",
                en: "Go to heading",
                key: "F3",
                action: "heading",
            },
            MenuEntry {
                fr: "Multi-fichiers",
                en: "Find in files",
                key: "",
                action: "find_files",
            },
        ],
    },
    Menu {
        fr: "Article",
        en: "Article",
        entries: &[
            MenuEntry {
                fr: "Template",
                en: "Template",
                key: "Alt+T",
                action: "template",
            },
            MenuEntry {
                fr: "Front-matter",
                en: "Front matter",
                key: "Alt+F",
                action: "frontmatter",
            },
            MenuEntry {
                fr: "Sommaire",
                en: "Table of contents",
                key: "Alt+S",
                action: "toc",
            },
            MenuEntry {
                fr: "Renuméroter",
                en: "Renumber",
                key: "Alt+N",
                action: "renumber",
            },
            MenuEntry {
                fr: "Section H2",
                en: "H2 heading",
                key: "Alt+2",
                action: "h2",
            },
            MenuEntry {
                fr: "Section H3",
                en: "H3 heading",
                key: "Alt+3",
                action: "h3",
            },
            MenuEntry {
                fr: "Code",
                en: "Code",
                key: "Alt+C",
                action: "code",
            },
            MenuEntry {
                fr: "Citation",
                en: "Quote",
                key: "Alt+Q",
                action: "quote",
            },
            MenuEntry {
                fr: "Tableau",
                en: "Table",
                key: "Alt+M",
                action: "table",
            },
            MenuEntry {
                fr: "Légende image",
                en: "Image caption",
                key: "Alt+P",
                action: "caption",
            },
            MenuEntry {
                fr: "Vérifier Markdown",
                en: "Check Markdown",
                key: "Alt+V",
                action: "validate",
            },
        ],
    },
    Menu {
        fr: "Code",
        en: "Code",
        entries: &[
            MenuEntry {
                fr: "Basculer le mode Code",
                en: "Toggle Code mode",
                key: "Alt+G",
                action: "toggle_code_mode",
            },
            MenuEntry {
                fr: "Choisir le langage",
                en: "Choose language",
                key: "",
                action: "code_language",
            },
            MenuEntry {
                fr: "Nouveau fichier de code",
                en: "New code file",
                key: "",
                action: "new_code",
            },
            MenuEntry {
                fr: "Exécuter / Compiler",
                en: "Run / compile",
                key: "F4",
                action: "run_code",
            },
        ],
    },
    Menu {
        fr: "Outils",
        en: "Tools",
        entries: &[
            MenuEntry {
                fr: "Palette de commandes",
                en: "Command palette",
                key: "Ctrl+P",
                action: "palette",
            },
            MenuEntry {
                fr: "Aperçu HTML",
                en: "HTML preview",
                key: "F6",
                action: "preview",
            },
            MenuEntry {
                fr: "Statistiques",
                en: "Statistics",
                key: "F7",
                action: "stats",
            },
            MenuEntry {
                fr: "Orthographe",
                en: "Spelling",
                key: "F8",
                action: "spell",
            },
            MenuEntry {
                fr: "Langue",
                en: "Language",
                key: "Alt+L",
                action: "language",
            },
            MenuEntry {
                fr: "Langue de l’interface",
                en: "Interface language",
                key: "Alt+U",
                action: "ui_language",
            },
            MenuEntry {
                fr: "Autocomplétion",
                en: "Completion",
                key: "Alt+D",
                action: "completion",
            },
            MenuEntry {
                fr: "Mode focus",
                en: "Focus mode",
                key: "Alt+Z",
                action: "focus",
            },
            MenuEntry {
                fr: "Retour visuel",
                en: "Soft wrap",
                key: "Alt+W",
                action: "wrap",
            },
            MenuEntry {
                fr: "Numéros de ligne",
                en: "Line numbers",
                key: "Alt+#",
                action: "numbers",
            },
            MenuEntry {
                fr: "Arborescence",
                en: "File tree",
                key: "F9",
                action: "tree",
            },
            MenuEntry {
                fr: "Changer dossier",
                en: "Change directory",
                key: "",
                action: "workdir",
            },
            MenuEntry {
                fr: "Thèmes",
                en: "Themes",
                key: "Alt+Y",
                action: "themes",
            },
            MenuEntry {
                fr: "Préférences",
                en: "Preferences",
                key: "",
                action: "preferences",
            },
        ],
    },
    Menu {
        fr: "Aide",
        en: "Help",
        entries: &[
            MenuEntry {
                fr: "Manuel",
                en: "Manual",
                key: "F1",
                action: "help",
            },
            MenuEntry {
                fr: "Raccourcis",
                en: "Shortcuts",
                key: "Alt+H",
                action: "shortcuts",
            },
            MenuEntry {
                fr: "À propos",
                en: "About",
                key: "F12",
                action: "about",
            },
            MenuEntry {
                fr: "Diagnostics",
                en: "Diagnostics",
                key: "",
                action: "diagnostics",
            },
        ],
    },
];

/// Fusionne les raccourcis du keymap et refuse doublons et touches réservées.
pub fn bindings(path: &Path) -> Result<HashMap<String, String>, String> {
    let mut actions: HashMap<String, String> = HashMap::new();
    for menu in &MENUS {
        for entry in menu.entries {
            actions.insert(entry.action.to_string(), entry.key.to_string());
        }
    }
    if path.exists() {
        let raw = fs::read_to_string(path).map_err(|error| error.to_string())?;
        let custom: serde_json::Value = serde_json::from_str(&raw)
            .map_err(|error| format!("keymap.json invalide : {error}"))?;
        let object = custom.as_object().ok_or("keymap.json : objet attendu")?;
        for (action, key) in object {
            if !actions.contains_key(action) || !key.is_string() {
                return Err(format!("Action ou raccourci invalide : {action}"));
            }
            actions.insert(action.clone(), key.as_str().unwrap_or_default().to_string());
        }
    }
    let expression = regex::Regex::new(r"Ctrl\+[A-Z\\]|Alt\+[A-Za-z0-9/#]|F(?:[1-9]|1[0-2])")
        .expect("regex de raccourci valide");
    let mut result = HashMap::new();
    for (action, key) in actions {
        if key.is_empty() {
            continue;
        }
        if !expression.is_match(&key) {
            return Err(format!("Raccourci non supporté : {key}"));
        }
        if ["Ctrl+I", "Ctrl+H", "Ctrl+M", "Ctrl+J"].contains(&key.as_str()) {
            return Err(format!("Raccourci réservé au terminal : {key}"));
        }
        if result.contains_key(&key) {
            return Err(format!("Conflit de raccourci : {key}"));
        }
        result.insert(key, action);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_bindings_are_complete_and_unique() {
        let bindings = bindings(Path::new("/nonexistent-keymap.json")).unwrap();
        assert_eq!(bindings.get("Ctrl+S").map(String::as_str), Some("save"));
        assert!(!bindings.contains_key("Alt+B"));
    }

    #[test]
    fn custom_bindings_reject_conflicts_and_reserved_keys() {
        let directory = std::env::temp_dir().join(format!(
            "gunterdown-keymap-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join("keymap.json");
        fs::write(&path, r#"{"save":"Ctrl+X"}"#).unwrap();
        assert!(bindings(&path).unwrap_err().contains("Conflit"));
        fs::write(&path, r#"{"save":"Ctrl+I"}"#).unwrap();
        assert!(bindings(&path).unwrap_err().contains("réservé"));
        fs::write(&path, r#"{"save":"Alt+1"}"#).unwrap();
        assert_eq!(bindings(&path).unwrap()["Alt+1"], "save");
        fs::write(&path, r#"{"unknown":"Alt+1"}"#).unwrap();
        assert!(bindings(&path).is_err());
        let _ = fs::remove_dir_all(directory);
    }
}
