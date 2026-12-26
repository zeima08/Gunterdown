//! Modèles d'article, rendu sûr des scalaires YAML et outils de titres.
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use chrono::Local;
use regex::Regex;
use unicode_normalization::UnicodeNormalization;

const DEFAULT_TEMPLATE: &str = include_str!("../assets/data/templates/article.md");

/// Normalise un titre en ancre ASCII minuscule, séparée par des tirets.
pub fn slugify(value: &str) -> String {
    // NFKD puis suppression de tout caractère non ASCII, comme
    // `encode("ascii", "ignore")` en Python.
    let ascii: String = value.nfkd().filter(char::is_ascii).collect();
    let lowered = ascii.replace('\'', "").to_ascii_lowercase();
    let mut slug = String::with_capacity(lowered.len());
    let mut separator = false;
    for character in lowered.chars() {
        if character.is_ascii_lowercase() || character.is_ascii_digit() {
            if separator && !slug.is_empty() {
                slug.push('-');
            }
            separator = false;
            slug.push(character);
        } else {
            separator = true;
        }
    }
    if slug.is_empty() {
        "article".to_string()
    } else {
        slug
    }
}

fn json_string(value: &str) -> Result<String, String> {
    serde_json::to_string(value).map_err(|error| error.to_string())
}

/// Développe un chemin fourni comme `~` en tête, puis lit le modèle.
fn template_path(path: &Path) -> PathBuf {
    crate::config::expand_user(&path.to_string_lossy())
}

/// Développe un modèle ; les métadonnées sont des chaînes JSON valides en YAML.
pub fn render(
    title: &str,
    author: &str,
    lang: &str,
    tags: &str,
    summary: &str,
    path: Option<&Path>,
    minimal: bool,
) -> Result<String, String> {
    let mut source = match path {
        Some(path) => {
            let expanded = template_path(path);
            fs::read_to_string(&expanded)
                .map_err(|error| format!("{} : {error}", expanded.display()))?
        }
        None => DEFAULT_TEMPLATE.to_string(),
    };

    let date = Local::now().date_naive().format("%Y-%m-%d").to_string();
    let slug = slugify(title);
    let values = [
        ("TITLE", title),
        ("AUTHOR", author),
        ("LANG", lang),
        ("DATE", date.as_str()),
        ("SLUG", slug.as_str()),
        ("TAGS", tags),
        ("SUMMARY", summary),
    ];

    // 1. Scalaires JSON à l'intérieur de guillemets : `"{{TITLE}}"`.
    for (key, value) in values {
        let pattern = format!("\"{{{{{key}}}}}\"");
        let replacement = json_string(value)?;
        source = source.replace(&pattern, &replacement);
    }

    // 2. Champs YAML composites. La liste reproduit les séparateurs de
    //    `json.dumps(..., ensure_ascii=False)` : `["a", "b"]`.
    let tag_values: Vec<&str> = tags
        .split(',')
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
        .collect();
    let tags_yaml = if tag_values.is_empty() {
        "[]".to_string()
    } else {
        let mut parts = Vec::with_capacity(tag_values.len());
        for tag in tag_values {
            parts.push(json_string(tag)?);
        }
        format!("[{}]", parts.join(", "))
    };
    source = source.replace("{{TAGS_YAML}}", &tags_yaml);
    source = source.replace("{{SUMMARY_YAML}}", &json_string(summary)?);

    // 3. Placeholders bruts, dans le même ordre que le dictionnaire Python.
    for (key, value) in values {
        source = source.replace(&format!("{{{{{key}}}}}"), value);
    }

    if minimal {
        // Équivalent de `source[:source.find("\n---", 3) + 4]` : on conserve
        // le comportement même si le modèle ne contient pas de délimiteur.
        let end = match find_after_three_chars(&source, "\n---") {
            Some(index) => index + "\n---".len(),
            None => char_boundary(&source, 3),
        };
        let header = &source[..end];
        return Ok(format!("{header}\n\n# {title}\n\n> {summary}\n"));
    }
    Ok(source)
}

fn char_boundary(text: &str, chars: usize) -> usize {
    text.char_indices()
        .nth(chars)
        .map(|(index, _)| index)
        .unwrap_or(text.len())
}

fn find_after_three_chars(text: &str, needle: &str) -> Option<usize> {
    let start = text.char_indices().nth(3).map(|(index, _)| index)?;
    text[start..].find(needle).map(|offset| start + offset)
}

fn heading_level(kind: &str) -> Option<usize> {
    match kind {
        "h1" => Some(1),
        "h2" => Some(2),
        "h3" => Some(3),
        "h4" => Some(4),
        "h5" => Some(5),
        "h6" => Some(6),
        _ => None,
    }
}

/// Titres réels et ancres uniques, à l'exclusion du code et des métadonnées.
pub fn headings(text: &str) -> Vec<(usize, usize, String, String)> {
    let lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    let tokens = crate::markdown_parser::Parser::new().parse(&lines);
    let mut result = Vec::new();
    let mut used: HashMap<String, usize> = HashMap::new();
    for (row, items) in tokens.iter().enumerate() {
        for token in items {
            let Some(level) = heading_level(&token.kind) else {
                continue;
            };
            let Some(title) = token.payload.get("title").filter(|title| !title.is_empty()) else {
                continue;
            };
            let anchor = slugify(title);
            let index = used.get(&anchor).copied().unwrap_or(0);
            used.insert(anchor.clone(), index + 1);
            let unique = if index == 0 {
                anchor
            } else {
                format!("{anchor}-{index}")
            };
            result.push((row, level, title.clone(), unique));
            break;
        }
    }
    result
}

/// Construit un sommaire H1–H3, en omettant son propre titre.
pub fn toc(text: &str) -> String {
    headings(text)
        .into_iter()
        .filter(|(_, level, title, _)| {
            let lowered = title.to_lowercase();
            *level <= 3 && lowered != "sommaire" && lowered != "table of contents"
        })
        .map(|(_, level, title, anchor)| {
            format!(
                "{}- [{title}](#{anchor})",
                "  ".repeat(level.saturating_sub(2))
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Met à jour un sommaire balisé ou en ajoute un ; l'opération est idempotente.
pub fn update_toc(text: &str) -> String {
    const START: &str = "<!-- TOC -->";
    const END: &str = "<!-- /TOC -->";
    let block = format!("{START}\n{}\n{END}", toc(text));
    if let (Some(start), Some(end)) = (text.find(START), text.find(END)) {
        if start < end {
            return format!("{}{}{}", &text[..start], block, &text[end + END.len()..]);
        }
    }
    format!("{}\n\n## Sommaire\n\n{block}\n", text.trim_end())
}

fn atx_heading_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(r"^#{1,6}\s").expect("motif ATX valide"))
}

fn number_prefix_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(r"^\d+(?:\.\d+)*\.?\s+").expect("motif de numérotation valide"))
}

fn frontmatter_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(r"(?s)\A---\r?\n.*?\r?\n---(?:\r?\n|$)").expect("motif de front matter valide")
    })
}

/// Recalcule les numéros des titres ATX, sans toucher au code ni au front matter.
pub fn renumber(text: &str) -> String {
    let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    let mut counts = [0usize; 6];
    for (row, level, title, _) in headings(text) {
        if !atx_heading_regex().is_match(&lines[row]) {
            continue;
        }
        counts[level - 1] += 1;
        for count in counts.iter_mut().skip(level) {
            *count = 0;
        }
        let title = number_prefix_regex().replace(&title, "");
        let number = counts[..level]
            .iter()
            .filter(|count| **count != 0)
            .map(|count| count.to_string())
            .collect::<Vec<_>>()
            .join(".");
        lines[row] = format!("{} {number}. {title}", "#".repeat(level));
    }
    lines.join("\n")
}

/// Insère ou remplace le front matter sans altérer le corps de l'article.
pub fn frontmatter(text: &str, title: &str, author: &str, lang: &str) -> String {
    let rendered = render(title, author, lang, "", "", None, true)
        .expect("le modèle intégré ne peut pas échouer");
    let header_body = rendered
        .split_once("\n---")
        .map(|(header, _)| header)
        .unwrap_or(&rendered);
    let header = format!("{header_body}\n---\n");
    let body = frontmatter_regex().replace(text, "");
    format!("{header}\n{}", body.trim_start_matches('\n'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn unique_path(name: &str) -> PathBuf {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let serial = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "gunterdown-template-{}-{serial}-{name}",
            std::process::id()
        ))
    }

    #[test]
    fn slugify_matches_python_normalization() {
        assert_eq!(slugify("L'été à Paris !"), "lete-a-paris");
        assert_eq!(slugify("Été 2024 — Résumé"), "ete-2024-resume");
        assert_eq!(slugify(""), "article");
        assert_eq!(slugify("!!!"), "article");
        assert_eq!(slugify("Café Café"), "cafe-cafe");
    }

    #[test]
    fn render_escapes_yaml_and_replaces_all_placeholders() {
        let text = render(
            "Un \"titre\"\npiégé",
            "L’auteur",
            "fr",
            "écriture, Python",
            "une\nligne",
            None,
            false,
        )
        .unwrap();
        assert!(text.contains("title: \"Un \\\"titre\\\"\\npiégé\""));
        assert!(text.contains("author: \"L’auteur\""));
        assert!(text.contains("tags: [\"écriture\", \"Python\"]"));
        assert!(text.contains("summary: \"une\\nligne\""));
        assert!(text.contains("slug: \"un-titre-piege\""));
        assert!(!text.contains("{{"));

        let minimal = render("Titre", "", "fr", "", "", None, true).unwrap();
        assert!(!minimal.contains("## Introduction"));
        assert!(minimal.contains("\n\n# Titre\n\n> \n"));
        assert!(minimal.starts_with("---\ntitle: \"Titre\"\n"));

        let default = render("Titre", "Auteur", "fr", "a, b", "Résumé", None, false).unwrap();
        assert!(default.contains("## Introduction"));
        assert!(default.contains("date: \""));
    }

    #[test]
    fn render_reads_a_custom_file_and_reports_read_errors() {
        let path = unique_path("custom.md");
        fs::write(&path, "TITRE={{TITLE}}\nTAGS={{TAGS_YAML}}\n").unwrap();
        let rendered = render("Titre", "", "fr", "a,b", "", Some(&path), false).unwrap();
        fs::remove_file(&path).unwrap();
        assert_eq!(rendered, "TITRE=Titre\nTAGS=[\"a\", \"b\"]\n");

        let missing = unique_path("missing.md");
        let error = render("Titre", "", "fr", "", "", Some(&missing), false).unwrap_err();
        assert!(!error.is_empty());
    }

    #[test]
    fn headings_and_toc_exclude_code_frontmatter_and_comments() {
        let text = "---\ntitle: x\n---\n# Titre\n## Sommaire\n```\n## caché\n```\n<!--\n## commenté\n-->\n## Café\n## Café\n### Détail\n";
        let headings = headings(text);
        assert_eq!(
            headings.iter().map(|h| h.3.as_str()).collect::<Vec<_>>(),
            ["titre", "sommaire", "cafe", "cafe-1", "detail"]
        );
        assert_eq!(headings[0].1, 1);
        assert_eq!(
            toc(text),
            "- [Titre](#titre)\n- [Café](#cafe)\n- [Café](#cafe-1)\n  - [Détail](#detail)"
        );
    }

    #[test]
    fn update_toc_is_idempotent_and_marks_the_block() {
        let initial = render("Titre", "Auteur", "fr", "", "Résumé", None, false).unwrap();
        let updated = update_toc(&initial);
        assert!(updated.contains("<!-- TOC -->"));
        assert!(updated.contains("<!-- /TOC -->"));
        assert!(updated.contains("- [Introduction](#introduction)"));
        assert_eq!(update_toc(&updated), updated);
        assert!(crate::markdown_parser::validate(&updated).is_empty());

        let appended = update_toc("# Titre\n");
        assert!(appended.ends_with("<!-- /TOC -->\n"));
        assert!(appended.contains("## Sommaire"));
        assert_eq!(update_toc(&appended), appended);
    }

    #[test]
    fn renumber_updates_only_atx_headings() {
        let source = "# Title\n## One\n## Two\n```\n# hidden\n```";
        assert_eq!(
            renumber(source),
            "# 1. Title\n## 1.1. One\n## 1.2. Two\n```\n# hidden\n```"
        );
        assert_eq!(
            renumber("# 1. Title\n## 1.1. One\n## 1.2. Two"),
            "# 1. Title\n## 1.1. One\n## 1.2. Two"
        );
        // Un titre setext n'est pas renuméroté.
        assert_eq!(renumber("Titre\n====="), "Titre\n=====");
    }

    #[test]
    fn frontmatter_is_inserted_replaced_and_idempotent() {
        let fm = frontmatter("# Body", "New", "A", "fr");
        assert!(fm.ends_with("# Body"));
        assert!(fm.starts_with("---\ntitle: \"New\"\n"));
        assert_eq!(frontmatter(&fm, "New", "A", "fr"), fm);

        let replaced = frontmatter("---\ntitle: old\n---\n\n# Body", "New", "A", "fr");
        assert!(replaced.ends_with("\n\n# Body"));
        assert!(!replaced.contains("old"));
        assert_eq!(frontmatter(&replaced, "New", "A", "fr"), replaced);
        assert_eq!(frontmatter("# Body", "New", "A", "fr"), fm);
    }
}
