//! Export HTML/EPUB/PDF et import de documents, avec repli HTML sûr.
//!
//! Portage de `gunterdown/export.py`. Les outils externes (pandoc, xelatex)
//! sont optionnels ; la présence d'un outil est vérifiée dans `PATH`, les
//! commandes sont lancées sans shell avec une durée maximale d'exécution.

use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use regex::Regex;

use crate::config;
use crate::template;

// ---------------------------------------------------------------------------
// Expressions régulières statiques
// ---------------------------------------------------------------------------

static CODE_RE: OnceLock<Regex> = OnceLock::new();
static LINK_RE: OnceLock<Regex> = OnceLock::new();
static BOLD_RE: OnceLock<Regex> = OnceLock::new();
static ITALIC_RE: OnceLock<Regex> = OnceLock::new();
static PLACEHOLDER_RE: OnceLock<Regex> = OnceLock::new();
static DANGEROUS_SCHEME_RE: OnceLock<Regex> = OnceLock::new();
static SCHEME_RE: OnceLock<Regex> = OnceLock::new();
static ALLOWED_SCHEME_RE: OnceLock<Regex> = OnceLock::new();
static FENCE_OPEN_RE: OnceLock<Regex> = OnceLock::new();
static ITEM_RE: OnceLock<Regex> = OnceLock::new();
static ATX_RE: OnceLock<Regex> = OnceLock::new();
static SETEXT_UNDERLINE_RE: OnceLock<Regex> = OnceLock::new();

fn compiled(cell: &'static OnceLock<Regex>, source: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(source).expect("expression régulière statique valide"))
}

// ---------------------------------------------------------------------------
// Échappement HTML (même comportement que html.escape de Python)
// ---------------------------------------------------------------------------

/// Remplace `&`, `<`, `>`, `"` et `'` par leurs entités HTML.
fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            other => out.push(other),
        }
    }
    out
}

/// Décode une entité HTML simple, une seule passe (comme html.unescape).
fn decode_entity(input: &str) -> Option<(String, usize)> {
    let rest = input.strip_prefix('&')?;
    let end = rest.find(';')?;
    if end == 0 || end > 32 {
        return None;
    }
    let name = &rest[..end];
    let decoded = if let Some(hex) = name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
        u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)?
    } else if let Some(decimal) = name.strip_prefix('#') {
        decimal.parse::<u32>().ok().and_then(char::from_u32)?
    } else {
        match name {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            "nbsp" => '\u{00a0}',
            "copy" => '©',
            "reg" => '®',
            "trade" => '™',
            "hellip" => '…',
            "mdash" => '—',
            "ndash" => '–',
            "lsquo" => '‘',
            "rsquo" => '’',
            "ldquo" => '“',
            "rdquo" => '”',
            "laquo" => '«',
            "raquo" => '»',
            "euro" => '€',
            "pound" => '£',
            "deg" => '°',
            "times" => '×',
            "divide" => '÷',
            "middot" => '·',
            _ => return None,
        }
    };
    Some((decoded.to_string(), end + 2))
}

/// Décode les entités HTML présentes dans une URL capturée.
fn unescape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(index) = rest.find('&') {
        out.push_str(&rest[..index]);
        rest = &rest[index..];
        if let Some((value, consumed)) = decode_entity(rest) {
            out.push_str(&value);
            rest = &rest[consumed..];
        } else {
            out.push('&');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}

// ---------------------------------------------------------------------------
// Sous-ensemble Markdown en ligne
// ---------------------------------------------------------------------------

/// Rend un sous-ensemble sûr du Markdown en ligne (code, liens, gras, italique).
///
/// Le texte est d'abord échappé, puis les liens sont analysés sur ce texte
/// échappé (l'URL est déséchappée pour contrôler son schéma). Les schémas
/// actifs et inconnus sont refusés : seuls http, https et mailto passent.
pub fn inline(text: &str) -> String {
    let escaped = escape_html(text);
    let mut stash: Vec<String> = Vec::new();

    let code = compiled(&CODE_RE, r"`([^`]+)`");
    let current = code
        .replace_all(&escaped, |caps: &regex::Captures<'_>| {
            let index = stash.len();
            stash.push(format!("<code>{}</code>", &caps[1]));
            format!("\x00{index}\x00")
        })
        .into_owned();

    // Le groupe 2 est l'URL échappée ; on la déséchappe avant analyse, comme
    // le fait Python avec html.unescape.
    let link = compiled(&LINK_RE, r"\[([^\]]+)\]\(([^)]*)\)");
    let dangerous = compiled(
        &DANGEROUS_SCHEME_RE,
        r"(?i)^(?:javascript|data|vbscript|file):",
    );
    let scheme = compiled(&SCHEME_RE, r"^[a-zA-Z][\w+.-]*:");
    let allowed = compiled(&ALLOWED_SCHEME_RE, r"(?i)^https?:|^mailto:");
    let current = link
        .replace_all(&current, |caps: &regex::Captures<'_>| {
            let label = &caps[1];
            let url = unescape_html(&caps[2]);
            let url = url.trim();
            if dangerous.is_match(url) {
                return label.to_string();
            }
            if scheme.is_match(url) && !allowed.is_match(url) {
                return label.to_string();
            }
            let index = stash.len();
            stash.push(format!("<a href=\"{}\">{}</a>", escape_html(url), label));
            format!("\x00{index}\x00")
        })
        .into_owned();

    let bold = compiled(&BOLD_RE, r"\*\*(.+?)\*\*");
    let current = bold
        .replace_all(&current, |caps: &regex::Captures<'_>| {
            format!("<strong>{}</strong>", &caps[1])
        })
        .into_owned();

    let current = replace_italic(&current);

    let placeholder = compiled(&PLACEHOLDER_RE, "\x00(\\d+)\x00");
    placeholder
        .replace_all(&current, |caps: &regex::Captures<'_>| {
            caps[1]
                .parse::<usize>()
                .ok()
                .and_then(|index| stash.get(index).cloned())
                .unwrap_or_default()
        })
        .into_owned()
}

/// Remplace `*texte*` sans toucher aux étoiles précédées d'une étoile.
///
/// Le crate `regex` ne gère pas les lookbehind ; on reproduit donc le
/// `(?<!\*)\*([^*]+)\*` de Python en filtrant les correspondances.
fn replace_italic(text: &str) -> String {
    let italic = compiled(&ITALIC_RE, r"\*([^*]+)\*");
    let mut output = String::with_capacity(text.len());
    let mut position = 0usize;
    let mut search_from = 0usize;
    while let Some(caps) = italic.captures(&text[search_from..]) {
        let matched = caps.get(0).expect("groupe 0 toujours présent");
        let start = search_from + matched.start();
        let end = search_from + matched.end();
        if start > 0 && text.as_bytes()[start - 1] == b'*' {
            // Python avance d'un caractère après un lookbehind négatif échoué.
            search_from = start + 1;
            continue;
        }
        output.push_str(&text[position..start]);
        output.push_str("<em>");
        output.push_str(&caps[1]);
        output.push_str("</em>");
        position = end;
        search_from = end;
    }
    output.push_str(&text[position..]);
    output
}

// ---------------------------------------------------------------------------
// HTML autonome de repli
// ---------------------------------------------------------------------------

/// Génère un HTML autonome échappé (titres, listes, citations, code, liens).
pub fn basic_html(text: &str, title: &str) -> String {
    let mut anchors = std::collections::HashMap::new();
    for (row, _level, _heading, anchor) in template::headings(text) {
        anchors.insert(row, anchor);
    }

    let mut output: Vec<String> = vec![
        "<!doctype html><html lang=\"fr\"><meta charset=\"utf-8\">".to_string(),
        "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">".to_string(),
        format!("<title>{}</title>", escape_html(title)),
        "<style>body{max-width:52rem;margin:3rem auto;padding:0 1rem;font:18px/1.6 system-ui}pre{overflow:auto;background:#eee;padding:1rem}blockquote{border-left:3px solid #999;padding-left:1rem}</style><body>".to_string(),
    ];

    let lines: Vec<&str> = text.split('\n').collect();
    let mut fence = String::new();
    let mut metadata = false;
    let mut list_type = "";

    let fence_open = compiled(&FENCE_OPEN_RE, r"^ {0,3}(`{3,}|~{3,})");
    let item_re = compiled(&ITEM_RE, r"^\s*([-+*]|\d+[.)])\s+(.*)");
    let atx_re = compiled(&ATX_RE, r"^\s*(#{1,6})\s+(.*?)(?:\s+#+)?\s*$");
    let underline_re = compiled(&SETEXT_UNDERLINE_RE, r"^\s*[=-]+\s*$");

    for (row, line) in lines.iter().enumerate() {
        let line = *line;

        if row == 0 && line.trim() == "---" {
            metadata = true;
            continue;
        }
        if metadata {
            if matches!(line.trim(), "---" | "...") {
                metadata = false;
            }
            continue;
        }

        if !fence.is_empty() {
            if closes_fence(line, &fence) {
                output.push("</code></pre>".to_string());
                fence.clear();
            } else {
                output.push(format!("{}\n", escape_html(line)));
            }
            continue;
        }

        let marker = fence_open.captures(line);
        let item = item_re.captures(line);
        let kind = match &item {
            Some(caps) => {
                if caps[1].chars().next().is_some_and(char::is_numeric) {
                    "ol"
                } else {
                    "ul"
                }
            }
            None => "",
        };
        if !list_type.is_empty() && kind != list_type {
            output.push(format!("</{list_type}>"));
            list_type = "";
        }

        if let Some(caps) = &marker {
            output.push("<pre><code>".to_string());
            fence = caps[1].to_string();
        } else if anchors.contains_key(&row) {
            let atx = atx_re.captures(line);
            let (level, heading_text) = match &atx {
                Some(caps) => (caps[1].len(), caps.get(2).map_or("", |m| m.as_str())),
                None => {
                    let level = if lines.get(row + 1).is_some_and(|next| next.contains('=')) {
                        1
                    } else {
                        2
                    };
                    (level, line)
                }
            };
            let anchor = &anchors[&row];
            output.push(format!(
                "<h{level} id=\"{anchor}\">{}</h{level}>",
                inline(heading_text)
            ));
        } else if row > 0 && anchors.contains_key(&(row - 1)) && underline_re.is_match(line) {
            continue;
        } else if let Some(caps) = &item {
            if list_type.is_empty() {
                output.push(format!("<{kind}>"));
                list_type = kind;
            }
            output.push(format!("<li>{}</li>", inline(&caps[2])));
        } else if let Some(quoted) = line.strip_prefix('>') {
            output.push(format!(
                "<blockquote>{}</blockquote>",
                inline(quoted.trim_start())
            ));
        } else if !line.trim().is_empty() {
            output.push(format!("<p>{}</p>", inline(line)));
        }
    }

    if !list_type.is_empty() {
        output.push(format!("</{list_type}>"));
    }
    if !fence.is_empty() {
        output.push("</code></pre>".to_string());
    }
    format!("{}\n</body></html>\n", output.join("\n"))
}

/// Indique si une ligne ferme le bloc de code ouvert par `fence`.
fn closes_fence(line: &str, fence: &str) -> bool {
    let Some(first) = fence.chars().next() else {
        return false;
    };
    let required = fence.chars().count();
    let mut chars = line.chars().peekable();

    let mut leading = 0;
    while leading < 3 && chars.peek() == Some(&' ') {
        chars.next();
        leading += 1;
    }

    let mut count = 0;
    while chars.peek() == Some(&first) {
        chars.next();
        count += 1;
    }
    if count < required {
        return false;
    }
    chars.all(|ch| ch.is_whitespace())
}

// ---------------------------------------------------------------------------
// Exécution bornée d'un outil externe
// ---------------------------------------------------------------------------

pub struct ToolOutput {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// Lance une commande sans shell, avec entrée facultative et délai maximal.
///
/// stdout et stderr sont lus dans des threads pour éviter tout interblocage.
/// En cas de dépassement, le processus est tué puis les threads sont rejoints.
pub fn run_tool(
    program: &str,
    args: &[OsString],
    input: Option<&[u8]>,
    timeout: Duration,
) -> Result<ToolOutput, String> {
    run_tool_in(program, args, input, timeout, None)
}

/// Lance une commande dans un répertoire donné (ou le répertoire courant).
pub fn run_tool_in(
    program: &str,
    args: &[OsString],
    input: Option<&[u8]>,
    timeout: Duration,
    current_dir: Option<&Path>,
) -> Result<ToolOutput, String> {
    let mut command = Command::new(program);
    if let Some(directory) = current_dir {
        command.current_dir(directory);
    }
    command
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if input.is_some() {
        command.stdin(Stdio::piped());
    } else {
        command.stdin(Stdio::null());
    }

    let mut child = command
        .spawn()
        .map_err(|error| format!("Impossible d'exécuter {program} : {error}"))?;

    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();
    let stdin_pipe = child.stdin.take();

    let stdout_thread = thread::spawn(move || {
        let mut buffer = Vec::new();
        if let Some(mut pipe) = stdout_pipe {
            let _ = pipe.read_to_end(&mut buffer);
        }
        buffer
    });
    let stderr_thread = thread::spawn(move || {
        let mut buffer = Vec::new();
        if let Some(mut pipe) = stderr_pipe {
            let _ = pipe.read_to_end(&mut buffer);
        }
        buffer
    });

    let stdin_thread = match (stdin_pipe, input) {
        (Some(mut pipe), Some(data)) => {
            let data = data.to_vec();
            Some(thread::spawn(move || {
                let _ = pipe.write_all(&data);
            }))
        }
        _ => None,
    };

    let deadline = Instant::now() + timeout;
    let waited = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err(format!(
                        "Délai dépassé ({} s) pour {program}",
                        timeout.as_secs()
                    ));
                }
                thread::sleep(Duration::from_millis(10));
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                break Err(format!("Attente de {program} impossible : {error}"));
            }
        }
    };

    let stdout = stdout_thread.join().unwrap_or_default();
    let stderr = stderr_thread.join().unwrap_or_default();
    if let Some(handle) = stdin_thread {
        let _ = handle.join();
    }

    let status = waited?;
    Ok(ToolOutput {
        status,
        stdout,
        stderr,
    })
}

/// Cherche un exécutable dans `PATH` sans lancer de shell.
fn which(program: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    for directory in env::split_paths(&path) {
        let candidate = directory.join(program);
        if is_executable(&candidate) {
            return Some(candidate);
        }
    }
    None
}

fn is_executable(path: &Path) -> bool {
    let Ok(metadata) = fs::metadata(path) else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

// ---------------------------------------------------------------------------
// Dossier temporaire nettoyé à la sortie
// ---------------------------------------------------------------------------

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Result<Self, String> {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let root = env::temp_dir();
        let mut last_error = None;
        for _ in 0..128 {
            let sequence = COUNTER.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0);
            let path = root.join(format!(
                "{prefix}{}-{}-{}",
                std::process::id(),
                sequence,
                nanos
            ));
            match fs::create_dir(&path) {
                Ok(()) => {
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o700));
                    }
                    return Ok(Self { path });
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    last_error = Some(error);
                }
                Err(error) => {
                    last_error = Some(error);
                    break;
                }
            }
        }
        let detail = last_error
            .map(|error| format!(" : {error}"))
            .unwrap_or_default();
        Err(format!("Impossible de créer un dossier temporaire{detail}"))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

// ---------------------------------------------------------------------------
// Export
// ---------------------------------------------------------------------------

/// Exporte en HTML, EPUB ou PDF via pandoc, avec repli HTML intégré.
pub fn export(text: &str, path: &Path, format: &str) -> Result<(), String> {
    export_with(text, path, format, &|name| which(name).is_some())
}

/// Variante testable de [`export`] : `available` dit si un outil est présent.
fn export_with(
    text: &str,
    path: &Path,
    format: &str,
    available: &dyn Fn(&str) -> bool,
) -> Result<(), String> {
    if !matches!(format, "html" | "epub" | "pdf") {
        return Err("Format attendu : html, epub ou pdf".to_string());
    }

    if !available("pandoc") {
        if format != "html" {
            return Err("pandoc est nécessaire pour EPUB/PDF".to_string());
        }
        let stem = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        let html = basic_html(text, &stem);
        return config::atomic_write(path, html.as_bytes()).map_err(|error| error.to_string());
    }

    if format == "pdf" && !available("xelatex") {
        return Err("xelatex est nécessaire pour le PDF".to_string());
    }

    let directory = TempDir::new("gunterdown-export-")?;
    let target = directory.path.join(format!("article.{format}"));
    let mut args: Vec<OsString> = vec![
        "--from=markdown".into(),
        "--standalone".into(),
        "--output".into(),
        target.clone().into_os_string(),
    ];
    if format == "pdf" {
        args.push("--pdf-engine=xelatex".into());
    }

    let output = run_tool(
        "pandoc",
        &args,
        Some(text.as_bytes()),
        Duration::from_secs(60),
    )?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            "Échec de pandoc".to_string()
        } else {
            stderr
        });
    }

    let bytes = fs::read(&target)
        .map_err(|error| format!("Lecture du résultat pandoc impossible : {error}"))?;
    // Publication atomique sur le système de fichiers de la destination,
    // uniquement après une conversion complète.
    config::atomic_write(path, &bytes).map_err(|error| error.to_string())
}

// ---------------------------------------------------------------------------
// Import
// ---------------------------------------------------------------------------

/// Lit un document texte, ou le convertit depuis org/rst avec pandoc.
pub fn import_document(path: &Path) -> Result<String, String> {
    import_document_with(path, &|name| which(name).is_some())
}

fn import_document_with(path: &Path, available: &dyn Fn(&str) -> bool) -> Result<String, String> {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.to_ascii_lowercase())
        .unwrap_or_default();

    match extension.as_str() {
        "txt" | "md" | "markdown" => fs::read_to_string(path).map_err(|error| error.to_string()),
        "org" | "rst" => {
            if !available("pandoc") {
                return Err("pandoc est nécessaire pour cet import".to_string());
            }
            let absolute = config::absolute(path);
            let args: Vec<OsString> =
                vec![absolute.into_os_string(), "-t".into(), "markdown".into()];
            let output = run_tool("pandoc", &args, None, Duration::from_secs(30))?;
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
                return Err(if stderr.is_empty() {
                    "Échec de pandoc".to_string()
                } else {
                    stderr
                });
            }
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        }
        _ => Err("Import accepté : txt, md, markdown, org, rst".to_string()),
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    static SCRATCH_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    struct Scratch {
        directory: PathBuf,
    }

    impl Scratch {
        fn new() -> Self {
            let sequence = SCRATCH_SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0);
            let directory = env::temp_dir().join(format!(
                "gunterdown-export-test-{}-{}-{}",
                std::process::id(),
                sequence,
                nanos
            ));
            fs::create_dir_all(&directory).expect("dossier de test créé");
            Self { directory }
        }

        fn path(&self, name: &str) -> PathBuf {
            self.directory.join(name)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.directory);
        }
    }

    #[test]
    fn inline_escapes_markdown_and_blocks_active_schemes() {
        assert_eq!(inline("<b>&\"'"), "&lt;b&gt;&amp;&quot;&#x27;");
        assert_eq!(inline("`<b>`"), "<code>&lt;b&gt;</code>");
        assert_eq!(
            inline("**gras** *ital*"),
            "<strong>gras</strong> <em>ital</em>"
        );

        assert_eq!(
            inline("[ok](https://example.test)"),
            "<a href=\"https://example.test\">ok</a>"
        );
        assert_eq!(
            inline("[x](https://a.test/?a=1&b=2)"),
            "<a href=\"https://a.test/?a=1&amp;b=2\">x</a>"
        );
        assert_eq!(
            inline("[x](mailto:a@b.test)"),
            "<a href=\"mailto:a@b.test\">x</a>"
        );
        assert_eq!(
            inline("[x](HTTPS://example.test)"),
            "<a href=\"HTTPS://example.test\">x</a>"
        );

        assert_eq!(inline("[bad](javascript:alert)"), "bad");
        assert_eq!(inline("[bad](JavaScript:alert)"), "bad");
        assert_eq!(inline("[bad](data:text/html,hi)"), "bad");
        assert_eq!(inline("[bad](vbscript:msgbox)"), "bad");
        assert_eq!(inline("[bad](file:///etc/passwd)"), "bad");
        assert_eq!(inline("[bad](ftp://example.test)"), "bad");
    }

    #[test]
    fn basic_html_matches_python_safety_case() {
        let text = "---\ntitle: hidden\n---\n# Café\n## Café\n<script>alert(1)</script>\n[bad](javascript:alert)\n[ok](https://example.test)\n- one\n- two\n1. first\n> quote\n```\n<b>code</b>\n```";
        let result = basic_html(text, "Article");
        assert!(result.contains("id=\"cafe-1\""), "{result}");
        assert!(!result.contains("<script>"), "{result}");
        assert!(!result.contains("href=\"javascript:"), "{result}");
        assert!(result.contains("&lt;b&gt;code&lt;/b&gt;"), "{result}");
        assert!(
            result.contains("<a href=\"https://example.test\">ok</a>"),
            "{result}"
        );
        assert!(result.contains("<ul>"), "{result}");
        assert!(result.contains("<ol>"), "{result}");
        assert!(!result.contains("title: hidden"), "{result}");
        assert!(
            result.contains("<blockquote>quote</blockquote>"),
            "{result}"
        );
        assert!(result.starts_with("<!doctype html><html lang=\"fr\">"));
        assert!(result.contains("<meta charset=\"utf-8\">"));
        assert!(result.contains("<title>Article</title>"));
    }

    #[test]
    fn basic_html_handles_titles_setext_duplicates_and_lists() {
        let html = basic_html("Title\n===\n\n## Café\n## Café\n\n1. one\n2. two", "T");
        assert!(html.contains("<h1 id=\"title\">Title</h1>"), "{html}");
        assert!(html.contains("<h2 id=\"cafe\">Café</h2>"), "{html}");
        assert!(html.contains("<h2 id=\"cafe-1\">Café</h2>"), "{html}");
        assert!(!html.contains("==="), "{html}");
        assert!(
            html.contains("<ol>\n<li>one</li>\n<li>two</li>\n</ol>"),
            "{html}"
        );

        let switched = basic_html("- a\n1. b", "T");
        assert!(
            switched.contains("<ul>\n<li>a</li>\n</ul>\n<ol>\n<li>b</li>\n</ol>"),
            "{switched}"
        );

        let escaped_title = basic_html("x", "<T & \"'");
        assert!(
            escaped_title.contains("<title>&lt;T &amp; &quot;&#x27;</title>"),
            "{escaped_title}"
        );
    }

    #[test]
    fn basic_html_skips_fenced_code_headings() {
        let html = basic_html("```\n# hidden\n```\n# visible", "T");
        assert!(!html.contains("id=\"hidden\""), "{html}");
        assert!(html.contains("<h1 id=\"visible\">visible</h1>"), "{html}");
        assert!(!html.contains("&lt;pre&gt;"), "{html}");
    }

    #[test]
    fn export_falls_back_to_html_and_reports_missing_tools() {
        let scratch = Scratch::new();
        let path = scratch.path("article.html");

        // pandoc absent : repli HTML intégré, titre = nom sans extension.
        export_with("# Title", &path, "html", &|_| false).expect("repli HTML");
        let content = fs::read_to_string(&path).expect("HTML écrit");
        assert!(content.contains("<h1 id=\"title\">Title</h1>"), "{content}");
        assert!(content.contains("<title>article</title>"), "{content}");

        // pandoc absent : EPUB et PDF refusés.
        let pdf = scratch.path("article.pdf");
        assert_eq!(
            export_with("# Title", &pdf, "pdf", &|_| false).unwrap_err(),
            "pandoc est nécessaire pour EPUB/PDF"
        );
        assert!(!pdf.exists());
        assert_eq!(
            export_with("# Title", &scratch.path("article.epub"), "epub", &|_| false).unwrap_err(),
            "pandoc est nécessaire pour EPUB/PDF"
        );

        // pandoc présent mais xelatex absent : PDF refusé avant tout appel.
        assert_eq!(
            export_with("# Title", &pdf, "pdf", &|name| name == "pandoc").unwrap_err(),
            "xelatex est nécessaire pour le PDF"
        );
        assert!(!pdf.exists());

        // Format inconnu.
        assert_eq!(
            export_with("", &path, "invalid", &|_| false).unwrap_err(),
            "Format attendu : html, epub ou pdf"
        );
    }

    #[test]
    fn import_reads_text_and_rejects_unknown_formats() {
        let scratch = Scratch::new();

        let text = scratch.path("article.txt");
        fs::write(&text, "hello").expect("écriture du texte");
        assert_eq!(import_document(&text).expect("import txt"), "hello");

        let markdown = scratch.path("NOTES.MD");
        fs::write(&markdown, "# Titre").expect("écriture du markdown");
        assert_eq!(
            import_document(&markdown).expect("import md (extension en majuscules)"),
            "# Titre"
        );

        let org = scratch.path("article.org");
        fs::write(&org, "* Title").expect("écriture de l'org");
        assert_eq!(
            import_document_with(&org, &|_| false).unwrap_err(),
            "pandoc est nécessaire pour cet import"
        );

        let unknown = scratch.path("bad.exe");
        assert_eq!(
            import_document(&unknown).unwrap_err(),
            "Import accepté : txt, md, markdown, org, rst"
        );
    }
}
