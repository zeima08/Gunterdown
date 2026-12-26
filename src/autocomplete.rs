//! Dictionnaires gzip validés et recherche de préfixes classée par fréquence.
//!
//! Portage de `gunterdown/autocomplete.py`. Les colonnes et positions sont des
//! indices de caractères, jamais des octets.
use std::collections::{HashMap, HashSet};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::sync::OnceLock;

use flate2::read::GzDecoder;
use regex::Regex;
use serde_json::Value;
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

use crate::detect_lang::{detect, has_french_accent, EN, FR, LANGUAGES};

/// Un candidat de complétion avec sa fréquence et ses catégories grammaticales.
#[derive(Clone, Debug)]
pub struct Entry {
    pub word: String,
    pub freq: i64,
    pub pos: Vec<String>,
    pub kind: String,
    pub language: String,
}

/// Charge uniquement les langues activées, puis effectue des recherches bornées.
pub struct Engine {
    pub entries: HashMap<String, Vec<Entry>>,
    pub warnings: Vec<String>,
    /// Mots repliés en minuscules, alignés sur `entries[langue]`.
    words: HashMap<String, Vec<String>>,
    /// Mot replié -> dernier index de `entries[langue]` (comme `dict(zip(...))`).
    lookup: HashMap<String, HashMap<String, usize>>,
    /// Forme repliée -> index des entrées, uniquement pour FR et EN.
    folded: HashMap<String, HashMap<String, Vec<usize>>>,
}

impl Engine {
    /// Ouvre un dossier de dictionnaires, ou les dictionnaires embarqués.
    ///
    /// Avec `directory = None`, `GUNTERDOWN_DICT_PATH` est consulté s'il est
    /// défini et non vide ; sinon les cinq dictionnaires embarqués sont lus.
    pub fn new(directory: Option<PathBuf>, disabled: &[String]) -> Result<Self, String> {
        let environment = env::var_os("GUNTERDOWN_DICT_PATH");
        Self::open(select_directory(directory, environment), disabled)
    }

    /// Variante sans dépendance à l'environnement, utilisée par les tests.
    fn open(directory: Option<PathBuf>, disabled: &[String]) -> Result<Self, String> {
        let mut engine = Self {
            entries: HashMap::new(),
            warnings: Vec::new(),
            words: HashMap::new(),
            lookup: HashMap::new(),
            folded: HashMap::new(),
        };
        for lang in LANGUAGES {
            if disabled.iter().any(|item| item.as_str() == lang) {
                continue;
            }
            let (bytes, label) = match &directory {
                Some(dir) => {
                    let path = dir.join(format!("{lang}.json.gz"));
                    if !path.exists() {
                        engine
                            .warnings
                            .push(format!("Dictionnaire absent : {lang}"));
                        continue;
                    }
                    let bytes = fs::read(&path).map_err(|error| {
                        format!("Dictionnaire corrompu {} : {error}", path.display())
                    })?;
                    (bytes, path.display().to_string())
                }
                None => (
                    embedded(lang).to_vec(),
                    format!("{lang}.json.gz (embarqué)"),
                ),
            };
            let root = decode_gzip_json(&bytes)
                .map_err(|error| format!("Dictionnaire corrompu {label} : {error}"))?;
            let entries = parse_entries(lang, root)
                .map_err(|error| format!("Dictionnaire corrompu {label} : {error}"))?;
            engine.add_language(lang, entries);
        }
        Ok(engine)
    }

    fn add_language(&mut self, lang: &str, entries: Vec<Entry>) {
        let mut keyed: Vec<(String, Entry)> = entries
            .into_iter()
            .map(|entry| (entry.word.to_lowercase(), entry))
            .collect();
        keyed.sort_by(|left, right| left.0.cmp(&right.0));
        let words: Vec<String> = keyed.iter().map(|(word, _)| word.clone()).collect();
        let entries: Vec<Entry> = keyed.into_iter().map(|(_, entry)| entry).collect();
        let lookup: HashMap<String, usize> = words
            .iter()
            .cloned()
            .enumerate()
            .map(|(index, word)| (word, index))
            .collect();
        if lang == "fr" || lang == "en" {
            let mut folded: HashMap<String, Vec<usize>> = HashMap::new();
            for (index, entry) in entries.iter().enumerate() {
                folded
                    .entry(Self::fold(&entry.word))
                    .or_default()
                    .push(index);
            }
            self.folded.insert(lang.to_string(), folded);
        }
        self.entries.insert(lang.to_string(), entries);
        self.words.insert(lang.to_string(), words);
        self.lookup.insert(lang.to_string(), lookup);
    }

    /// Retourne les mots fréquents commençant par `prefix`, sans le mot exact.
    pub fn suggest(&self, prefix: &str, lang: &str, limit: usize) -> Vec<Entry> {
        if prefix.is_empty() || limit == 0 {
            return Vec::new();
        }
        let (Some(entries), Some(words)) = (self.entries.get(lang), self.words.get(lang)) else {
            return Vec::new();
        };
        let key = prefix.to_lowercase().replace('’', "'");
        let lo = words.partition_point(|word| word.as_str() < key.as_str());
        let hi = match prefix_upper_bound(&key) {
            Some(upper) => words.partition_point(|word| word.as_str() < upper.as_str()),
            None => words.len(),
        };
        let mut candidates: Vec<&Entry> = (lo..hi)
            .filter(|&index| words[index].as_str() != key.as_str())
            .map(|index| &entries[index])
            .collect();
        candidates.sort_by(|left, right| {
            right
                .freq
                .cmp(&left.freq)
                .then_with(|| left.word.cmp(&right.word))
        });
        candidates.truncate(limit);
        candidates.into_iter().cloned().collect()
    }

    /// Replie les accents latins pour la recherche de corrections.
    pub fn fold(word: &str) -> String {
        word.to_lowercase()
            .replace('’', "'")
            .nfkd()
            .filter(|ch| !is_combining_mark(*ch))
            .collect()
    }

    /// Propose des accents et des fautes à une édition, en FR/EN uniquement.
    pub fn corrections(&self, word: &str, lang: &str, limit: usize) -> Vec<Entry> {
        let Some(folded) = self.folded.get(lang) else {
            return Vec::new();
        };
        let Some(entries) = self.entries.get(lang) else {
            return Vec::new();
        };
        if limit == 0 || !(3..=32).contains(&word.chars().count()) {
            return Vec::new();
        }
        if let Some(lookup) = self.lookup.get(lang) {
            if lookup.contains_key(&word.to_lowercase()) {
                return Vec::new();
            }
        }
        let key = Self::fold(word);
        let chars: Vec<char> = key.chars().collect();
        let mut splits: Vec<(String, String)> = Vec::with_capacity(chars.len() + 1);
        for index in 0..=chars.len() {
            splits.push((
                chars[..index].iter().collect(),
                chars[index..].iter().collect(),
            ));
        }
        let mut edits: HashSet<String> = HashSet::new();
        edits.insert(key.clone());
        const ALPHABET: &str = "abcdefghijklmnopqrstuvwxyz'-";
        for (head, tail) in &splits {
            let tail_chars: Vec<char> = tail.chars().collect();
            if !tail_chars.is_empty() {
                let mut deleted = head.clone();
                deleted.extend(&tail_chars[1..]);
                edits.insert(deleted);
            }
            if tail_chars.len() > 1 {
                let mut transposed = head.clone();
                transposed.push(tail_chars[1]);
                transposed.push(tail_chars[0]);
                transposed.extend(&tail_chars[2..]);
                edits.insert(transposed);
            }
            for replacement in ALPHABET.chars() {
                if !tail_chars.is_empty() {
                    let mut replaced = head.clone();
                    replaced.push(replacement);
                    replaced.extend(&tail_chars[1..]);
                    edits.insert(replaced);
                }
                let mut inserted = head.clone();
                inserted.push(replacement);
                inserted.push_str(tail);
                edits.insert(inserted);
            }
        }
        let mut candidates: HashMap<&str, usize> = HashMap::new();
        for edit in &edits {
            if let Some(indices) = folded.get(edit) {
                for &index in indices {
                    candidates.insert(entries[index].word.as_str(), index);
                }
            }
        }
        let mut ranked: Vec<(&Entry, bool)> = candidates
            .values()
            .map(|&index| {
                let entry = &entries[index];
                (entry, Self::fold(&entry.word) != key)
            })
            .collect();
        ranked.sort_by(|(left, left_diff), (right, right_diff)| {
            left_diff
                .cmp(right_diff)
                .then_with(|| right.freq.cmp(&left.freq))
                .then_with(|| left.word.cmp(&right.word))
        });
        ranked.truncate(limit);
        ranked
            .into_iter()
            .map(|(entry, _)| {
                let mut corrected = entry.clone();
                corrected.kind = "correction".to_string();
                corrected
            })
            .collect()
    }

    /// Résout la langue, le préfixe courant et les suggestions.
    pub fn complete(
        &self,
        text: &str,
        col: usize,
        paragraph: &str,
        fallback: &str,
        forced: &str,
        threshold: usize,
    ) -> (String, String, Vec<Entry>) {
        let mut lang = detect(paragraph, fallback, forced);
        let before_cursor: String = text.chars().take(col).collect();
        let prefix = trailing_word(&before_cursor);
        if prefix.is_empty() {
            return (lang, prefix, Vec::new());
        }
        // Le mot en cours prime sur un autre système d'écriture du paragraphe.
        if forced == "auto" {
            let token_lang = detect(&prefix, &lang, "auto");
            if prefix
                .chars()
                .any(|ch| matches!(ch as u32, 0xAC00..=0xD7AF))
            {
                lang = "ko".to_string();
            } else if prefix
                .chars()
                .any(|ch| matches!(ch as u32, 0x3040..=0x30FF))
            {
                lang = "ja".to_string();
            } else if prefix
                .chars()
                .any(|ch| matches!(ch as u32, 0x3400..=0x9FFF))
            {
                lang = token_lang;
            } else if lang != "fr" && lang != "en" {
                lang = if fallback == "fr" || fallback == "en" {
                    fallback.to_string()
                } else {
                    "fr".to_string()
                };
            }
        }
        if lang == "ja" || lang == "zh" || lang == "ko" {
            // Une sortie IME est déjà en Unicode ; on essaie les suffixes.
            let minimum = threshold.min(if lang == "zh" { 1 } else { 2 });
            let length = prefix.chars().count();
            if length < minimum {
                return (lang, prefix, Vec::new());
            }
            let first_start = length.saturating_sub(32);
            for start in first_start..=length - minimum {
                let suffix: String = prefix.chars().skip(start).collect();
                let suggestions = self.suggest(&suffix, &lang, 5);
                if !suggestions.is_empty() {
                    return (lang, suffix, suggestions);
                }
            }
            return (lang, prefix, Vec::new());
        }
        let length = prefix.chars().count();
        if length < threshold {
            return (lang, prefix, Vec::new());
        }
        let mut suggestions = self.suggest(&prefix, &lang, 5);
        // Un court texte latin ne distingue pas toujours FR de EN.
        let lowered = paragraph.to_lowercase();
        let tools = word_regex()
            .find_iter(&lowered)
            .filter(|found| {
                let word = found.as_str();
                FR.contains(&word) || EN.contains(&word)
            })
            .count();
        let uncertain = forced == "auto" && tools < 3 && !has_french_accent(paragraph);
        if uncertain {
            let other = if lang == "fr" { "en" } else { "fr" };
            let secondary = self.suggest(&prefix, other, 5);
            let mut merged: HashMap<String, Entry> = HashMap::new();
            for entry in suggestions.into_iter().chain(secondary) {
                let key = entry.word.to_lowercase();
                if merged
                    .get(&key)
                    .map_or(true, |existing| entry.freq > existing.freq)
                {
                    merged.insert(key, entry);
                }
            }
            suggestions = merged.into_values().collect();
            suggestions.sort_by(|left, right| {
                right
                    .freq
                    .cmp(&left.freq)
                    .then_with(|| left.word.cmp(&right.word))
            });
            suggestions.truncate(5);
        }
        let corrections = self.corrections(&prefix, &lang, 5);
        if !corrections.is_empty() {
            let keep = suggestions.len().min(3);
            let room = 5usize.saturating_sub(keep).max(2);
            let mut combined: Vec<Entry> = suggestions.into_iter().take(keep).collect();
            combined.extend(corrections.into_iter().take(room));
            suggestions = combined;
        }
        (lang, prefix, suggestions)
    }
}

/// Choisit le dossier réel : argument explicite, puis variable d'environnement.
fn select_directory(directory: Option<PathBuf>, environment: Option<OsString>) -> Option<PathBuf> {
    directory.or_else(|| {
        environment
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    })
}

/// Dictionnaires embarqués à la compilation.
fn embedded(lang: &str) -> &'static [u8] {
    match lang {
        "fr" => include_bytes!("../assets/data/dicts/fr.json.gz"),
        "en" => include_bytes!("../assets/data/dicts/en.json.gz"),
        "ja" => include_bytes!("../assets/data/dicts/ja.json.gz"),
        "zh" => include_bytes!("../assets/data/dicts/zh.json.gz"),
        "ko" => include_bytes!("../assets/data/dicts/ko.json.gz"),
        _ => &[],
    }
}

fn decode_gzip_json(bytes: &[u8]) -> Result<Value, String> {
    let mut decoder = GzDecoder::new(bytes);
    let mut json = String::new();
    decoder
        .read_to_string(&mut json)
        .map_err(|error| error.to_string())?;
    serde_json::from_str(&json).map_err(|error| error.to_string())
}

/// Valide les entrées exactement comme la version Python.
fn parse_entries(lang: &str, root: Value) -> Result<Vec<Entry>, String> {
    let raw = match root {
        Value::Array(items) => items,
        _ => return Err("liste attendue".to_string()),
    };
    let mut entries = Vec::with_capacity(raw.len());
    for item in raw {
        let object = item
            .as_object()
            .ok_or_else(|| "entrée invalide".to_string())?;
        let word = object
            .get("word")
            .and_then(Value::as_str)
            .filter(|word| !word.is_empty())
            .ok_or_else(|| "entrée invalide".to_string())?;
        let freq = object
            .get("freq")
            .and_then(Value::as_i64)
            .filter(|freq| *freq >= 0)
            .ok_or_else(|| "entrée invalide".to_string())?;
        let pos = match object.get("pos") {
            None => Vec::new(),
            Some(Value::Array(values)) => values
                .iter()
                .map(|value| {
                    value
                        .as_str()
                        .map(str::to_string)
                        .ok_or_else(|| "entrée invalide".to_string())
                })
                .collect::<Result<Vec<String>, String>>()?,
            Some(_) => return Err("entrée invalide".to_string()),
        };
        entries.push(Entry {
            word: word.to_string(),
            freq,
            pos,
            kind: "completion".to_string(),
            language: lang.to_string(),
        });
    }
    Ok(entries)
}

fn word_regex() -> &'static Regex {
    static WORDS: OnceLock<Regex> = OnceLock::new();
    WORDS.get_or_init(|| Regex::new(r"[^\W\d_]+").expect("regex des mots valide"))
}

/// Mot final du texte, tel que `re.search(r"[^\W\d_]+(?:['’][^\W\d_]+)*$", text)`.
fn trailing_word(text: &str) -> String {
    // En Python, `$` accepte aussi la position juste avant un saut de ligne final.
    let text = text.strip_suffix('\n').unwrap_or(text);
    static TRAILING: OnceLock<Regex> = OnceLock::new();
    let regex = TRAILING.get_or_init(|| {
        Regex::new(r"[^\W\d_]+(?:['’][^\W\d_]+)*$").expect("regex du mot final valide")
    });
    regex
        .find(text)
        .map(|found| found.as_str().to_string())
        .unwrap_or_default()
}

/// Successeur lexicographique exclusif, en sautant les paires de substitution.
fn prefix_upper_bound(key: &str) -> Option<String> {
    let mut chars: Vec<char> = key.chars().collect();
    while chars.last().copied() == Some('\u{10FFFF}') {
        chars.pop();
    }
    let last = chars.pop()?;
    let mut code = last as u32 + 1;
    if (0xD800..=0xDFFF).contains(&code) {
        code = 0xE000;
    }
    let next = char::from_u32(code)?;
    let mut upper: String = chars.into_iter().collect();
    upper.push(next);
    Some(upper)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use std::path::Path;
    use std::sync::atomic::{AtomicU64, Ordering};

    use flate2::write::GzEncoder;
    use flate2::Compression;
    use serde_json::json;

    static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let unique = TEMP_COUNTER.fetch_add(1, Ordering::SeqCst);
            let path = env::temp_dir().join(format!(
                "gunterdown-autocomplete-test-{}-{}",
                std::process::id(),
                unique
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("création du dossier temporaire");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn write_value(dir: &Path, lang: &str, value: &Value) {
        let file = File::create(dir.join(format!("{lang}.json.gz"))).expect("création du gzip");
        let mut encoder = GzEncoder::new(file, Compression::default());
        encoder
            .write_all(
                serde_json::to_string(value)
                    .expect("sérialisation JSON")
                    .as_bytes(),
            )
            .expect("écriture du JSON");
        encoder.finish().expect("finalisation du gzip");
    }

    fn write_rows(dir: &Path, lang: &str, rows: &[(&str, i64)]) {
        let value = Value::Array(
            rows.iter()
                .map(|(word, freq)| json!({"word": word, "freq": freq, "pos": []}))
                .collect(),
        );
        write_value(dir, lang, &value);
    }

    fn write_raw(dir: &Path, lang: &str, bytes: &[u8]) {
        fs::write(dir.join(format!("{lang}.json.gz")), bytes).expect("écriture brute");
    }

    /// Petit corpus contrôlé couvrant les cinq langues.
    fn fixture() -> (TempDir, Engine) {
        let dir = TempDir::new();
        write_rows(
            dir.path(),
            "fr",
            &[
                ("bonjour", 100),
                ("bonsoir", 80),
                ("bon", 50),
                ("bonjourno", 5),
                ("aujourd'hui", 200),
                ("développement", 100),
                ("developpementx", 100_000),
            ],
        );
        write_rows(
            dir.path(),
            "en",
            &[("hello", 100), ("help", 80), ("hell", 60), ("world", 90)],
        );
        write_rows(dir.path(), "ja", &[("こんにちは", 100), ("こん", 5)]);
        write_rows(dir.path(), "zh", &[("你好", 100), ("你", 50)]);
        write_rows(dir.path(), "ko", &[("안녕하세요", 100), ("안녕", 50)]);
        let engine = Engine::open(Some(dir.path().to_path_buf()), &[]).expect("chargement");
        (dir, engine)
    }

    fn load_error(directory: PathBuf, disabled: &[String]) -> String {
        match Engine::open(Some(directory), disabled) {
            Ok(_) => panic!("le chargement aurait dû échouer"),
            Err(error) => error,
        }
    }

    fn words(entries: &[Entry]) -> Vec<&str> {
        entries.iter().map(|entry| entry.word.as_str()).collect()
    }

    #[test]
    fn suggest_orders_by_frequency_and_excludes_the_exact_word() {
        let (_dir, engine) = fixture();
        assert_eq!(
            words(&engine.suggest("bon", "fr", 5)),
            vec!["bonjour", "bonsoir", "bonjourno"]
        );
        assert_eq!(
            words(&engine.suggest("bon", "fr", 2)),
            vec!["bonjour", "bonsoir"]
        );
        assert_eq!(
            words(&engine.suggest("bonjour", "fr", 5)),
            vec!["bonjourno"]
        );
        assert_eq!(words(&engine.suggest("BON", "fr", 1)), vec!["bonjour"]);
        assert_eq!(
            words(&engine.suggest("aujourd’h", "fr", 5)),
            vec!["aujourd'hui"]
        );
        assert!(engine.suggest("", "fr", 5).is_empty());
        assert!(engine.suggest("zzz", "fr", 5).is_empty());
        assert!(engine.suggest("bon", "xx", 5).is_empty());
        assert!(engine.suggest("bon", "fr", 0).is_empty());
        // Les suggestions sont des copies des entrées du corpus.
        assert_eq!(engine.suggest("bon", "fr", 1)[0].language, "fr");
    }

    #[test]
    fn disabled_languages_are_not_loaded_or_suggested() {
        let dir = TempDir::new();
        write_rows(dir.path(), "fr", &[("bonjour", 100)]);
        write_rows(dir.path(), "en", &[("hello", 100)]);
        write_rows(dir.path(), "zh", &[("你好", 100)]);
        let disabled = vec!["ja".to_string(), "ko".to_string()];
        let engine = Engine::open(Some(dir.path().to_path_buf()), &disabled).expect("chargement");
        assert!(engine.warnings.is_empty());
        assert_eq!(engine.entries.len(), 3);
        assert!(!engine.entries.contains_key("ja"));
        assert!(!engine.entries.contains_key("ko"));
        assert!(engine.suggest("こん", "ja", 5).is_empty());
        assert!(engine.suggest("안녕", "ko", 5).is_empty());
        // La langue absente mais désactivée ne produit pas d'avertissement.
        assert_eq!(
            engine.entries.keys().cloned().collect::<HashSet<_>>().len(),
            3
        );
    }

    #[test]
    fn absent_dictionaries_only_produce_warnings() {
        let dir = TempDir::new();
        let engine = Engine::open(Some(dir.path().to_path_buf()), &[]).expect("chargement");
        assert_eq!(
            engine.warnings,
            vec![
                "Dictionnaire absent : fr",
                "Dictionnaire absent : en",
                "Dictionnaire absent : ja",
                "Dictionnaire absent : zh",
                "Dictionnaire absent : ko",
            ]
        );
        assert!(engine.entries.is_empty());
        assert!(engine.suggest("bon", "fr", 5).is_empty());
    }

    #[test]
    fn corrections_cover_typos_accents_known_words_and_languages() {
        let (_dir, engine) = fixture();
        for typo in ["bonjor", "bonjjour", "bnojour", "bonjoru"] {
            let result = engine.corrections(typo, "fr", 5);
            assert!(result.iter().any(|entry| entry.word == "bonjour"), "{typo}");
            assert!(result.iter().all(|entry| entry.kind == "correction"));
        }
        // Une correspondance exacte après repli des accents est prioritaire,
        // même si un autre candidat est plus fréquent.
        let accented = engine.corrections("developpement", "fr", 5);
        assert_eq!(
            accented.first().map(|entry| entry.word.as_str()),
            Some("développement")
        );
        assert!(accented.iter().all(|entry| entry.kind == "correction"));
        assert!(engine.corrections("bonjour", "fr", 5).is_empty());
        assert!(engine.corrections(&"x".repeat(100), "fr", 5).is_empty());
        assert!(engine.corrections("ab", "fr", 5).is_empty());
        assert!(engine.corrections("日本語", "ja", 5).is_empty());
        assert!(engine.corrections("hello", "missing", 5).is_empty());
        assert!(engine
            .corrections("helllo", "en", 5)
            .iter()
            .any(|entry| entry.word == "hello"));
        assert_eq!(engine.corrections("helllo", "en", 1).len(), 1);
    }

    #[test]
    fn complete_checks_cjk_minimums_and_suffixes() {
        let (_dir, engine) = fixture();
        // JA : minimum 2 caractères.
        assert!(engine.complete("こ", 1, "", "ja", "ja", 3).2.is_empty());
        let (lang, prefix, suggestions) = engine.complete("こん", 2, "", "ja", "ja", 3);
        assert_eq!((lang.as_str(), prefix.as_str()), ("ja", "こん"));
        assert_eq!(words(&suggestions), vec!["こんにちは"]);
        // ZH : minimum 1 caractère.
        let (lang, prefix, suggestions) = engine.complete("你", 1, "", "zh", "zh", 3);
        assert_eq!((lang.as_str(), prefix.as_str()), ("zh", "你"));
        assert_eq!(words(&suggestions), vec!["你好"]);
        // KO : minimum 2 caractères.
        assert!(engine.complete("안", 1, "", "ko", "ko", 3).2.is_empty());
        let (lang, prefix, suggestions) = engine.complete("안녕", 2, "", "ko", "ko", 3);
        assert_eq!((lang.as_str(), prefix.as_str()), ("ko", "안녕"));
        assert_eq!(words(&suggestions), vec!["안녕하세요"]);
        // Le suffixe est cherché jusqu'à 32 caractères en arrière.
        let (lang, prefix, suggestions) = engine.complete("xxこん", 4, "", "ja", "ja", 3);
        assert_eq!((lang.as_str(), prefix.as_str()), ("ja", "こん"));
        assert_eq!(words(&suggestions), vec!["こんにちは"]);
        // En automatique, le système d'écriture du mot en cours prime.
        let (lang, prefix, suggestions) = engine.complete("こん", 2, "", "fr", "auto", 3);
        assert_eq!((lang.as_str(), prefix.as_str()), ("ja", "こん"));
        assert_eq!(words(&suggestions), vec!["こんにちは"]);
    }

    #[test]
    fn complete_merges_fr_en_when_uncertain_and_respects_thresholds() {
        let (_dir, engine) = fixture();
        let (lang, prefix, suggestions) = engine.complete("hel", 3, "", "fr", "auto", 3);
        assert_eq!((lang.as_str(), prefix.as_str()), ("fr", "hel"));
        assert_eq!(words(&suggestions), vec!["hello", "help", "hell"]);
        let (lang, prefix, suggestions) = engine.complete("BON", 3, "Bonjour", "fr", "auto", 3);
        assert_eq!(
            (lang.as_str(), prefix.as_str(), suggestions[0].word.as_str()),
            ("fr", "BON", "bonjour")
        );
        // En dessous du seuil, aucune suggestion.
        assert!(engine.complete("bo", 2, "", "fr", "auto", 3).2.is_empty());
        // Un mot accentué du paragraphe lève l'incertitude FR/EN.
        let (_, _, suggestions) = engine.complete("hel", 3, "café", "fr", "auto", 3);
        assert!(suggestions.is_empty());
        let (_, prefix, suggestions) = engine.complete("helllo", 6, "", "en", "en", 3);
        assert_eq!(prefix, "helllo");
        assert!(suggestions
            .iter()
            .any(|entry| entry.word == "hello" && entry.kind == "correction"));
        assert!(suggestions.len() <= 5);
        let (_, _, suggestions) = engine.complete("bonjor", 6, "", "fr", "auto", 3);
        assert!(suggestions.iter().any(|entry| entry.word == "bonjour"));
        // `col` est un nombre de caractères, pas d'octets.
        let (lang, prefix, suggestions) = engine.complete("éこん", 3, "", "fr", "auto", 3);
        assert_eq!((lang.as_str(), prefix.as_str()), ("ja", "こん"));
        assert_eq!(words(&suggestions), vec!["こんにちは"]);
        // Comme le `$` de Python, un unique saut de ligne final est ignoré.
        let (lang, prefix, suggestions) = engine.complete("bonj\n", 5, "", "fr", "auto", 3);
        assert_eq!((lang.as_str(), prefix.as_str()), ("fr", "bonj"));
        assert_eq!(suggestions[0].word, "bonjour");
        assert!(engine
            .complete("bonj\n\n", 6, "", "fr", "auto", 3)
            .2
            .is_empty());
    }

    #[test]
    fn corrupt_dictionaries_are_reported_as_errors() {
        let dir = TempDir::new();
        write_raw(dir.path(), "fr", b"invalid gzip");
        let error = load_error(dir.path().to_path_buf(), &[]);
        assert!(error.contains("corrompu"), "{error}");
        assert!(error.contains("fr.json.gz"), "{error}");

        let malformed = vec![
            json!({}),
            json!([{"word": "x", "freq": "bad"}]),
            json!([{"word": "x", "freq": 1, "pos": [3]}]),
            json!([{"word": "", "freq": 1}]),
            json!([{"word": "x", "freq": -1}]),
            json!([{"word": "x", "freq": 1.5}]),
            json!(["x"]),
        ];
        for value in malformed {
            write_value(dir.path(), "fr", &value);
            let error = load_error(dir.path().to_path_buf(), &[]);
            assert!(error.contains("corrompu"), "{value}: {error}");
        }

        // Gzip valide mais contenu non JSON / non UTF-8.
        let file = File::create(dir.path().join("fr.json.gz")).expect("création");
        let mut encoder = GzEncoder::new(file, Compression::default());
        encoder.write_all(b"pas du json").expect("écriture");
        encoder.finish().expect("finalisation");
        let error = load_error(dir.path().to_path_buf(), &[]);
        assert!(error.contains("corrompu"), "{error}");
    }

    #[test]
    fn directory_resolution_prefers_explicit_path_then_nonempty_environment() {
        let explicit = PathBuf::from("/explicit");
        let from_env = PathBuf::from("/environnement");
        assert_eq!(
            select_directory(Some(explicit.clone()), None),
            Some(explicit.clone())
        );
        assert_eq!(
            select_directory(Some(explicit.clone()), Some(OsString::from("/autre"))),
            Some(explicit)
        );
        assert_eq!(
            select_directory(None, Some(OsString::from("/environnement"))),
            Some(from_env)
        );
        assert_eq!(select_directory(None, Some(OsString::new())), None);
        assert_eq!(select_directory(None, None), None);
    }

    #[test]
    fn embedded_dictionaries_are_loaded_when_no_directory_is_given() {
        // `open(None, ...)` évite toute mutation de l'environnement global.
        let engine = Engine::open(None, &[]).expect("chargement des dictionnaires embarqués");
        assert_eq!(engine.warnings.len(), 0);
        assert_eq!(engine.entries.len(), LANGUAGES.len());
        for lang in LANGUAGES {
            let count = engine.entries.get(lang).map_or(0, Vec::len);
            assert!(count > 30_000, "{lang}: {count}");
        }
        assert!(engine
            .suggest("bonj", "fr", 5)
            .iter()
            .any(|entry| entry.word == "bonjour"));
        assert!(engine
            .suggest("aujourd’h", "fr", 5)
            .iter()
            .any(|entry| entry.word == "aujourd'hui"));
        assert!(engine
            .suggest("hel", "en", 5)
            .iter()
            .any(|entry| entry.word == "hello"));
        assert!(!engine.suggest("こん", "ja", 5).is_empty());
        assert!(!engine.suggest("你", "zh", 5).is_empty());
        assert!(!engine.suggest("안녕", "ko", 5).is_empty());
        assert!(engine
            .suggest("bonjour", "fr", 5)
            .iter()
            .all(|entry| entry.word != "bonjour"));
        for typo in ["bonjor", "bonjjour", "bnojour", "bonjoru"] {
            assert!(engine
                .corrections(typo, "fr", 5)
                .iter()
                .any(|entry| entry.word == "bonjour"));
        }
        assert!(engine.corrections("bonjour", "fr", 5).is_empty());
        assert!(engine
            .corrections("helllo", "en", 5)
            .iter()
            .any(|entry| entry.word == "hello"));
        assert!(engine
            .corrections("developpement", "fr", 5)
            .iter()
            .any(|entry| entry.word == "développement"));
    }
}
