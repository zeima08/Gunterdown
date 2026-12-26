//! Coloration Markdown incrémentale et validation de base.
//!
//! Le parseur reproduit le modèle de l'implémentation Python : chaque ligne
//! reçoit des jetons dont les intervalles sont exprimés en caractères, et un
//! cache mémorise `(ligne, état avant, ligne suivante, état après, jetons)`.
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use regex::Regex;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: String,
    pub start: usize,
    pub end: usize,
    pub payload: HashMap<String, String>,
}

impl Token {
    fn new(kind: &str, start: usize, end: usize) -> Self {
        Self {
            kind: kind.to_string(),
            start,
            end,
            payload: HashMap::new(),
        }
    }
}

/// Entrée de cache : le contexte qui a produit les jetons et l'état résultant.
#[derive(Clone, Debug)]
pub struct CacheEntry {
    pub line: String,
    pub before: String,
    pub following: String,
    pub after: String,
    pub tokens: Vec<Token>,
}

/// Motifs compilés une seule fois pour tout le processus.
struct Patterns {
    fence: Regex,
    heading: Regex,
    setext_underline: Regex,
    horizontal_rule: Regex,
    quote: Regex,
    list: Regex,
    image: Regex,
    link: Regex,
    bold: Regex,
    italic: Regex,
    code: Regex,
    anchor_link: Regex,
}

fn patterns() -> &'static Patterns {
    static PATTERNS: OnceLock<Patterns> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        let compile = |pattern: &str| Regex::new(pattern).expect("motif Markdown valide");
        Patterns {
            fence: compile(r"^ {0,3}(`{3,}|~{3,})(.*)$"),
            heading: compile(r"^ {0,3}(#{1,6})\s+(.+?)(?:\s+#+)?\s*$"),
            setext_underline: compile(r"^ {0,3}(=+|-+)\s*$"),
            horizontal_rule: compile(r"^(?:\s*(?:\*\s*){3,}|\s*(?:-\s*){3,}|\s*(?:_\s*){3,})$"),
            quote: compile(r"^\s*>\s?"),
            list: compile(r"^\s*(?:[-+*]|\d+[.)])\s+"),
            image: compile(r"!\[[^\]]*\]\([^)]*\)"),
            link: compile(r"\[[^\]]+\]\([^)]*\)"),
            bold: compile(r"\*\*.+?\*\*|__.+?__"),
            // Les assertions de contexte (lookbehind/lookahead) sont
            // vérifiées à la main : la crate `regex` ne les accepte pas.
            italic: compile(r"\*[^*]+\*|_[^_]+_"),
            code: compile(r"`+[^`]+`+"),
            anchor_link: compile(r"\]\(#([^)]*)\)"),
        }
    })
}

/// Projette les bornes en octets d'un match vers des décalages en caractères.
fn byte_to_char_table(line: &str) -> Vec<usize> {
    let mut table = vec![0usize; line.len() + 1];
    let mut chars = 0usize;
    for (byte, _) in line.char_indices() {
        table[byte] = chars;
        chars += 1;
    }
    table[line.len()] = chars;
    table
}

fn char_count(line: &str) -> usize {
    line.chars().count()
}

/// Fermeture d'un bloc clôturé par un marqueur de fence (```` ``` ```` ou `~~~`).
fn closes_fence(line: &str, marker: &str) -> bool {
    let Some(symbol) = marker.chars().next() else {
        return false;
    };
    let needed = marker.chars().count();
    let mut rest = line;
    let mut spaces = 0;
    while spaces < 3 && rest.starts_with(' ') {
        rest = &rest[1..];
        spaces += 1;
    }
    let mut found = 0;
    for character in rest.chars() {
        if character == symbol {
            found += 1;
        } else {
            break;
        }
    }
    if found < needed {
        return false;
    }
    let remaining = &rest[symbol.len_utf8() * found..];
    remaining.chars().all(char::is_whitespace)
}

/// Parser incrémental avec réutilisation des jetons inchangés.
#[derive(Clone, Debug, Default)]
pub struct Parser {
    pub cache: Vec<CacheEntry>,
}

impl Parser {
    pub fn new() -> Self {
        Self::default()
    }

    /// Retourne les jetons de chaque ligne, en ne réparant que le nécessaire.
    pub fn parse(&mut self, lines: &[String]) -> Vec<Vec<Token>> {
        let mut state = String::new();
        let mut cache = Vec::with_capacity(lines.len());
        for (row, line) in lines.iter().enumerate() {
            let following = lines.get(row + 1).map(String::as_str).unwrap_or("");
            let before = state.clone();
            let cached = self.cache.get(row).filter(|entry| {
                entry.line == *line && entry.before == before && entry.following == following
            });
            let (tokens, after) = if let Some(entry) = cached {
                (entry.tokens.clone(), entry.after.clone())
            } else {
                self.parse_line(line, row, following, &state)
            };
            state = after.clone();
            cache.push(CacheEntry {
                line: line.clone(),
                before,
                following: following.to_string(),
                after,
                tokens,
            });
        }
        self.cache = cache;
        self.cache
            .iter()
            .map(|entry| entry.tokens.clone())
            .collect()
    }

    fn parse_line(
        &self,
        line: &str,
        row: usize,
        following: &str,
        state: &str,
    ) -> (Vec<Token>, String) {
        let full = |kind: &str, payload: HashMap<String, String>| {
            vec![Token {
                kind: kind.to_string(),
                start: 0,
                end: char_count(line),
                payload,
            }]
        };
        let empty = HashMap::new;

        if row == 0 && line.trim() == "---" {
            return (full("yaml_fm", empty()), "yaml".to_string());
        }
        if state == "yaml" {
            let next = if matches!(line.trim(), "---" | "...") {
                ""
            } else {
                "yaml"
            };
            return (full("yaml_fm", empty()), next.to_string());
        }
        if let Some(marker) = state.strip_prefix("fence:") {
            if closes_fence(line, marker) {
                return (full("code_block", empty()), String::new());
            }
            return (full("code_block", empty()), state.to_string());
        }
        if let Some(captures) = patterns().fence.captures(line) {
            let payload = HashMap::from([("lang".to_string(), captures[2].trim().to_string())]);
            let next = format!("fence:{}", &captures[1]);
            return (full("code_block", payload), next);
        }
        if state == "comment" {
            let next = if line.contains("-->") { "" } else { "comment" };
            return (full("comment", empty()), next.to_string());
        }
        if let Some(start) = line.find("<!--") {
            let next = if line[start..].contains("-->") {
                ""
            } else {
                "comment"
            };
            return (full("comment", empty()), next.to_string());
        }
        if let Some(captures) = patterns().heading.captures(line) {
            let level = captures[1].len();
            let payload = HashMap::from([("title".to_string(), captures[2].to_string())]);
            return (full(&format!("h{level}"), payload), String::new());
        }
        if !line.trim().is_empty() && patterns().setext_underline.is_match(following) {
            let kind = if following.contains('=') { "h1" } else { "h2" };
            let payload = HashMap::from([("title".to_string(), line.trim().to_string())]);
            return (full(kind, payload), String::new());
        }
        if patterns().horizontal_rule.is_match(line) {
            return (full("hr", empty()), String::new());
        }

        let mut tokens = Vec::new();
        if patterns().quote.is_match(line) {
            tokens.extend(full("quote", empty()));
        }
        if patterns().list.is_match(line) {
            tokens.extend(full("list", empty()));
        }
        if line.contains('|') {
            tokens.extend(full("table", empty()));
        }

        let table = byte_to_char_table(line);
        let to_chars = |start: usize, end: usize| (table[start], table[end]);

        for matched in patterns().image.find_iter(line) {
            let (start, end) = to_chars(matched.start(), matched.end());
            tokens.push(Token::new("image", start, end));
        }
        // `(?<!!)` : un lien ne doit pas commencer juste après un `!`.
        let mut search = 0usize;
        while search < line.len() {
            let Some(matched) = patterns().link.find_at(line, search) else {
                break;
            };
            let preceding = line[..matched.start()].chars().next_back();
            if preceding != Some('!') {
                let (start, end) = to_chars(matched.start(), matched.end());
                tokens.push(Token::new("link", start, end));
                search = matched.end();
            } else {
                search = next_char_boundary(line, matched.start());
            }
        }
        for matched in patterns().bold.find_iter(line) {
            let (start, end) = to_chars(matched.start(), matched.end());
            tokens.push(Token::new("bold", start, end));
        }
        // L'italique exige que le délimiteur ne fasse pas partie d'un
        // double délimiteur (`**`/`__`) : on reproduit les assertions Python.
        search = 0;
        while search < line.len() {
            let Some(matched) = patterns().italic.find_at(line, search) else {
                break;
            };
            let delimiter = line[matched.start()..].chars().next().unwrap_or('\0');
            let preceding = line[..matched.start()].chars().next_back();
            let following_char = line[matched.end()..].chars().next();
            let valid = preceding != Some(delimiter) && following_char != Some(delimiter);
            if valid {
                let (start, end) = to_chars(matched.start(), matched.end());
                tokens.push(Token::new("italic", start, end));
                search = matched.end();
            } else {
                search = next_char_boundary(line, matched.start());
            }
        }
        for matched in patterns().code.find_iter(line) {
            let (start, end) = to_chars(matched.start(), matched.end());
            tokens.push(Token::new("code", start, end));
        }
        (tokens, String::new())
    }
}

fn next_char_boundary(line: &str, byte: usize) -> usize {
    line[byte..]
        .chars()
        .next()
        .map(|c| byte + c.len_utf8())
        .unwrap_or(line.len())
}

/// Signale les blocs non fermés et les ancres de liens introuvables.
pub fn validate(text: &str) -> Vec<String> {
    let lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    let mut parser = Parser::new();
    parser.parse(&lines);
    let mut issues = Vec::new();
    if let Some(state) = parser.cache.last().map(|entry| entry.after.as_str()) {
        if !state.is_empty() {
            issues.push(format!("Bloc non fermé : {state}"));
        }
    }
    let targets: HashSet<String> = crate::template::headings(text)
        .into_iter()
        .map(|(_, _, _, anchor)| anchor)
        .collect();
    for (row, line) in lines.iter().enumerate() {
        let tokens = &parser.cache[row].tokens;
        if tokens
            .iter()
            .any(|token| matches!(token.kind.as_str(), "code_block" | "yaml_fm" | "comment"))
        {
            continue;
        }
        for captures in patterns().anchor_link.captures_iter(line) {
            let target = &captures[1];
            if !targets.contains(target) {
                issues.push(format!("Ligne {} : ancre absente #{target}", row + 1));
            }
        }
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<String> {
        text.split('\n').map(str::to_string).collect()
    }

    fn kinds(tokens: &[Token]) -> Vec<&str> {
        tokens.iter().map(|token| token.kind.as_str()).collect()
    }

    #[test]
    fn state_propagation_and_cache_are_incremental() {
        let mut parser = Parser::new();
        let mut source = vec![
            "# Article".to_string(),
            "```python".to_string(),
            "# code".to_string(),
            "```".to_string(),
            "## Section".to_string(),
        ];
        let first = parser.parse(&source);
        assert_eq!(first[2][0].kind, "code_block");
        assert_eq!(
            first[1][0].payload.get("lang").map(String::as_str),
            Some("python")
        );
        assert_eq!(first[0][0].kind, "h1");
        // Ligne inchangée : le cache est réutilisé (mêmes jetons et état).
        let second = parser.parse(&source);
        assert_eq!(second[2][0], first[2][0]);
        assert_eq!(parser.cache[1].after, "fence:```");
        assert_eq!(parser.cache[3].after, "");
        // Le cache est réellement consulté : une entrée modifiée est réémise.
        parser.cache[0].tokens[0].kind = "sentinel".to_string();
        let third = parser.parse(&source);
        assert_eq!(third[0][0].kind, "sentinel");
        // Changer l'ouverture de fence doit se propager jusqu'à la fin.
        source[1] = "ordinary text".to_string();
        let updated = parser.parse(&source);
        assert_eq!(updated[2][0].kind, "h1");
        assert_eq!(updated[4][0].kind, "code_block");
        assert!(!validate("```\nhello").is_empty());
    }

    #[test]
    fn blocks_inline_yaml_setext_and_anchors() {
        let text = "---\ntitle: x\n---\nTitle\n===\n\n## Café\n## Café\n> **bold** *em* `x` [link](url) ![image](x)\n- list\n| table |\n<!--\n## hidden\n-->";
        let headings = crate::template::headings(text);
        assert_eq!(
            headings.iter().map(|h| h.3.as_str()).collect::<Vec<_>>(),
            ["title", "cafe", "cafe-1"]
        );
        // Les titres HTML ne sont pas des titres Markdown.
        assert_eq!(headings[0].1, 1);

        let tokens = Parser::new().parse(&lines(text));
        let found: HashSet<&str> = tokens
            .iter()
            .flatten()
            .map(|token| token.kind.as_str())
            .collect();
        for expected in [
            "yaml_fm", "bold", "italic", "code", "image", "link", "table", "list", "quote",
            "comment",
        ] {
            assert!(found.contains(expected), "jeton manquant : {expected}");
        }
        assert!(validate(text).is_empty());
        assert!(validate("[x](#missing)")[0].contains("ancre absente"));
        assert!(validate("```\n[x](#missing)\n```").is_empty());
    }

    #[test]
    fn inline_offsets_are_in_characters_and_context_is_respected() {
        let tokens = Parser::new().parse(&["é *x* ![a](b) [l](u) **g**".to_string()]);
        let token_kinds = kinds(&tokens[0]);
        assert_eq!(token_kinds, ["image", "link", "bold", "italic"]);
        let italic = tokens[0]
            .iter()
            .find(|token| token.kind == "italic")
            .unwrap();
        assert_eq!((italic.start, italic.end), (2, 5));
        let image = tokens[0]
            .iter()
            .find(|token| token.kind == "image")
            .unwrap();
        assert_eq!((image.start, image.end), (6, 13));

        // Le lookbehind/lookahead de l'italique exclut les délimiteurs doublés.
        let tokens = Parser::new().parse(&["**bold** *em* __strong__ _it_".to_string()]);
        let token_kinds = kinds(&tokens[0]);
        assert_eq!(
            token_kinds.iter().filter(|kind| **kind == "bold").count(),
            2
        );
        assert_eq!(
            token_kinds.iter().filter(|kind| **kind == "italic").count(),
            2
        );

        // Un motif d'italique rejeté ne doit pas masquer un motif suivant.
        let tokens = Parser::new().parse(&["**a*b*".to_string()]);
        let italic = tokens[0]
            .iter()
            .find(|token| token.kind == "italic")
            .unwrap();
        assert_eq!((italic.start, italic.end), (3, 6));
    }

    #[test]
    fn headings_payload_setext_hr_and_validation_messages() {
        let tokens = Parser::new().parse(&[
            "### Titre ###".to_string(),
            "Sous-titre".to_string(),
            "======".to_string(),
            String::new(),
            "---".to_string(),
            "***".to_string(),
        ]);
        assert_eq!(tokens[0][0].kind, "h3");
        assert_eq!(
            tokens[0][0].payload.get("title").map(String::as_str),
            Some("Titre")
        );
        assert_eq!(tokens[1][0].kind, "h1");
        assert_eq!(
            tokens[1][0].payload.get("title").map(String::as_str),
            Some("Sous-titre")
        );
        assert!(tokens[2].is_empty());
        assert!(tokens[3].is_empty());
        assert_eq!(tokens[4][0].kind, "hr");
        assert_eq!(tokens[5][0].kind, "hr");

        assert_eq!(
            validate("<!--\nfin"),
            vec!["Bloc non fermé : comment".to_string()]
        );
        assert_eq!(
            validate("~~~~\ncode"),
            vec!["Bloc non fermé : fence:~~~~".to_string()]
        );
        assert_eq!(
            validate("---\ntitle: x"),
            vec!["Bloc non fermé : yaml".to_string()]
        );
        assert_eq!(
            validate("# Titre\n\n[x](#absent)\n[y](#titre)")[0],
            "Ligne 3 : ancre absente #absent"
        );
        // Les liens dans le code, le YAML et les commentaires sont ignorés.
        assert!(validate("---\n[x](#a)\n---\n<!--\n[x](#b)\n-->\n```\n[x](#c)\n```").is_empty());
    }

    #[test]
    fn fence_closers_need_enough_markers_and_language_is_trimmed() {
        let source = vec![
            "````   rust   ".to_string(),
            "```".to_string(),
            "````x".to_string(),
            "````".to_string(),
            "## after".to_string(),
        ];
        let mut parser = Parser::new();
        let tokens = parser.parse(&source);
        assert_eq!(
            tokens[0][0].payload.get("lang").map(String::as_str),
            Some("rust")
        );
        assert_eq!(tokens[1][0].kind, "code_block");
        assert_eq!(tokens[2][0].kind, "code_block");
        assert_eq!(parser.cache[1].after, "fence:````");
        assert_eq!(parser.cache[2].after, "fence:````");
        assert_eq!(parser.cache[3].after, "");
        assert_eq!(tokens[4][0].kind, "h2");
    }

    #[test]
    fn setext_headings_support_both_underlines() {
        let tokens = Parser::new().parse(&["Titre un".to_string(), "=====".to_string()]);
        assert_eq!(tokens[0][0].kind, "h1");
        assert_eq!(
            tokens[0][0].payload.get("title").map(String::as_str),
            Some("Titre un")
        );

        let tokens = Parser::new().parse(&["Titre deux".to_string(), "-----".to_string()]);
        assert_eq!(tokens[0][0].kind, "h2");
        assert_eq!(tokens[1][0].kind, "hr");
    }
}
