//! Coloration syntaxique lexicale pour le mode code.
//!
//! Le module ne vise pas un parseur complet : chaque langage dispose d'un
//! scanner volontairement simple qui produit des jetons contigus, triés et
//! exprimés en décalages de caractères (jamais en octets). Les états
//! multi-lignes nécessaires (commentaires `/* */`, chaînes triples Python,
//! gabarits JavaScript, chaînes brutes Rust) sont portés d'une ligne à l'autre.

use std::collections::HashMap;
use std::path::Path;

use crate::markdown_parser::{Parser, Token};

/// Langages reconnus par le mode code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Rust,
    Python,
    C,
    Cpp,
    JavaScript,
    TypeScript,
    Shell,
    Go,
    Java,
    CSharp,
    Ruby,
    Php,
    Lua,
    Sql,
    Kotlin,
    Swift,
    Html,
    Css,
    Json,
    Yaml,
    Toml,
    Markdown,
}

impl Language {
    /// Langages proposés dans le mode code (sans Markdown).
    pub const CODE_LANGUAGES: [Language; 21] = [
        Language::Rust,
        Language::Python,
        Language::C,
        Language::Cpp,
        Language::JavaScript,
        Language::TypeScript,
        Language::Shell,
        Language::Go,
        Language::Java,
        Language::CSharp,
        Language::Ruby,
        Language::Php,
        Language::Lua,
        Language::Sql,
        Language::Kotlin,
        Language::Swift,
        Language::Html,
        Language::Css,
        Language::Json,
        Language::Yaml,
        Language::Toml,
    ];

    /// Tous les langages, Markdown compris.
    pub const ALL: [Language; 22] = [
        Language::Rust,
        Language::Python,
        Language::C,
        Language::Cpp,
        Language::JavaScript,
        Language::TypeScript,
        Language::Shell,
        Language::Go,
        Language::Java,
        Language::CSharp,
        Language::Ruby,
        Language::Php,
        Language::Lua,
        Language::Sql,
        Language::Kotlin,
        Language::Swift,
        Language::Html,
        Language::Css,
        Language::Json,
        Language::Yaml,
        Language::Toml,
        Language::Markdown,
    ];

    /// Reconnaît un nom de langage ou un alias, sans tenir compte de la casse.
    pub fn from_name(name: &str) -> Option<Language> {
        match name.trim().to_ascii_lowercase().as_str() {
            "rs" | "rust" => Some(Language::Rust),
            "py" | "python" => Some(Language::Python),
            "c" => Some(Language::C),
            "cc" | "cpp" | "c++" | "cxx" => Some(Language::Cpp),
            "js" | "javascript" => Some(Language::JavaScript),
            "ts" | "typescript" => Some(Language::TypeScript),
            "sh" | "bash" | "shell" | "zsh" | "fish" => Some(Language::Shell),
            "go" | "golang" => Some(Language::Go),
            "java" => Some(Language::Java),
            "cs" | "c#" | "csharp" => Some(Language::CSharp),
            "rb" | "ruby" => Some(Language::Ruby),
            "php" => Some(Language::Php),
            "lua" => Some(Language::Lua),
            "sql" => Some(Language::Sql),
            "kt" | "kts" | "kotlin" => Some(Language::Kotlin),
            "swift" => Some(Language::Swift),
            "html" | "htm" => Some(Language::Html),
            "css" | "scss" | "less" => Some(Language::Css),
            "json" => Some(Language::Json),
            "yaml" | "yml" => Some(Language::Yaml),
            "toml" => Some(Language::Toml),
            "md" | "markdown" => Some(Language::Markdown),
            _ => None,
        }
    }

    /// Déduit le langage de l'extension d'un chemin.
    pub fn from_path(path: &Path) -> Option<Language> {
        let extension = path.extension()?.to_str()?.to_ascii_lowercase();
        match extension.as_str() {
            "rs" => Some(Language::Rust),
            "py" => Some(Language::Python),
            "c" | "h" => Some(Language::C),
            "cc" | "cpp" | "cxx" | "hpp" | "hh" => Some(Language::Cpp),
            "js" | "mjs" | "cjs" | "jsx" => Some(Language::JavaScript),
            "ts" | "tsx" => Some(Language::TypeScript),
            "sh" | "bash" | "zsh" | "fish" => Some(Language::Shell),
            "go" => Some(Language::Go),
            "java" => Some(Language::Java),
            "cs" => Some(Language::CSharp),
            "rb" => Some(Language::Ruby),
            "php" => Some(Language::Php),
            "lua" => Some(Language::Lua),
            "sql" => Some(Language::Sql),
            "kt" | "kts" => Some(Language::Kotlin),
            "swift" => Some(Language::Swift),
            "html" | "htm" => Some(Language::Html),
            "css" | "scss" | "less" => Some(Language::Css),
            "json" => Some(Language::Json),
            "yaml" | "yml" => Some(Language::Yaml),
            "toml" => Some(Language::Toml),
            "md" | "markdown" => Some(Language::Markdown),
            _ => None,
        }
    }

    /// Nom canonique, utilisé par la configuration et la ligne de statut.
    pub fn name(self) -> &'static str {
        match self {
            Language::Rust => "rust",
            Language::Python => "python",
            Language::C => "c",
            Language::Cpp => "cpp",
            Language::JavaScript => "javascript",
            Language::TypeScript => "typescript",
            Language::Shell => "shell",
            Language::Go => "go",
            Language::Java => "java",
            Language::CSharp => "csharp",
            Language::Ruby => "ruby",
            Language::Php => "php",
            Language::Lua => "lua",
            Language::Sql => "sql",
            Language::Kotlin => "kotlin",
            Language::Swift => "swift",
            Language::Html => "html",
            Language::Css => "css",
            Language::Json => "json",
            Language::Yaml => "yaml",
            Language::Toml => "toml",
            Language::Markdown => "markdown",
        }
    }

    /// Libellé lisible pour l'interface.
    pub fn label(self) -> &'static str {
        match self {
            Language::Rust => "Rust",
            Language::Python => "Python",
            Language::C => "C",
            Language::Cpp => "C++",
            Language::JavaScript => "JavaScript",
            Language::TypeScript => "TypeScript",
            Language::Shell => "Shell",
            Language::Go => "Go",
            Language::Java => "Java",
            Language::CSharp => "C#",
            Language::Ruby => "Ruby",
            Language::Php => "PHP",
            Language::Lua => "Lua",
            Language::Sql => "SQL",
            Language::Kotlin => "Kotlin",
            Language::Swift => "Swift",
            Language::Html => "HTML",
            Language::Css => "CSS",
            Language::Json => "JSON",
            Language::Yaml => "YAML",
            Language::Toml => "TOML",
            Language::Markdown => "Markdown",
        }
    }

    pub fn is_markdown(self) -> bool {
        self == Language::Markdown
    }
}

/// Extensions affichées dans l'arborescence en plus des dossiers.
const CODE_OR_TEXT_EXTENSIONS: &[&str] = &[
    "md", "markdown", "txt", "rs", "py", "c", "h", "cc", "cpp", "cxx", "hpp", "hh", "js", "mjs",
    "cjs", "jsx", "ts", "tsx", "sh", "bash", "zsh", "fish", "go", "java", "cs", "rb", "php", "lua",
    "sql", "kt", "kts", "swift", "html", "htm", "css", "scss", "less", "json", "toml", "yaml",
    "yml",
];

/// Indique si un chemin correspond à un fichier affichable dans l'arborescence.
pub fn is_code_or_text_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| {
            CODE_OR_TEXT_EXTENSIONS
                .iter()
                .any(|known| extension.eq_ignore_ascii_case(known))
        })
        .unwrap_or(false)
}

/// Coloration lexicale de toutes les lignes d'un fichier code.
///
/// Le résultat est un vecteur de jetons par ligne, offsets en caractères,
/// triés et sans chevauchement. Pour Markdown, le parseur existant est
/// réutilisé tel quel.
pub fn highlight(lines: &[String], language: Language) -> Vec<Vec<Token>> {
    if language.is_markdown() {
        return Parser::new().parse(lines);
    }
    let mut state = LexState::default();
    lines
        .iter()
        .map(|line| scan_line(line, language, &mut state))
        .collect()
}

/// Recolore le contenu des blocs de code Markdown (```` ```rust ````, etc.).
///
/// Les lignes de fence, le texte Markdown et les blocs de langage inconnu
/// conservent les jetons produits par `markdown_parser`. La coloration d'un
/// bloc est calculée d'un seul tenant pour que les états multi-lignes
/// (commentaires, chaînes triples) se propagent correctement.
pub fn highlight_markdown(lines: &[String], tokens: Vec<Vec<Token>>) -> Vec<Vec<Token>> {
    let mut tokens = tokens;
    tokens.truncate(lines.len());
    tokens.resize_with(lines.len(), Vec::new);

    let mut index = 0;
    while index < lines.len() {
        let Some(opening) = tokens[index]
            .iter()
            .find(|token| token.kind == "code_block" && token.payload.contains_key("lang"))
        else {
            index += 1;
            continue;
        };
        let language = opening
            .payload
            .get("lang")
            .and_then(|name| Language::from_name(name));
        let marker = fence_marker(&lines[index]).unwrap_or_default();

        let content_start = index + 1;
        let mut content_end = content_start;
        while content_end < lines.len()
            && tokens[content_end]
                .iter()
                .any(|token| token.kind == "code_block")
            && !closes_fence(&lines[content_end], &marker)
        {
            content_end += 1;
        }

        if let Some(language) = language {
            let highlighted = highlight(&lines[content_start..content_end], language);
            for (offset, line_tokens) in highlighted.into_iter().enumerate() {
                tokens[content_start + offset] = line_tokens;
            }
        }

        index = if content_end < lines.len() {
            content_end + 1
        } else {
            content_end
        };
    }
    tokens
}

fn token(kind: &str, start: usize, end: usize) -> Token {
    Token {
        kind: kind.to_string(),
        start,
        end,
        payload: HashMap::new(),
    }
}

/// Style de commentaire de bloc en cours de lecture.
#[derive(Clone, Copy, PartialEq, Eq)]
enum BlockComment {
    C,
    Html,
    Lua,
}

/// État conservé entre deux lignes d'un même fichier.
#[derive(Default)]
struct LexState {
    block_comment: Option<BlockComment>,
    triple_quote: Option<char>,
    in_template: bool,
    raw_string_hashes: Option<usize>,
    in_go_raw_string: bool,
    in_html_tag: bool,
}

fn scan_line(line: &str, language: Language, state: &mut LexState) -> Vec<Token> {
    let chars: Vec<char> = line.chars().collect();
    let len = chars.len();
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut ruby_expect_function = false;

    while i < len {
        if let Some(kind) = state.block_comment {
            let closing = match kind {
                BlockComment::C => find_pair(&chars, i, '*', '/').map(|end| (end, 2)),
                BlockComment::Html => {
                    find_sequence(&chars, i, &['-', '-', '>']).map(|end| (end, 3))
                }
                BlockComment::Lua => find_pair(&chars, i, ']', ']').map(|end| (end, 2)),
            };
            if let Some((end, width)) = closing {
                tokens.push(token("code_comment", i, end + width));
                i = end + width;
                state.block_comment = None;
            } else {
                tokens.push(token("code_comment", i, len));
                i = len;
            }
            continue;
        }
        if state.in_go_raw_string {
            if let Some(end) = find_char(&chars, i, '`') {
                tokens.push(token("code_string", i, end + 1));
                i = end + 1;
                state.in_go_raw_string = false;
            } else {
                tokens.push(token("code_string", i, len));
                i = len;
            }
            continue;
        }
        if let Some(quote) = state.triple_quote {
            if let Some(end) = find_triple(&chars, i, quote) {
                tokens.push(token("code_string", i, end + 3));
                i = end + 3;
                state.triple_quote = None;
            } else {
                tokens.push(token("code_string", i, len));
                i = len;
            }
            continue;
        }
        if state.in_template {
            if let Some(end) = find_unescaped(&chars, i, '`') {
                tokens.push(token("code_string", i, end + 1));
                i = end + 1;
                state.in_template = false;
            } else {
                tokens.push(token("code_string", i, len));
                i = len;
            }
            continue;
        }
        if let Some(hashes) = state.raw_string_hashes {
            if let Some(end) = find_raw_close(&chars, i, hashes) {
                tokens.push(token("code_string", i, end));
                i = end;
                state.raw_string_hashes = None;
            } else {
                tokens.push(token("code_string", i, len));
                i = len;
            }
            continue;
        }

        let character = chars[i];

        if character.is_whitespace() {
            i += 1;
            continue;
        }

        // Commentaires de ligne et de bloc.
        let c_like = matches!(
            language,
            Language::Rust
                | Language::C
                | Language::Cpp
                | Language::JavaScript
                | Language::TypeScript
                | Language::Go
                | Language::Java
                | Language::CSharp
                | Language::Kotlin
                | Language::Swift
                | Language::Php
                | Language::Json
                | Language::Css
        );
        if c_like {
            if character == '/' && chars.get(i + 1) == Some(&'/') {
                tokens.push(token("code_comment", i, len));
                i = len;
                continue;
            }
            if character == '/' && chars.get(i + 1) == Some(&'*') {
                if let Some(end) = find_pair(&chars, i + 2, '*', '/') {
                    tokens.push(token("code_comment", i, end + 2));
                    i = end + 2;
                } else {
                    tokens.push(token("code_comment", i, len));
                    state.block_comment = Some(BlockComment::C);
                    i = len;
                }
                continue;
            }
        }
        if matches!(language, Language::Sql | Language::Lua)
            && character == '-'
            && chars.get(i + 1) == Some(&'-')
        {
            if language == Language::Lua
                && chars.get(i + 2) == Some(&'[')
                && chars.get(i + 3) == Some(&'[')
            {
                if let Some(end) = find_pair(&chars, i + 4, ']', ']') {
                    tokens.push(token("code_comment", i, end + 2));
                    i = end + 2;
                } else {
                    tokens.push(token("code_comment", i, len));
                    state.block_comment = Some(BlockComment::Lua);
                    i = len;
                }
            } else {
                tokens.push(token("code_comment", i, len));
                i = len;
            }
            continue;
        }
        if language == Language::Sql && character == '/' && chars.get(i + 1) == Some(&'*') {
            if let Some(end) = find_pair(&chars, i + 2, '*', '/') {
                tokens.push(token("code_comment", i, end + 2));
                i = end + 2;
            } else {
                tokens.push(token("code_comment", i, len));
                state.block_comment = Some(BlockComment::C);
                i = len;
            }
            continue;
        }
        if character == '#' {
            let starts_comment = match language {
                Language::Python | Language::Ruby | Language::Php | Language::Toml => true,
                Language::Shell | Language::Yaml => shell_comment_boundary(&chars, i),
                _ => false,
            };
            if starts_comment {
                tokens.push(token("code_comment", i, len));
                i = len;
                continue;
            }
        }

        if language == Language::Rust {
            if let Some((quote, hashes)) = rust_raw_string_start(&chars, i) {
                if let Some(end) = find_raw_close(&chars, quote + 1, hashes) {
                    tokens.push(token("code_string", i, end));
                    i = end;
                } else {
                    tokens.push(token("code_string", i, len));
                    state.raw_string_hashes = Some(hashes);
                    i = len;
                }
                continue;
            }
            if character == 'b' && chars.get(i + 1) == Some(&'"') {
                let end = scan_quoted(&chars, i + 1, '"', true);
                tokens.push(token("code_string", i, end));
                i = end;
                continue;
            }
            if character == 'b' && chars.get(i + 1) == Some(&'\'') {
                if let Some(end) = rust_char_literal_end(&chars, i + 1) {
                    tokens.push(token("code_string", i, end));
                    i = end;
                    continue;
                }
            }
            if character == '"' {
                let end = scan_quoted(&chars, i, '"', true);
                tokens.push(token("code_string", i, end));
                i = end;
                continue;
            }
            if character == '\'' {
                if let Some(end) = rust_char_literal_end(&chars, i) {
                    tokens.push(token("code_string", i, end));
                    i = end;
                } else if chars
                    .get(i + 1)
                    .is_some_and(|next| is_identifier_start(*next))
                {
                    // Durée de vie (`'a`, `'static`, `'_`) : jamais une chaîne.
                    let mut end = i + 1;
                    while end < len && is_identifier_continue(chars[end]) {
                        end += 1;
                    }
                    tokens.push(token("code_keyword", i, end));
                    i = end;
                } else {
                    i += 1;
                }
                continue;
            }
            if character == '#' {
                if let Some(end) = rust_attribute_end(&chars, i) {
                    tokens.push(token("code_attribute", i, end));
                    i = end;
                    continue;
                }
            }
        }

        if matches!(
            language,
            Language::Python | Language::Java | Language::Kotlin | Language::Swift | Language::Toml
        ) && (character == '"' || character == '\'')
        {
            let triple =
                chars.get(i + 1) == Some(&character) && chars.get(i + 2) == Some(&character);
            if triple {
                if let Some(end) = find_triple(&chars, i + 3, character) {
                    tokens.push(token("code_string", i, end + 3));
                    i = end + 3;
                } else {
                    tokens.push(token("code_string", i, len));
                    state.triple_quote = Some(character);
                    i = len;
                }
            } else {
                let end = scan_quoted(&chars, i, character, true);
                tokens.push(token("code_string", i, end));
                i = end;
            }
            continue;
        }

        if matches!(
            language,
            Language::Python | Language::Java | Language::Kotlin | Language::Swift
        ) && character == '@'
        {
            if let Some(end) = decorator_end(&chars, i) {
                tokens.push(token("code_attribute", i, end));
                i = end;
                continue;
            }
        }

        if matches!(language, Language::C | Language::Cpp) {
            if character == '#' && chars[..i].iter().all(|also| also.is_whitespace()) {
                if let Some(end) = preprocessor_directive_end(&chars, i) {
                    tokens.push(token("code_attribute", i, end));
                    i = end;
                    continue;
                }
            }
            if character == '"' || character == '\'' {
                let end = scan_quoted(&chars, i, character, true);
                tokens.push(token("code_string", i, end));
                i = end;
                continue;
            }
        }

        if matches!(language, Language::JavaScript | Language::TypeScript) {
            if character == '"' || character == '\'' {
                let end = scan_quoted(&chars, i, character, true);
                tokens.push(token("code_string", i, end));
                i = end;
                continue;
            }
            if character == '`' {
                if let Some(end) = find_unescaped(&chars, i + 1, '`') {
                    tokens.push(token("code_string", i, end + 1));
                    i = end + 1;
                } else {
                    tokens.push(token("code_string", i, len));
                    state.in_template = true;
                    i = len;
                }
                continue;
            }
        }

        if language == Language::Shell {
            if character == '"' {
                let end = scan_quoted(&chars, i, '"', true);
                tokens.push(token("code_string", i, end));
                i = end;
                continue;
            }
            if character == '\'' {
                let end = scan_quoted(&chars, i, '\'', false);
                tokens.push(token("code_string", i, end));
                i = end;
                continue;
            }
            if character == '$' {
                if let Some(end) = shell_variable_end(&chars, i) {
                    tokens.push(token("code_variable", i, end));
                    i = end;
                    continue;
                }
            }
        }

        if language == Language::Go {
            if character == '`' {
                if let Some(end) = find_char(&chars, i + 1, '`') {
                    tokens.push(token("code_string", i, end + 1));
                    i = end + 1;
                } else {
                    tokens.push(token("code_string", i, len));
                    state.in_go_raw_string = true;
                    i = len;
                }
                continue;
            }
            if character == '"' || character == '\'' {
                let end = scan_quoted(&chars, i, character, true);
                tokens.push(token("code_string", i, end));
                i = end;
                continue;
            }
        }

        if language == Language::CSharp {
            if character == '@' && chars.get(i + 1) == Some(&'"') {
                let end = scan_quoted_doubled(&chars, i + 1, '"', false);
                tokens.push(token("code_string", i, end));
                i = end;
                continue;
            }
            if character == '$' && chars.get(i + 1) == Some(&'"') {
                let end = scan_quoted(&chars, i + 1, '"', true);
                tokens.push(token("code_string", i, end));
                i = end;
                continue;
            }
            if character == '"' || character == '\'' {
                let end = scan_quoted(&chars, i, character, true);
                tokens.push(token("code_string", i, end));
                i = end;
                continue;
            }
        }

        if language == Language::Ruby && (character == '"' || character == '\'') {
            let end = scan_quoted(&chars, i, character, true);
            tokens.push(token("code_string", i, end));
            i = end;
            continue;
        }

        if language == Language::Php {
            if character == '"' || character == '\'' {
                let end = scan_quoted(&chars, i, character, true);
                tokens.push(token("code_string", i, end));
                i = end;
                continue;
            }
            if character == '$' {
                if let Some(end) = shell_variable_end(&chars, i) {
                    tokens.push(token("code_variable", i, end));
                    i = end;
                    continue;
                }
            }
        }

        if language == Language::Lua && (character == '"' || character == '\'') {
            let end = scan_quoted(&chars, i, character, true);
            tokens.push(token("code_string", i, end));
            i = end;
            continue;
        }

        if language == Language::Sql && (character == '\'' || character == '"') {
            let end = scan_quoted_doubled(&chars, i, character, false);
            tokens.push(token("code_string", i, end));
            i = end;
            continue;
        }

        if language == Language::Html {
            if character == '<'
                && chars.get(i + 1) == Some(&'!')
                && chars.get(i + 2) == Some(&'-')
                && chars.get(i + 3) == Some(&'-')
            {
                if let Some(end) = find_sequence(&chars, i + 4, &['-', '-', '>']) {
                    tokens.push(token("code_comment", i, end + 3));
                    i = end + 3;
                } else {
                    tokens.push(token("code_comment", i, len));
                    state.block_comment = Some(BlockComment::Html);
                    i = len;
                }
                continue;
            }
            if !state.in_html_tag && character == '<' {
                let mut end = i + 1;
                if matches!(chars.get(end), Some('/' | '!' | '?')) {
                    end += 1;
                }
                if chars
                    .get(end)
                    .is_some_and(|next| is_identifier_start(*next))
                {
                    end += 1;
                    while end < len
                        && (is_identifier_continue(chars[end])
                            || matches!(chars[end], '-' | ':' | '.'))
                    {
                        end += 1;
                    }
                    tokens.push(token("code_attribute", i, end));
                    state.in_html_tag = true;
                    i = end;
                    continue;
                }
            }
            if state.in_html_tag {
                if character == '>' {
                    state.in_html_tag = false;
                    i += 1;
                    continue;
                }
                if character == '"' || character == '\'' {
                    let end = scan_quoted(&chars, i, character, true);
                    tokens.push(token("code_string", i, end));
                    i = end;
                    continue;
                }
            }
        }

        if language == Language::Css {
            if character == '"' || character == '\'' {
                let end = scan_quoted(&chars, i, character, true);
                tokens.push(token("code_string", i, end));
                i = end;
                continue;
            }
            if character == '@' {
                if let Some(end) = css_at_rule_end(&chars, i) {
                    tokens.push(token("code_attribute", i, end));
                    i = end;
                    continue;
                }
            }
            if character == '#' {
                let mut end = i + 1;
                while end < len && chars[end].is_ascii_hexdigit() {
                    end += 1;
                }
                if end > i + 1 {
                    tokens.push(token("code_number", i, end));
                    i = end;
                    continue;
                }
            }
            if is_identifier_start(character) {
                let mut end = i + 1;
                while end < len && (is_identifier_continue(chars[end]) || chars[end] == '-') {
                    end += 1;
                }
                let mut after = end;
                while after < len && chars[after].is_whitespace() {
                    after += 1;
                }
                if chars.get(after) == Some(&':') {
                    tokens.push(token("code_attribute", i, end));
                    i = end;
                    continue;
                }
            }
        }

        if language == Language::Json && character == '"' {
            let end = scan_quoted(&chars, i, '"', true);
            tokens.push(token("code_string", i, end));
            i = end;
            continue;
        }

        if language == Language::Yaml && (character == '"' || character == '\'') {
            let end = scan_quoted(&chars, i, character, true);
            tokens.push(token("code_string", i, end));
            i = end;
            continue;
        }

        if matches!(language, Language::Yaml | Language::Toml) && is_identifier_start(character) {
            let mut end = i + 1;
            while end < len
                && (is_identifier_continue(chars[end]) || matches!(chars[end], '-' | '.'))
            {
                end += 1;
            }
            let mut after = end;
            while after < len && chars[after].is_whitespace() {
                after += 1;
            }
            let is_yaml = language == Language::Yaml;
            let marker = if is_yaml { ':' } else { '=' };
            let key_followed_by_value = !is_yaml
                || chars
                    .get(after + 1)
                    .map_or(true, |next| next.is_whitespace() || *next == '#');
            if chars.get(after) == Some(&marker) && key_followed_by_value {
                tokens.push(token("code_variable", i, end));
                i = end;
                continue;
            }
        }

        if character.is_ascii_digit() {
            let end = scan_number(&chars, i);
            tokens.push(token("code_number", i, end));
            i = end;
            continue;
        }

        if is_identifier_start(character) {
            let mut end = i + 1;
            while end < len && is_identifier_continue(chars[end]) {
                end += 1;
            }
            let word: String = chars[i..end].iter().collect();

            if language == Language::Rust
                && chars.get(end) == Some(&'!')
                && chars.get(end + 1) != Some(&'=')
            {
                tokens.push(token("code_macro", i, end + 1));
                i = end + 1;
                continue;
            }
            if is_keyword(&word, language) {
                tokens.push(token("code_keyword", i, end));
                if language == Language::Ruby && word == "def" {
                    ruby_expect_function = true;
                }
            } else if language == Language::Ruby && ruby_expect_function {
                tokens.push(token("code_function", i, end));
                ruby_expect_function = false;
            } else if matches!(language, Language::CSharp | Language::Go)
                && chars.get(end) == Some(&'(')
            {
                // C# et Go exportent souvent des fonctions en PascalCase
                // (`Main`, `fmt.Println`), qui priment sur la majuscule « type ».
                tokens.push(token("code_function", i, end));
            } else if is_type_name(&word, language) {
                tokens.push(token("code_type", i, end));
            } else if chars.get(end) == Some(&'(') {
                tokens.push(token("code_function", i, end));
            }
            // Un identifiant ordinaire reste sans jeton : la TUI utilise la
            // couleur de texte par défaut.
            i = end;
            continue;
        }

        i += 1;
    }

    tokens
}

fn is_identifier_start(character: char) -> bool {
    character.is_alphabetic() || character == '_'
}

fn is_identifier_continue(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

fn find_pair(chars: &[char], from: usize, first: char, second: char) -> Option<usize> {
    let mut index = from;
    while index + 1 < chars.len() {
        if chars[index] == first && chars[index + 1] == second {
            return Some(index);
        }
        index += 1;
    }
    None
}

fn find_sequence(chars: &[char], from: usize, needle: &[char]) -> Option<usize> {
    if needle.is_empty() {
        return None;
    }
    let mut index = from;
    while index + needle.len() <= chars.len() {
        if chars.get(index..index + needle.len()) == Some(needle) {
            return Some(index);
        }
        index += 1;
    }
    None
}

fn find_char(chars: &[char], from: usize, target: char) -> Option<usize> {
    let mut index = from;
    while index < chars.len() {
        if chars[index] == target {
            return Some(index);
        }
        index += 1;
    }
    None
}

fn find_triple(chars: &[char], from: usize, quote: char) -> Option<usize> {
    let mut index = from;
    while index + 2 < chars.len() {
        if chars[index] == quote && chars[index + 1] == quote && chars[index + 2] == quote {
            return Some(index);
        }
        index += 1;
    }
    None
}

fn find_unescaped(chars: &[char], from: usize, quote: char) -> Option<usize> {
    let mut index = from;
    while index < chars.len() {
        if chars[index] == '\\' {
            index += 2;
            continue;
        }
        if chars[index] == quote {
            return Some(index);
        }
        index += 1;
    }
    None
}

/// Fin d'une chaîne délimitée par `quote`, ou fin de ligne si elle est ouverte.
fn scan_quoted(chars: &[char], start: usize, quote: char, escapes: bool) -> usize {
    let mut index = start + 1;
    while index < chars.len() {
        let character = chars[index];
        if escapes && character == '\\' {
            index += 2;
            continue;
        }
        if character == quote {
            return index + 1;
        }
        index += 1;
    }
    chars.len()
}

/// Variante où `quote` peut être doublé pour s'échapper (`''` en SQL, `""`
/// dans une chaîne verbatim C#).
fn scan_quoted_doubled(chars: &[char], start: usize, quote: char, escapes: bool) -> usize {
    let mut index = start + 1;
    while index < chars.len() {
        let character = chars[index];
        if escapes && character == '\\' {
            index += 2;
            continue;
        }
        if character == quote {
            if chars.get(index + 1) == Some(&quote) {
                index += 2;
                continue;
            }
            return index + 1;
        }
        index += 1;
    }
    chars.len()
}

/// Fin d'une chaîne brute (`r"..."`, `r#"..."#`, `br#"..."#`).
fn rust_raw_string_start(chars: &[char], start: usize) -> Option<(usize, usize)> {
    let mut index = start;
    match (chars.get(index), chars.get(index + 1)) {
        (Some('r'), _) => index += 1,
        (Some('b'), Some('r')) => index += 2,
        _ => return None,
    }
    let hashes_start = index;
    while chars.get(index) == Some(&'#') {
        index += 1;
    }
    let hashes = index - hashes_start;
    if chars.get(index) == Some(&'"') {
        Some((index, hashes))
    } else {
        None
    }
}

fn find_raw_close(chars: &[char], from: usize, hashes: usize) -> Option<usize> {
    let mut index = from;
    while index < chars.len() {
        if chars[index] == '"' {
            let mut after = index + 1;
            let mut found = 0;
            while after < chars.len() && chars[after] == '#' && found < hashes {
                after += 1;
                found += 1;
            }
            if found == hashes {
                return Some(after);
            }
        }
        index += 1;
    }
    None
}

/// Reconnaît un littéral de caractère Rust (`'a'`, `'\n'`, `'\u{1F600}'`).
fn rust_char_literal_end(chars: &[char], start: usize) -> Option<usize> {
    let mut index = start + 1;
    if index >= chars.len() {
        return None;
    }
    if chars[index] == '\\' {
        index += 1;
        if index >= chars.len() {
            return None;
        }
        if chars[index] == 'u' && chars.get(index + 1) == Some(&'{') {
            index += 2;
            while index < chars.len() && chars[index] != '}' {
                index += 1;
            }
            if index >= chars.len() {
                return None;
            }
            index += 1;
        } else {
            index += 1;
        }
    } else {
        index += 1;
    }
    if chars.get(index) == Some(&'\'') {
        Some(index + 1)
    } else {
        None
    }
}

/// Fin d'un attribut Rust (`#[...]`, `#![...]`), crochets imbriqués compris.
fn rust_attribute_end(chars: &[char], start: usize) -> Option<usize> {
    let mut index = start + 1;
    if chars.get(index) == Some(&'!') {
        index += 1;
    }
    if chars.get(index) != Some(&'[') {
        return None;
    }
    let mut depth = 0usize;
    while index < chars.len() {
        match chars[index] {
            '[' => depth += 1,
            ']' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(index + 1);
                }
            }
            _ => {}
        }
        index += 1;
    }
    // Attribut non fermé sur la ligne : on colore jusqu'à la fin, sans panique.
    Some(chars.len())
}

/// Fin d'un décorateur ou attribut (`@nom`, `@module.fonction`, `@Override`).
fn decorator_end(chars: &[char], start: usize) -> Option<usize> {
    if !chars
        .get(start + 1)
        .is_some_and(|next| is_identifier_start(*next))
    {
        return None;
    }
    let mut index = start + 1;
    while index < chars.len() && (is_identifier_continue(chars[index]) || chars[index] == '.') {
        index += 1;
    }
    while index > start + 1 && chars[index - 1] == '.' {
        index -= 1;
    }
    Some(index)
}

/// Fin d'une règle `@` CSS (`@media`, `@font-face`, ...).
fn css_at_rule_end(chars: &[char], start: usize) -> Option<usize> {
    if !chars
        .get(start + 1)
        .is_some_and(|next| is_identifier_start(*next))
    {
        return None;
    }
    let mut index = start + 1;
    while index < chars.len() && (is_identifier_continue(chars[index]) || chars[index] == '-') {
        index += 1;
    }
    Some(index)
}

/// Fin d'une directive de préprocesseur C (`#include`, `#define`, ...).
fn preprocessor_directive_end(chars: &[char], start: usize) -> Option<usize> {
    let mut index = start + 1;
    while index < chars.len() && chars[index].is_whitespace() {
        index += 1;
    }
    let word_start = index;
    while index < chars.len() && is_identifier_continue(chars[index]) {
        index += 1;
    }
    if index > word_start {
        Some(index)
    } else {
        None
    }
}

/// Commentaire Shell : `#` ne commence un commentaire qu'au début d'un mot.
fn shell_comment_boundary(chars: &[char], start: usize) -> bool {
    if start == 0 {
        return true;
    }
    let previous = chars[start - 1];
    previous.is_whitespace() || ";&|()<>`".contains(previous)
}

/// Fin d'une variable Shell (`$VAR`, `${VAR}`, `$1`, `$?`, ...).
fn shell_variable_end(chars: &[char], start: usize) -> Option<usize> {
    let next = *chars.get(start + 1)?;
    if next == '{' {
        let mut index = start + 2;
        while index < chars.len() {
            if chars[index] == '}' {
                return Some(index + 1);
            }
            index += 1;
        }
        return Some(chars.len());
    }
    if next.is_ascii_digit() {
        let mut index = start + 2;
        while index < chars.len() && chars[index].is_ascii_digit() {
            index += 1;
        }
        return Some(index);
    }
    if is_identifier_start(next) {
        let mut index = start + 2;
        while index < chars.len() && is_identifier_continue(chars[index]) {
            index += 1;
        }
        return Some(index);
    }
    if matches!(next, '?' | '@' | '#' | '*' | '$' | '!' | '-') {
        return Some(start + 2);
    }
    None
}

/// Fin d'un nombre (bases, décimales, exposants, séparateurs et suffixes).
fn scan_number(chars: &[char], start: usize) -> usize {
    let len = chars.len();
    let mut index = start;
    if chars[index] == '0'
        && matches!(
            chars.get(index + 1),
            Some('x' | 'X' | 'b' | 'B' | 'o' | 'O')
        )
    {
        index += 2;
        while index < len && (chars[index].is_ascii_hexdigit() || chars[index] == '_') {
            index += 1;
        }
        while index < len && (chars[index].is_alphanumeric() || chars[index] == '_') {
            index += 1;
        }
        return index;
    }
    while index < len && (chars[index].is_ascii_digit() || chars[index] == '_') {
        index += 1;
    }
    if chars.get(index) == Some(&'.')
        && chars.get(index + 1).is_some_and(|dot| dot.is_ascii_digit())
    {
        index += 1;
        while index < len && (chars[index].is_ascii_digit() || chars[index] == '_') {
            index += 1;
        }
    }
    if matches!(chars.get(index), Some('e' | 'E')) {
        let mut exponent = index + 1;
        if matches!(chars.get(exponent), Some('+' | '-')) {
            exponent += 1;
        }
        if chars
            .get(exponent)
            .is_some_and(|digit| digit.is_ascii_digit())
        {
            index = exponent + 1;
            while index < len && chars[index].is_ascii_digit() {
                index += 1;
            }
        }
    }
    while index < len && (chars[index].is_alphanumeric() || chars[index] == '_') {
        index += 1;
    }
    index
}

fn is_keyword(word: &str, language: Language) -> bool {
    match language {
        Language::Rust => RUST_KEYWORDS.contains(&word),
        Language::Python => PYTHON_KEYWORDS.contains(&word),
        Language::C => C_KEYWORDS.contains(&word),
        Language::Cpp => C_KEYWORDS.contains(&word) || CPP_KEYWORDS.contains(&word),
        Language::JavaScript => JS_KEYWORDS.contains(&word),
        Language::TypeScript => JS_KEYWORDS.contains(&word) || TS_KEYWORDS.contains(&word),
        Language::Shell => SHELL_KEYWORDS.contains(&word),
        Language::Go => GO_KEYWORDS.contains(&word),
        Language::Java => JAVA_KEYWORDS.contains(&word),
        Language::CSharp => CSHARP_KEYWORDS.contains(&word),
        Language::Ruby => RUBY_KEYWORDS.contains(&word),
        Language::Php => PHP_KEYWORDS.contains(&word),
        Language::Lua => LUA_KEYWORDS.contains(&word),
        Language::Sql => SQL_KEYWORDS
            .iter()
            .any(|keyword| keyword.eq_ignore_ascii_case(word)),
        Language::Kotlin => KOTLIN_KEYWORDS.contains(&word),
        Language::Swift => SWIFT_KEYWORDS.contains(&word),
        Language::Html | Language::Css => false,
        Language::Json => JSON_KEYWORDS.contains(&word),
        Language::Yaml => YAML_KEYWORDS
            .iter()
            .any(|keyword| keyword.eq_ignore_ascii_case(word)),
        Language::Toml => TOML_KEYWORDS.contains(&word),
        Language::Markdown => false,
    }
}

fn is_type_name(word: &str, language: Language) -> bool {
    let uppercase_initial = word.chars().next().is_some_and(char::is_uppercase);
    match language {
        Language::Rust => uppercase_initial || RUST_PRIMITIVE_TYPES.contains(&word),
        Language::Go => uppercase_initial || GO_TYPE_NAMES.contains(&word),
        Language::Php => uppercase_initial || PHP_TYPE_NAMES.contains(&word),
        Language::Sql => SQL_TYPE_NAMES
            .iter()
            .any(|name| name.eq_ignore_ascii_case(word)),
        Language::Python
        | Language::C
        | Language::Cpp
        | Language::JavaScript
        | Language::TypeScript
        | Language::Java
        | Language::CSharp
        | Language::Ruby
        | Language::Kotlin
        | Language::Swift => uppercase_initial,
        Language::Shell
        | Language::Lua
        | Language::Html
        | Language::Css
        | Language::Json
        | Language::Yaml
        | Language::Toml
        | Language::Markdown => false,
    }
}

const RUST_KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while", "abstract", "become", "box", "do", "final", "macro",
    "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "union",
];

const RUST_PRIMITIVE_TYPES: &[&str] = &[
    "bool", "char", "str", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64",
    "u128", "usize", "f32", "f64",
];

const PYTHON_KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield", "match", "case",
];

const C_KEYWORDS: &[&str] = &[
    "auto",
    "break",
    "case",
    "char",
    "const",
    "continue",
    "default",
    "do",
    "double",
    "else",
    "enum",
    "extern",
    "float",
    "for",
    "goto",
    "if",
    "inline",
    "int",
    "long",
    "register",
    "restrict",
    "return",
    "short",
    "signed",
    "sizeof",
    "static",
    "struct",
    "switch",
    "typedef",
    "union",
    "unsigned",
    "void",
    "volatile",
    "while",
    "_Bool",
    "_Complex",
    "_Imaginary",
    "_Atomic",
    "_Thread_local",
    "_Alignas",
    "_Alignof",
    "_Static_assert",
    "_Noreturn",
];

const CPP_KEYWORDS: &[&str] = &[
    "alignas",
    "alignof",
    "and",
    "and_eq",
    "asm",
    "bitand",
    "bitor",
    "bool",
    "catch",
    "char8_t",
    "char16_t",
    "char32_t",
    "class",
    "compl",
    "concept",
    "consteval",
    "constexpr",
    "constinit",
    "const_cast",
    "co_await",
    "co_return",
    "co_yield",
    "decltype",
    "delete",
    "dynamic_cast",
    "explicit",
    "export",
    "false",
    "friend",
    "mutable",
    "namespace",
    "new",
    "noexcept",
    "not",
    "not_eq",
    "nullptr",
    "operator",
    "or",
    "or_eq",
    "override",
    "final",
    "private",
    "protected",
    "public",
    "reinterpret_cast",
    "requires",
    "static_assert",
    "static_cast",
    "template",
    "this",
    "thread_local",
    "throw",
    "true",
    "try",
    "typeid",
    "typename",
    "using",
    "virtual",
    "wchar_t",
    "xor",
    "xor_eq",
];

const JS_KEYWORDS: &[&str] = &[
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "debugger",
    "default",
    "delete",
    "do",
    "else",
    "export",
    "extends",
    "finally",
    "for",
    "function",
    "if",
    "import",
    "in",
    "instanceof",
    "let",
    "new",
    "return",
    "super",
    "switch",
    "this",
    "throw",
    "try",
    "typeof",
    "var",
    "void",
    "while",
    "with",
    "yield",
    "async",
    "await",
    "static",
    "get",
    "set",
    "of",
    "from",
    "as",
    "true",
    "false",
    "null",
    "undefined",
    "NaN",
    "Infinity",
];

const TS_KEYWORDS: &[&str] = &[
    "interface",
    "type",
    "implements",
    "public",
    "private",
    "protected",
    "readonly",
    "enum",
    "namespace",
    "declare",
    "abstract",
    "any",
    "number",
    "string",
    "boolean",
    "unknown",
    "never",
    "keyof",
    "infer",
    "is",
    "asserts",
    "satisfies",
    "constructor",
    "module",
    "require",
];

const SHELL_KEYWORDS: &[&str] = &[
    "if", "then", "else", "elif", "fi", "for", "while", "until", "do", "done", "case", "esac",
    "in", "function", "select", "time", "coproc", "return", "exit", "break", "continue", "local",
    "export", "readonly", "declare", "typeset", "unset", "shift", "source", "alias", "true",
    "false",
];

const GO_KEYWORDS: &[&str] = &[
    "break",
    "default",
    "func",
    "interface",
    "select",
    "case",
    "defer",
    "go",
    "map",
    "struct",
    "chan",
    "else",
    "goto",
    "package",
    "switch",
    "const",
    "fallthrough",
    "if",
    "range",
    "type",
    "continue",
    "for",
    "import",
    "return",
    "var",
];

const GO_TYPE_NAMES: &[&str] = &[
    "bool",
    "byte",
    "complex64",
    "complex128",
    "error",
    "float32",
    "float64",
    "int",
    "int8",
    "int16",
    "int32",
    "int64",
    "rune",
    "string",
    "uint",
    "uint8",
    "uint16",
    "uint32",
    "uint64",
    "uintptr",
];

const JAVA_KEYWORDS: &[&str] = &[
    "abstract",
    "assert",
    "boolean",
    "break",
    "byte",
    "case",
    "catch",
    "char",
    "class",
    "const",
    "continue",
    "default",
    "do",
    "double",
    "else",
    "enum",
    "extends",
    "final",
    "finally",
    "float",
    "for",
    "goto",
    "if",
    "implements",
    "import",
    "instanceof",
    "int",
    "interface",
    "long",
    "native",
    "new",
    "package",
    "private",
    "protected",
    "public",
    "return",
    "short",
    "static",
    "strictfp",
    "super",
    "switch",
    "synchronized",
    "this",
    "throw",
    "throws",
    "transient",
    "try",
    "void",
    "volatile",
    "while",
    "true",
    "false",
    "null",
    "var",
    "record",
    "sealed",
    "permits",
    "yield",
];

const CSHARP_KEYWORDS: &[&str] = &[
    "abstract",
    "as",
    "base",
    "bool",
    "break",
    "byte",
    "case",
    "catch",
    "char",
    "checked",
    "class",
    "const",
    "continue",
    "decimal",
    "default",
    "delegate",
    "do",
    "double",
    "else",
    "enum",
    "event",
    "explicit",
    "extern",
    "false",
    "finally",
    "fixed",
    "float",
    "for",
    "foreach",
    "goto",
    "if",
    "implicit",
    "in",
    "int",
    "interface",
    "internal",
    "is",
    "lock",
    "long",
    "namespace",
    "new",
    "null",
    "object",
    "operator",
    "out",
    "override",
    "params",
    "private",
    "protected",
    "public",
    "readonly",
    "ref",
    "return",
    "sbyte",
    "sealed",
    "short",
    "sizeof",
    "stackalloc",
    "static",
    "string",
    "struct",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "typeof",
    "uint",
    "ulong",
    "unchecked",
    "unsafe",
    "ushort",
    "using",
    "virtual",
    "void",
    "volatile",
    "while",
    "async",
    "await",
    "var",
    "dynamic",
    "get",
    "set",
    "value",
    "nameof",
    "when",
    "yield",
    "record",
    "init",
    "required",
    "with",
    "where",
    "partial",
    "global",
    "file",
];

const RUBY_KEYWORDS: &[&str] = &[
    "BEGIN",
    "END",
    "alias",
    "and",
    "begin",
    "break",
    "case",
    "class",
    "def",
    "do",
    "else",
    "elsif",
    "end",
    "ensure",
    "false",
    "for",
    "if",
    "in",
    "module",
    "next",
    "nil",
    "not",
    "or",
    "redo",
    "rescue",
    "retry",
    "return",
    "self",
    "super",
    "then",
    "true",
    "undef",
    "unless",
    "until",
    "when",
    "while",
    "yield",
    "require",
    "include",
    "extend",
    "attr_reader",
    "attr_writer",
    "attr_accessor",
    "private",
    "protected",
    "public",
    "puts",
    "raise",
    "lambda",
    "proc",
];

const PHP_KEYWORDS: &[&str] = &[
    "abstract",
    "and",
    "as",
    "break",
    "case",
    "catch",
    "class",
    "clone",
    "const",
    "continue",
    "declare",
    "default",
    "do",
    "echo",
    "else",
    "elseif",
    "empty",
    "enddeclare",
    "endfor",
    "endforeach",
    "endif",
    "endswitch",
    "endwhile",
    "enum",
    "extends",
    "final",
    "finally",
    "fn",
    "for",
    "foreach",
    "function",
    "global",
    "goto",
    "if",
    "implements",
    "include",
    "include_once",
    "instanceof",
    "insteadof",
    "interface",
    "isset",
    "list",
    "match",
    "namespace",
    "new",
    "or",
    "print",
    "private",
    "protected",
    "public",
    "readonly",
    "require",
    "require_once",
    "return",
    "static",
    "switch",
    "throw",
    "trait",
    "try",
    "unset",
    "use",
    "var",
    "while",
    "xor",
    "yield",
    "true",
    "false",
    "null",
    "self",
    "parent",
    "this",
];

const PHP_TYPE_NAMES: &[&str] = &[
    "array", "callable", "bool", "float", "int", "iterable", "object", "string", "void", "mixed",
    "never",
];

const LUA_KEYWORDS: &[&str] = &[
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "goto", "if", "in",
    "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
];

const SQL_KEYWORDS: &[&str] = &[
    "SELECT",
    "FROM",
    "WHERE",
    "INSERT",
    "INTO",
    "VALUES",
    "UPDATE",
    "SET",
    "DELETE",
    "CREATE",
    "TABLE",
    "ALTER",
    "DROP",
    "INDEX",
    "VIEW",
    "JOIN",
    "INNER",
    "LEFT",
    "RIGHT",
    "FULL",
    "OUTER",
    "ON",
    "AS",
    "AND",
    "OR",
    "NOT",
    "NULL",
    "IS",
    "IN",
    "LIKE",
    "BETWEEN",
    "EXISTS",
    "CASE",
    "WHEN",
    "THEN",
    "ELSE",
    "END",
    "GROUP",
    "BY",
    "ORDER",
    "HAVING",
    "LIMIT",
    "OFFSET",
    "DISTINCT",
    "UNION",
    "ALL",
    "ASC",
    "DESC",
    "PRIMARY",
    "KEY",
    "FOREIGN",
    "REFERENCES",
    "CONSTRAINT",
    "DEFAULT",
    "UNIQUE",
    "CHECK",
    "BEGIN",
    "COMMIT",
    "ROLLBACK",
    "TRANSACTION",
    "GRANT",
    "REVOKE",
    "WITH",
    "RECURSIVE",
    "USING",
    "RETURNING",
    "TRUE",
    "FALSE",
    "IF",
    "PROCEDURE",
    "FUNCTION",
    "TRIGGER",
    "DATABASE",
    "SCHEMA",
    "EXPLAIN",
    "ANALYZE",
];

const SQL_TYPE_NAMES: &[&str] = &[
    "INT",
    "INTEGER",
    "SMALLINT",
    "TINYINT",
    "BIGINT",
    "DECIMAL",
    "NUMERIC",
    "FLOAT",
    "REAL",
    "DOUBLE",
    "CHAR",
    "VARCHAR",
    "NVARCHAR",
    "TEXT",
    "DATE",
    "TIME",
    "TIMESTAMP",
    "DATETIME",
    "BOOLEAN",
    "BOOL",
    "BLOB",
    "CLOB",
    "UUID",
    "JSON",
    "JSONB",
    "SERIAL",
    "BIGSERIAL",
    "MONEY",
];

const KOTLIN_KEYWORDS: &[&str] = &[
    "as",
    "break",
    "class",
    "continue",
    "do",
    "else",
    "false",
    "for",
    "fun",
    "if",
    "in",
    "interface",
    "is",
    "null",
    "object",
    "package",
    "return",
    "super",
    "this",
    "throw",
    "true",
    "try",
    "typealias",
    "typeof",
    "val",
    "var",
    "when",
    "while",
    "by",
    "catch",
    "constructor",
    "delegate",
    "dynamic",
    "field",
    "file",
    "finally",
    "get",
    "import",
    "init",
    "param",
    "property",
    "receiver",
    "set",
    "setparam",
    "where",
    "actual",
    "abstract",
    "annotation",
    "companion",
    "const",
    "crossinline",
    "data",
    "enum",
    "expect",
    "external",
    "final",
    "infix",
    "inline",
    "inner",
    "internal",
    "lateinit",
    "noinline",
    "open",
    "operator",
    "out",
    "override",
    "private",
    "protected",
    "public",
    "reified",
    "sealed",
    "suspend",
    "tailrec",
    "vararg",
];

const SWIFT_KEYWORDS: &[&str] = &[
    "associatedtype",
    "class",
    "deinit",
    "enum",
    "extension",
    "fileprivate",
    "func",
    "import",
    "init",
    "inout",
    "internal",
    "let",
    "open",
    "operator",
    "private",
    "protocol",
    "public",
    "rethrows",
    "static",
    "struct",
    "subscript",
    "typealias",
    "var",
    "break",
    "case",
    "continue",
    "default",
    "defer",
    "do",
    "else",
    "fallthrough",
    "for",
    "guard",
    "if",
    "in",
    "repeat",
    "return",
    "throw",
    "switch",
    "where",
    "while",
    "as",
    "Any",
    "catch",
    "false",
    "is",
    "nil",
    "super",
    "self",
    "Self",
    "throws",
    "true",
    "try",
];

const JSON_KEYWORDS: &[&str] = &["true", "false", "null"];

const YAML_KEYWORDS: &[&str] = &["true", "false", "null", "yes", "no", "on", "off"];

const TOML_KEYWORDS: &[&str] = &["true", "false"];

/// Premier marqueur d'ouverture de fence Markdown (```` ``` ```` ou `~~~`).
fn fence_marker(line: &str) -> Option<String> {
    let trimmed = line.trim_start_matches(' ');
    let symbol = trimmed.chars().next()?;
    if symbol != '`' && symbol != '~' {
        return None;
    }
    let count = trimmed
        .chars()
        .take_while(|character| *character == symbol)
        .count();
    if count < 3 {
        return None;
    }
    Some(std::iter::repeat(symbol).take(count).collect())
}

/// Même règle de fermeture que le parseur Markdown : au moins autant de
/// marqueurs que le fence d'ouverture, puis uniquement des espaces.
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
    let found = rest
        .chars()
        .take_while(|character| *character == symbol)
        .count();
    if found < needed {
        return false;
    }
    rest[symbol.len_utf8() * found..]
        .chars()
        .all(char::is_whitespace)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<String> {
        text.split('\n').map(str::to_string).collect()
    }

    fn text_of(line: &str, token: &Token) -> String {
        line.chars()
            .skip(token.start)
            .take(token.end - token.start)
            .collect()
    }

    fn assert_valid(line: &str, tokens: &[Token]) {
        let line_length = line.chars().count();
        let mut previous_end = 0;
        for token in tokens {
            assert!(
                token.kind.starts_with("code_"),
                "kind inattendu : {}",
                token.kind
            );
            assert!(
                token.start < token.end,
                "jeton vide {}..{} sur {line:?}",
                token.start,
                token.end
            );
            assert!(
                token.start >= previous_end,
                "jetons qui se chevauchent ou désordonnés sur {line:?}"
            );
            assert!(
                token.end <= line_length,
                "jeton hors ligne {}..{} (longueur {line_length}) sur {line:?}",
                token.start,
                token.end
            );
            previous_end = token.end;
        }
    }

    #[test]
    fn language_metadata_and_aliases() {
        assert_eq!(Language::CODE_LANGUAGES.len(), 21);
        assert!(!Language::CODE_LANGUAGES.contains(&Language::Markdown));
        assert_eq!(Language::ALL.len(), 22);
        assert_eq!(Language::ALL[21], Language::Markdown);
        assert_eq!(
            Language::CODE_LANGUAGES
                .iter()
                .filter(|language| language.is_markdown())
                .count(),
            0
        );

        for (alias, language) in [
            ("rs", Language::Rust),
            ("RUST", Language::Rust),
            ("py", Language::Python),
            ("Python", Language::Python),
            ("c", Language::C),
            ("cc", Language::Cpp),
            ("cpp", Language::Cpp),
            ("c++", Language::Cpp),
            ("cxx", Language::Cpp),
            ("js", Language::JavaScript),
            ("JavaScript", Language::JavaScript),
            ("ts", Language::TypeScript),
            ("typescript", Language::TypeScript),
            ("sh", Language::Shell),
            ("bash", Language::Shell),
            ("shell", Language::Shell),
            ("zsh", Language::Shell),
            ("go", Language::Go),
            ("golang", Language::Go),
            ("java", Language::Java),
            ("cs", Language::CSharp),
            ("c#", Language::CSharp),
            ("csharp", Language::CSharp),
            ("rb", Language::Ruby),
            ("ruby", Language::Ruby),
            ("php", Language::Php),
            ("lua", Language::Lua),
            ("sql", Language::Sql),
            ("kt", Language::Kotlin),
            ("kts", Language::Kotlin),
            ("kotlin", Language::Kotlin),
            ("swift", Language::Swift),
            ("html", Language::Html),
            ("htm", Language::Html),
            ("css", Language::Css),
            ("scss", Language::Css),
            ("less", Language::Css),
            ("json", Language::Json),
            ("yaml", Language::Yaml),
            ("yml", Language::Yaml),
            ("toml", Language::Toml),
            ("md", Language::Markdown),
            ("Markdown", Language::Markdown),
        ] {
            assert_eq!(Language::from_name(alias), Some(language), "alias {alias}");
        }
        assert_eq!(Language::from_name("inconnu"), None);

        assert_eq!(Language::Rust.name(), "rust");
        assert_eq!(Language::Cpp.label(), "C++");
        assert_eq!(Language::CSharp.name(), "csharp");
        assert_eq!(Language::CSharp.label(), "C#");
        assert_eq!(Language::Php.label(), "PHP");
        assert_eq!(Language::Html.label(), "HTML");
        assert_eq!(Language::Sql.label(), "SQL");
        assert_eq!(Language::Markdown.name(), "markdown");
        assert!(Language::Markdown.is_markdown());
        assert!(!Language::Rust.is_markdown());

        assert_eq!(
            Language::from_path(Path::new("src/main.rs")),
            Some(Language::Rust)
        );
        assert_eq!(
            Language::from_path(Path::new("a/b.tsx")),
            Some(Language::TypeScript)
        );
        for (name, language) in [
            ("main.go", Language::Go),
            ("Main.java", Language::Java),
            ("Program.cs", Language::CSharp),
            ("script.rb", Language::Ruby),
            ("index.php", Language::Php),
            ("init.lua", Language::Lua),
            ("schema.sql", Language::Sql),
            ("Main.kt", Language::Kotlin),
            ("build.gradle.kts", Language::Kotlin),
            ("App.swift", Language::Swift),
            ("index.html", Language::Html),
            ("page.htm", Language::Html),
            ("style.css", Language::Css),
            ("theme.scss", Language::Css),
            ("mix.less", Language::Css),
            ("data.json", Language::Json),
            ("config.yaml", Language::Yaml),
            ("config.yml", Language::Yaml),
            ("Cargo.toml", Language::Toml),
        ] {
            assert_eq!(
                Language::from_path(Path::new(name)),
                Some(language),
                "{name}"
            );
        }
        assert_eq!(Language::from_path(Path::new("image.png")), None);
        assert_eq!(Language::from_path(Path::new("sans_extension")), None);
    }

    #[test]
    fn code_or_text_paths() {
        for name in [
            "a.md",
            "a.markdown",
            "a.txt",
            "a.rs",
            "a.py",
            "a.c",
            "a.h",
            "a.cc",
            "a.cpp",
            "a.cxx",
            "a.hpp",
            "a.hh",
            "a.js",
            "a.mjs",
            "a.cjs",
            "a.jsx",
            "a.ts",
            "a.tsx",
            "a.sh",
            "a.bash",
            "a.zsh",
            "a.fish",
            "a.go",
            "a.java",
            "a.cs",
            "a.rb",
            "a.php",
            "a.lua",
            "a.sql",
            "a.kt",
            "a.kts",
            "a.swift",
            "a.html",
            "a.htm",
            "a.css",
            "a.scss",
            "a.less",
            "a.json",
            "a.toml",
            "a.yaml",
            "a.yml",
            "README.MD",
        ] {
            assert!(is_code_or_text_path(Path::new(name)), "{name}");
        }
        for name in ["a.png", "a.jpg", "a.bin", "sans_extension", "a.md.bak"] {
            assert!(!is_code_or_text_path(Path::new(name)), "{name}");
        }
    }

    #[test]
    fn rust_keywords_types_functions_macros_attributes_and_lifetimes() {
        let source = lines(
            "#[derive(Debug)]\n\
             fn café(nom: &'a str) -> Vec<String> {\n\
             \x20   let n = 42u32; // commentaire\n\
             \x20   let raw = r#\"a\"b\"#; let s = \"é漢\";\n\
             \x20   println!(\"{}\", n);\n\
             \x20   /* début\n\
             \x20   fin */ let ok = true;",
        );
        let highlighted = highlight(&source, Language::Rust);
        for (line, tokens) in source.iter().zip(&highlighted) {
            assert_valid(line, tokens);
        }

        let attributes: Vec<&Token> = highlighted[0]
            .iter()
            .filter(|token| token.kind == "code_attribute")
            .collect();
        assert_eq!(attributes.len(), 1);
        assert_eq!(text_of(&source[0], attributes[0]), "#[derive(Debug)]");

        assert!(highlighted[1]
            .iter()
            .any(|token| token.kind == "code_function" && text_of(&source[1], token) == "café"));
        assert!(highlighted[1]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(&source[1], token) == "fn"));
        let lifetime = highlighted[1]
            .iter()
            .find(|token| text_of(&source[1], token) == "'a")
            .expect("lifetime coloré");
        assert_eq!(lifetime.kind, "code_keyword");
        assert!(!highlighted[1]
            .iter()
            .any(|token| token.kind == "code_string"));
        for type_name in ["str", "Vec", "String"] {
            assert!(highlighted[1]
                .iter()
                .any(|token| token.kind == "code_type" && text_of(&source[1], token) == type_name));
        }

        assert!(highlighted[2]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(&source[2], token) == "let"));
        assert!(highlighted[2]
            .iter()
            .any(|token| token.kind == "code_number" && text_of(&source[2], token) == "42u32"));
        assert!(highlighted[2]
            .iter()
            .any(|token| token.kind == "code_comment"
                && text_of(&source[2], token) == "// commentaire"));

        let strings: Vec<String> = highlighted[3]
            .iter()
            .filter(|token| token.kind == "code_string")
            .map(|token| text_of(&source[3], token))
            .collect();
        assert_eq!(strings, ["r#\"a\"b\"#", "\"é漢\""]);
        // Les offsets sont en caractères : la chaîne accentuée garde sa longueur
        // logique (4 caractères) et non sa longueur en octets.
        let accented = highlighted[3]
            .iter()
            .find(|token| text_of(&source[3], token) == "\"é漢\"")
            .unwrap();
        assert_eq!(accented.end - accented.start, 4);

        assert!(highlighted[4]
            .iter()
            .any(|token| token.kind == "code_macro" && text_of(&source[4], token) == "println!"));
        assert!(highlighted[4]
            .iter()
            .any(|token| token.kind == "code_string" && text_of(&source[4], token) == "\"{}\""));

        assert_eq!(highlighted[5].len(), 1);
        assert_eq!(highlighted[5][0].kind, "code_comment");
        assert_eq!(text_of(&source[5], &highlighted[5][0]), "/* début");
        assert_eq!(highlighted[6][0].kind, "code_comment");
        assert!(text_of(&source[6], &highlighted[6][0]).ends_with("*/"));
        assert!(highlighted[6]
            .iter()
            .any(|token| { token.kind == "code_keyword" && text_of(&source[6], token) == "true" }));
    }

    #[test]
    fn python_comments_strings_decorators_and_triple_quotes() {
        let source = lines(
            "@décorateur\n\
             def saluer(nom):\n\
             \x20   \"\"\"Docstring\n\
             \x20   sur deux lignes\"\"\"\n\
             \x20   x = 3.14  # café\n\
             \x20   return \"bonjour\"",
        );
        let highlighted = highlight(&source, Language::Python);
        for (line, tokens) in source.iter().zip(&highlighted) {
            assert_valid(line, tokens);
        }

        assert_eq!(highlighted[0].len(), 1);
        assert_eq!(highlighted[0][0].kind, "code_attribute");
        assert_eq!(text_of(&source[0], &highlighted[0][0]), "@décorateur");

        assert!(highlighted[1]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(&source[1], token) == "def"));
        assert!(highlighted[1]
            .iter()
            .any(|token| token.kind == "code_function" && text_of(&source[1], token) == "saluer"));

        assert!(highlighted[2].iter().any(|token| {
            token.kind == "code_string" && text_of(&source[2], token) == "\"\"\"Docstring"
        }));
        assert!(highlighted[3].iter().any(|token| {
            token.kind == "code_string"
                && text_of(&source[3], token).ends_with("sur deux lignes\"\"\"")
        }));

        assert!(highlighted[4]
            .iter()
            .any(|token| token.kind == "code_number" && text_of(&source[4], token) == "3.14"));
        assert!(highlighted[4]
            .iter()
            .any(|token| token.kind == "code_comment" && text_of(&source[4], token) == "# café"));

        assert!(highlighted[5]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(&source[5], token) == "return"));
        assert!(highlighted[5].iter().any(
            |token| token.kind == "code_string" && text_of(&source[5], token) == "\"bonjour\""
        ));
    }

    #[test]
    fn c_preprocessor_comments_strings_and_functions() {
        let source = lines(
            "#include <stdio.h>\n\
             #define MAX 10\n\
             /* bloc\n\
             \x20  fin */ int main(void) {\n\
             \x20   char *s = \"héllo\"; // x\n\
             \x20   return 0;\n\
             }",
        );
        let highlighted = highlight(&source, Language::C);
        for (line, tokens) in source.iter().zip(&highlighted) {
            assert_valid(line, tokens);
        }

        assert!(highlighted[0].iter().any(
            |token| token.kind == "code_attribute" && text_of(&source[0], token) == "#include"
        ));
        assert!(
            highlighted[1]
                .iter()
                .any(|token| token.kind == "code_attribute"
                    && text_of(&source[1], token) == "#define")
        );
        assert_eq!(highlighted[2].len(), 1);
        assert_eq!(highlighted[2][0].kind, "code_comment");

        assert_eq!(highlighted[3][0].kind, "code_comment");
        assert!(text_of(&source[3], &highlighted[3][0]).ends_with("*/"));
        assert!(highlighted[3]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(&source[3], token) == "int"));
        assert!(highlighted[3]
            .iter()
            .any(|token| token.kind == "code_function" && text_of(&source[3], token) == "main"));

        assert!(highlighted[4]
            .iter()
            .any(|token| token.kind == "code_string" && text_of(&source[4], token) == "\"héllo\""));
        assert!(highlighted[4]
            .iter()
            .any(|token| token.kind == "code_comment" && text_of(&source[4], token) == "// x"));

        // Même comportement pour C++ et ses mots-clés propres.
        let cpp = highlight(&lines("class Élément : public Base {};"), Language::Cpp);
        assert!(cpp[0].iter().any(|token| token.kind == "code_keyword"
            && text_of("class Élément : public Base {};", token) == "class"));
        assert!(cpp[0].iter().any(|token| token.kind == "code_keyword"
            && text_of("class Élément : public Base {};", token) == "public"));
        assert!(cpp[0].iter().any(|token| token.kind == "code_type"
            && text_of("class Élément : public Base {};", token) == "Élément"));
    }

    #[test]
    fn javascript_and_typescript_tokens() {
        let js_line = "  console.log(`héllo ${nom}`); // café";
        let source = lines(&format!(
            "const saluer = (nom) => {{\n{js_line}\n  return \"ok\";\n}};"
        ));
        let highlighted = highlight(&source, Language::JavaScript);
        for (line, tokens) in source.iter().zip(&highlighted) {
            assert_valid(line, tokens);
        }
        assert!(highlighted[0]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(&source[0], token) == "const"));
        assert!(highlighted[1]
            .iter()
            .any(|token| token.kind == "code_function" && text_of(&source[1], token) == "log"));
        assert!(highlighted[1]
            .iter()
            .any(|token| token.kind == "code_string"
                && text_of(&source[1], token) == "`héllo ${nom}`"));
        assert!(highlighted[1]
            .iter()
            .any(|token| token.kind == "code_comment" && text_of(&source[1], token) == "// café"));
        assert!(highlighted[2]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(&source[2], token) == "return"));
        assert!(highlighted[2]
            .iter()
            .any(|token| token.kind == "code_string" && text_of(&source[2], token) == "\"ok\""));

        let ts_line = "function f(x: number): Promise<void> { return x; }";
        let ts = highlight(&[ts_line.to_string()], Language::TypeScript);
        assert_valid(ts_line, &ts[0]);
        assert!(ts[0]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(ts_line, token) == "function"));
        assert!(ts[0]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(ts_line, token) == "number"));
        assert!(ts[0]
            .iter()
            .any(|token| token.kind == "code_type" && text_of(ts_line, token) == "Promise"));
    }

    #[test]
    fn shell_comments_strings_variables_and_shebang() {
        let source = lines(
            "#!/bin/bash\n\
             nom=\"monde # pas un commentaire\"\n\
             echo $nom ${nom} # commentaire\n\
             if [ \"$nom\" = \"x\" ]; then\n\
             \x20   echo ok\n\
             fi",
        );
        let highlighted = highlight(&source, Language::Shell);
        for (line, tokens) in source.iter().zip(&highlighted) {
            assert_valid(line, tokens);
        }

        assert_eq!(highlighted[0].len(), 1);
        assert_eq!(highlighted[0][0].kind, "code_comment");
        assert_eq!(text_of(&source[0], &highlighted[0][0]), "#!/bin/bash");

        // Le `#` à l'intérieur de la chaîne ne commence pas un commentaire.
        assert!(highlighted[1]
            .iter()
            .any(|token| token.kind == "code_string"
                && text_of(&source[1], token) == "\"monde # pas un commentaire\""));
        assert!(!highlighted[1]
            .iter()
            .any(|token| token.kind == "code_comment"));

        let variables: Vec<String> = highlighted[2]
            .iter()
            .filter(|token| token.kind == "code_variable")
            .map(|token| text_of(&source[2], token))
            .collect();
        assert_eq!(variables, ["$nom", "${nom}"]);
        assert!(highlighted[2]
            .iter()
            .any(|token| token.kind == "code_comment"
                && text_of(&source[2], token) == "# commentaire"));

        assert!(highlighted[3]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(&source[3], token) == "if"));
        assert!(highlighted[3]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(&source[3], token) == "then"));
        assert_eq!(
            highlighted[3]
                .iter()
                .filter(|token| token.kind == "code_string")
                .map(|token| text_of(&source[3], token))
                .collect::<Vec<_>>(),
            ["\"$nom\"", "\"x\""]
        );
        assert!(highlighted[5]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(&source[5], token) == "fi"));
    }

    #[test]
    fn markdown_code_blocks_are_recolored_only_when_language_is_known() {
        let source = lines(
            "# Titre\n\
             ```rust\n\
             fn main() {\n\
             \x20   let x = 42; // café\n\
             }\n\
             ```\n\
             ```inconnu\n\
             let x = 1;\n\
             ```\n\
             texte",
        );
        let parsed = Parser::new().parse(&source);
        let colored = highlight_markdown(&source, parsed);

        assert_eq!(colored.len(), source.len());
        assert_eq!(colored[0][0].kind, "h1");
        // Les fences conservent leurs jetons et leur langage.
        assert_eq!(colored[1][0].kind, "code_block");
        assert_eq!(
            colored[1][0].payload.get("lang").map(String::as_str),
            Some("rust")
        );
        assert_eq!(colored[5][0].kind, "code_block");

        assert!(colored[2]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(&source[2], token) == "fn"));
        assert!(colored[3]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(&source[3], token) == "let"));
        assert!(colored[3]
            .iter()
            .any(|token| token.kind == "code_number" && text_of(&source[3], token) == "42"));
        assert!(colored[3]
            .iter()
            .any(|token| token.kind == "code_comment" && text_of(&source[3], token) == "// café"));
        assert!(colored[3]
            .iter()
            .all(|token| token.kind.starts_with("code_")));

        // Langage inconnu : le bloc reste en `code_block`.
        assert!(colored[6][0].payload.contains_key("lang"));
        assert_eq!(colored[7].len(), 1);
        assert_eq!(colored[7][0].kind, "code_block");
        assert_eq!(colored[8][0].kind, "code_block");
        assert!(colored[9].is_empty());
    }

    #[test]
    fn markdown_multiline_state_survives_inside_a_code_block() {
        let source = lines("```c\n/* début\nfin */ int x;\n```");
        let parsed = Parser::new().parse(&source);
        let colored = highlight_markdown(&source, parsed);
        assert_eq!(colored[1].len(), 1);
        assert_eq!(colored[1][0].kind, "code_comment");
        assert!(colored[2]
            .iter()
            .any(|token| token.kind == "code_comment"
                && text_of(&source[2], token).contains("fin */")));
        assert!(colored[2]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(&source[2], token) == "int"));
    }

    #[test]
    fn highlight_handles_empty_lines_and_markdown_language() {
        let highlighted = highlight(&[String::new(), "  ".to_string()], Language::Rust);
        assert!(highlighted[0].is_empty());
        assert!(highlighted[1].is_empty());

        let markdown = highlight(&["# Titre".to_string()], Language::Markdown);
        assert_eq!(markdown[0][0].kind, "h1");
    }

    #[test]
    fn tokens_do_not_overlap_and_offsets_are_characters() {
        let source = lines(
            "let s = \"aé漢\"; // 💡 commentaire\n\
             let n = 1_000.5e3; let c = 'é';",
        );
        for language in [Language::Rust, Language::JavaScript, Language::TypeScript] {
            let highlighted = highlight(&source, language);
            for (line, tokens) in source.iter().zip(&highlighted) {
                assert_valid(line, tokens);
            }
        }
        let rust = highlight(&source, Language::Rust);
        let comment = rust[0]
            .iter()
            .find(|token| token.kind == "code_comment")
            .unwrap();
        assert_eq!(text_of(&source[0], comment), "// 💡 commentaire");
        assert_eq!(comment.end, source[0].chars().count());
    }

    #[test]
    fn go_java_csharp_kotlin_swift_tokens() {
        let go_source = lines(
            "package main\n\
             // café\n\
             func main() {\n\
             \x20   s := \"héllo\"\n\
             \x20   n := 42\n\
             \x20   brut := `ligne1\n\
             ligne2`\n\
             }",
        );
        let go = highlight(&go_source, Language::Go);
        for (line, tokens) in go_source.iter().zip(&go) {
            assert_valid(line, tokens);
        }
        assert!(go[0].iter().any(
            |token| token.kind == "code_keyword" && text_of(&go_source[0], token) == "package"
        ));
        assert_eq!(go[1].len(), 1);
        assert_eq!(go[1][0].kind, "code_comment");
        assert_eq!(text_of(&go_source[1], &go[1][0]), "// café");
        assert!(go[2]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(&go_source[2], token) == "func"));
        assert!(go[2]
            .iter()
            .any(|token| token.kind == "code_function" && text_of(&go_source[2], token) == "main"));
        assert!(go[3].iter().any(
            |token| token.kind == "code_string" && text_of(&go_source[3], token) == "\"héllo\""
        ));
        assert!(go[4]
            .iter()
            .any(|token| token.kind == "code_number" && text_of(&go_source[4], token) == "42"));
        // Chaîne brute Go au backtick : état multi-ligne, sans échappement.
        assert!(
            go[5]
                .iter()
                .any(|token| token.kind == "code_string"
                    && text_of(&go_source[5], token) == "`ligne1")
        );
        assert!(
            go[6]
                .iter()
                .any(|token| token.kind == "code_string"
                    && text_of(&go_source[6], token) == "ligne2`")
        );

        let java_source = lines(
            "public class Bonjour { // café\n\
             \x20   private String nom = \"héllo\";\n\
             \x20   public void saluer(int n) { return; }\n\
             }",
        );
        let java = highlight(&java_source, Language::Java);
        for (line, tokens) in java_source.iter().zip(&java) {
            assert_valid(line, tokens);
        }
        assert!(java[0].iter().any(
            |token| token.kind == "code_keyword" && text_of(&java_source[0], token) == "class"
        ));
        assert!(
            java[0]
                .iter()
                .any(|token| token.kind == "code_type"
                    && text_of(&java_source[0], token) == "Bonjour")
        );
        assert!(java[0]
            .iter()
            .any(|token| token.kind == "code_comment"
                && text_of(&java_source[0], token) == "// café"));
        assert!(java[1]
            .iter()
            .any(|token| token.kind == "code_type" && text_of(&java_source[1], token) == "String"));
        assert!(java[1]
            .iter()
            .any(|token| token.kind == "code_string"
                && text_of(&java_source[1], token) == "\"héllo\""));
        assert!(java[2]
            .iter()
            .any(|token| token.kind == "code_function"
                && text_of(&java_source[2], token) == "saluer"));
        assert!(java[2].iter().any(
            |token| token.kind == "code_keyword" && text_of(&java_source[2], token) == "return"
        ));

        let cs_source = lines(
            "public class Program {\n\
             \x20   // café\n\
             \x20   static void Main() { string s = \"héllo\"; int n = 42; }\n\
             }",
        );
        let cs = highlight(&cs_source, Language::CSharp);
        for (line, tokens) in cs_source.iter().zip(&cs) {
            assert_valid(line, tokens);
        }
        assert!(cs[0]
            .iter()
            .any(|token| token.kind == "code_type" && text_of(&cs_source[0], token) == "Program"));
        assert_eq!(cs[1].len(), 1);
        assert_eq!(cs[1][0].kind, "code_comment");
        assert!(cs[2]
            .iter()
            .any(|token| token.kind == "code_function" && text_of(&cs_source[2], token) == "Main"));
        assert!(
            cs[2]
                .iter()
                .any(|token| token.kind == "code_keyword"
                    && text_of(&cs_source[2], token) == "string")
        );
        assert!(cs[2].iter().any(
            |token| token.kind == "code_string" && text_of(&cs_source[2], token) == "\"héllo\""
        ));
        assert!(cs[2]
            .iter()
            .any(|token| token.kind == "code_number" && text_of(&cs_source[2], token) == "42"));

        let kotlin_source = lines(
            "fun saluer(nom: String): Int {\n\
             \x20   val message = \"héllo\" // café\n\
             \x20   return 42\n\
             }",
        );
        let kotlin = highlight(&kotlin_source, Language::Kotlin);
        for (line, tokens) in kotlin_source.iter().zip(&kotlin) {
            assert_valid(line, tokens);
        }
        assert!(kotlin[0].iter().any(
            |token| token.kind == "code_keyword" && text_of(&kotlin_source[0], token) == "fun"
        ));
        assert!(kotlin[0]
            .iter()
            .any(|token| token.kind == "code_function"
                && text_of(&kotlin_source[0], token) == "saluer"));
        assert!(kotlin[0].iter().any(
            |token| token.kind == "code_type" && text_of(&kotlin_source[0], token) == "String"
        ));
        assert!(kotlin[0]
            .iter()
            .any(|token| token.kind == "code_type" && text_of(&kotlin_source[0], token) == "Int"));
        assert!(kotlin[1]
            .iter()
            .any(|token| token.kind == "code_string"
                && text_of(&kotlin_source[1], token) == "\"héllo\""));
        assert!(kotlin[1]
            .iter()
            .any(|token| token.kind == "code_comment"
                && text_of(&kotlin_source[1], token) == "// café"));
        assert!(kotlin[2]
            .iter()
            .any(|token| token.kind == "code_number" && text_of(&kotlin_source[2], token) == "42"));

        let swift_source = lines(
            "func saluer(nom: String) -> Int {\n\
             \x20   let message = \"héllo\" // café\n\
             \x20   return 42\n\
             }",
        );
        let swift = highlight(&swift_source, Language::Swift);
        for (line, tokens) in swift_source.iter().zip(&swift) {
            assert_valid(line, tokens);
        }
        assert!(swift[0].iter().any(
            |token| token.kind == "code_keyword" && text_of(&swift_source[0], token) == "func"
        ));
        assert!(swift[0]
            .iter()
            .any(|token| token.kind == "code_function"
                && text_of(&swift_source[0], token) == "saluer"));
        assert!(
            swift[0]
                .iter()
                .any(|token| token.kind == "code_type"
                    && text_of(&swift_source[0], token) == "String")
        );
        assert!(swift[1]
            .iter()
            .any(|token| token.kind == "code_string"
                && text_of(&swift_source[1], token) == "\"héllo\""));
        assert!(swift[1]
            .iter()
            .any(|token| token.kind == "code_comment"
                && text_of(&swift_source[1], token) == "// café"));
        assert!(swift[2]
            .iter()
            .any(|token| token.kind == "code_number" && text_of(&swift_source[2], token) == "42"));
    }

    #[test]
    fn ruby_php_lua_tokens() {
        let ruby_source = lines(
            "# café\n\
             def saluer(nom)\n\
             \x20   message = \"héllo\"\n\
             \x20   return 42\n\
             end",
        );
        let ruby = highlight(&ruby_source, Language::Ruby);
        for (line, tokens) in ruby_source.iter().zip(&ruby) {
            assert_valid(line, tokens);
        }
        assert_eq!(ruby[0].len(), 1);
        assert_eq!(ruby[0][0].kind, "code_comment");
        assert_eq!(text_of(&ruby_source[0], &ruby[0][0]), "# café");
        assert!(ruby[1]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(&ruby_source[1], token) == "def"));
        assert!(ruby[1]
            .iter()
            .any(|token| token.kind == "code_function"
                && text_of(&ruby_source[1], token) == "saluer"));
        assert!(ruby[2]
            .iter()
            .any(|token| token.kind == "code_string"
                && text_of(&ruby_source[2], token) == "\"héllo\""));
        assert!(ruby[3].iter().any(
            |token| token.kind == "code_keyword" && text_of(&ruby_source[3], token) == "return"
        ));
        assert!(ruby[3]
            .iter()
            .any(|token| token.kind == "code_number" && text_of(&ruby_source[3], token) == "42"));
        assert!(ruby[4]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(&ruby_source[4], token) == "end"));

        let php_source = lines(
            "<?php\n\
             // café\n\
             $nom = \"héllo\";\n\
             function saluer(int $n): string { return $n; }",
        );
        let php = highlight(&php_source, Language::Php);
        for (line, tokens) in php_source.iter().zip(&php) {
            assert_valid(line, tokens);
        }
        assert_eq!(php[1].len(), 1);
        assert_eq!(php[1][0].kind, "code_comment");
        assert!(
            php[2]
                .iter()
                .any(|token| token.kind == "code_variable"
                    && text_of(&php_source[2], token) == "$nom")
        );
        assert!(php[2]
            .iter()
            .any(|token| token.kind == "code_string"
                && text_of(&php_source[2], token) == "\"héllo\""));
        assert!(php[3]
            .iter()
            .any(|token| token.kind == "code_keyword"
                && text_of(&php_source[3], token) == "function"));
        assert!(php[3].iter().any(
            |token| token.kind == "code_function" && text_of(&php_source[3], token) == "saluer"
        ));
        assert!(php[3]
            .iter()
            .any(|token| token.kind == "code_type" && text_of(&php_source[3], token) == "string"));

        let lua_source = lines(
            "-- café\n\
             function saluer(nom)\n\
             \x20   local message = \"héllo\"\n\
             \x20   return 42\n\
             end",
        );
        let lua = highlight(&lua_source, Language::Lua);
        for (line, tokens) in lua_source.iter().zip(&lua) {
            assert_valid(line, tokens);
        }
        assert_eq!(lua[0].len(), 1);
        assert_eq!(lua[0][0].kind, "code_comment");
        assert_eq!(text_of(&lua_source[0], &lua[0][0]), "-- café");
        assert!(lua[1]
            .iter()
            .any(|token| token.kind == "code_keyword"
                && text_of(&lua_source[1], token) == "function"));
        assert!(lua[1].iter().any(
            |token| token.kind == "code_function" && text_of(&lua_source[1], token) == "saluer"
        ));
        assert!(
            lua[2]
                .iter()
                .any(|token| token.kind == "code_keyword"
                    && text_of(&lua_source[2], token) == "local")
        );
        assert!(lua[2]
            .iter()
            .any(|token| token.kind == "code_string"
                && text_of(&lua_source[2], token) == "\"héllo\""));
        assert!(lua[3]
            .iter()
            .any(|token| token.kind == "code_number" && text_of(&lua_source[3], token) == "42"));
        assert!(lua[4]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(&lua_source[4], token) == "end"));
    }

    #[test]
    fn sql_tokens_are_case_insensitive() {
        let source = lines(
            "-- café\n\
             select nom, COUNT(*) from clients where age >= 42;\n\
             INSERT INTO clients (nom) VALUES ('l''été');",
        );
        let sql = highlight(&source, Language::Sql);
        for (line, tokens) in source.iter().zip(&sql) {
            assert_valid(line, tokens);
        }
        assert_eq!(sql[0].len(), 1);
        assert_eq!(sql[0][0].kind, "code_comment");
        assert_eq!(text_of(&source[0], &sql[0][0]), "-- café");
        for keyword in ["select", "from", "where"] {
            assert!(
                sql[1]
                    .iter()
                    .any(|token| token.kind == "code_keyword"
                        && text_of(&source[1], token) == keyword),
                "mot-clé SQL manquant : {keyword}"
            );
        }
        assert!(sql[1]
            .iter()
            .any(|token| token.kind == "code_function" && text_of(&source[1], token) == "COUNT"));
        assert!(sql[1]
            .iter()
            .any(|token| token.kind == "code_number" && text_of(&source[1], token) == "42"));
        for keyword in ["INSERT", "INTO", "VALUES"] {
            assert!(
                sql[2]
                    .iter()
                    .any(|token| token.kind == "code_keyword"
                        && text_of(&source[2], token) == keyword)
            );
        }
        assert!(sql[2]
            .iter()
            .any(|token| token.kind == "code_string" && text_of(&source[2], token) == "'l''été'"));
    }

    #[test]
    fn html_css_tokens() {
        let html_source = lines(
            "<!-- café -->\n\
             <div class=\"boîte\">Texte</div>",
        );
        let html = highlight(&html_source, Language::Html);
        for (line, tokens) in html_source.iter().zip(&html) {
            assert_valid(line, tokens);
        }
        assert_eq!(html[0].len(), 1);
        assert_eq!(html[0][0].kind, "code_comment");
        assert_eq!(text_of(&html_source[0], &html[0][0]), "<!-- café -->");
        assert!(html[1].iter().any(
            |token| token.kind == "code_attribute" && text_of(&html_source[1], token) == "<div"
        ));
        assert!(html[1]
            .iter()
            .any(|token| token.kind == "code_string"
                && text_of(&html_source[1], token) == "\"boîte\""));
        assert!(html[1]
            .iter()
            .any(|token| token.kind == "code_attribute"
                && text_of(&html_source[1], token) == "</div"));

        let css_source = lines(
            "/* café */\n\
             @media screen { .boîte { color: \"rouge\"; width: 42px; background: #fff; } }",
        );
        let css = highlight(&css_source, Language::Css);
        for (line, tokens) in css_source.iter().zip(&css) {
            assert_valid(line, tokens);
        }
        assert_eq!(css[0].len(), 1);
        assert_eq!(css[0][0].kind, "code_comment");
        assert!(css[1]
            .iter()
            .any(|token| token.kind == "code_attribute"
                && text_of(&css_source[1], token) == "@media"));
        assert!(css[1].iter().any(
            |token| token.kind == "code_attribute" && text_of(&css_source[1], token) == "color"
        ));
        assert!(css[1]
            .iter()
            .any(|token| token.kind == "code_string"
                && text_of(&css_source[1], token) == "\"rouge\""));
        assert!(css[1]
            .iter()
            .any(|token| token.kind == "code_number" && text_of(&css_source[1], token) == "42px"));
        assert!(css[1]
            .iter()
            .any(|token| token.kind == "code_number" && text_of(&css_source[1], token) == "#fff"));
    }

    #[test]
    fn json_yaml_toml_tokens() {
        let json_line = "{\"nom\": \"héllo\", \"age\": 42, \"actif\": true, \"vide\": null}";
        let json = highlight(&[json_line.to_string()], Language::Json);
        assert_valid(json_line, &json[0]);
        assert!(json[0]
            .iter()
            .any(|token| token.kind == "code_string" && text_of(json_line, token) == "\"nom\""));
        assert!(json[0]
            .iter()
            .any(|token| token.kind == "code_string" && text_of(json_line, token) == "\"héllo\""));
        assert!(json[0]
            .iter()
            .any(|token| token.kind == "code_number" && text_of(json_line, token) == "42"));
        for keyword in ["true", "null"] {
            assert!(json[0]
                .iter()
                .any(|token| token.kind == "code_keyword" && text_of(json_line, token) == keyword));
        }

        let yaml_source = lines(
            "# café\n\
             nom: \"héllo\"\n\
             age: 42\n\
             actif: true\n\
             sous-titre: café",
        );
        let yaml = highlight(&yaml_source, Language::Yaml);
        for (line, tokens) in yaml_source.iter().zip(&yaml) {
            assert_valid(line, tokens);
        }
        assert_eq!(yaml[0].len(), 1);
        assert_eq!(yaml[0][0].kind, "code_comment");
        assert!(
            yaml[1]
                .iter()
                .any(|token| token.kind == "code_variable"
                    && text_of(&yaml_source[1], token) == "nom")
        );
        assert!(yaml[1]
            .iter()
            .any(|token| token.kind == "code_string"
                && text_of(&yaml_source[1], token) == "\"héllo\""));
        assert!(yaml[2]
            .iter()
            .any(|token| token.kind == "code_number" && text_of(&yaml_source[2], token) == "42"));
        assert!(
            yaml[3]
                .iter()
                .any(|token| token.kind == "code_keyword"
                    && text_of(&yaml_source[3], token) == "true")
        );
        assert!(yaml[4].iter().any(|token| token.kind == "code_variable"
            && text_of(&yaml_source[4], token) == "sous-titre"));

        let toml_source = lines(
            "# café\n\
             nom = \"héllo\"\n\
             age = 42\n\
             actif = true\n\
             texte = \"\"\"ligne1\n\
             ligne2\"\"\"",
        );
        let toml = highlight(&toml_source, Language::Toml);
        for (line, tokens) in toml_source.iter().zip(&toml) {
            assert_valid(line, tokens);
        }
        assert_eq!(toml[0].len(), 1);
        assert_eq!(toml[0][0].kind, "code_comment");
        assert!(
            toml[1]
                .iter()
                .any(|token| token.kind == "code_variable"
                    && text_of(&toml_source[1], token) == "nom")
        );
        assert!(toml[1]
            .iter()
            .any(|token| token.kind == "code_string"
                && text_of(&toml_source[1], token) == "\"héllo\""));
        assert!(toml[2]
            .iter()
            .any(|token| token.kind == "code_number" && text_of(&toml_source[2], token) == "42"));
        assert!(
            toml[3]
                .iter()
                .any(|token| token.kind == "code_keyword"
                    && text_of(&toml_source[3], token) == "true")
        );
        assert!(toml[4].iter().any(|token| token.kind == "code_string"
            && text_of(&toml_source[4], token) == "\"\"\"ligne1"));
        assert!(toml[5].iter().any(|token| token.kind == "code_string"
            && text_of(&toml_source[5], token) == "ligne2\"\"\""));
    }

    #[test]
    fn markdown_fences_recognize_new_languages() {
        let source = vec![
            "```go".to_string(),
            "func main() {}".to_string(),
            "```".to_string(),
            "```json".to_string(),
            "{\"clé\": 42}".to_string(),
            "```".to_string(),
            "```html".to_string(),
            "<div class=\"x\">x</div>".to_string(),
            "```".to_string(),
        ];
        let parsed = Parser::new().parse(&source);
        let colored = highlight_markdown(&source, parsed);
        assert!(colored[1]
            .iter()
            .any(|token| token.kind == "code_keyword" && text_of(&source[1], token) == "func"));
        assert!(colored[4]
            .iter()
            .any(|token| token.kind == "code_string" && text_of(&source[4], token) == "\"clé\""));
        assert!(colored[4]
            .iter()
            .any(|token| token.kind == "code_number" && text_of(&source[4], token) == "42"));
        assert!(colored[7]
            .iter()
            .any(|token| token.kind == "code_attribute" && text_of(&source[7], token) == "<div"));
        assert!(colored[7]
            .iter()
            .any(|token| token.kind == "code_string" && text_of(&source[7], token) == "\"x\""));
        for fence in [0, 2, 3, 5, 6, 8] {
            assert_eq!(colored[fence][0].kind, "code_block");
        }
    }

    #[test]
    fn scanner_never_panics_and_keeps_tokens_valid_on_odd_lines() {
        let samples = [
            "",
            " ",
            "\"'",
            "/*",
            "//",
            "#",
            "@",
            "<",
            "`",
            "\\",
            "é漢",
            "0x",
            "r#\"",
            "]]",
            "-->",
            "<div class=\"x",
            "<!--",
            "/* café",
            "\"\"\"",
            "--[[",
            "select 'a''b'",
            "''",
            "<!",
            "@-",
        ];
        let source: Vec<String> = samples.iter().map(|sample| (*sample).to_string()).collect();
        for language in Language::CODE_LANGUAGES {
            let highlighted = highlight(&source, language);
            assert_eq!(highlighted.len(), source.len());
            for (line, tokens) in source.iter().zip(&highlighted) {
                assert_valid(line, tokens);
            }
        }
    }
}
