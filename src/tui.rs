//! Interface TUI et ligne de commande de Gunterdown (portage Rust).
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::buffer::Buffer as TuiBuffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::{Frame, Terminal};
use unicode_width::UnicodeWidthChar;

use crate::autocomplete::{Engine, Entry};
use crate::coding::{self, Language};
use crate::config::{self, Settings};
use crate::detect_lang;
use crate::editor::{Buffer, SaveError};
use crate::export;
use crate::i18n::{self, LANGUAGE_NAMES, UI_LANGUAGES};
use crate::logo_art;
use crate::markdown_parser::{self, Parser};
use crate::menus::{self, Menu, MENUS};
use crate::recovery;
use crate::template;
use crate::themes::{self, Theme};
use crate::treeview::TreeView;

#[derive(Clone, Debug, Default)]
struct Args {
    file: Option<String>,
    version: bool,
    help: bool,
    new: Option<String>,
    lang: Option<String>,
    ui_lang: Option<String>,
    no_lang: String,
    workdir: String,
    theme: Option<String>,
    no_color: bool,
    tree: bool,
    diagnostics: bool,
    template: Option<String>,
}

const HELP: &str = "\
Gunterdown — éditeur Markdown en terminal

Usage : gunterdown [OPTIONS] [FICHIER]

Arguments :
  FICHIER                 fichier ou dossier à ouvrir

Options :
  -h, --help              afficher cette aide
  -V, --version           afficher la version
  --new FICHIER           nouvel article avec modèle
  -l, --lang LANGUE       auto, fr, en, ja, zh ou ko
  --ui-lang LANGUE        interface : fr, en, ja, zh ou ko
  --no-lang LANGUES       langues désactivées, séparées par des virgules
  -w, --workdir DOSSIER   dossier de travail
  --theme NOM             thème intégré ou personnel
  --no-color              désactiver les couleurs
  --tree                  afficher l’arborescence au démarrage
  --no-tree               masquer l’arborescence (F9 pour basculer)
  --diagnostics           afficher les diagnostics et quitter
  --template FICHIER      modèle d’article personnalisé
";

fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut args = Args {
        workdir: env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .to_string_lossy()
            .to_string(),
        ..Args::default()
    };
    let mut index = 0;
    let mut arguments = argv.iter();
    while let Some(argument) = arguments.next() {
        let mut take_value = |name: &str, inline: Option<&str>| -> Result<String, String> {
            match inline {
                Some(value) => Ok(value.to_string()),
                None => arguments
                    .next()
                    .cloned()
                    .ok_or_else(|| format!("l’option {name} attend une valeur")),
            }
        };
        let (name, inline) = match argument.split_once('=') {
            Some((name, value)) if name.starts_with("--") => (name, Some(value)),
            _ => (argument.as_str(), None),
        };
        match name {
            "-h" | "--help" => args.help = true,
            "-V" | "--version" => args.version = true,
            "--new" => args.new = Some(take_value("--new", inline)?),
            "-l" | "--lang" => args.lang = Some(take_value(name, inline)?),
            "--ui-lang" => args.ui_lang = Some(take_value("--ui-lang", inline)?),
            "--no-lang" => args.no_lang = take_value("--no-lang", inline)?,
            "-w" | "--workdir" => args.workdir = take_value(name, inline)?,
            "--theme" => args.theme = Some(take_value("--theme", inline)?),
            "--no-color" => args.no_color = true,
            "--tree" => args.tree = true,
            "--no-tree" => args.tree = false,
            "--diagnostics" => args.diagnostics = true,
            "--template" => args.template = Some(take_value("--template", inline)?),
            _ if name.starts_with('-') && name != "-" => {
                return Err(format!("option inconnue : {name}"));
            }
            _ => {
                if args.file.is_some() {
                    return Err(format!("argument inattendu : {argument}"));
                }
                args.file = Some(argument.clone());
            }
        }
        index += 1;
        let _ = index;
    }
    if let Some(lang) = &args.lang {
        if !["auto", "fr", "en", "ja", "zh", "ko"].contains(&lang.as_str()) {
            return Err(format!("--lang : choix invalide : {lang}"));
        }
    }
    if let Some(lang) = &args.ui_lang {
        if !UI_LANGUAGES.contains(&lang.as_str()) {
            return Err(format!("--ui-lang : choix invalide : {lang}"));
        }
    }
    Ok(args)
}

fn cell_width(character: char) -> usize {
    if character == '\t' || character.is_control() {
        return 1;
    }
    UnicodeWidthChar::width(character).unwrap_or(0)
}

fn display_char(character: char, column: usize, tab_size: usize) -> String {
    if character == '\t' {
        return " ".repeat(tab_size - column % tab_size);
    }
    if character.is_control() {
        return "�".to_string();
    }
    character.to_string()
}

fn text_width(text: &str) -> usize {
    text.chars().map(cell_width).sum()
}

fn fit_text(text: &str, width: usize, tab_size: usize) -> String {
    let mut result = String::new();
    let mut used = 0;
    for character in text.chars() {
        let shown = display_char(character, used, tab_size);
        let size = shown.chars().map(cell_width).sum::<usize>();
        if used + size > width {
            break;
        }
        result.push_str(&shown);
        used += size;
    }
    result
}

fn pad_cells(text: &str, width: usize, tab_size: usize) -> String {
    let clipped = fit_text(text, width, tab_size);
    format!(
        "{}{}",
        clipped,
        " ".repeat(width.saturating_sub(text_width(&clipped)))
    )
}

fn put_text(
    buf: &mut TuiBuffer,
    area: Rect,
    x: usize,
    y: usize,
    text: &str,
    style: Style,
    max_width: usize,
) {
    if y >= area.height as usize || x >= area.width as usize {
        return;
    }
    let available = (area.width as usize - x).min(max_width);
    if available == 0 {
        return;
    }
    let clipped = fit_text(text, available, 4);
    buf.set_stringn(x as u16, y as u16, clipped, available, style);
}

fn fill_background(buf: &mut TuiBuffer, area: Rect, style: Style) {
    for y in 0..area.height {
        for x in 0..area.width {
            if let Some(cell) = buf.cell_mut((x, y)) {
                cell.set_char(' ').set_style(style);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_box(
    buf: &mut TuiBuffer,
    area: Rect,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    title: &str,
    border_style: Style,
    fill_style: Style,
) {
    if width < 2 || height < 2 || x >= area.width as usize || y >= area.height as usize {
        return;
    }
    let width = width.min(area.width as usize - x);
    let height = height.min(area.height as usize - y);
    for row in y..y + height {
        for col in x..x + width {
            if let Some(cell) = buf.cell_mut((col as u16, row as u16)) {
                cell.set_char(' ').set_style(fill_style);
            }
        }
    }
    for col in x + 1..x + width.saturating_sub(1) {
        put_text(buf, area, col, y, "─", border_style, 1);
        put_text(buf, area, col, y + height - 1, "─", border_style, 1);
    }
    for row in y + 1..y + height.saturating_sub(1) {
        put_text(buf, area, x, row, "│", border_style, 1);
        put_text(buf, area, x + width - 1, row, "│", border_style, 1);
    }
    put_text(buf, area, x, y, "┌", border_style, 1);
    put_text(buf, area, x + width - 1, y, "┐", border_style, 1);
    put_text(buf, area, x, y + height - 1, "└", border_style, 1);
    put_text(
        buf,
        area,
        x + width - 1,
        y + height - 1,
        "┘",
        border_style,
        1,
    );
    if !title.is_empty() && width > 4 {
        put_text(
            buf,
            area,
            x + 2,
            y,
            &format!(" {title} "),
            border_style,
            width.saturating_sub(4),
        );
    }
}

fn read_key_from(event: Event) -> Option<String> {
    match event {
        Event::Key(key) if matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) => {
            normalize_key(key)
        }
        Event::Resize(_, _) => Some("Resize".to_string()),
        _ => None,
    }
}

fn normalize_key(key: KeyEvent) -> Option<String> {
    let control = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    let shift = key.modifiers.contains(KeyModifiers::SHIFT);
    let result = match key.code {
        KeyCode::Char(' ') if control => "Ctrl+Space".to_string(),
        KeyCode::Char(character) if control => {
            format!("Ctrl+{}", character.to_ascii_uppercase())
        }
        KeyCode::Char(character) if alt => {
            let shown = if character.is_alphabetic() {
                character.to_ascii_uppercase()
            } else {
                character
            };
            format!("Alt+{shown}")
        }
        KeyCode::Char(character) => character.to_string(),
        KeyCode::Tab => "Tab".to_string(),
        KeyCode::BackTab => "Shift+Tab".to_string(),
        KeyCode::Enter => "Enter".to_string(),
        KeyCode::Backspace => "Backspace".to_string(),
        KeyCode::Delete => "Delete".to_string(),
        KeyCode::Esc => "Escape".to_string(),
        KeyCode::Left if shift => "Shift+Left".to_string(),
        KeyCode::Right if shift => "Shift+Right".to_string(),
        KeyCode::Left if control => "Ctrl+Left".to_string(),
        KeyCode::Right if control => "Ctrl+Right".to_string(),
        KeyCode::Left => "Left".to_string(),
        KeyCode::Right => "Right".to_string(),
        KeyCode::Up => "Up".to_string(),
        KeyCode::Down => "Down".to_string(),
        KeyCode::Home if control => "Ctrl+Home".to_string(),
        KeyCode::End if control => "Ctrl+End".to_string(),
        KeyCode::Home => "Home".to_string(),
        KeyCode::End => "End".to_string(),
        KeyCode::PageUp => "PageUp".to_string(),
        KeyCode::PageDown => "PageDown".to_string(),
        KeyCode::F(number) => format!("F{number}"),
        _ => return None,
    };
    Some(result)
}

fn read_key_blocking() -> Result<String, String> {
    loop {
        let event = event::read().map_err(|error| error.to_string())?;
        if let Some(key) = read_key_from(event) {
            return Ok(key);
        }
    }
}

fn read_key_timeout(timeout: Duration) -> Result<Option<String>, String> {
    if !event::poll(timeout).map_err(|error| error.to_string())? {
        return Ok(None);
    }
    loop {
        let event = event::read().map_err(|error| error.to_string())?;
        if let Some(key) = read_key_from(event) {
            return Ok(Some(key));
        }
    }
}

fn terminal_colors(no_color: bool) -> u16 {
    if no_color || env::var("GUNTERDOWN_NO_COLOR").ok().as_deref() == Some("1") {
        return 0;
    }
    let term = env::var("TERM").unwrap_or_default();
    if term.is_empty() || term == "dumb" {
        return 0;
    }
    if term.contains("256color")
        || env::var("COLORTERM")
            .map(|value| value.contains("truecolor") || value.contains("24bit"))
            .unwrap_or(false)
    {
        return 256;
    }
    if term == "linux" || term == "ansi" {
        return 8;
    }
    16
}

struct TempDirectory {
    path: PathBuf,
}

impl TempDirectory {
    fn new(prefix: &str) -> io::Result<Self> {
        static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let number = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = env::temp_dir().join(format!(
            "{prefix}-{}-{number}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(&path)?;
        Ok(Self { path })
    }
}

impl Drop for TempDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Focus {
    Editor,
    Tree,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EditorMode {
    Markdown,
    Code,
}

#[derive(Clone)]
struct PaletteItem {
    label: String,
    action: String,
    key: String,
    search: String,
}

#[allow(dead_code)]
enum InputSource {
    Terminal,
    Scripted(std::collections::VecDeque<String>),
}

struct Application {
    args: Args,
    settings: Settings,
    engine: Engine,
    buffers: Vec<Buffer>,
    current: usize,
    parsers: HashMap<u64, Parser>,
    keymap: HashMap<String, String>,
    tree: TreeView,
    show_tree: bool,
    focus_mode: bool,
    focus: Focus,
    scroll: usize,
    left: usize,
    ui_lang: String,
    message: String,
    clipboard: String,
    running: bool,
    forced: String,
    lang: String,
    completion: bool,
    large_completion: bool,
    suggestions: Vec<Entry>,
    suggestion_index: usize,
    prefix: String,
    query: String,
    query_regex: bool,
    query_case: bool,
    last_checkpoint: Instant,
    palette: HashMap<String, Style>,
    colors: u16,
    preview_directory: Option<TempDirectory>,
    input: InputSource,
    modes: HashMap<u64, EditorMode>,
    code_languages: HashMap<u64, Language>,
}

impl Application {
    fn new(
        args: Args,
        settings: Settings,
        engine: Engine,
        buffer: Buffer,
        keymap: HashMap<String, String>,
        colors: u16,
    ) -> Result<Self, String> {
        let tree = TreeView::new(
            &config::absolute(&config::expand_user(&args.workdir)),
            settings.ui.show_hidden_files,
            &settings.ui.tree_sort,
        );
        let ui_lang = args
            .ui_lang
            .clone()
            .unwrap_or_else(|| settings.ui.language.clone());
        let forced = args
            .lang
            .clone()
            .or_else(|| env::var("GUNTERDOWN_LANG").ok())
            .unwrap_or_else(|| "auto".to_string());
        let message = if engine.warnings.is_empty() {
            String::new()
        } else {
            engine.warnings.join(" | ")
        };
        let mut application = Self {
            show_tree: args.tree,
            args,
            settings,
            engine,
            buffers: vec![buffer],
            current: 0,
            parsers: HashMap::new(),
            keymap,
            tree,
            focus_mode: false,
            focus: Focus::Editor,
            scroll: 0,
            left: 0,
            ui_lang,
            message,
            clipboard: String::new(),
            running: true,
            forced,
            lang: String::new(),
            completion: true,
            large_completion: false,
            suggestions: Vec::new(),
            suggestion_index: 0,
            prefix: String::new(),
            query: String::new(),
            query_regex: false,
            query_case: false,
            last_checkpoint: Instant::now(),
            palette: HashMap::new(),
            colors,
            preview_directory: None,
            input: InputSource::Terminal,
            modes: HashMap::new(),
            code_languages: HashMap::new(),
        };
        application.lang = application.settings.editor.default_lang.clone();
        application.completion = application.settings.editor.autocompletion;
        if let Some(language) = application.buffers[0]
            .path
            .as_deref()
            .and_then(Language::from_path)
        {
            if !language.is_markdown() {
                let id = application.buffers[0].id;
                application.modes.insert(id, EditorMode::Code);
                application.code_languages.insert(id, language);
            }
        }
        application.build_palette();
        Ok(application)
    }

    fn buffer(&self) -> &Buffer {
        &self.buffers[self.current]
    }

    fn buffer_mut(&mut self) -> &mut Buffer {
        &mut self.buffers[self.current]
    }
    fn mode(&self) -> EditorMode {
        self.modes
            .get(&self.buffer().id)
            .copied()
            .unwrap_or(EditorMode::Markdown)
    }

    fn code_language(&self) -> Language {
        self.code_languages
            .get(&self.buffer().id)
            .copied()
            .unwrap_or(Language::Rust)
    }

    fn t(&self, key: &str) -> String {
        i18n::translate(key, &self.ui_lang, &[])
    }

    fn tf(&self, key: &str, values: &[(&str, String)]) -> String {
        i18n::translate(key, &self.ui_lang, values)
    }

    fn label(&self, fr: &str, en: &str) -> String {
        let translated = self.t(fr);
        if translated == fr && self.ui_lang == "en" {
            en.to_string()
        } else {
            translated
        }
    }

    fn build_palette(&mut self) {
        self.palette.clear();
        if self.colors == 0 {
            return;
        }
        let directory = config::config_home().join("themes");
        let theme = themes::load(&self.settings.ui.theme, &directory)
            .or_else(|_| themes::load("dark", &directory))
            .unwrap_or_else(|_| Theme {
                name: "dark".into(),
                fg: 252,
                bg: 234,
                accent: 114,
                heading: 114,
                code: 180,
                link: 81,
                comment: 244,
                quote: 109,
                yaml: 176,
                gutter: 244,
                selection_fg: 234,
                selection_bg: 114,
                header_bg: 237,
            });
        let colors = self.colors;
        let color = |index: u8| Color::Indexed(themes::terminal_color(index, colors));
        let style = |foreground: u8, background: u8| {
            Style::default().fg(color(foreground)).bg(color(background))
        };
        self.palette
            .insert("text".into(), style(theme.fg, theme.bg));
        self.palette
            .insert("header".into(), style(theme.accent, theme.header_bg));
        self.palette.insert(
            "selection".into(),
            style(theme.selection_fg, theme.selection_bg),
        );
        self.palette
            .insert("status".into(), style(theme.fg, theme.header_bg));
        for (role, foreground) in [
            ("heading", theme.heading),
            ("code", theme.code),
            ("link", theme.link),
            ("comment", theme.comment),
            ("accent", theme.accent),
            ("quote", theme.quote),
            ("yaml", theme.yaml),
            ("gutter", theme.gutter),
        ] {
            self.palette
                .insert(role.into(), style(foreground, theme.bg));
        }
    }

    fn role_style(&self, role: &str, fallback: Modifier) -> Style {
        self.palette
            .get(role)
            .copied()
            .unwrap_or_else(|| Style::default().add_modifier(fallback))
    }

    fn text_style(&self) -> Style {
        self.palette.get("text").copied().unwrap_or_default()
    }

    fn style_for_kind(&self, kind: &str) -> Style {
        if kind.starts_with('h') && kind.len() == 2 {
            return self
                .role_style("heading", Modifier::BOLD)
                .add_modifier(Modifier::BOLD);
        }
        if kind.starts_with("code_") && kind != "code_block" {
            return match kind {
                "code_keyword" => self
                    .role_style("accent", Modifier::BOLD)
                    .add_modifier(Modifier::BOLD),
                "code_string" | "code_number" => self.role_style("code", Modifier::empty()),
                "code_comment" => self.role_style("comment", Modifier::empty()),
                "code_type" => self.role_style("heading", Modifier::empty()),
                "code_function" => self.role_style("link", Modifier::empty()),
                "code_macro" | "code_attribute" => self.role_style("yaml", Modifier::empty()),
                "code_variable" => self.role_style("quote", Modifier::empty()),
                _ => self.text_style(),
            };
        }
        match kind {
            "bold" | "list" => Style::default().add_modifier(Modifier::BOLD),
            "italic" => Style::default().add_modifier(Modifier::UNDERLINED),
            "code_block" => self.role_style("code", Modifier::empty()),
            "image" => self.role_style("link", Modifier::empty()),
            "yaml_fm" => self.role_style("yaml", Modifier::empty()),
            other => self.role_style(other, Modifier::empty()),
        }
    }

    fn next_key_blocking(&mut self) -> Result<String, String> {
        match &mut self.input {
            InputSource::Terminal => read_key_blocking(),
            InputSource::Scripted(keys) => keys
                .pop_front()
                .ok_or_else(|| "Entrées de test épuisées".to_string()),
        }
    }

    fn next_key_timeout(&mut self, timeout: Duration) -> Result<Option<String>, String> {
        match &mut self.input {
            InputSource::Terminal => read_key_timeout(timeout),
            InputSource::Scripted(keys) => Ok(keys.pop_front()),
        }
    }

    fn set_ui_language(&mut self, language: &str) -> Result<(), String> {
        if !UI_LANGUAGES.contains(&language) {
            return Err("Unsupported interface language".into());
        }
        self.ui_lang = language.to_string();
        self.settings.ui.language = language.to_string();
        self.message =
            self.t("F2 : menus · Ctrl+P : commandes · Ctrl+S : enregistrer · Ctrl+X : quitter");
        config::save(&self.settings)
    }

    fn set_message_error(&mut self, error: impl ToString) {
        let error = self.t(&error.to_string());
        self.message = self.tf("Erreur : {error}", &[("error", error)]);
    }

    fn refresh_completion(&mut self, force: bool) {
        self.suggestions.clear();
        if self.mode() == EditorMode::Code
            || self.buffer().anchor.is_some()
            || !self.completion
            || (self.buffer().text().chars().count() > 200_000 && !self.large_completion)
        {
            return;
        }
        let row = self.buffer().row;
        let col = self.buffer().col;
        let line = self.buffer().lines[row].clone();
        let first = {
            let mut first = row;
            while first > 0 && !self.buffer().lines[first - 1].trim().is_empty() {
                first -= 1;
            }
            first
        };
        let last = {
            let mut last = row;
            while last + 1 < self.buffer().lines.len()
                && !self.buffer().lines[last + 1].trim().is_empty()
            {
                last += 1;
            }
            last
        };
        let paragraph = self.buffer().lines[first..=last].join("\n");
        let fallback = self.lang.clone();
        let (lang, prefix, suggestions) = self.engine.complete(
            &line,
            col,
            &paragraph,
            &fallback,
            &self.forced,
            if force {
                1
            } else {
                self.settings.editor.autocompletion_threshold as usize
            },
        );
        self.lang = lang;
        self.prefix = prefix;
        self.suggestions = suggestions;
        self.suggestion_index = 0;
    }
}

impl Application {
    fn draw_editor_into(&mut self, buf: &mut TuiBuffer, area: Rect) -> Option<(u16, u16)> {
        let width = area.width as usize;
        let height = area.height as usize;
        fill_background(buf, area, self.text_style());
        if height < 5 || width < 20 {
            put_text(
                buf,
                area,
                0,
                0,
                &self.t("Terminal trop petit"),
                self.text_style(),
                width,
            );
            return None;
        }
        let buffer_index = self.current;
        let mode = self.mode();
        let code_language = self.code_language();
        let modified = self.buffers[buffer_index].modified();
        let path_name = self.buffers[buffer_index]
            .path
            .as_ref()
            .map(|path| path.to_string_lossy().to_string())
            .unwrap_or_else(|| "sans_titre.md".to_string());
        let context = if mode == EditorMode::Code {
            format!("Code · {}", code_language.label())
        } else {
            self.lang.clone()
        };
        let header_style = self.role_style("header", Modifier::REVERSED);
        let menu_visible = !self.focus_mode;
        if menu_visible {
            for column in 0..width {
                if let Some(cell) = buf.cell_mut((column as u16, 0)) {
                    cell.set_char(' ').set_style(header_style);
                }
            }
            let mut x = 1;
            for menu in &MENUS {
                let label = self.label(menu.fr, menu.en);
                put_text(
                    buf,
                    area,
                    x,
                    0,
                    &label,
                    header_style.add_modifier(Modifier::BOLD),
                    width.saturating_sub(x),
                );
                x += text_width(&label) + 3;
            }
        }
        let top = if menu_visible { 1 } else { 0 };
        let bottom = height - 2;
        let tree_width = if self.show_tree && !self.focus_mode && width >= 60 {
            ((width * self.settings.ui.tree_width as usize) / 100).max(12)
        } else {
            0
        };
        if tree_width > 0 {
            let root = self.tree.root.to_string_lossy().to_string();
            put_text(
                buf,
                area,
                0,
                top,
                &root,
                self.role_style("accent", Modifier::empty()),
                tree_width.saturating_sub(1),
            );
            let visible_height = bottom.saturating_sub(top);
            let offset = self
                .tree
                .cursor_index
                .saturating_sub(visible_height.saturating_sub(2));
            for (index, node) in self
                .tree
                .visible_nodes
                .iter()
                .enumerate()
                .skip(offset)
                .take(visible_height)
            {
                let marker = if node.is_dir {
                    if node.expanded {
                        "▾ "
                    } else {
                        "▸ "
                    }
                } else {
                    "  "
                };
                let mut label = format!(
                    "{}{}{}",
                    " ".repeat((node.depth * 2).min(tree_width.saturating_sub(8))),
                    marker,
                    node.path
                        .file_name()
                        .map(|name| name.to_string_lossy().to_string())
                        .unwrap_or_default()
                );
                if node.path.is_symlink() {
                    label.push('@');
                }
                if !is_writable(&node.path) {
                    label.push('#');
                }
                if self
                    .buffers
                    .iter()
                    .any(|doc| doc.path.as_deref() == Some(node.path.as_path()) && doc.modified())
                {
                    label.push('*');
                }
                let style = if index == self.tree.cursor_index && self.focus == Focus::Tree {
                    self.role_style("selection", Modifier::REVERSED)
                } else {
                    Style::default()
                };
                put_text(
                    buf,
                    area,
                    0,
                    top + 1 + index - offset,
                    &label,
                    style,
                    tree_width.saturating_sub(1),
                );
            }
            for y in top..=bottom {
                put_text(
                    buf,
                    area,
                    tree_width - 1,
                    y,
                    "│",
                    self.role_style("accent", Modifier::empty()),
                    1,
                );
            }
        }
        let x0 = tree_width + if tree_width > 0 { 1 } else { 0 };
        let gutter = if self.settings.ui.show_line_numbers {
            self.buffers[buffer_index].lines.len().to_string().len() + 3
        } else {
            0
        };
        let content_width = width.saturating_sub(x0 + gutter + 1).max(1);
        let tokens = {
            let id = self.buffers[buffer_index].id;
            let lines = &self.buffers[buffer_index].lines;
            match mode {
                EditorMode::Code => coding::highlight(lines, code_language),
                EditorMode::Markdown => {
                    let parser = self.parsers.entry(id).or_default();
                    coding::highlight_markdown(lines, parser.parse(lines))
                }
            }
        };
        let b = &self.buffers[buffer_index];
        let mut rows: Vec<(usize, usize, usize, String)> = Vec::new();
        let mut cursor_visual = 0usize;
        let mut cursor_cell = 0usize;
        let wrap = self.settings.editor.soft_wrap;
        let tab_size = self.settings.ui.tab_size as usize;
        for (row, line) in b.lines.iter().enumerate() {
            let mut start = 0usize;
            let mut used = 0usize;
            let mut rendered = String::new();
            let chars: Vec<char> = line.chars().collect();
            for (col, character) in chars.iter().enumerate() {
                let mut shown = display_char(*character, used, tab_size);
                let mut size = shown.chars().map(cell_width).sum::<usize>();
                if wrap && used + size > content_width && !rendered.is_empty() {
                    rows.push((row, start, col, std::mem::take(&mut rendered)));
                    start = col;
                    used = 0;
                    shown = display_char(*character, used, tab_size);
                    size = shown.chars().map(cell_width).sum::<usize>();
                }
                if row == b.row && col == b.col {
                    cursor_visual = rows.len();
                    cursor_cell = used;
                }
                used += size;
                rendered.push_str(&shown);
            }
            if row == b.row && b.col == chars.len() {
                cursor_visual = rows.len();
                cursor_cell = used;
            }
            rows.push((row, start, chars.len(), rendered));
            if wrap && row == b.row && b.col == chars.len() && used >= content_width {
                cursor_visual = rows.len();
                cursor_cell = 0;
                rows.push((row, chars.len(), chars.len(), String::new()));
            }
        }
        let height_visible = (bottom - top + 1).max(1);
        if cursor_visual < self.scroll {
            self.scroll = cursor_visual;
        }
        if cursor_visual >= self.scroll + height_visible {
            self.scroll = cursor_visual + 1 - height_visible;
        }
        if wrap {
            self.left = 0;
        } else {
            if cursor_cell < self.left {
                self.left = cursor_cell;
            }
            if cursor_cell >= self.left + content_width {
                self.left = cursor_cell + 1 - content_width;
            }
        }
        let (selection_start, selection_end) = b.selection();
        let mut line_offsets = Vec::with_capacity(b.lines.len());
        let mut running = 0usize;
        for line in &b.lines {
            line_offsets.push(running);
            running += line.chars().count() + 1;
        }
        for (visual, (row, start, end, _rendered)) in rows
            .iter()
            .enumerate()
            .skip(self.scroll)
            .take(height_visible)
        {
            let y = top + visual - self.scroll;
            if gutter > 0 {
                let label = if *start == 0 {
                    format!("{:>width$} │ ", row + 1, width = gutter.saturating_sub(3))
                } else {
                    " ".repeat(gutter)
                };
                put_text(
                    buf,
                    area,
                    x0,
                    y,
                    &label,
                    self.role_style("gutter", Modifier::DIM),
                    gutter,
                );
            }
            let mut cell = 0usize;
            let chars: Vec<char> = b.lines[*row].chars().collect();
            for (col, character) in chars.iter().enumerate().take(*end).skip(*start) {
                let shown = display_char(*character, cell, tab_size);
                let size = shown.chars().map(cell_width).sum::<usize>();
                let mut style = Style::default();
                for token in &tokens[*row] {
                    if token.start <= col && col < token.end {
                        style = self.style_for_kind(&token.kind);
                    }
                }
                if selection_start <= line_offsets[*row] + col
                    && line_offsets[*row] + col < selection_end
                {
                    style = self.role_style("selection", Modifier::REVERSED);
                }
                if self.left <= cell && cell + size <= self.left + content_width {
                    put_text(
                        buf,
                        area,
                        x0 + gutter + cell - self.left,
                        y,
                        &shown,
                        style,
                        size.max(1),
                    );
                }
                cell += size;
            }
        }
        let cursor_y = (top + cursor_visual.saturating_sub(self.scroll)).clamp(top, bottom);
        let cursor_x =
            (x0 + gutter + cursor_cell.saturating_sub(self.left)).min(width.saturating_sub(2));
        if !self.suggestions.is_empty() && self.focus == Focus::Editor {
            self.draw_suggestions_into(buf, area, cursor_y, cursor_x, top, bottom, x0);
        }
        let status_style = self.role_style("status", Modifier::REVERSED);
        for column in 0..width {
            if let Some(cell) = buf.cell_mut((column as u16, (height - 1) as u16)) {
                cell.set_char(' ').set_style(status_style);
            }
        }
        let mut display_name = Path::new(&path_name)
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| path_name.clone());
        if modified {
            display_name.push_str(" *");
        }
        let mut info = format!(
            "[{}] [UTF-8] [Espaces:{}] {}:{} [{}]",
            context,
            tab_size,
            self.buffers[buffer_index].row + 1,
            self.buffers[buffer_index].col + 1,
            display_name
        );
        if text_width(&info) > width.saturating_sub(4) {
            info = format!(
                "{}:{} [{}]",
                self.buffers[buffer_index].row + 1,
                self.buffers[buffer_index].col + 1,
                display_name
            );
        }
        let info = fit_text(&info, width, 4);
        let info_x = width.saturating_sub(text_width(&info) + 1);
        put_text(
            buf,
            area,
            info_x,
            height - 1,
            &info,
            status_style,
            width.saturating_sub(info_x),
        );
        if !self.message.is_empty() && info_x > 2 {
            put_text(
                buf,
                area,
                1,
                height - 1,
                &self.message,
                status_style,
                info_x.saturating_sub(2),
            );
        }
        if self.focus == Focus::Editor {
            Some((cursor_x as u16, cursor_y as u16))
        } else {
            None
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_suggestions_into(
        &self,
        buf: &mut TuiBuffer,
        area: Rect,
        cursor_y: usize,
        cursor_x: usize,
        top: usize,
        bottom: usize,
        editor_left: usize,
    ) {
        let screen_width = area.width as usize;
        let above = cursor_y.saturating_sub(top);
        let below = bottom.saturating_sub(cursor_y);
        let available = above.max(below);
        if available < 3 {
            return;
        }
        let count = self.suggestions.len().min(available - 2);
        if count < 1 {
            return;
        }
        let height = count + 2;
        let y = if below >= height {
            cursor_y + 1
        } else {
            cursor_y.saturating_sub(height)
        };
        let widest = self
            .suggestions
            .iter()
            .map(|entry| text_width(&entry.word))
            .max()
            .unwrap_or(0);
        let width = (screen_width.saturating_sub(editor_left + 1))
            .min(48)
            .min(30.max(widest + 5));
        if width < 12 {
            return;
        }
        let x = editor_left.max(cursor_x.min(screen_width.saturating_sub(width + 1)));
        let kinds: std::collections::HashSet<&str> = self
            .suggestions
            .iter()
            .map(|entry| entry.kind.as_str())
            .collect();
        let mode = if kinds.len() > 1 {
            "Suggestions"
        } else if kinds.contains("correction") {
            "Corriger"
        } else {
            "Compléter"
        };
        let title = format!(" {} · {} ", self.t(mode), self.lang.to_uppercase());
        let footer = format!(" {} ", self.t("Tab : valider · Échap"));
        let selection = self.role_style("selection", Modifier::REVERSED);
        let border = |text: &str, left: &str, right: &str| -> String {
            let label = fit_text(text, width.saturating_sub(2), 4);
            format!(
                "{}{}{}{}",
                left,
                label,
                "─".repeat(width.saturating_sub(2 + text_width(&label))),
                right
            )
        };
        put_text(buf, area, x, y, &border(&title, "┌", "┐"), selection, width);
        let offset = self
            .suggestion_index
            .saturating_sub(count.saturating_sub(1));
        for (index, entry) in self.suggestions.iter().enumerate().skip(offset).take(count) {
            let prefix = if index == self.suggestion_index {
                "› "
            } else {
                "  "
            };
            let marker = if entry.kind == "correction" {
                "↺ "
            } else {
                ""
            };
            let language = if !entry.language.is_empty() && entry.language != self.lang {
                format!(" · {}", entry.language.to_uppercase())
            } else {
                String::new()
            };
            let label = fit_text(
                &format!("{prefix}{marker}{}{language}", entry.word),
                width.saturating_sub(2),
                4,
            );
            let padding = width.saturating_sub(2 + text_width(&label));
            let line = format!("│{}{}│", label, " ".repeat(padding));
            let style = if index == self.suggestion_index {
                selection.add_modifier(Modifier::BOLD)
            } else {
                selection
            };
            put_text(buf, area, x, y + 1 + index - offset, &line, style, width);
        }
        put_text(
            buf,
            area,
            x,
            y + height - 1,
            &border(&footer, "└", "┘"),
            selection,
            width,
        );
    }

    fn draw_logo_into(&self, buf: &mut TuiBuffer, area: Rect, x: usize, y: usize) {
        if x + logo_art::LOGO_COLS > area.width as usize
            || y + logo_art::LOGO_ROWS > area.height as usize
        {
            return;
        }
        if self.colors == 0 {
            let style = self.role_style("accent", Modifier::BOLD);
            for (row, line) in logo_art::LOGO_ASCII.iter().enumerate() {
                put_text(buf, area, x, y + row, line, style, logo_art::LOGO_COLS);
            }
        } else {
            for row in 0..logo_art::LOGO_ROWS {
                for col in 0..logo_art::LOGO_COLS {
                    let (top_color, bottom_color) =
                        logo_art::LOGO_CELLS[row * logo_art::LOGO_COLS + col];
                    let style = Style::default()
                        .fg(Color::Indexed(themes::terminal_color(
                            top_color,
                            self.colors,
                        )))
                        .bg(Color::Indexed(themes::terminal_color(
                            bottom_color,
                            self.colors,
                        )));
                    put_text(buf, area, x + col, y + row, "▀", style, 1);
                }
            }
        }
    }
}

fn is_writable(path: &Path) -> bool {
    fs::metadata(path)
        .map(|metadata| !metadata.permissions().readonly())
        .unwrap_or(false)
}

impl Application {
    fn render_choose(
        &mut self,
        frame: &mut Frame,
        title: &str,
        items: &[String],
        selected: usize,
        logo: bool,
    ) {
        let area = frame.area();
        let width = area.width as usize;
        let height = area.height as usize;
        let title_text = self.t(title);
        if logo {
            let buf = frame.buffer_mut();
            fill_background(buf, area, self.text_style());
            let show_logo = width >= 80 && height >= 27;
            let (list_x, top) = if show_logo {
                self.draw_logo_into(buf, area, 2, 2);
                (50, 2)
            } else {
                (2, if height > 5 { 2 } else { 0 })
            };
            put_text(
                buf,
                area,
                list_x,
                top,
                &format!("{} · {}", title_text, self.t("↑↓ Entrée Échap")),
                Style::default().add_modifier(Modifier::BOLD),
                width.saturating_sub(list_x),
            );
            let visible = height.saturating_sub(top + 2).max(1);
            let offset = selected.saturating_sub(visible.saturating_sub(1));
            for (row, index) in (offset..items.len()).enumerate().take(visible) {
                let style = if index == selected {
                    self.role_style("selection", Modifier::REVERSED)
                } else {
                    Style::default()
                };
                put_text(
                    buf,
                    area,
                    list_x,
                    top + 1 + row,
                    &items[index],
                    style,
                    width.saturating_sub(list_x),
                );
            }
            return;
        }
        let fill = self.text_style();
        let border = self.role_style("accent", Modifier::BOLD);
        let max_item = items.iter().map(|item| text_width(item)).max().unwrap_or(0);
        let panel_width = (max_item.max(text_width(&title_text)) + 8)
            .clamp(32, 64)
            .min(width.saturating_sub(4));
        let max_height = height.saturating_sub(4);
        if width < 32 || max_height < 4 {
            let buf = frame.buffer_mut();
            fill_background(buf, area, fill);
            put_text(
                buf,
                area,
                1,
                0,
                &title_text,
                border,
                width.saturating_sub(2),
            );
            for (index, item) in items.iter().enumerate().take(height.saturating_sub(2)) {
                let style = if index == selected {
                    self.role_style("selection", Modifier::REVERSED)
                } else {
                    fill
                };
                put_text(
                    buf,
                    area,
                    1,
                    1 + index,
                    item,
                    style,
                    width.saturating_sub(2),
                );
            }
            return;
        }
        let visible = items.len().min(max_height.saturating_sub(3)).max(1);
        let panel_height = visible + 3;
        let panel_x = (width - panel_width) / 2;
        let panel_y = (height - panel_height) / 2;
        let buf = frame.buffer_mut();
        let _ = self.draw_editor_into(buf, area);
        draw_box(
            buf,
            area,
            panel_x,
            panel_y,
            panel_width,
            panel_height,
            &title_text,
            border,
            fill,
        );
        let offset = selected.saturating_sub(visible.saturating_sub(1));
        for (row, index) in (offset..items.len()).enumerate().take(visible) {
            let style = if index == selected {
                self.role_style("selection", Modifier::REVERSED)
            } else {
                fill
            };
            put_text(
                buf,
                area,
                panel_x + 2,
                panel_y + 1 + row,
                &items[index],
                style,
                panel_width.saturating_sub(4),
            );
        }
        put_text(
            buf,
            area,
            panel_x + 2,
            panel_y + panel_height - 2,
            &self.t("↑↓ Entrée Échap"),
            self.role_style("comment", Modifier::DIM),
            panel_width.saturating_sub(4),
        );
    }

    fn choose<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
        title: &str,
        items: &[String],
        logo: bool,
    ) -> Result<Option<usize>, String> {
        if items.is_empty() {
            self.message = i18n::translate("empty", &self.ui_lang, &[]);
            return Ok(None);
        }
        let mut selected = 0usize;
        loop {
            terminal
                .draw(|frame| self.render_choose(frame, title, items, selected, logo))
                .map_err(|error| error.to_string())?;
            let key = self.next_key_blocking()?;
            match key.as_str() {
                "Escape" | "Ctrl+X" => return Ok(None),
                "Enter" => return Ok(Some(selected)),
                "Down" | "Tab" => selected = (selected + 1) % items.len(),
                "Up" | "Shift+Tab" => selected = (selected + items.len() - 1) % items.len(),
                "PageDown" => selected = (selected + (items.len() / 2).max(1)).min(items.len() - 1),
                "PageUp" => selected = selected.saturating_sub((items.len() / 2).max(1)),
                _ => {}
            }
        }
    }

    fn prompt<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
        label: &str,
        initial: &str,
        incremental: bool,
    ) -> Result<Option<String>, String> {
        let mut value: Vec<char> = initial.chars().collect();
        let mut cursor = value.len();
        let origin = {
            let b = self.buffer();
            (b.row, b.col, b.anchor)
        };
        loop {
            let size = terminal.size().map_err(|error| error.to_string())?;
            let width = size.width as usize;
            let prefix = format!("{} : ", fit_text(&self.t(label), (width / 2).max(1), 4));
            let available = width.saturating_sub(text_width(&prefix) + 2).max(1);
            let mut left = cursor;
            let mut used = 0usize;
            while left > 0 {
                let size = cell_width(value[left - 1]);
                if used + size > available {
                    break;
                }
                left -= 1;
                used += size;
            }
            let visible: String = value[left..].iter().collect();
            let before: String = value[left..cursor].iter().collect();
            let prompt_x = (text_width(&prefix) + text_width(&before)).min(width.saturating_sub(2));
            terminal
                .draw(|frame| {
                    let area = frame.area();
                    let width = area.width as usize;
                    let height = area.height as usize;
                    {
                        let buf = frame.buffer_mut();
                        let _ = self.draw_editor_into(buf, area);
                        let text_style = self.text_style();
                        for x in 0..width {
                            if let Some(cell) =
                                buf.cell_mut((x as u16, height.saturating_sub(1) as u16))
                            {
                                cell.set_char(' ').set_style(text_style);
                            }
                        }
                        put_text(
                            buf,
                            area,
                            0,
                            height.saturating_sub(1),
                            &format!("{prefix}{visible}"),
                            text_style,
                            width,
                        );
                    }
                    frame.set_cursor_position((prompt_x as u16, height.saturating_sub(1) as u16));
                })
                .map_err(|error| error.to_string())?;
            let key = self.next_key_blocking()?;
            match key.as_str() {
                "Escape" => {
                    let b = self.buffer_mut();
                    b.row = origin.0;
                    b.col = origin.1;
                    b.anchor = origin.2;
                    return Ok(None);
                }
                "Enter" => return Ok(Some(value.into_iter().collect())),
                "Backspace" if cursor > 0 => {
                    value.remove(cursor - 1);
                    cursor -= 1;
                }
                "Delete" => {
                    if cursor < value.len() {
                        value.remove(cursor);
                    }
                }
                "Left" => cursor = cursor.saturating_sub(1),
                "Right" => cursor = (cursor + 1).min(value.len()),
                "Home" => cursor = 0,
                "End" => cursor = value.len(),
                "Ctrl+U" => {
                    value.clear();
                    cursor = 0;
                }
                _ => {
                    let mut chars = key.chars();
                    if let Some(character) = chars.next() {
                        if chars.next().is_none() && !character.is_control() {
                            value.insert(cursor, character);
                            cursor += 1;
                        }
                    }
                }
            }
            if incremental && !value.is_empty() {
                let b = self.buffer_mut();
                b.row = origin.0;
                b.col = origin.1;
                b.anchor = origin.2;
                let text: String = value.iter().collect();
                let (query, regex, case) = parse_query(&text);
                if !query.is_empty() {
                    let _ = b.find(&query, false, regex, case);
                }
            }
        }
    }

    fn confirm<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
        text: &str,
    ) -> Result<bool, String> {
        let items = vec![self.label("Non", "No"), self.label("Oui", "Yes")];
        Ok(self.choose(terminal, text, &items, false)? == Some(1))
    }

    fn render_view(
        &mut self,
        frame: &mut Frame,
        title: &str,
        lines: &[&str],
        offset: usize,
        logo: bool,
    ) {
        let area = frame.area();
        let width = area.width as usize;
        let height = area.height as usize;
        let buf = frame.buffer_mut();
        fill_background(buf, area, self.text_style());
        put_text(
            buf,
            area,
            0,
            0,
            &format!("{} · {}", self.t(title), self.t("Échap : retour")),
            self.role_style("header", Modifier::REVERSED),
            width,
        );
        let show_logo = logo && width >= 80 && height >= 27;
        let text_x = if show_logo {
            self.draw_logo_into(buf, area, 2, 2);
            50
        } else {
            0
        };
        for (index, line) in lines
            .iter()
            .enumerate()
            .skip(offset)
            .take(height.saturating_sub(2).max(1))
        {
            put_text(
                buf,
                area,
                text_x,
                1 + index - offset,
                line,
                self.text_style(),
                width.saturating_sub(text_x),
            );
        }
    }

    fn view<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
        title: &str,
        text: &str,
        logo: bool,
    ) -> Result<(), String> {
        let mut offset = 0usize;
        let owned: Vec<String> = text.lines().map(str::to_string).collect();
        let lines: Vec<&str> = if owned.is_empty() {
            vec![""]
        } else {
            owned.iter().map(String::as_str).collect()
        };
        loop {
            terminal
                .draw(|frame| self.render_view(frame, title, &lines, offset, logo))
                .map_err(|error| error.to_string())?;
            let key = self.next_key_blocking()?;
            if ["Escape", "Ctrl+X", "F1"].contains(&key.as_str()) {
                return Ok(());
            }
            let size = terminal.size().map_err(|error| error.to_string())?;
            let height = size.height as usize;
            let delta: isize = match key.as_str() {
                "Down" => 1,
                "Up" => -1,
                "PageDown" => height.saturating_sub(2) as isize,
                "PageUp" => 2 - height as isize,
                _ => 0,
            };
            let maximum = (lines.len().saturating_sub(height.saturating_sub(2))) as isize;
            offset = (offset as isize + delta).clamp(0, maximum.max(0)) as usize;
            if key == "Home" {
                offset = 0;
            } else if key == "End" {
                offset = maximum.max(0) as usize;
            }
        }
    }

    fn startup_menu<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
    ) -> Result<bool, String> {
        let items = vec![
            self.t("Configurer : langues, dictionnaire et modèles"),
            self.t("Configuration rapide : réglages par défaut"),
            self.t("Lancer directement · configurer plus tard dans Préférences"),
        ];
        let choice = self.choose(terminal, "Bienvenue dans Gunterdown", &items, true)?;
        if choice.is_none() || choice == Some(2) {
            return Ok(false);
        }
        if choice == Some(0) {
            let names: Vec<String> = UI_LANGUAGES
                .iter()
                .map(|code| {
                    LANGUAGE_NAMES
                        .iter()
                        .find(|(key, _)| key == code)
                        .map(|(_, name)| name.to_string())
                        .unwrap_or_default()
                })
                .collect();
            let index = self.choose(terminal, "Langue de l’interface", &names, false)?;
            let Some(index) = index else {
                return Ok(false);
            };
            self.set_ui_language(UI_LANGUAGES[index])?;
            let document_languages = detect_lang::LANGUAGES;
            let labels: Vec<String> = document_languages
                .iter()
                .map(|code| {
                    LANGUAGE_NAMES
                        .iter()
                        .find(|(key, _)| key == code)
                        .map(|(_, name)| name.to_string())
                        .unwrap_or_default()
                })
                .collect();
            let index = self.choose(
                terminal,
                "Langue du document et dictionnaire",
                &labels,
                false,
            )?;
            let Some(index) = index else {
                return Ok(false);
            };
            let language = document_languages[index];
            self.settings.editor.default_lang = language.to_string();
            self.lang = language.to_string();
            if self.args.lang.is_none() && env::var("GUNTERDOWN_LANG").is_err() {
                self.forced = "auto".to_string();
            }
            let modes = vec![
                self.t("Demander à chaque nouveau document"),
                self.t("Toujours insérer le modèle"),
                self.t("Commencer avec un document vide"),
            ];
            let index = self.choose(terminal, "Modèles d’article", &modes, false)?;
            let Some(index) = index else {
                return Ok(false);
            };
            self.settings.template.auto_insert = ["ask", "always", "never"][index].to_string();
        }
        config::save(&self.settings)?;
        Ok(true)
    }

    fn select_theme<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
    ) -> Result<(), String> {
        let directory = config::config_home().join("themes");
        let names = themes::available(&directory);
        if names.is_empty() {
            return Ok(());
        }
        let original = self.settings.ui.theme.clone();
        let mut selected = names
            .iter()
            .position(|name| name == &original)
            .or_else(|| {
                (original == "catppuccin")
                    .then(|| names.iter().position(|name| name == "catppuccin-mocha"))
                    .flatten()
            })
            .unwrap_or(0);
        let mut accepted = false;
        let result = (|| -> Result<(), String> {
            loop {
                self.settings.ui.theme = names[selected].clone();
                self.build_palette();
                let labels: Vec<String> = names
                    .iter()
                    .map(|name| {
                        let display = themes::load(name, &directory)
                            .map(|theme| self.t(&theme.name))
                            .unwrap_or_else(|_| name.clone());
                        format!("{display} ({name})")
                    })
                    .collect();
                terminal
                    .draw(|frame| {
                        let area = frame.area();
                        let width = area.width as usize;
                        let height = area.height as usize;
                        if width < 32 || height < 8 {
                            let buf = frame.buffer_mut();
                            fill_background(buf, area, self.text_style());
                            put_text(
                                buf,
                                area,
                                1,
                                0,
                                &self.t("Thèmes"),
                                self.role_style("accent", Modifier::BOLD),
                                width.saturating_sub(2),
                            );
                            let count = height.saturating_sub(2).max(1);
                            let offset = selected.saturating_sub(count.saturating_sub(1));
                            for (row, index) in (offset..names.len()).enumerate().take(count) {
                                let style = if index == selected {
                                    self.role_style("selection", Modifier::REVERSED)
                                } else {
                                    self.text_style()
                                };
                                put_text(
                                    buf,
                                    area,
                                    1,
                                    1 + row,
                                    &labels[index],
                                    style,
                                    width.saturating_sub(2),
                                );
                            }
                            return;
                        }
                        let max_label = labels
                            .iter()
                            .map(|label| text_width(label))
                            .max()
                            .unwrap_or(0);
                        let panel_width = (max_label.max(text_width(&self.t("Thèmes"))) + 8)
                            .clamp(36, 68)
                            .min(width.saturating_sub(4));
                        let max_height = height.saturating_sub(4);
                        let visible = names.len().min(max_height.saturating_sub(3)).max(1);
                        let panel_height = visible + 3;
                        let panel_x = (width - panel_width) / 2;
                        let panel_y = (height - panel_height) / 2;
                        let fill = self.text_style();
                        let border = self.role_style("accent", Modifier::BOLD);
                        let buf = frame.buffer_mut();
                        let _ = self.draw_editor_into(buf, area);
                        draw_box(
                            buf,
                            area,
                            panel_x,
                            panel_y,
                            panel_width,
                            panel_height,
                            &self.t("Thèmes"),
                            border,
                            fill,
                        );
                        let offset = selected.saturating_sub(visible.saturating_sub(1));
                        for (row, index) in (offset..names.len()).enumerate().take(visible) {
                            let style = if index == selected {
                                self.role_style("selection", Modifier::REVERSED)
                            } else {
                                fill
                            };
                            put_text(
                                buf,
                                area,
                                panel_x + 2,
                                panel_y + 1 + row,
                                &labels[index],
                                style,
                                panel_width.saturating_sub(4),
                            );
                        }
                        put_text(
                            buf,
                            area,
                            panel_x + 2,
                            panel_y + panel_height - 2,
                            &self.t("Aperçu · ↑↓ choisir · Entrée appliquer · Échap annuler"),
                            self.role_style("comment", Modifier::DIM),
                            panel_width.saturating_sub(4),
                        );
                    })
                    .map_err(|error| error.to_string())?;
                let key = self.next_key_blocking()?;
                match key.as_str() {
                    "Escape" | "Ctrl+X" => return Ok(()),
                    "Enter" => {
                        config::save(&self.settings)?;
                        accepted = true;
                        let name = themes::load(&names[selected], &directory)
                            .map(|theme| self.t(&theme.name))
                            .unwrap_or_else(|_| names[selected].clone());
                        self.message = self.tf("Thème appliqué : {theme}", &[("theme", name)]);
                        return Ok(());
                    }
                    "Down" | "Tab" => selected = (selected + 1) % names.len(),
                    "Up" | "Shift+Tab" => selected = (selected + names.len() - 1) % names.len(),
                    "Home" => selected = 0,
                    "End" => selected = names.len() - 1,
                    _ => {}
                }
            }
        })();
        if !accepted {
            self.settings.ui.theme = original;
            self.build_palette();
        }
        result
    }

    fn menu<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
    ) -> Result<(), String> {
        let mut selected = 0usize;
        let mut item = 0usize;
        loop {
            terminal
                .draw(|frame| {
                    let area = frame.area();
                    let width = area.width as usize;
                    let height = area.height as usize;
                    let buf = frame.buffer_mut();
                    let _ = self.draw_editor_into(buf, area);
                    let menu: &Menu = &MENUS[selected];
                    let title = self.label(menu.fr, menu.en);
                    let prefix_width: usize = MENUS
                        .iter()
                        .take(selected)
                        .map(|menu| text_width(&self.label(menu.fr, menu.en)) + 3)
                        .sum();
                    let bar_x = prefix_width + 1;
                    if bar_x < width {
                        put_text(
                            buf,
                            area,
                            bar_x,
                            0,
                            &title,
                            self.role_style("selection", Modifier::REVERSED),
                            width.saturating_sub(bar_x),
                        );
                    }
                    let entries: Vec<(String, String)> = menu
                        .entries
                        .iter()
                        .map(|entry| {
                            let key = self
                                .keymap
                                .iter()
                                .find(|(_, action)| action.as_str() == entry.action)
                                .map(|(key, _)| key.clone())
                                .unwrap_or_else(|| entry.key.to_string());
                            (self.label(entry.fr, entry.en), key)
                        })
                        .collect();
                    let content_width = entries
                        .iter()
                        .map(|(label, key)| text_width(label) + 2 + text_width(key))
                        .max()
                        .unwrap_or(0);
                    let panel_width = (content_width + 4)
                        .clamp(28, 52)
                        .min(width.saturating_sub(2))
                        .max(20);
                    let panel_height = entries.len().min(height.saturating_sub(4).max(1)) + 2;
                    let panel_x = bar_x.min(width.saturating_sub(panel_width + 1));
                    let border = self.role_style("accent", Modifier::BOLD);
                    let fill = self.text_style();
                    draw_box(
                        buf,
                        area,
                        panel_x,
                        1,
                        panel_width,
                        panel_height,
                        "",
                        border,
                        fill,
                    );
                    let visible = entries.len().min(panel_height.saturating_sub(2));
                    let offset = item.saturating_sub(visible.saturating_sub(1));
                    for (row, index) in (offset..entries.len()).enumerate().take(visible) {
                        let (label, key) = &entries[index];
                        let inner_width = panel_width.saturating_sub(4);
                        let key_width = text_width(key);
                        let label_width = inner_width.saturating_sub(key_width + 2);
                        let text = format!("{}{}", pad_cells(label, label_width, 4), key);
                        let style = if index == item {
                            self.role_style("selection", Modifier::REVERSED)
                        } else {
                            self.text_style()
                        };
                        put_text(buf, area, panel_x + 2, 2 + row, &text, style, inner_width);
                    }
                })
                .map_err(|error| error.to_string())?;
            let key = self.next_key_blocking()?;
            match key.as_str() {
                "Escape" | "F2" => return Ok(()),
                "Left" => {
                    selected = (selected + MENUS.len() - 1) % MENUS.len();
                    item = 0;
                }
                "Right" => {
                    selected = (selected + 1) % MENUS.len();
                    item = 0;
                }
                "Up" => {
                    let count = MENUS[selected].entries.len();
                    item = (item + count - 1) % count;
                }
                "Down" => {
                    let count = MENUS[selected].entries.len();
                    item = (item + 1) % count;
                }
                "Enter" => {
                    let action = MENUS[selected].entries[item].action.to_string();
                    self.action(&action, terminal)?;
                    return Ok(());
                }
                _ => {}
            }
        }
    }

    fn palette_items(&self) -> Vec<PaletteItem> {
        let mut items = Vec::new();
        for menu in &MENUS {
            let menu_label = self.label(menu.fr, menu.en);
            for entry in menu.entries {
                if entry.action == "palette" {
                    continue;
                }
                let label = format!("{menu_label} › {}", self.label(entry.fr, entry.en));
                let key = self
                    .keymap
                    .iter()
                    .find(|(_, action)| action.as_str() == entry.action)
                    .map(|(key, _)| key.clone())
                    .unwrap_or_else(|| entry.key.to_string());
                let search = format!(
                    "{} {} {} {} {}",
                    menu.fr, menu.en, entry.fr, entry.en, entry.action
                )
                .to_lowercase();
                items.push(PaletteItem {
                    label,
                    action: entry.action.to_string(),
                    key,
                    search,
                });
            }
        }
        items
    }

    fn command_palette<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
    ) -> Result<(), String> {
        let items = self.palette_items();
        let mut query = String::new();
        let mut selected = 0usize;
        loop {
            let needle = query.to_lowercase();
            let filtered: Vec<&PaletteItem> = items
                .iter()
                .filter(|item| item.search.contains(&needle))
                .collect();
            if selected >= filtered.len() {
                selected = filtered.len().saturating_sub(1);
            }
            terminal
                .draw(|frame| {
                    let area = frame.area();
                    let width = area.width as usize;
                    let height = area.height as usize;
                    {
                        let buf = frame.buffer_mut();
                        let _ = self.draw_editor_into(buf, area);
                    }
                    if width < 24 || height < 8 {
                        return;
                    }
                    let panel_width = width.saturating_sub(4).min(72);
                    let panel_height = height.saturating_sub(4).min(22);
                    let panel_x = (width - panel_width) / 2;
                    let panel_y = (height - panel_height) / 2;
                    let border = self.role_style("accent", Modifier::BOLD);
                    let fill = self.text_style();
                    let buf = frame.buffer_mut();
                    draw_box(
                        buf,
                        area,
                        panel_x,
                        panel_y,
                        panel_width,
                        panel_height,
                        &self.t("Palette de commandes"),
                        border,
                        fill,
                    );
                    put_text(
                        buf,
                        area,
                        panel_x + 2,
                        panel_y + 1,
                        &format!("> {query}"),
                        self.text_style(),
                        panel_width.saturating_sub(4),
                    );
                    for col in panel_x + 2..panel_x + panel_width.saturating_sub(2) {
                        put_text(buf, area, col, panel_y + 2, "─", border, 1);
                    }
                    let list_height = panel_height.saturating_sub(4);
                    let offset = selected.saturating_sub(list_height.saturating_sub(1));
                    if filtered.is_empty() {
                        put_text(
                            buf,
                            area,
                            panel_x + 2,
                            panel_y + 3,
                            &self.t("Aucun résultat"),
                            self.role_style("comment", Modifier::DIM),
                            panel_width.saturating_sub(4),
                        );
                    }
                    for (row, index) in (offset..filtered.len()).enumerate().take(list_height) {
                        let item = filtered[index];
                        let inner_width = panel_width.saturating_sub(4);
                        let key_width = text_width(&item.key);
                        let label_width = inner_width.saturating_sub(key_width + 2);
                        let text =
                            format!("{}{}", pad_cells(&item.label, label_width, 4), item.key);
                        let style = if index == selected {
                            self.role_style("selection", Modifier::REVERSED)
                        } else {
                            self.text_style()
                        };
                        put_text(
                            buf,
                            area,
                            panel_x + 2,
                            panel_y + 3 + row,
                            &text,
                            style,
                            inner_width,
                        );
                    }
                    let cursor_x = (panel_x + 4 + text_width(&query))
                        .min(panel_x + panel_width.saturating_sub(2));
                    frame.set_cursor_position((cursor_x as u16, (panel_y + 1) as u16));
                })
                .map_err(|error| error.to_string())?;
            let key = self.next_key_blocking()?;
            match key.as_str() {
                "Escape" | "Ctrl+P" => return Ok(()),
                "Enter" => {
                    if let Some(item) = filtered.get(selected) {
                        let action = item.action.clone();
                        return self.action(&action, terminal);
                    }
                }
                "Up" => {
                    if !filtered.is_empty() {
                        selected = (selected + filtered.len() - 1) % filtered.len();
                    }
                }
                "Down" | "Tab" => {
                    if !filtered.is_empty() {
                        selected = (selected + 1) % filtered.len();
                    }
                }
                "Backspace" => {
                    query.pop();
                    selected = 0;
                }
                "Ctrl+U" => {
                    query.clear();
                    selected = 0;
                }
                other => {
                    let mut chars = other.chars();
                    if let Some(character) = chars.next() {
                        if chars.next().is_none() && !character.is_control() {
                            query.push(character);
                            selected = 0;
                        }
                    }
                }
            }
        }
    }

    fn remember(&mut self, path: Option<PathBuf>) {
        if let Some(path) = path {
            let key = path.to_string_lossy().to_string();
            let mut recent = vec![key.clone()];
            recent.extend(
                self.settings
                    .recent
                    .iter()
                    .filter(|item| **item != key)
                    .take(9)
                    .cloned(),
            );
            self.settings.recent = recent;
        }
    }

    fn save_buffer<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
        index: usize,
        save_as: bool,
    ) -> Result<bool, String> {
        let old_path = self.buffers[index].path.clone();
        let mut target: Option<PathBuf> = None;
        if save_as || old_path.is_none() {
            let initial = old_path
                .as_ref()
                .map(|path| path.to_string_lossy().to_string())
                .unwrap_or_else(|| "sans_titre.md".to_string());
            let value = self.prompt(
                terminal,
                &self.label("Enregistrer sous", "Save as"),
                &initial,
                false,
            )?;
            let Some(value) = value else {
                return Ok(false);
            };
            if value.is_empty() {
                return Ok(false);
            }
            let path = config::absolute(&config::expand_user(&value));
            let replacing = path.exists() && old_path.as_ref() != Some(&path);
            if replacing
                && !self.confirm(
                    terminal,
                    &self.tf(
                        "Remplacer {path} ?",
                        &[("path", path.display().to_string())],
                    ),
                )?
            {
                return Ok(false);
            }
            target = Some(path);
        }
        match self.buffers[index].save(target.as_deref(), false) {
            Ok(()) => {}
            Err(SaveError::ExternalChange) => {
                if !self.confirm(terminal, "Le fichier a changé sur disque. Écraser ?")? {
                    return Ok(false);
                }
                self.buffers[index]
                    .save(target.as_deref(), true)
                    .map_err(|error| error.to_string())?;
            }
            Err(error) => return Err(error.to_string()),
        }
        let new_path = self.buffers[index].path.clone();
        recovery::clear(old_path.as_deref());
        recovery::clear(new_path.as_deref());
        self.message = i18n::translate("saved", &self.ui_lang, &[]);
        self.remember(new_path);
        self.tree.refresh();
        Ok(true)
    }

    fn may_close<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
        index: usize,
    ) -> Result<bool, String> {
        if !self.buffers[index].modified() {
            return Ok(true);
        }
        let path = self.buffers[index]
            .path
            .as_ref()
            .map(|path| path.to_string_lossy().to_string())
            .unwrap_or_else(|| "sans_titre".to_string());
        let title = format!(
            "{} · {path}",
            i18n::translate("unsaved", &self.ui_lang, &[])
        );
        let items = vec![
            self.label("Enregistrer", "Save"),
            self.label("Abandonner", "Discard"),
            self.t("Annuler opération"),
        ];
        match self.choose(terminal, &title, &items, false)? {
            Some(0) => self.save_buffer(terminal, index, false),
            Some(1) => {
                let path = self.buffers[index].path.clone();
                recovery::clear(path.as_deref());
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn open_file<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
        path: &Path,
    ) -> Result<(), String> {
        let path = config::absolute(&config::expand_user(&path.to_string_lossy()));
        if let Some(index) = self
            .buffers
            .iter()
            .position(|buffer| buffer.path.as_deref() == Some(path.as_path()))
        {
            self.current = index;
        } else {
            if path.exists() {
                let size = fs::metadata(&path)
                    .map(|metadata| metadata.len())
                    .unwrap_or(0);
                if size > 5 * 1024 * 1024
                    && !self.confirm(terminal, "Fichier de plus de 5 Mo. Ouvrir ?")?
                {
                    return Ok(());
                }
            }
            let mut buffer = Buffer::open(&path).map_err(|error| error.to_string())?;
            let recovered = recovery::restore(Some(&path))?;
            if recovered.is_some()
                && self.confirm(terminal, "Restaurer le fichier de récupération ?")?
            {
                let text = recovered.unwrap_or_default();
                let length = buffer.text().chars().count();
                buffer.replace(0, length, &text);
                buffer.clear_undo();
            }
            self.buffers.push(buffer);
            self.current = self.buffers.len() - 1;
        }
        self.scroll = 0;
        self.left = 0;
        self.focus = Focus::Editor;
        let id = self.buffer().id;
        let language = self.buffer().path.as_deref().and_then(Language::from_path);
        match language {
            Some(language) if !language.is_markdown() => {
                self.modes.insert(id, EditorMode::Code);
                self.code_languages.insert(id, language);
            }
            _ => {
                self.modes.insert(id, EditorMode::Markdown);
            }
        }
        self.remember(self.buffer().path.clone());
        self.refresh_completion(false);
        Ok(())
    }

    fn insert_template<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
        minimal: bool,
    ) -> Result<(), String> {
        let title = self.prompt(
            terminal,
            &self.label("Titre", "Title"),
            &self.t("Mon article"),
            false,
        )?;
        let Some(title) = title else {
            return Ok(());
        };
        let tags = self.prompt(terminal, "Tags (virgules)", "", false)?;
        let Some(tags) = tags else {
            return Ok(());
        };
        let summary = self.prompt(terminal, &self.label("Résumé", "Summary"), "", false)?;
        let Some(summary) = summary else {
            return Ok(());
        };
        let path = self.args.template.clone().or_else(|| {
            (!self.settings.template.path.is_empty()).then(|| self.settings.template.path.clone())
        });
        let rendered = template::render(
            &title,
            &self.settings.template.author,
            &self.lang,
            &tags,
            &summary,
            path.as_deref().map(Path::new),
            minimal,
        )?;
        self.buffer_mut().insert(&rendered);
        Ok(())
    }
}

impl Application {
    fn action<B: ratatui::backend::Backend>(
        &mut self,
        action: &str,
        terminal: &mut Terminal<B>,
    ) -> Result<(), String> {
        match action {
            "palette" => self.command_palette(terminal)?,
            "toggle_code_mode" => self.toggle_code_mode(),
            "code_language" => self.choose_code_language(terminal)?,
            "new_code" => self.new_code_file(terminal)?,
            "run_code" => self.run_code(terminal)?,
            "quit" => {
                let count = self.buffers.len();
                for index in 0..count {
                    if !self.may_close(terminal, index)? {
                        return Ok(());
                    }
                }
                self.running = false;
            }
            "save" => {
                let index = self.current;
                self.save_buffer(terminal, index, false)?;
            }
            "save_as" => {
                let index = self.current;
                self.save_buffer(terminal, index, true)?;
            }
            "save_all" => {
                for index in 0..self.buffers.len() {
                    if self.buffers[index].modified()
                        && !self.save_buffer(terminal, index, false)?
                    {
                        break;
                    }
                }
            }
            "new" => {
                self.buffers.push(Buffer::new(""));
                self.current = self.buffers.len() - 1;
                let id = self.buffer().id;
                self.modes.insert(id, EditorMode::Markdown);
                self.scroll = 0;
                self.left = 0;
                let items = vec![
                    self.t("Template complet"),
                    self.t("Template minimal"),
                    self.t("Vide"),
                ];
                let choice = self.choose(terminal, "Nouveau document", &items, false)?;
                if let Some(index) = choice {
                    if index == 0 || index == 1 {
                        self.insert_template(terminal, index == 1)?;
                    }
                }
            }
            "close" => {
                let index = self.current;
                if self.may_close(terminal, index)? {
                    let id = self.buffers[index].id;
                    self.buffers.remove(index);
                    self.parsers.remove(&id);
                    self.modes.remove(&id);
                    self.code_languages.remove(&id);
                    if self.buffers.is_empty() {
                        self.buffers.push(Buffer::new(""));
                    }
                    self.current = self.buffers.len() - 1;
                    self.scroll = 0;
                    self.left = 0;
                }
            }
            "open" => {
                let initial = format!("{}/", self.tree.root.display());
                if let Some(value) = self.prompt(terminal, "Ouvrir", &initial, false)? {
                    if !value.is_empty() {
                        self.open_file(terminal, Path::new(&value))?;
                    }
                }
            }
            "recent" => {
                let recent = self.settings.recent.clone();
                if let Some(index) = self.choose(terminal, "Récents", &recent, false)? {
                    if let Some(path) = recent.get(index) {
                        self.open_file(terminal, Path::new(path))?;
                    }
                }
            }
            "undo" => self.buffer_mut().undo(),
            "redo" => self.buffer_mut().redo(),
            "cut" => self.clipboard = self.buffer_mut().cut(),
            "copy" => self.clipboard = self.buffer().selected_text(),
            "paste" => {
                let clipboard = self.clipboard.clone();
                self.buffer_mut().insert(&clipboard);
            }
            "select_all" => {
                let text = self.buffer().text();
                let (row, col) = self.buffer().position(text.chars().count());
                let b = self.buffer_mut();
                b.anchor = Some((0, 0));
                b.row = row;
                b.col = col;
            }
            "indent" | "unindent" => {
                let size = self.settings.ui.tab_size as usize;
                self.buffer_mut().indent(size, action == "unindent");
            }
            "comment" => {
                let (start, end) = self.buffer().selection();
                let (start, end, value) = if start == end {
                    let start = self.buffer().offset(Some((self.buffer().row, 0)));
                    let line = self.buffer().lines[self.buffer().row].clone();
                    let end = start + line.chars().count();
                    (start, end, line)
                } else {
                    (start, end, self.buffer().selected_text())
                };
                let commented = if value.starts_with("<!-- ") && value.ends_with(" -->") {
                    value[5..value.len() - 4].to_string()
                } else {
                    format!("<!-- {value} -->")
                };
                self.buffer_mut().replace(start, end, &commented);
            }
            "date" => {
                let date = chrono::Local::now()
                    .date_naive()
                    .format("%Y-%m-%d")
                    .to_string();
                self.buffer_mut().insert(&date);
            }
            "link" | "image" | "caption" => {
                let label = self.prompt(terminal, "Texte / alt", "", false)?;
                let Some(label) = label else {
                    return Ok(());
                };
                let url = self.prompt(terminal, "URL / chemin", "", false)?;
                if let Some(url) = url {
                    let mut text = String::new();
                    if action != "link" {
                        text.push('!');
                    }
                    text.push_str(&format!("[{label}]({url})"));
                    if action == "caption" {
                        text.push_str(" *Légende*");
                    }
                    self.buffer_mut().insert(&text);
                }
            }
            "find" => {
                if let Some(value) =
                    self.prompt(terminal, "Rechercher (\\r regex, \\c casse)", "", true)?
                {
                    if !value.is_empty() {
                        let (query, regex, case) = parse_query(&value);
                        self.query = query;
                        self.query_regex = regex;
                        self.query_case = case;
                        self.message = self.tf("Recherche : {query}", &[("query", value)]);
                    }
                }
            }
            "next" | "previous" => {
                let query = self.query.clone();
                if !query.is_empty() {
                    let regex = self.query_regex;
                    let case = self.query_case;
                    let found = self
                        .buffer_mut()
                        .find(&query, action == "previous", regex, case)
                        .map_err(|error| error.to_string())?;
                    self.message = self.t(if found.is_some() {
                        "Occurrence trouvée"
                    } else {
                        "Aucune occurrence"
                    });
                }
            }
            "replace" => {
                let Some(value) =
                    self.prompt(terminal, "Rechercher (\\r regex, \\c casse)", "", false)?
                else {
                    return Ok(());
                };
                let (query, regex, case) = parse_query(&value);
                if query.is_empty() {
                    return Ok(());
                }
                let Some(replacement) = self.prompt(terminal, "Remplacer par", "", false)? else {
                    return Ok(());
                };
                let items = vec![
                    self.t("Toutes les occurrences"),
                    self.t("Première occurrence"),
                    self.t("Section courante"),
                ];
                if let Some(mode) = self.choose(terminal, "Portée", &items, false)? {
                    let count = self
                        .buffer_mut()
                        .substitute(&query, &replacement, regex, case, mode == 2, mode != 1)
                        .map_err(|error| error.to_string())?;
                    self.message =
                        self.tf("{count} remplacement(s)", &[("count", count.to_string())]);
                }
            }
            "goto" => {
                if let Some(value) = self.prompt(terminal, "Ligne", "", false)? {
                    if !value.is_empty() {
                        let number: usize = value
                            .trim()
                            .parse()
                            .map_err(|_| "Numéro de ligne invalide".to_string())?;
                        let b = self.buffer_mut();
                        b.row = number.saturating_sub(1).min(b.lines.len() - 1);
                        b.col = 0;
                        b.anchor = None;
                    }
                }
            }
            "heading" => {
                let text = self.buffer().text();
                let headings = template::headings(&text);
                let labels: Vec<String> = headings
                    .iter()
                    .map(|(_, level, title, _)| {
                        format!("{}{title}", "  ".repeat(level.saturating_sub(1)))
                    })
                    .collect();
                if let Some(index) = self.choose(terminal, "Titres", &labels, false)? {
                    if let Some((row, _, _, _)) = headings.get(index) {
                        let b = self.buffer_mut();
                        b.row = *row;
                        b.col = 0;
                        b.anchor = None;
                    }
                }
            }
            "find_files" => {
                if let Some(query) = self.prompt(terminal, "Recherche multi-fichiers", "", false)? {
                    if !query.is_empty() {
                        let mut results = Vec::new();
                        search_files(&self.tree.root, &query, &mut results);
                        let labels: Vec<String> = results
                            .iter()
                            .map(|(path, row, line)| {
                                let relative = path
                                    .strip_prefix(&self.tree.root)
                                    .map(|path| path.to_string_lossy().to_string())
                                    .unwrap_or_else(|_| path.to_string_lossy().to_string());
                                format!("{relative}:{}: {line}", row + 1)
                            })
                            .collect();
                        if let Some(index) =
                            self.choose(terminal, "Résultats (1000 maximum)", &labels, false)?
                        {
                            if let Some((path, row, _)) = results.get(index).cloned() {
                                self.open_file(terminal, &path)?;
                                let b = self.buffer_mut();
                                b.row = (row).min(b.lines.len() - 1);
                                b.col = 0;
                            }
                        }
                    }
                }
            }
            "template" => self.insert_template(terminal, false)?,
            "frontmatter" => {
                if let Some(title) =
                    self.prompt(terminal, "Titre", &self.t("Mon article"), false)?
                {
                    let text = self.buffer().text();
                    let updated = template::frontmatter(
                        &text,
                        &title,
                        &self.settings.template.author,
                        &self.lang,
                    );
                    let length = text.chars().count();
                    self.buffer_mut().replace(0, length, &updated);
                }
            }
            "toc" => {
                let text = self.buffer().text();
                let updated = template::update_toc(&text);
                let length = text.chars().count();
                self.buffer_mut().replace(0, length, &updated);
            }
            "renumber" => {
                let text = self.buffer().text();
                let updated = template::renumber(&text);
                let length = text.chars().count();
                self.buffer_mut().replace(0, length, &updated);
            }
            "h2" | "h3" | "code" | "quote" | "table" => {
                let snippet = match action {
                    "h2" => "## Section\n",
                    "h3" => "### Sous-section\n",
                    "code" => "```text\n\n```\n",
                    "quote" => "> Citation\n",
                    _ => "| A | B | C |\n| --- | --- | --- |\n|  |  |  |\n|  |  |  |\n|  |  |  |\n",
                };
                self.buffer_mut().insert(snippet);
            }
            "validate" => {
                let text = self.buffer().text();
                let issues = markdown_parser::validate(&text);
                let report = if issues.is_empty() {
                    self.t("Aucun problème détecté")
                } else {
                    issues
                        .iter()
                        .map(|issue| self.t(issue))
                        .collect::<Vec<_>>()
                        .join("\n")
                };
                self.view(terminal, "Vérification Markdown", &report, false)?;
            }
            "stats" => {
                let text = self.buffer().text();
                let words = text.split_whitespace().count();
                let chars = text.chars().count();
                let lines = self.buffer().lines.len();
                let report = self.tf(
                    "{words} mots\n{chars} caractères\n{lines} lignes",
                    &[
                        ("words", words.to_string()),
                        ("chars", chars.to_string()),
                        ("lines", lines.to_string()),
                    ],
                );
                self.view(terminal, "Statistiques", &report, false)?;
            }
            "language" => {
                let languages = ["auto", "fr", "en", "ja", "zh", "ko"];
                let mut items = vec![self.t("Automatique")];
                for code in &languages[1..] {
                    items.push(format!("{} ({code})", language_name(code)));
                }
                if let Some(index) = self.choose(terminal, "Langue", &items, false)? {
                    self.forced = languages[index].to_string();
                }
            }
            "completion" => {
                self.completion = !self.completion;
                self.large_completion = self.completion;
                let state = self.t(if self.completion {
                    "Activée"
                } else {
                    "Désactivée"
                });
                self.message = self.tf("Autocomplétion : {state}", &[("state", state)]);
            }
            "focus" => {
                self.focus_mode = !self.focus_mode;
                self.focus = Focus::Editor;
            }
            "wrap" => {
                self.settings.editor.soft_wrap = !self.settings.editor.soft_wrap;
            }
            "numbers" => {
                self.settings.ui.show_line_numbers = !self.settings.ui.show_line_numbers;
            }
            "tree" => {
                self.show_tree = !self.show_tree;
                self.focus = Focus::Editor;
            }
            "workdir" => {
                let initial = self.tree.root.to_string_lossy().to_string();
                if let Some(value) = self.prompt(terminal, "Dossier", &initial, false)? {
                    if !value.is_empty() {
                        let path = config::absolute(&config::expand_user(&value));
                        if !path.is_dir() {
                            return Err("Dossier introuvable".into());
                        }
                        let hidden = self.tree.hidden;
                        let sort = self.tree.sort.clone();
                        self.tree = TreeView::new(&path, hidden, &sort);
                    }
                }
            }
            "ui_language" => {
                let names: Vec<String> = UI_LANGUAGES
                    .iter()
                    .map(|code| language_name(code))
                    .collect();
                if let Some(index) =
                    self.choose(terminal, "Langue de l’interface", &names, false)?
                {
                    self.set_ui_language(UI_LANGUAGES[index])?;
                }
            }
            "themes" => self.select_theme(terminal)?,
            "preferences" => {
                let items = vec![
                    self.t("Thèmes"),
                    self.t("Langue de l’interface"),
                    self.t("Configurer : langues, dictionnaire et modèles"),
                ];
                match self.choose(terminal, "Préférences", &items, false)? {
                    Some(0) => self.select_theme(terminal)?,
                    Some(1) => self.action("ui_language", terminal)?,
                    Some(2) => {
                        self.startup_menu(terminal)?;
                    }
                    _ => {}
                }
            }
            "export" | "preview" => {
                let format = if action == "export" {
                    let formats: Vec<String> = if has_tool("pandoc") {
                        vec!["html".into(), "epub".into(), "pdf".into()]
                    } else {
                        vec!["html".into()]
                    };
                    let index = self.choose(terminal, "Format", &formats, false)?;
                    let Some(index) = index else {
                        return Ok(());
                    };
                    formats[index].clone()
                } else {
                    "html".to_string()
                };
                let path = if action == "export" {
                    let base = self
                        .buffer()
                        .path
                        .clone()
                        .unwrap_or_else(|| PathBuf::from("article.md"));
                    let initial = base.with_extension(&format).to_string_lossy().to_string();
                    let Some(value) = self.prompt(terminal, "Destination", &initial, false)? else {
                        return Ok(());
                    };
                    if value.is_empty() {
                        return Ok(());
                    }
                    let path = config::absolute(&config::expand_user(&value));
                    if path.exists()
                        && !self.confirm(
                            terminal,
                            &self.tf(
                                "Remplacer {path} ?",
                                &[("path", path.display().to_string())],
                            ),
                        )?
                    {
                        return Ok(());
                    }
                    path
                } else {
                    if self.preview_directory.is_none() {
                        self.preview_directory = Some(
                            TempDirectory::new("gunterdown-preview")
                                .map_err(|error| error.to_string())?,
                        );
                    }
                    self.preview_directory
                        .as_ref()
                        .expect("dossier d’aperçu")
                        .path
                        .join("article.html")
                };
                let text = self.buffer().text();
                export::export(&text, &path, &format)?;
                let key = if action == "preview" {
                    "Aperçu : {path}"
                } else {
                    "Export : {path}"
                };
                self.message = self.tf(key, &[("path", path.display().to_string())]);
                if action == "preview" {
                    let content = format!(
                        "{}\n\n{}",
                        path.display(),
                        self.t("Ouvrez ce fichier dans votre navigateur.\nF6 régénère l'aperçu à partir du buffer courant.")
                    );
                    self.view(terminal, "Aperçu HTML généré", &content, false)?;
                }
            }
            "import" => {
                if let Some(value) =
                    self.prompt(terminal, "Importer (.txt, .org, .rst)", "", false)?
                {
                    if !value.is_empty() {
                        let path = config::absolute(&config::expand_user(&value));
                        let text = export::import_document(&path)?;
                        let mut buffer = Buffer::new(&text);
                        buffer.saved_text = String::new();
                        self.buffers.push(buffer);
                        self.current = self.buffers.len() - 1;
                        let id = self.buffer().id;
                        self.modes.insert(id, EditorMode::Markdown);
                        self.focus = Focus::Editor;
                    }
                }
            }
            "spell" => {
                if !has_tool("aspell") {
                    return Err("aspell n'est pas installé".into());
                }
                if self.lang != "fr" && self.lang != "en" {
                    return Err("Orthographe disponible pour fr/en".into());
                }
                let text = self.buffer().text();
                let args = vec![
                    std::ffi::OsString::from("list"),
                    std::ffi::OsString::from(format!("--lang={}", self.lang)),
                    std::ffi::OsString::from("--encoding=utf-8"),
                ];
                let output = export::run_tool(
                    "aspell",
                    &args,
                    Some(text.as_bytes()),
                    Duration::from_secs(15),
                )?;
                if !output.status.success() {
                    return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
                }
                let stdout = String::from_utf8_lossy(&output.stdout);
                let words: std::collections::BTreeSet<&str> = stdout.lines().collect();
                let report = if words.is_empty() {
                    self.t("Aucun")
                } else {
                    words.into_iter().collect::<Vec<_>>().join("\n")
                };
                self.view(terminal, "Mots inconnus", &report, false)?;
            }
            "print" => {
                if !has_tool("lpr") {
                    return Err("lpr n'est pas installé".into());
                }
                if self.confirm(terminal, "Envoyer le texte à l'imprimante par défaut ?")? {
                    let text = self.buffer().text();
                    let output = export::run_tool(
                        "lpr",
                        &[],
                        Some(text.as_bytes()),
                        Duration::from_secs(15),
                    )?;
                    if !output.status.success() {
                        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
                    }
                    self.message = self.t("Document envoyé à l'imprimante");
                }
            }
            "help" => {
                let (title, text) = match self.ui_lang.as_str() {
                    "en" => (
                        "Gunterdown manual",
                        include_str!("../assets/data/docs/MANUEL.en.md"),
                    ),
                    "ja" => (
                        "Gunterdown マニュアル",
                        include_str!("../assets/data/docs/MANUEL.ja.md"),
                    ),
                    "zh" => (
                        "Gunterdown 使用手册",
                        include_str!("../assets/data/docs/MANUEL.zh.md"),
                    ),
                    "ko" => (
                        "Gunterdown 사용 설명서",
                        include_str!("../assets/data/docs/MANUEL.ko.md"),
                    ),
                    _ => (
                        "Manuel Gunterdown",
                        include_str!("../assets/data/docs/MANUEL.md"),
                    ),
                };
                self.view(terminal, title, text, false)?;
            }
            "shortcuts" => {
                let mut entries: Vec<(String, String)> = Vec::new();
                for (key, action) in &self.keymap {
                    let name = MENUS
                        .iter()
                        .flat_map(|menu| menu.entries.iter())
                        .find(|entry| entry.action == action)
                        .map(|entry| self.label(entry.fr, entry.en))
                        .unwrap_or_else(|| action.clone());
                    entries.push((key.clone(), name));
                }
                entries.sort();
                let mut text: Vec<String> = entries
                    .into_iter()
                    .map(|(key, name)| format!("{key:<14} {name}"))
                    .collect();
                text.push(String::new());
                text.push(self.t("Tab : suggestion / arborescence\nShift+flèches : sélection\nAlt+B : changer de buffer"));
                self.view(terminal, "Raccourcis", &text.join("\n"), false)?;
            }
            "about" => {
                let text = format!(
                    "Gunterdown {}\n{}\n\n{}\n{}",
                    env!("CARGO_PKG_VERSION"),
                    self.t("Par Zeima · Licence MIT"),
                    self.t("Éditeur Markdown en Rust (TUI)."),
                    self.t("Dictionnaires FrequencyWords FR/EN/JA/ZH/KO · CC BY-SA 4.0.")
                );
                self.view(terminal, "À propos", &text, true)?;
            }
            "diagnostics" => {
                let report = diagnostics_text(&self.ui_lang, &self.engine, &self.tree.root);
                self.view(terminal, "Diagnostics", &report, false)?;
            }
            _ => {}
        }
        Ok(())
    }
}

fn language_name(code: &str) -> String {
    LANGUAGE_NAMES
        .iter()
        .find(|(candidate, _)| *candidate == code)
        .map(|(_, name)| (*name).to_string())
        .unwrap_or_else(|| code.to_string())
}

fn has_tool(name: &str) -> bool {
    env::var_os("PATH")
        .map(|paths| {
            env::split_paths(&paths).any(|directory| {
                let path = directory.join(name);
                fs::metadata(&path)
                    .map(|metadata| {
                        metadata.is_file() && {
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
                    })
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false)
}

fn parse_query(mut value: &str) -> (String, bool, bool) {
    let mut regex = false;
    let mut case = false;
    while value.starts_with("\\r") || value.starts_with("\\c") {
        regex = regex || value.starts_with("\\r");
        case = case || value.starts_with("\\c");
        value = &value[2..];
    }
    (value.to_string(), regex, case)
}

fn search_files(root: &Path, query: &str, results: &mut Vec<(PathBuf, usize, String)>) {
    fn walk(directory: &Path, query: &str, results: &mut Vec<(PathBuf, usize, String)>) {
        if results.len() >= 1000 {
            return;
        }
        let Ok(entries) = fs::read_dir(directory) else {
            return;
        };
        let mut entries: Vec<_> = entries.flatten().collect();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            if results.len() >= 1000 {
                return;
            }
            let path = entry.path();
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() {
                if entry.file_name().to_string_lossy().starts_with('.') {
                    continue;
                }
                walk(&path, query, results);
            } else if file_type.is_file() && !file_type.is_symlink() {
                if !coding::is_code_or_text_path(&path) {
                    continue;
                }
                let Ok(metadata) = fs::metadata(&path) else {
                    continue;
                };
                if metadata.len() > 5 * 1024 * 1024 {
                    continue;
                }
                let Ok(text) = fs::read_to_string(&path) else {
                    continue;
                };
                for (row, line) in text.lines().enumerate() {
                    if line.to_lowercase().contains(&query.to_lowercase()) {
                        results.push((path.clone(), row, line.to_string()));
                        if results.len() >= 1000 {
                            return;
                        }
                    }
                }
            }
        }
    }
    walk(root, query, results);
}

fn diagnostics_text(ui_lang: &str, engine: &Engine, workdir: &Path) -> String {
    let t = |key: &str| i18n::translate(key, ui_lang, &[]);
    let executable = env::current_exe()
        .map(|path| path.display().to_string())
        .unwrap_or_else(|_| "?".into());
    let locale = env::var("LC_ALL")
        .or_else(|_| env::var("LC_MESSAGES"))
        .or_else(|_| env::var("LANG"))
        .unwrap_or_else(|_| t("absent"));
    let mut lines = vec![
        format!("Gunterdown {}", env!("CARGO_PKG_VERSION")),
        format!("Rust : {} / {}", env::consts::ARCH, env::consts::OS),
        format!("{} : {executable}", t("Exécutable")),
        format!("Locale : {locale}"),
        format!(
            "Terminal : {}",
            env::var("TERM").unwrap_or_else(|_| t("absent"))
        ),
        format!(
            "{} : {}",
            t("Configuration"),
            config::config_home().display()
        ),
        format!("{} : {}", t("Dossier"), workdir.display()),
        format!(
            "{} : {}",
            t("Écriture"),
            t(if is_writable(workdir) { "Oui" } else { "Non" })
        ),
        format!(
            "{} : {}",
            t("Dictionnaires"),
            detect_lang::LANGUAGES
                .iter()
                .filter_map(|code| engine
                    .entries
                    .get(*code)
                    .map(|entries| format!("{code} ({})", entries.len())))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        format!(
            "pandoc : {}",
            if has_tool("pandoc") {
                "ok".into()
            } else {
                t("absent")
            }
        ),
        format!(
            "xelatex : {}",
            if has_tool("xelatex") {
                "ok".into()
            } else {
                t("absent")
            }
        ),
        format!(
            "aspell : {}",
            if has_tool("aspell") {
                "ok".into()
            } else {
                t("absent")
            }
        ),
        "CJK : 日本語 中文 한국어".to_string(),
    ];
    lines.extend(engine.warnings.iter().cloned());
    lines.join("\n")
}

impl Application {
    fn insert_code_character(&mut self, character: char) {
        let closing = match character {
            '(' => Some(')'),
            '[' => Some(']'),
            '{' => Some('}'),
            '"' => Some('"'),
            '\'' => Some('\''),
            '`' => Some('`'),
            _ => None,
        };
        if let Some(closing) = closing {
            if self.buffer().anchor.is_none() {
                let mut pair = String::new();
                pair.push(character);
                pair.push(closing);
                self.buffer_mut().insert(&pair);
                self.buffer_mut().move_cursor(0, -1, false);
                return;
            }
        }
        self.buffer_mut().insert(&character.to_string());
    }

    fn code_newline(&mut self) {
        let b = self.buffer();
        let line = &b.lines[b.row];
        let indent: String = line
            .chars()
            .take_while(|character| *character == ' ' || *character == '\t')
            .collect();
        let extra = if matches!(
            line.trim_end().chars().last(),
            Some('{') | Some('[') | Some('(') | Some(':')
        ) {
            " ".repeat(self.settings.ui.tab_size as usize)
        } else {
            String::new()
        };
        let text = format!("\n{indent}{extra}");
        self.buffer_mut().insert(&text);
    }

    fn code_backspace(&mut self) {
        let (start, end) = self.buffer().selection();
        if start != end {
            self.buffer_mut().backspace();
            return;
        }
        let (row, col) = (self.buffer().row, self.buffer().col);
        if col > 0 && col < self.buffer().lines[row].chars().count() {
            let chars: Vec<char> = self.buffer().lines[row].chars().collect();
            let pair = matches!(
                (chars[col - 1], chars[col]),
                ('(', ')') | ('[', ']') | ('{', '}') | ('"', '"') | ('\'', '\'') | ('`', '`')
            );
            if pair {
                let offset = self.buffer().offset(None);
                self.buffer_mut().replace(offset - 1, offset + 1, "");
                return;
            }
        }
        self.buffer_mut().backspace();
    }

    fn accept_suggestion(&mut self) {
        let Some(entry) = self.suggestions.get(self.suggestion_index).cloned() else {
            return;
        };
        let mut word = entry.word.clone();
        let has_letters = self
            .prefix
            .chars()
            .any(|character| character.is_alphabetic());
        if has_letters && self.prefix.to_uppercase() == self.prefix {
            word = word.to_uppercase();
        } else if self
            .prefix
            .chars()
            .next()
            .map(|character| character.is_uppercase())
            .unwrap_or(false)
        {
            let mut chars = word.chars();
            if let Some(first) = chars.next() {
                word = format!("{}{}", first.to_uppercase(), chars.as_str());
            }
        }
        let row = self.buffer().row;
        let col = self.buffer().col;
        let line = self.buffer().lines[row].clone();
        let chars: Vec<char> = line.chars().collect();
        let tail: String = chars[col.min(chars.len())..].iter().collect();
        let suffix = regex::Regex::new(r"[^\W\d_]+(?:['’][^\W\d_]+)*")
            .expect("regex de suffixe valide")
            .find(&tail)
            .map(|found| found.as_str().chars().count())
            .unwrap_or(0);
        let start = self
            .buffer()
            .offset(None)
            .saturating_sub(self.prefix.chars().count());
        let end = self.buffer().offset(None) + suffix;
        self.buffer_mut().replace(start, end, &word);
        if !entry.language.is_empty() {
            self.lang = entry.language;
        }
        self.suggestions.clear();
    }

    fn toggle_code_mode(&mut self) {
        let id = self.buffer().id;
        match self.mode() {
            EditorMode::Code => {
                self.modes.insert(id, EditorMode::Markdown);
                self.message = self.t("Mode Markdown");
            }
            EditorMode::Markdown => {
                let language = self
                    .buffer()
                    .path
                    .as_deref()
                    .and_then(Language::from_path)
                    .filter(|language| !language.is_markdown())
                    .unwrap_or_else(|| self.code_language());
                self.modes.insert(id, EditorMode::Code);
                self.code_languages.insert(id, language);
                self.message = format!("{} : {}", self.t("Mode Code"), language.label());
            }
        }
        self.suggestions.clear();
    }

    fn choose_code_language<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
    ) -> Result<(), String> {
        let labels: Vec<String> = Language::ALL
            .iter()
            .map(|language| language.label().to_string())
            .collect();
        if let Some(index) = self.choose(terminal, "Langage", &labels, false)? {
            let language = Language::ALL[index];
            let id = self.buffer().id;
            if language.is_markdown() {
                self.modes.insert(id, EditorMode::Markdown);
                self.message = self.t("Mode Markdown");
            } else {
                self.modes.insert(id, EditorMode::Code);
                self.code_languages.insert(id, language);
                self.message = format!("{} : {}", self.t("Mode Code"), language.label());
            }
            self.suggestions.clear();
        }
        Ok(())
    }

    fn new_code_file<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
    ) -> Result<(), String> {
        let labels: Vec<String> = Language::CODE_LANGUAGES
            .iter()
            .map(|language| language.label().to_string())
            .collect();
        let Some(index) = self.choose(terminal, "Langage", &labels, false)? else {
            return Ok(());
        };
        let language = Language::CODE_LANGUAGES[index];
        self.buffers.push(Buffer::new(""));
        self.current = self.buffers.len() - 1;
        let id = self.buffer().id;
        self.modes.insert(id, EditorMode::Code);
        self.code_languages.insert(id, language);
        self.scroll = 0;
        self.left = 0;
        self.focus = Focus::Editor;
        self.message = format!(
            "{} : {}",
            self.t("Nouveau fichier de code"),
            language.label()
        );
        self.suggestions.clear();
        Ok(())
    }

    fn run_code<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
    ) -> Result<(), String> {
        if self.mode() != EditorMode::Code || self.code_language().is_markdown() {
            return Err("Ce fichier n'est pas exécutable".into());
        }
        if self.buffer().modified() || self.buffer().path.is_none() {
            if !self.confirm(terminal, "Enregistrer avant d'exécuter ?")? {
                return Ok(());
            }
            let index = self.current;
            if !self.save_buffer(terminal, index, false)? {
                return Ok(());
            }
        }
        let Some(path) = self.buffer().path.clone() else {
            return Ok(());
        };
        let language = self.code_language();
        let (output, success) = run_code_file(language, &path)?;
        let title = self.t(if success {
            "Exécution"
        } else {
            "Échec de l'exécution"
        });
        self.view(terminal, &title, &output, false)
    }

    fn tree_key<B: ratatui::backend::Backend>(
        &mut self,
        key: &str,
        terminal: &mut Terminal<B>,
    ) -> Result<(), String> {
        match key {
            "Tab" => self.focus = Focus::Editor,
            "Up" => self.tree.move_cursor(-1),
            "Down" => self.tree.move_cursor(1),
            "Right" => self.tree.toggle_expand(),
            "Left" => {
                if let Some(node) = self.tree.current().cloned() {
                    if node.is_dir && node.expanded {
                        self.tree.toggle_expand();
                    } else {
                        self.tree.parent();
                    }
                }
            }
            "Enter" => {
                if let Some(node) = self.tree.current().cloned() {
                    if node.is_dir {
                        self.tree.toggle_expand();
                    } else {
                        self.open_file(terminal, &node.path)?;
                    }
                }
            }
            "." => {
                self.tree.hidden = !self.tree.hidden;
                self.settings.ui.show_hidden_files = self.tree.hidden;
                self.tree.refresh();
            }
            "f" => {
                if let Some(value) = self.prompt(terminal, "Filtre regex", "", false)? {
                    self.tree
                        .filter(&value)
                        .map_err(|error| error.to_string())?;
                }
            }
            "s" => {
                let choices = ["alpha", "reverse", "mtime", "size"];
                let items: Vec<String> =
                    choices.iter().map(|choice| (*choice).to_string()).collect();
                if let Some(index) = self.choose(terminal, "Tri", &items, false)? {
                    self.tree.sort = choices[index].to_string();
                    self.settings.ui.tree_sort = self.tree.sort.clone();
                    self.tree.refresh();
                }
            }
            "n" | "m" => {
                let label = if key == "m" {
                    "Nouveau dossier"
                } else {
                    "Nouveau fichier"
                };
                if let Some(value) = self.prompt(terminal, label, "", false)? {
                    if !value.is_empty() {
                        let path = self.tree.create(&value, key == "m")?;
                        if key == "n" {
                            self.open_file(terminal, &path)?;
                        }
                    }
                }
            }
            "d" => {
                if let Some(node) = self.tree.current().cloned() {
                    if self
                        .buffers
                        .iter()
                        .any(|buffer| buffer.path.as_deref() == Some(node.path.as_path()))
                    {
                        return Err("Fermez le buffer avant de supprimer ce fichier".into());
                    }
                    if self.confirm(
                        terminal,
                        &self.tf(
                            "Supprimer {path} ?",
                            &[("path", node.path.display().to_string())],
                        ),
                    )? {
                        self.tree.delete()?;
                    }
                }
            }
            "r" => {
                if let Some(node) = self.tree.current().cloned() {
                    let old = node.path.clone();
                    let initial = old
                        .file_name()
                        .map(|name| name.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let label = self.t("Renommer");
                    if let Some(value) = self.prompt(terminal, &label, &initial, false)? {
                        if !value.is_empty() {
                            if node.is_dir
                                && self.buffers.iter().any(|buffer| {
                                    buffer
                                        .path
                                        .as_ref()
                                        .map(|path| path.starts_with(&old) && path != &old)
                                        .unwrap_or(false)
                                })
                            {
                                return Err(
                                    "Fermez les buffers de ce dossier avant de le renommer".into(),
                                );
                            }
                            self.tree.rename(&value)?;
                            let new_path = old.with_file_name(&value);
                            for buffer in &mut self.buffers {
                                if buffer.path.as_deref() == Some(old.as_path()) {
                                    recovery::clear(Some(&old));
                                    buffer.path = Some(new_path.clone());
                                    buffer.refresh_disk_stamp();
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn dispatch<B: ratatui::backend::Backend>(
        &mut self,
        key: &str,
        terminal: &mut Terminal<B>,
    ) -> Result<(), String> {
        if let Some(action) = self.keymap.get(key).cloned() {
            self.action(&action, terminal)?;
        } else if key == "F2" {
            self.menu(terminal)?;
        } else if key == "Alt+B" {
            let labels: Vec<String> = self
                .buffers
                .iter()
                .map(|buffer| {
                    format!(
                        "{}{}",
                        buffer
                            .path
                            .as_ref()
                            .map(|path| path.to_string_lossy().to_string())
                            .unwrap_or_else(|| "sans_titre.md".to_string()),
                        if buffer.modified() { " *" } else { "" }
                    )
                })
                .collect();
            if let Some(index) = self.choose(terminal, "Buffers", &labels, false)? {
                if index < self.buffers.len() {
                    self.current = index;
                    self.scroll = 0;
                    self.left = 0;
                    self.refresh_completion(false);
                }
            }
        } else if self.focus == Focus::Tree {
            self.tree_key(key, terminal)?;
        } else {
            match key {
                "Up" | "Down" if !self.suggestions.is_empty() => {
                    let length = self.suggestions.len();
                    self.suggestion_index = if key == "Down" {
                        (self.suggestion_index + 1) % length
                    } else {
                        (self.suggestion_index + length - 1) % length
                    };
                    return Ok(());
                }
                "Up" | "Down" | "Left" | "Right" | "Shift+Left" | "Shift+Right" => {
                    let dr = if key == "Up" {
                        -1
                    } else if key == "Down" {
                        1
                    } else {
                        0
                    };
                    let dc = if key.ends_with("Left") {
                        -1
                    } else if key.ends_with("Right") {
                        1
                    } else {
                        0
                    };
                    self.buffer_mut()
                        .move_cursor(dr, dc, key.starts_with("Shift"));
                }
                "Ctrl+Left" | "Ctrl+Right" => {
                    self.buffer_mut()
                        .word(if key == "Ctrl+Left" { -1 } else { 1 });
                }
                "Home" | "End" | "Ctrl+Home" | "Ctrl+End" => {
                    let b = self.buffer_mut();
                    if key.starts_with("Ctrl") {
                        b.row = if key == "Ctrl+Home" {
                            0
                        } else {
                            b.lines.len() - 1
                        };
                    }
                    b.col = if key.ends_with("Home") {
                        0
                    } else {
                        b.lines[b.row].chars().count()
                    };
                    b.anchor = None;
                }
                "PageUp" | "PageDown" => {
                    let height = terminal.size().map_err(|error| error.to_string())?.height as i32;
                    self.buffer_mut().move_cursor(
                        (height - 4) * if key == "PageUp" { -1 } else { 1 },
                        0,
                        false,
                    );
                }
                "Backspace" => {
                    if self.mode() == EditorMode::Code {
                        self.code_backspace();
                    } else {
                        self.buffer_mut().backspace();
                    }
                }
                "Delete" => self.buffer_mut().delete(),
                "Enter" => {
                    if self.mode() == EditorMode::Code {
                        self.code_newline();
                    } else {
                        let auto_indent = self.settings.editor.auto_indent;
                        self.buffer_mut().newline(auto_indent);
                    }
                }
                "Tab" => {
                    if self.buffer().anchor.is_some() {
                        let size = self.settings.ui.tab_size as usize;
                        self.buffer_mut().indent(size, false);
                    } else if !self.suggestions.is_empty() {
                        self.accept_suggestion();
                        return Ok(());
                    } else if self.show_tree && !self.focus_mode {
                        let width =
                            terminal.size().map_err(|error| error.to_string())?.width as usize;
                        if width >= 60 {
                            self.focus = Focus::Tree;
                        } else {
                            let size = self.settings.ui.tab_size as usize;
                            self.buffer_mut().insert(&" ".repeat(size));
                        }
                    } else {
                        let size = self.settings.ui.tab_size as usize;
                        self.buffer_mut().insert(&" ".repeat(size));
                    }
                }
                "Shift+Tab" => {
                    if !self.suggestions.is_empty() {
                        let length = self.suggestions.len();
                        self.suggestion_index = (self.suggestion_index + 1) % length;
                        return Ok(());
                    }
                    let size = self.settings.ui.tab_size as usize;
                    self.buffer_mut().indent(size, true);
                }
                "Ctrl+Space" => {
                    self.refresh_completion(true);
                    return Ok(());
                }
                "Escape" => {
                    self.suggestions.clear();
                    self.buffer_mut().anchor = None;
                    return Ok(());
                }
                other => {
                    let mut chars = other.chars();
                    if let Some(character) = chars.next() {
                        if chars.next().is_none() && !character.is_control() {
                            if self.mode() == EditorMode::Code {
                                self.insert_code_character(character);
                            } else {
                                self.buffer_mut().insert(&character.to_string());
                            }
                        }
                    }
                }
            }
        }
        if key != "Resize" {
            self.refresh_completion(false);
        }
        Ok(())
    }

    fn draw<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
    ) -> Result<(), String> {
        terminal
            .draw(|frame| {
                let area = frame.area();
                let cursor = {
                    let buf = frame.buffer_mut();
                    self.draw_editor_into(buf, area)
                };
                if let Some((x, y)) = cursor {
                    frame.set_cursor_position((x, y));
                }
            })
            .map_err(|error| error.to_string())?;
        Ok(())
    }

    fn run<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut Terminal<B>,
    ) -> Result<(), String> {
        let offer_template = if !config::config_home().join("config.json").exists() {
            self.startup_menu(terminal)?
        } else {
            true
        };
        recovery::purge();
        let recovered = recovery::restore(self.buffer().path.as_deref())?;
        if recovered.is_some() && self.confirm(terminal, "Restaurer le document récupéré ?")? {
            let text = recovered.unwrap_or_default();
            let length = self.buffer().text().chars().count();
            self.buffer_mut().replace(0, length, &text);
        }
        if self.args.new.is_some() {
            self.insert_template(terminal, false)?;
        } else if offer_template && !self.buffer().exists && self.buffer().text().is_empty() {
            let mode = self.settings.template.auto_insert.clone();
            if mode == "always"
                || (mode == "ask" && self.confirm(terminal, "Insérer un template d'article ?")?)
            {
                self.insert_template(terminal, false)?;
            }
        }
        self.refresh_completion(false);
        self.draw(terminal)?;
        let result = (|| -> Result<(), String> {
            while self.running {
                let key = self.next_key_timeout(Duration::from_millis(100))?;
                if let Some(key) = &key {
                    if let Err(error) = self.dispatch(key, terminal) {
                        self.set_message_error(&error);
                    }
                }
                let now = Instant::now();
                if now.duration_since(self.last_checkpoint) >= Duration::from_secs(30) {
                    for buffer in &self.buffers {
                        let _ = recovery::snapshot(buffer);
                    }
                    self.last_checkpoint = now;
                }
                let interval = self.settings.editor.auto_save_interval;
                if interval > 0 {
                    for index in 0..self.buffers.len() {
                        let due = self.buffers[index].path.is_some()
                            && self.buffers[index].modified()
                            && now.duration_since(self.buffers[index].last_edit)
                                >= Duration::from_secs(interval);
                        if due {
                            if let Err(error) = self.buffers[index].save(None, false) {
                                self.set_message_error(error);
                            } else {
                                let path = self.buffers[index].path.clone();
                                recovery::clear(path.as_deref());
                            }
                        }
                    }
                }
                if key.is_some() && self.running {
                    self.draw(terminal)?;
                }
            }
            config::save(&self.settings)?;
            Ok(())
        })();
        if result.is_err() {
            for buffer in &self.buffers {
                let _ = recovery::snapshot(buffer);
            }
            recovery::log_crash();
        }
        result
    }
}

fn restore_terminal() {
    let _ = disable_raw_mode();
    let _ = execute!(io::stdout(), LeaveAlternateScreen, crossterm::cursor::Show);
}

fn run_tui(
    args: Args,
    settings: Settings,
    engine: Engine,
    buffer: Buffer,
    keymap: HashMap<String, String>,
) -> Result<(), String> {
    let colors = terminal_colors(args.no_color);
    enable_raw_mode().map_err(|error| error.to_string())?;
    if let Err(error) = execute!(io::stdout(), EnterAlternateScreen) {
        let _ = disable_raw_mode();
        return Err(error.to_string());
    }
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_terminal();
        previous(info);
    }));
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend).map_err(|error| error.to_string())?;
    let mut application = Application::new(args, settings, engine, buffer, keymap, colors)?;
    let result = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        application.run(&mut terminal)
    })) {
        Ok(result) => result,
        Err(_) => {
            for buffer in &application.buffers {
                let _ = recovery::snapshot(buffer);
            }
            recovery::log_crash();
            Err("Erreur interne ; une copie de récupération a été enregistrée".into())
        }
    };
    let _ = terminal.show_cursor();
    restore_terminal();
    let _ = std::panic::take_hook();
    result
}

/// Point d'entrée CLI : valide les réglages puis lance la TUI.
pub fn main(argv: Option<Vec<String>>) -> i32 {
    let argv = argv.unwrap_or_else(|| env::args().skip(1).collect());
    let args = match parse_args(&argv) {
        Ok(args) => args,
        Err(error) => {
            eprintln!("Gunterdown : {error}");
            return 2;
        }
    };
    if args.help {
        let _ = io::stdout().write_all(HELP.as_bytes());
        return 0;
    }
    let result = (|| -> Result<i32, String> {
        let mut settings = config::load()?;
        if let Some(language) = &args.ui_lang {
            settings.ui.language = language.clone();
        }
        if let Some(theme) = &args.theme {
            themes::load(theme, &config::config_home().join("themes"))?;
            settings.ui.theme = theme.clone();
        }
        let disabled: Vec<String> = args
            .no_lang
            .split(',')
            .map(str::trim)
            .filter(|language| !language.is_empty())
            .map(str::to_string)
            .collect();
        if let Some(language) = disabled
            .iter()
            .find(|language| !detect_lang::LANGUAGES.contains(&language.as_str()))
        {
            return Err(format!("--no-lang : code inconnu : {language}"));
        }
        if let Ok(language) = env::var("GUNTERDOWN_LANG") {
            if !["auto", "fr", "en", "ja", "zh", "ko"].contains(&language.as_str()) {
                return Err("GUNTERDOWN_LANG invalide".into());
            }
        }
        let engine = Engine::new(None, &disabled)?;
        let keymap = menus::bindings(&config::config_home().join("keymap.json"))?;
        if args.version {
            let mut output = io::stdout().lock();
            let _ = writeln!(output, "Gunterdown {}", env!("CARGO_PKG_VERSION"));
            if let Ok(path) = env::current_exe() {
                let _ = writeln!(output, "{}", path.display());
            }
            let dictionaries: Vec<&str> = detect_lang::LANGUAGES
                .iter()
                .copied()
                .filter(|language| engine.entries.contains_key(*language))
                .collect();
            let _ = writeln!(
                output,
                "{} : {}",
                i18n::translate("Dictionnaires", &settings.ui.language, &[]),
                dictionaries.join(", ")
            );
            return Ok(0);
        }
        let raw_path = args.new.clone().or_else(|| args.file.clone());
        let mut path = raw_path
            .as_ref()
            .map(|value| config::absolute(&config::expand_user(value)));
        let mut workdir = config::absolute(&config::expand_user(&args.workdir));
        if let Some(candidate) = &path {
            if candidate.is_dir() {
                workdir = candidate.clone();
                path = None;
            }
        }
        if !workdir.is_dir() {
            return Err(format!("Dossier introuvable : {}", workdir.display()));
        }
        if args.diagnostics {
            let report = diagnostics_text(&settings.ui.language, &engine, &workdir);
            let _ = writeln!(io::stdout(), "{report}");
            let home = config::config_home();
            fs::create_dir_all(&home).map_err(|error| error.to_string())?;
            config::atomic_write(
                &home.join("diagnostics.log"),
                format!("{report}\n").as_bytes(),
            )
            .map_err(|error| error.to_string())?;
            return Ok(0);
        }
        if args.new.is_some() && path.as_ref().map(|path| path.exists()).unwrap_or(false) {
            return Err("--new refuse d'écraser un fichier existant".into());
        }
        if let Some(template) = &args.template {
            let template = config::expand_user(template);
            if !template.is_file() {
                return Err("Template introuvable".into());
            }
        }
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            return Err(
                "L'éditeur nécessite un terminal interactif ; utilisez --help ou --diagnostics"
                    .into(),
            );
        }
        if let Some(candidate) = &path {
            if candidate.exists() {
                let size = fs::metadata(candidate)
                    .map(|metadata| metadata.len())
                    .unwrap_or(0);
                if size > 5 * 1024 * 1024 {
                    let mut output = io::stdout();
                    let _ = output.write_all(b"Fichier de plus de 5 Mo. Ouvrir ? [o/N] ");
                    let _ = output.flush();
                    let mut answer = String::new();
                    let _ = io::stdin().read_line(&mut answer);
                    if !matches!(
                        answer.trim().to_lowercase().as_str(),
                        "o" | "oui" | "y" | "yes"
                    ) {
                        return Ok(0);
                    }
                }
            }
        }
        let buffer = match &path {
            Some(path) => Buffer::open(path).map_err(|error| error.to_string())?,
            None => Buffer::new(""),
        };
        let mut args = args;
        args.workdir = workdir.to_string_lossy().to_string();
        run_tui(args, settings, engine, buffer, keymap)?;
        Ok(0)
    })();
    match result {
        Ok(code) => code,
        Err(error) => {
            eprintln!("Gunterdown : {error}");
            1
        }
    }
}

fn first_tool(names: &[&'static str]) -> Option<&'static str> {
    names.iter().copied().find(|name| has_tool(name))
}

fn run_code_file(language: Language, path: &Path) -> Result<(String, bool), String> {
    let directory = path
        .parent()
        .filter(|parent| parent.is_dir())
        .unwrap_or_else(|| Path::new("."));
    let mut transcript = String::new();
    let result = match language {
        Language::Markdown
        | Language::Sql
        | Language::Html
        | Language::Css
        | Language::Json
        | Language::Yaml
        | Language::Toml => {
            return Err("Ce fichier n'est pas exécutable".into());
        }
        Language::Python => {
            let program = first_tool(&["python3", "python"])
                .ok_or("python3 ou python est nécessaire pour exécuter Python")?;
            run_interpreted(program, &[], path, directory, &mut transcript)?
        }
        Language::JavaScript => {
            if let Some(program) = first_tool(&["node", "bun"]) {
                run_interpreted(program, &[], path, directory, &mut transcript)?
            } else if has_tool("deno") {
                run_interpreted("deno", &["run"], path, directory, &mut transcript)?
            } else {
                return Err("node, bun ou deno est nécessaire pour JavaScript".into());
            }
        }
        Language::TypeScript => {
            if let Some(program) = first_tool(&["tsx"]) {
                run_interpreted(program, &[], path, directory, &mut transcript)?
            } else if has_tool("deno") {
                run_interpreted("deno", &["run"], path, directory, &mut transcript)?
            } else if has_tool("bun") {
                run_interpreted("bun", &["run"], path, directory, &mut transcript)?
            } else {
                return Err("tsx, deno ou bun est nécessaire pour TypeScript".into());
            }
        }
        Language::Shell => {
            let extension = path
                .extension()
                .and_then(|value| value.to_str())
                .unwrap_or("")
                .to_lowercase();
            let program = match extension.as_str() {
                "fish" if has_tool("fish") => "fish",
                "zsh" if has_tool("zsh") => "zsh",
                "bash" if has_tool("bash") => "bash",
                _ => "sh",
            };
            run_interpreted(program, &[], path, directory, &mut transcript)?
        }
        Language::Rust => {
            let compiler = first_tool(&["rustc"]).ok_or("rustc est nécessaire pour Rust")?;
            compile_and_run(
                compiler,
                &["--edition=2021"],
                path,
                directory,
                &mut transcript,
            )?
        }
        Language::C => {
            let compiler = first_tool(&["cc", "gcc", "clang"])
                .ok_or("cc, gcc ou clang est nécessaire pour le C")?;
            compile_and_run(compiler, &[], path, directory, &mut transcript)?
        }
        Language::Cpp => {
            let compiler = first_tool(&["c++", "g++", "clang++"])
                .ok_or("c++, g++ ou clang++ est nécessaire pour le C++")?;
            compile_and_run(compiler, &[], path, directory, &mut transcript)?
        }
        Language::Go => {
            let program = first_tool(&["go"]).ok_or("go est nécessaire pour Go")?;
            run_interpreted(program, &["run"], path, directory, &mut transcript)?
        }
        Language::Java => {
            let program = first_tool(&["java"]).ok_or("java est nécessaire pour Java")?;
            run_interpreted(program, &[], path, directory, &mut transcript)?
        }
        Language::CSharp => {
            if let Some(program) = first_tool(&["dotnet-script"]) {
                run_interpreted(program, &[], path, directory, &mut transcript)?
            } else if has_tool("dotnet") {
                run_interpreted("dotnet", &["run"], path, directory, &mut transcript)?
            } else {
                return Err("dotnet ou dotnet-script est nécessaire pour C#".into());
            }
        }
        Language::Ruby => {
            let program = first_tool(&["ruby"]).ok_or("ruby est nécessaire pour Ruby")?;
            run_interpreted(program, &[], path, directory, &mut transcript)?
        }
        Language::Php => {
            let program = first_tool(&["php"]).ok_or("php est nécessaire pour PHP")?;
            run_interpreted(program, &[], path, directory, &mut transcript)?
        }
        Language::Lua => {
            let program =
                first_tool(&["lua", "luajit"]).ok_or("lua ou luajit est nécessaire pour Lua")?;
            run_interpreted(program, &[], path, directory, &mut transcript)?
        }
        Language::Kotlin => {
            let program = first_tool(&["kotlin"]).ok_or("kotlin est nécessaire pour Kotlin")?;
            run_interpreted(program, &[], path, directory, &mut transcript)?
        }
        Language::Swift => {
            let program = first_tool(&["swift"]).ok_or("swift est nécessaire pour Swift")?;
            run_interpreted(program, &[], path, directory, &mut transcript)?
        }
    };
    Ok((transcript, result))
}

fn run_interpreted(
    program: &str,
    extra: &[&str],
    path: &Path,
    directory: &Path,
    transcript: &mut String,
) -> Result<bool, String> {
    let mut args: Vec<std::ffi::OsString> = extra.iter().map(std::ffi::OsString::from).collect();
    args.push(path.as_os_str().to_os_string());
    execute_and_record(program, &args, directory, 60, transcript)
}

fn compile_and_run(
    compiler: &str,
    extra: &[&str],
    path: &Path,
    directory: &Path,
    transcript: &mut String,
) -> Result<bool, String> {
    let temporary = TempDirectory::new("gunterdown-code").map_err(|error| error.to_string())?;
    let binary = temporary.path.join("program");
    let mut args: Vec<std::ffi::OsString> = extra.iter().map(std::ffi::OsString::from).collect();
    args.push(path.as_os_str().to_os_string());
    args.push(std::ffi::OsString::from("-o"));
    args.push(binary.as_os_str().to_os_string());
    if !execute_and_record(compiler, &args, directory, 60, transcript)? {
        return Ok(false);
    }
    execute_and_record(&binary.to_string_lossy(), &[], directory, 60, transcript)
}

fn execute_and_record(
    program: &str,
    args: &[std::ffi::OsString],
    directory: &Path,
    timeout_seconds: u64,
    transcript: &mut String,
) -> Result<bool, String> {
    transcript.push_str("$ ");
    transcript.push_str(program);
    for argument in args {
        transcript.push(' ');
        transcript.push_str(&argument.to_string_lossy());
    }
    transcript.push('\n');
    let output = export::run_tool_in(
        program,
        args,
        None,
        Duration::from_secs(timeout_seconds),
        Some(directory),
    )?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    if !stdout.is_empty() {
        transcript.push_str(&stdout);
        if !stdout.ends_with('\n') {
            transcript.push('\n');
        }
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stderr.is_empty() {
        transcript.push_str(&stderr);
        if !stderr.ends_with('\n') {
            transcript.push('\n');
        }
    }
    if !output.status.success() {
        transcript.push_str(&format!("[code {}]\n", output.status.code().unwrap_or(-1)));
    }
    Ok(output.status.success())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch_directory(label: &str) -> PathBuf {
        static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let path = env::temp_dir().join(format!(
            "gunterdown-tui-{label}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).expect("dossier temporaire");
        path
    }

    fn application(directory: &Path, text: &str, colors: u16) -> Application {
        let args = Args {
            workdir: directory.to_string_lossy().to_string(),
            ..Args::default()
        };
        let engine = Engine::new(None, &["fr", "en", "ja", "zh", "ko"].map(String::from))
            .expect("moteur sans dictionnaire");
        Application::new(
            args,
            Settings::default(),
            engine,
            Buffer::new(text),
            menus::bindings(Path::new("/nonexistent-keymap.json")).expect("keymap par défaut"),
            colors,
        )
        .expect("application")
    }

    fn rendered(buffer: &TuiBuffer) -> String {
        buffer
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<Vec<_>>()
            .join("")
    }

    #[test]
    fn editor_render_draws_title_cursor_and_logo_art() {
        let directory = scratch_directory("render");
        let mut app = application(&directory, "# Bonjour 日本語\nligne deux", 16);
        let area = Rect::new(0, 0, 100, 30);
        let mut buffer = TuiBuffer::empty(area);
        let cursor = app
            .draw_editor_into(&mut buffer, area)
            .expect("curseur visible");
        assert!(cursor.0 < 100 && cursor.1 < 30);
        let screen = rendered(&buffer);
        assert!(screen.contains("Fichier"));
        assert!(screen.contains("Espaces:"));
        assert_eq!(
            logo_art::LOGO_CELLS.len(),
            logo_art::LOGO_COLS * logo_art::LOGO_ROWS
        );
        assert_eq!(logo_art::LOGO_ASCII.len(), logo_art::LOGO_ROWS);
        let mut logo_buffer = TuiBuffer::empty(area);
        app.draw_logo_into(&mut logo_buffer, area, 0, 0);
        assert!(rendered(&logo_buffer).contains('▀') || rendered(&logo_buffer).contains('@'));
        let monochrome = application(&directory, "texte", 0);
        let mut mono_buffer = TuiBuffer::empty(area);
        monochrome.draw_logo_into(&mut mono_buffer, area, 0, 0);
        assert!(rendered(&mono_buffer).contains('@') || rendered(&mono_buffer).contains('#'));
        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn clipboard_actions_change_the_current_buffer() {
        let directory = scratch_directory("clipboard");
        let mut app = application(&directory, "one\ntwo", 0);
        let text = app.buffer().text();
        let (row, col) = app.buffer().position(text.chars().count());
        let b = app.buffer_mut();
        b.anchor = Some((0, 0));
        b.row = row;
        b.col = col;
        app.clipboard = app.buffer().selected_text();
        assert_eq!(app.clipboard, "one\ntwo");
        app.buffer_mut().insert("");
        assert!(app.buffer().selected_text().is_empty());
        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn argument_parser_handles_long_options_and_files() {
        let args = parse_args(&[
            "--lang=en".into(),
            "--no-tree".into(),
            "--workdir".into(),
            "/tmp".into(),
            "article.md".into(),
        ])
        .expect("arguments valides");
        assert_eq!(args.lang.as_deref(), Some("en"));
        assert!(!args.tree);
        assert_eq!(args.workdir, "/tmp");
        assert_eq!(args.file.as_deref(), Some("article.md"));
        assert!(parse_args(&["--lang=xx".into()]).is_err());
        assert!(parse_args(&["--inconnue".into()]).is_err());
        assert!(parse_args(&["a".into(), "b".into()]).is_err());
        assert!(parse_args(&["--tree".into()]).unwrap().tree);
        assert!(!parse_args(&["--no-tree".into()]).unwrap().tree);
    }

    #[test]
    fn key_normalization_covers_shortcuts() {
        let key = |code, modifiers| normalize_key(KeyEvent::new(code, modifiers));
        assert_eq!(
            key(KeyCode::Char('s'), KeyModifiers::CONTROL).as_deref(),
            Some("Ctrl+S")
        );
        assert_eq!(
            key(KeyCode::Char('e'), KeyModifiers::ALT).as_deref(),
            Some("Alt+E")
        );
        assert_eq!(
            key(KeyCode::Char('\\'), KeyModifiers::CONTROL).as_deref(),
            Some("Ctrl+\\")
        );
        assert_eq!(
            key(KeyCode::Char(' '), KeyModifiers::CONTROL).as_deref(),
            Some("Ctrl+Space")
        );
        assert_eq!(
            key(KeyCode::Left, KeyModifiers::SHIFT).as_deref(),
            Some("Shift+Left")
        );
        assert_eq!(
            key(KeyCode::BackTab, KeyModifiers::SHIFT).as_deref(),
            Some("Shift+Tab")
        );
        assert_eq!(
            key(KeyCode::F(2), KeyModifiers::NONE).as_deref(),
            Some("F2")
        );
    }

    #[test]
    fn query_flags_are_stripped_in_any_order() {
        assert_eq!(parse_query("\\r\\cfoo"), ("foo".to_string(), true, true));
        assert_eq!(parse_query("\\c\\r\\rfoo"), ("foo".to_string(), true, true));
        assert_eq!(parse_query("foo"), ("foo".to_string(), false, false));
    }
    fn test_terminal(width: u16, height: u16) -> Terminal<ratatui::backend::TestBackend> {
        Terminal::new(ratatui::backend::TestBackend::new(width, height)).expect("terminal de test")
    }

    fn script(app: &mut Application, keys: &[&str]) {
        app.input = InputSource::Scripted(keys.iter().map(|key| (*key).to_string()).collect());
    }

    #[test]
    fn modal_choose_prompt_view_and_menu_use_scripted_keys() {
        let directory = scratch_directory("modals");
        let mut app = application(&directory, "contenu", 16);
        let mut terminal = test_terminal(80, 24);
        let items = vec!["un".to_string(), "deux".to_string()];
        script(&mut app, &["Down", "Enter"]);
        assert_eq!(
            app.choose(&mut terminal, "Choix", &items, false).unwrap(),
            Some(1)
        );
        script(&mut app, &["a", "b", "Enter"]);
        assert_eq!(
            app.prompt(&mut terminal, "Nom", "", false)
                .unwrap()
                .as_deref(),
            Some("ab")
        );
        script(&mut app, &["x", "Escape"]);
        assert!(app
            .prompt(&mut terminal, "Nom", "", false)
            .unwrap()
            .is_none());
        script(&mut app, &["Down", "Escape"]);
        app.view(&mut terminal, "Lecture", "ligne 1\nligne 2", false)
            .unwrap();
        script(&mut app, &["Right", "Down", "Escape"]);
        app.menu(&mut terminal).unwrap();
        assert_eq!(app.buffer().text(), "contenu");
        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn dispatch_edits_undoes_redoes_and_saves_bound_actions() {
        let directory = scratch_directory("dispatch");
        let document = directory.join("article.md");
        let mut app = application(&directory, "", 0);
        app.buffers[0].path = Some(document.clone());
        let mut terminal = test_terminal(80, 24);
        app.dispatch("x", &mut terminal).unwrap();
        app.dispatch("y", &mut terminal).unwrap();
        assert_eq!(app.buffer().text(), "xy");
        app.dispatch("Ctrl+U", &mut terminal).unwrap();
        assert_eq!(app.buffer().text(), "x");
        app.dispatch("Ctrl+Y", &mut terminal).unwrap();
        assert_eq!(app.buffer().text(), "xy");
        app.dispatch("Ctrl+S", &mut terminal).unwrap();
        assert_eq!(fs::read_to_string(&document).unwrap(), "xy");
        app.dispatch("Ctrl+X", &mut terminal).unwrap();
        assert!(!app.running);
        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn find_action_uses_scripted_prompt_and_selects_match() {
        let directory = scratch_directory("find");
        let mut app = application(&directory, "bonjour le monde", 0);
        let mut terminal = test_terminal(80, 24);
        script(&mut app, &["m", "o", "n", "d", "e", "Enter"]);
        app.dispatch("Ctrl+W", &mut terminal).unwrap();
        let selected = app.buffer().selected_text();
        assert_eq!(selected, "monde");
        let _ = fs::remove_dir_all(directory);
    }
    #[test]
    fn coding_mode_toggles_auto_pairs_and_indents() {
        let directory = scratch_directory("coding-mode");
        let mut app = application(&directory, "", 0);
        let mut terminal = test_terminal(80, 24);
        app.dispatch("Alt+G", &mut terminal).unwrap();
        assert_eq!(app.mode(), EditorMode::Code);
        app.dispatch("(", &mut terminal).unwrap();
        assert_eq!(app.buffer().text(), "()");
        assert_eq!(app.buffer().col, 1);
        app.dispatch("Backspace", &mut terminal).unwrap();
        assert_eq!(app.buffer().text(), "");
        app.buffer_mut().insert("fn main() {");
        app.dispatch("Enter", &mut terminal).unwrap();
        assert_eq!(app.buffer().text(), "fn main() {\n    ");
        app.dispatch("Alt+G", &mut terminal).unwrap();
        assert_eq!(app.mode(), EditorMode::Markdown);
        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn command_palette_filters_and_runs_an_action() {
        let directory = scratch_directory("palette");
        let mut app = application(&directory, "", 0);
        let mut terminal = test_terminal(80, 24);
        script(
            &mut app,
            &[
                "t", "o", "g", "g", "l", "e", " ", "c", "o", "d", "e", "Enter",
            ],
        );
        app.command_palette(&mut terminal).unwrap();
        assert_eq!(app.mode(), EditorMode::Code);
        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn code_files_enable_coding_mode_on_open() {
        let directory = scratch_directory("code-detect");
        let path = directory.join("main.rs");
        fs::write(&path, "fn main() {}\n").unwrap();
        let args = Args {
            workdir: directory.to_string_lossy().to_string(),
            ..Args::default()
        };
        let engine = Engine::new(None, &["fr", "en", "ja", "zh", "ko"].map(String::from))
            .expect("moteur sans dictionnaire");
        let app = Application::new(
            args,
            Settings::default(),
            engine,
            Buffer::open(&path).unwrap(),
            menus::bindings(Path::new("/nonexistent-keymap.json")).unwrap(),
            0,
        )
        .unwrap();
        assert_eq!(app.mode(), EditorMode::Code);
        assert_eq!(app.code_language(), Language::Rust);
        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn shell_code_can_be_executed_and_output_is_captured() {
        let directory = scratch_directory("code-run");
        let path = directory.join("hello.sh");
        fs::write(&path, "#!/bin/sh\necho bonjour\n").unwrap();
        let (output, success) = run_code_file(Language::Shell, &path).unwrap();
        assert!(success, "{output}");
        assert!(output.contains("bonjour"), "{output}");
        let _ = fs::remove_dir_all(directory);
    }
    #[test]
    fn rust_code_can_be_compiled_and_executed() {
        let directory = scratch_directory("rust-run");
        let path = directory.join("main.rs");
        fs::write(&path, "fn main() { println!(\"bonjour\"); }\n").unwrap();
        let (output, success) = run_code_file(Language::Rust, &path).unwrap();
        assert!(success, "{output}");
        assert!(output.contains("bonjour"), "{output}");
        let _ = fs::remove_dir_all(directory);
    }
}
