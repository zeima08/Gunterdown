//! Gunterdown — éditeur Markdown multilingue pour terminal.
//!
//! Le portage Rust reprend les modules du programme Python historique ;
//! l'interface reste une TUI pilotée au clavier.

pub mod autocomplete;
pub mod coding;
pub mod config;
pub mod detect_lang;
pub mod editor;
pub mod export;
pub mod i18n;
pub mod logo_art;
pub mod markdown_parser;
pub mod menus;
pub mod recovery;
pub mod template;
pub mod themes;
pub mod treeview;
pub mod tui;
