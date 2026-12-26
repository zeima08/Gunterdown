//! Modèle de document indépendant de curses, avec historique borné.
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use std::time::{Instant, UNIX_EPOCH};

use regex::Regex;

use crate::config;

#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub start: usize,
    pub removed: String,
    pub inserted: String,
    pub before: (usize, usize),
    pub after: (usize, usize),
}

#[derive(Debug)]
pub enum SaveError {
    NoName,
    ExternalChange,
    Io(io::Error),
}

impl fmt::Display for SaveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoName => write!(formatter, "Aucun nom de fichier"),
            Self::ExternalChange => write!(formatter, "Le fichier a changé sur disque"),
            Self::Io(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for SaveError {}

/// Texte modifiable avec curseur, sélection et enregistrement atomique.
pub struct Buffer {
    pub id: u64,
    pub newline_style: String,
    pub lines: Vec<String>,
    pub row: usize,
    pub col: usize,
    pub path: Option<PathBuf>,
    pub anchor: Option<(usize, usize)>,
    pub undo_stack: Vec<Change>,
    pub redo_stack: Vec<Change>,
    pub saved_text: String,
    pub exists: bool,
    pub disk_stamp: Option<(u128, u64)>,
    pub last_edit: Instant,
    pub revision: u64,
}

impl Buffer {
    pub fn new(text: &str) -> Self {
        let newline_style = if text.contains("\r\n") { "\r\n" } else { "\n" }.to_string();
        let normalized = text.replace("\r\n", "\n");
        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        Self {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            newline_style,
            lines: normalized.split('\n').map(str::to_string).collect(),
            row: 0,
            col: 0,
            path: None,
            anchor: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            saved_text: normalized,
            exists: false,
            disk_stamp: None,
            last_edit: Instant::now(),
            revision: 0,
        }
    }

    /// Lit un UTF-8 (BOM facultatif) en conservant le style de fins de ligne.
    pub fn open(path: &Path) -> io::Result<Self> {
        let path = config::absolute(&config::expand_user(&path.to_string_lossy()));
        if path.exists() {
            let bytes = fs::read(&path)?;
            let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&bytes);
            let text = String::from_utf8(bytes.to_vec())
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?;
            let mut buffer = Self::new(&text);
            buffer.path = Some(path);
            buffer.exists = true;
            buffer.disk_stamp = buffer.stamp();
            Ok(buffer)
        } else {
            let mut buffer = Self::new("");
            buffer.path = Some(path);
            Ok(buffer)
        }
    }

    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    pub fn modified(&self) -> bool {
        self.text() != self.saved_text
    }

    pub fn refresh_disk_stamp(&mut self) {
        self.disk_stamp = self.stamp();
    }

    fn stamp(&self) -> Option<(u128, u64)> {
        let path = self.path.as_ref()?;
        let metadata = fs::metadata(path).ok()?;
        let modified = metadata.modified().ok()?;
        let nanos = modified.duration_since(UNIX_EPOCH).ok()?.as_nanos();
        Some((nanos, metadata.len()))
    }

    pub fn offset(&self, position: Option<(usize, usize)>) -> usize {
        let (row, col) = position.unwrap_or((self.row, self.col));
        self.lines
            .iter()
            .take(row)
            .map(|line| line.chars().count() + 1)
            .sum::<usize>()
            + col
    }

    /// Convertit un décalage en caractères vers une position bornée.
    pub fn position(&self, mut offset: usize) -> (usize, usize) {
        let length = self.text().chars().count();
        offset = offset.min(length);
        for (row, line) in self.lines.iter().enumerate() {
            let size = line.chars().count();
            if offset <= size {
                return (row, offset);
            }
            offset -= size + 1;
        }
        let last = self.lines.len().saturating_sub(1);
        (last, self.lines[last].chars().count())
    }

    pub fn selection(&self) -> (usize, usize) {
        let point = self.offset(None);
        match self.anchor {
            Some(anchor) => {
                let anchor = self.offset(Some(anchor));
                (anchor.min(point), anchor.max(point))
            }
            None => (point, point),
        }
    }

    pub fn selected_text(&self) -> String {
        let (start, end) = self.selection();
        slice_chars(&self.text(), start, end).to_string()
    }

    /// Remplace une plage et enregistre une opération d'historique différentielle.
    pub fn replace(&mut self, start: usize, end: usize, value: &str) {
        let old = self.text();
        let length = old.chars().count();
        let start = start.min(length);
        let end = end.max(start).min(length);
        let before = (self.row, self.col);
        let removed = slice_chars(&old, start, end).to_string();
        let mut next = String::with_capacity(old.len() + value.len());
        next.push_str(slice_chars(&old, 0, start));
        next.push_str(value);
        next.push_str(slice_chars(&old, end, length));
        self.lines = next.split('\n').map(str::to_string).collect();
        let (row, col) = self.position(start + value.chars().count());
        self.row = row;
        self.col = col;
        self.anchor = None;
        if removed != value {
            self.undo_stack.push(Change {
                start,
                removed,
                inserted: value.to_string(),
                before,
                after: (self.row, self.col),
            });
            if self.undo_stack.len() > 1000 {
                let excess = self.undo_stack.len() - 1000;
                self.undo_stack.drain(0..excess);
            }
            self.redo_stack.clear();
            self.revision += 1;
            self.last_edit = Instant::now();
        }
    }

    pub fn insert(&mut self, value: &str) {
        let (start, end) = self.selection();
        self.replace(start, end, value);
    }

    pub fn backspace(&mut self) {
        let (start, end) = self.selection();
        self.replace(
            if start != end {
                start
            } else {
                start.saturating_sub(1)
            },
            end,
            "",
        );
    }

    pub fn delete(&mut self) {
        let (start, end) = self.selection();
        self.replace(start, if start != end { end } else { end + 1 }, "");
    }

    pub fn newline(&mut self, auto_indent: bool) {
        let indent = if auto_indent {
            self.lines[self.row]
                .chars()
                .take_while(|character| *character == ' ' || *character == '\t')
                .collect::<String>()
        } else {
            String::new()
        };
        self.insert(&format!("\n{indent}"));
    }

    pub fn move_cursor(&mut self, dr: i32, dc: i32, select: bool) {
        if select && self.anchor.is_none() {
            self.anchor = Some((self.row, self.col));
        } else if !select {
            self.anchor = None;
        }
        if dr != 0 {
            let row = (self.row as i32 + dr).max(0) as usize;
            self.row = row.min(self.lines.len() - 1);
            self.col = self.col.min(self.lines[self.row].chars().count());
        }
        if dc != 0 {
            let offset = self.offset(None) as i64 + dc as i64;
            let (row, col) = self.position(offset.max(0) as usize);
            self.row = row;
            self.col = col;
        }
    }

    pub fn word(&mut self, direction: i32) {
        let text = self.text();
        let offset = self.offset(None);
        let new_offset = if direction > 0 {
            let tail = slice_chars(&text, offset, text.chars().count());
            match Regex::new(r"\w+\W*|\W+").expect("regex valide").find(tail) {
                Some(found) => {
                    offset + tail[..found.start()].chars().count() + found.as_str().chars().count()
                }
                None => offset,
            }
        } else {
            let head = slice_chars(&text, 0, offset);
            match Regex::new(r"\w+\W*$|\W+$")
                .expect("regex valide")
                .find(head)
            {
                Some(found) => head[..found.start()].chars().count(),
                None => 0,
            }
        };
        let (row, col) = self.position(new_offset);
        self.row = row;
        self.col = col;
        self.anchor = None;
    }

    pub fn cut(&mut self) -> String {
        let (mut start, mut end) = self.selection();
        if start == end {
            start = self.offset(Some((self.row, 0)));
            end = start + self.lines[self.row].chars().count();
            if self.row + 1 < self.lines.len() {
                end += 1;
            }
            if start == end && start > 0 {
                start -= 1;
            }
        }
        let value = self.selected_range(start, end);
        self.replace(start, end, "");
        value
    }

    fn selected_range(&self, start: usize, end: usize) -> String {
        slice_chars(&self.text(), start, end).to_string()
    }

    pub fn indent(&mut self, size: usize, reverse: bool) {
        let (start, end) = self.selection();
        let (first, _) = self.position(start);
        let (mut last, last_col) = self.position(end);
        if end > start && last_col == 0 {
            last = last.saturating_sub(1);
        }
        let a = self.offset(Some((first, 0)));
        let b = self.offset(Some((last, self.lines[last].chars().count())));
        let lines: Vec<String> = self.lines[first..=last]
            .iter()
            .map(|line| {
                if reverse {
                    unindent_line(line, size)
                } else {
                    format!("{}{}", " ".repeat(size), line)
                }
            })
            .collect();
        self.replace(a, b, &lines.join("\n"));
        self.anchor = Some(self.position(a));
    }

    pub fn undo(&mut self) {
        if let Some(change) = self.undo_stack.pop() {
            let text = self.text();
            let mut next = String::new();
            next.push_str(slice_chars(&text, 0, change.start));
            next.push_str(&change.removed);
            next.push_str(slice_chars(
                &text,
                change.start + change.inserted.chars().count(),
                text.chars().count(),
            ));
            self.lines = next.split('\n').map(str::to_string).collect();
            self.row = change.before.0;
            self.col = change.before.1;
            self.anchor = None;
            self.redo_stack.push(change);
            self.revision += 1;
        }
    }

    pub fn redo(&mut self) {
        if let Some(change) = self.redo_stack.pop() {
            let text = self.text();
            let mut next = String::new();
            next.push_str(slice_chars(&text, 0, change.start));
            next.push_str(&change.inserted);
            next.push_str(slice_chars(
                &text,
                change.start + change.removed.chars().count(),
                text.chars().count(),
            ));
            self.lines = next.split('\n').map(str::to_string).collect();
            self.row = change.after.0;
            self.col = change.after.1;
            self.anchor = None;
            self.undo_stack.push(change);
            self.revision += 1;
        }
    }

    /// Cherche l'occurrence suivante avec retour au début, puis la sélectionne.
    pub fn find(
        &mut self,
        query: &str,
        reverse: bool,
        regex: bool,
        case: bool,
    ) -> Result<Option<(usize, usize)>, regex::Error> {
        let pattern = if regex {
            query.to_string()
        } else {
            regex::escape(query)
        };
        let pattern = if case {
            pattern
        } else {
            format!("(?i){pattern}")
        };
        let expression = Regex::new(&pattern)?;
        let text = self.text();
        let matches: Vec<(usize, usize)> = expression
            .find_iter(&text)
            .map(|found| {
                (
                    text[..found.start()].chars().count(),
                    text[..found.end()].chars().count(),
                )
            })
            .collect();
        if matches.is_empty() {
            return Ok(None);
        }
        let offset = self.offset(None);
        let found = if reverse {
            matches
                .iter()
                .rev()
                .find(|(start, _)| *start < offset)
                .or_else(|| matches.last())
        } else {
            matches
                .iter()
                .find(|(start, _)| *start >= offset)
                .or_else(|| matches.first())
        }
        .expect("occurrence présente");
        self.anchor = Some(self.position(if reverse { found.1 } else { found.0 }));
        let (row, col) = self.position(if reverse { found.0 } else { found.1 });
        self.row = row;
        self.col = col;
        Ok(Some(*found))
    }

    /// Remplace les occurrences d'une plage, éventuellement dans la section courante.
    pub fn substitute(
        &mut self,
        query: &str,
        value: &str,
        regex: bool,
        case: bool,
        section: bool,
        all_matches: bool,
    ) -> Result<usize, regex::Error> {
        let pattern = if regex {
            query.to_string()
        } else {
            regex::escape(query)
        };
        let pattern = if case {
            pattern
        } else {
            format!("(?i){pattern}")
        };
        let expression = Regex::new(&pattern)?;
        let text = self.text();
        let total = text.chars().count();
        let (mut start, mut end) = (0usize, total);
        if section {
            let mut first = self.row;
            while first > 0 && !heading_line_regex().is_match(&self.lines[first]) {
                first -= 1;
            }
            let level = self.lines[first]
                .chars()
                .take_while(|character| *character == '#')
                .count();
            let mut last = first + 1;
            while last < self.lines.len() {
                if let Some(found) = heading_prefix_regex().find(&self.lines[last]) {
                    if found
                        .as_str()
                        .chars()
                        .take_while(|character| *character == '#')
                        .count()
                        <= level
                    {
                        break;
                    }
                }
                last += 1;
            }
            start = self.offset(Some((first, 0)));
            end = if last < self.lines.len() {
                self.offset(Some((last, 0)))
            } else {
                total
            };
        }
        let source = slice_chars(&text, start, end).to_string();
        let limit = if all_matches { 0 } else { 1 };
        let (replacement, count) = if regex {
            replace_with_template(&expression, &source, value, limit)
        } else {
            replace_literal(&source, &expression, value, limit)
        };
        if count > 0 {
            self.replace(start, end, &replacement);
        }
        Ok(count)
    }

    /// Enregistre atomiquement ; refuse une modification externe sans forcer.
    pub fn save(&mut self, path: Option<&Path>, force: bool) -> Result<(), SaveError> {
        let target = match path {
            Some(path) => config::absolute(&config::expand_user(&path.to_string_lossy())),
            None => self.path.clone().ok_or(SaveError::NoName)?,
        };
        let same = self.path.as_ref() == Some(&target);
        if same && !force && self.stamp() != self.disk_stamp {
            return Err(SaveError::ExternalChange);
        }
        if same && self.exists && !self.modified() {
            return Ok(());
        }
        let content = self.text().replace('\n', &self.newline_style);
        config::atomic_write(&target, content.as_bytes()).map_err(SaveError::Io)?;
        self.path = Some(target);
        self.saved_text = self.text();
        self.exists = true;
        self.disk_stamp = self.stamp();
        Ok(())
    }

    pub fn clear_undo(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }
}

fn slice_chars(text: &str, start: usize, end: usize) -> &str {
    if start >= end {
        return "";
    }
    let start_byte = text
        .char_indices()
        .nth(start)
        .map(|(index, _)| index)
        .unwrap_or(text.len());
    let end_byte = text
        .char_indices()
        .nth(end)
        .map(|(index, _)| index)
        .unwrap_or(text.len());
    &text[start_byte..end_byte]
}

fn unindent_line(line: &str, size: usize) -> String {
    if let Some(rest) = line.strip_prefix('\t') {
        return rest.to_string();
    }
    let spaces = line
        .chars()
        .take_while(|character| *character == ' ')
        .count();
    line.chars().skip(spaces.min(size)).collect()
}

fn replace_literal(source: &str, expression: &Regex, value: &str, limit: usize) -> (String, usize) {
    let mut result = String::with_capacity(source.len());
    let mut last = 0;
    let mut count = 0;
    for found in expression.find_iter(source) {
        if limit != 0 && count >= limit {
            break;
        }
        result.push_str(&source[last..found.start()]);
        result.push_str(value);
        last = found.end();
        count += 1;
    }
    result.push_str(&source[last..]);
    (result, count)
}

fn replace_with_template(
    expression: &Regex,
    source: &str,
    template: &str,
    limit: usize,
) -> (String, usize) {
    let mut result = String::with_capacity(source.len());
    let mut last = 0;
    let mut count = 0;
    for captures in expression.captures_iter(source) {
        if limit != 0 && count >= limit {
            break;
        }
        let whole = captures.get(0).expect("groupe 0");
        result.push_str(&source[last..whole.start()]);
        result.push_str(&expand_template(&captures, template));
        last = whole.end();
        count += 1;
    }
    result.push_str(&source[last..]);
    (result, count)
}

fn expand_template(captures: &regex::Captures<'_>, template: &str) -> String {
    let chars: Vec<char> = template.chars().collect();
    let mut result = String::new();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] != '\\' {
            result.push(chars[index]);
            index += 1;
            continue;
        }
        index += 1;
        if index >= chars.len() {
            result.push('\\');
            break;
        }
        let marker = chars[index];
        if marker.is_ascii_digit() {
            let mut digits = String::new();
            while index < chars.len() && chars[index].is_ascii_digit() {
                digits.push(chars[index]);
                index += 1;
            }
            let number: usize = digits.parse().unwrap_or(0);
            if let Some(found) = captures.get(number) {
                result.push_str(found.as_str());
            }
        } else if marker == 'g' && index + 1 < chars.len() && chars[index + 1] == '<' {
            index += 2;
            let mut name = String::new();
            while index < chars.len() && chars[index] != '>' {
                name.push(chars[index]);
                index += 1;
            }
            index += 1;
            if let Some(found) = captures.name(&name) {
                result.push_str(found.as_str());
            }
        } else {
            match marker {
                'n' => result.push('\n'),
                't' => result.push('\t'),
                'r' => result.push('\r'),
                '\\' => result.push('\\'),
                other => result.push(other),
            }
            index += 1;
        }
    }
    result
}

fn heading_line_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(r"^#{1,6} ").expect("regex valide"))
}

fn heading_prefix_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(r"^(#{1,6}) ").expect("regex valide"))
}
