//! Arborescence paresseuse avec filtre et opérations explicites sur les fichiers.
//!
//! L'état « étendu » est porté par un ensemble de chemins : c'est l'équivalent
//! Rust des objets `TreeNode` partagés de l'implémentation Python, qui
//! conservaient leur état d'expansion entre deux rafraîchissements.
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::time::UNIX_EPOCH;

use regex::{Regex, RegexBuilder};
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

/// Profondeur maximale affichée sous la racine.
const MAX_DEPTH: usize = 64;
/// Message d'erreur pour un nom qui n'est pas un simple nom de fichier.
const SIMPLE_NAME_ERROR: &str = "Un nom simple est attendu";

/// Un nœud visible, prêt à être affiché par la TUI.
#[derive(Clone, Debug)]
pub struct VisibleNode {
    pub path: PathBuf,
    pub is_dir: bool,
    pub expanded: bool,
    pub depth: usize,
}

/// Entrée enfantine mise en cache, sans état d'expansion.
#[derive(Clone, Debug)]
struct Child {
    path: PathBuf,
    is_dir: bool,
}

#[derive(Debug)]
struct CacheEntry {
    stamp: u128,
    children: Vec<Child>,
}

/// Arborescence paresseuse d'un dossier racine.
pub struct TreeView {
    pub root: PathBuf,
    pub hidden: bool,
    pub sort: String,
    pub pattern: Option<Regex>,
    pub cursor_index: usize,
    pub visible_nodes: Vec<VisibleNode>,
    pub errors: Vec<String>,
    cache: HashMap<PathBuf, CacheEntry>,
    expanded: HashSet<PathBuf>,
}

impl TreeView {
    /// Crée l'arborescence sur `root` (canonicalisé si possible) et la rafraîchit.
    pub fn new(root: &Path, hidden: bool, sort: &str) -> Self {
        let root = fs::canonicalize(root).unwrap_or_else(|_| crate::config::absolute(root));
        let mut tree = Self {
            root,
            hidden,
            sort: sort.to_string(),
            pattern: None,
            cursor_index: 0,
            visible_nodes: Vec::new(),
            errors: Vec::new(),
            cache: HashMap::new(),
            expanded: HashSet::new(),
        };
        // La racine est toujours développée ; elle n'apparaît pas elle-même
        // dans `visible_nodes`, donc elle n'a pas besoin d'être dans l'ensemble.
        tree.refresh();
        tree
    }

    /// Nœud sélectionné, ou `None` si rien n'est visible.
    pub fn current(&self) -> Option<&VisibleNode> {
        self.visible_nodes.get(self.cursor_index)
    }

    /// Reconstruit les nœuds visibles en conservant la sélection par chemin.
    pub fn refresh(&mut self) {
        self.errors.clear();
        let selected = self.current().map(|node| node.path.clone());
        let mut visible = Vec::new();
        let root = self.root.clone();
        self.visit(&root, 0, &mut visible);
        match selected.and_then(|path| visible.iter().position(|node| node.path == path)) {
            Some(index) => self.cursor_index = index,
            None => {
                self.cursor_index = self.cursor_index.min(visible.len().saturating_sub(1));
            }
        }
        self.visible_nodes = visible;
    }

    /// Applique un filtre regex insensible à la casse. Une regex invalide
    /// laisse le filtre précédent intact.
    pub fn filter(&mut self, value: &str) -> Result<(), regex::Error> {
        let pattern = if value.is_empty() {
            None
        } else {
            Some(RegexBuilder::new(value).case_insensitive(true).build()?)
        };
        self.pattern = pattern;
        self.refresh();
        Ok(())
    }

    /// Déplace le curseur de `delta` lignes, en le bornant à la liste visible.
    pub fn move_cursor(&mut self, delta: isize) {
        let last = self.visible_nodes.len().saturating_sub(1);
        let target = (self.cursor_index as isize).saturating_add(delta);
        self.cursor_index = target.clamp(0, last as isize) as usize;
    }

    /// Développe ou replie le dossier sélectionné.
    pub fn toggle_expand(&mut self) {
        let Some(node) = self.current().cloned() else {
            return;
        };
        if !node.is_dir {
            return;
        }
        if !self.expanded.remove(&node.path) {
            self.expanded.insert(node.path);
        }
        self.refresh();
    }

    /// Déplace la racine de l'arborescence vers son dossier parent.
    pub fn parent(&mut self) {
        if let Some(parent) = self.root.parent() {
            self.root = parent.to_path_buf();
        }
        self.cursor_index = 0;
        self.refresh();
    }

    /// Crée un enfant direct du nœud courant (ou de la racine si rien n'est
    /// visible) en refusant toute traversée de chemin et tout écrasement.
    pub fn create(&mut self, name: &str, directory: bool) -> Result<PathBuf, String> {
        validate_name(name)?;
        let base = match self.current() {
            Some(node) if node.is_dir => node.path.clone(),
            Some(node) => node
                .path
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| self.root.clone()),
            None => self.root.clone(),
        };
        let target = base.join(name);
        let created = if directory {
            fs::create_dir(&target)
        } else {
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&target)
                .map(|_| ())
        };
        created.map_err(|error| io_error(&target, error))?;
        self.refresh();
        Ok(target)
    }

    /// Renomme le nœud sélectionné, en refusant les collisions et les noms
    /// composés.
    pub fn rename(&mut self, name: &str) -> Result<(), String> {
        if self.visible_nodes.is_empty() {
            return Ok(());
        }
        validate_name(name)?;
        let Some(node) = self.current().cloned() else {
            return Ok(());
        };
        let target = node.path.with_file_name(name);
        // `symlink_metadata` voit aussi les liens symboliques cassés, comme
        // `os.path.lexists` côté Python.
        if fs::symlink_metadata(&target).is_ok() {
            return Err(target.display().to_string());
        }
        fs::rename(&node.path, &target).map_err(|error| io_error(&target, error))?;
        self.cache.clear();
        // L'ancien dossier et ses descendants perdent leur état d'expansion,
        // comme lorsque Python abandonne leurs anciens objets `TreeNode`.
        self.expanded.retain(|path| !path.starts_with(&node.path));
        self.refresh();
        Ok(())
    }

    /// Supprime le fichier sélectionné ou le dossier sélectionné s'il est vide.
    pub fn delete(&mut self) -> Result<(), String> {
        if self.visible_nodes.is_empty() {
            return Ok(());
        }
        let Some(node) = self.current().cloned() else {
            return Ok(());
        };
        let removed = if node.is_dir {
            fs::remove_dir(&node.path)
        } else {
            fs::remove_file(&node.path)
        };
        removed.map_err(|error| io_error(&node.path, error))?;
        self.cache.clear();
        self.expanded.retain(|path| !path.starts_with(&node.path));
        self.refresh();
        Ok(())
    }

    /// Parcours récursif : un dossier n'est visité que s'il est développé ou
    /// si un filtre est actif (pour retrouver ses descendants correspondants).
    fn visit(&mut self, directory: &Path, depth: usize, out: &mut Vec<VisibleNode>) {
        let children = self.sorted_children(directory);
        let pattern_active = self.pattern.is_some();
        for child in children {
            let expanded = child.is_dir && self.expanded.contains(&child.path);
            let mut descendants = Vec::new();
            if child.is_dir && (expanded || pattern_active) && depth < MAX_DEPTH {
                self.visit(&child.path, depth + 1, &mut descendants);
            }
            let matched = if pattern_active {
                self.pattern
                    .as_ref()
                    .map(|pattern| {
                        let name = child
                            .path
                            .file_name()
                            .map(|name| name.to_string_lossy())
                            .unwrap_or_default();
                        pattern.is_match(&name)
                    })
                    .unwrap_or(false)
            } else {
                true
            };
            if matched || !descendants.is_empty() {
                out.push(VisibleNode {
                    path: child.path,
                    is_dir: child.is_dir,
                    expanded,
                    depth,
                });
                out.extend(descendants);
            }
        }
    }

    /// Enfants filtrés (noms cachés) et triés d'un dossier, avec cache par
    /// date de modification du dossier.
    fn sorted_children(&mut self, directory: &Path) -> Vec<Child> {
        let stamp = match fs::metadata(directory) {
            Ok(metadata) => match metadata.modified() {
                Ok(modified) => modified
                    .duration_since(UNIX_EPOCH)
                    .map(|duration| duration.as_nanos())
                    .unwrap_or(0),
                Err(error) => {
                    self.errors.push(error.to_string());
                    return Vec::new();
                }
            },
            Err(error) => {
                self.errors.push(error.to_string());
                return Vec::new();
            }
        };
        let children = match self.cache.get(directory) {
            Some(entry) if entry.stamp == stamp => entry.children.clone(),
            _ => match read_children(directory) {
                Ok(children) => {
                    self.cache.insert(
                        directory.to_path_buf(),
                        CacheEntry {
                            stamp,
                            children: children.clone(),
                        },
                    );
                    children
                }
                Err(error) => {
                    self.errors.push(error.to_string());
                    return Vec::new();
                }
            },
        };
        let mut children: Vec<Child> = children
            .into_iter()
            .filter(|child| self.hidden || !has_hidden_name(&child.path))
            .collect();
        self.sort_children(&mut children);
        children
    }

    /// Trie selon `sort`, puis place toujours les dossiers avant les fichiers.
    fn sort_children(&self, children: &mut [Child]) {
        match self.sort.as_str() {
            "mtime" | "size" => {
                let field = self.sort.as_str();
                children.sort_by_cached_key(|child| stat_sort_key(child, field));
            }
            "reverse" => {
                children.sort_by_cached_key(|child| std::cmp::Reverse(fold_name(child)));
            }
            _ => {
                children.sort_by_cached_key(fold_name);
            }
        }
        // Tri stable : l'ordre précédent est conservé à l'intérieur des
        // dossiers et des fichiers.
        children.sort_by_key(|child| !child.is_dir);
    }
}

/// Lit les enfants d'un dossier, sans jamais considérer un lien symbolique
/// vers un dossier comme un dossier à parcourir.
fn read_children(directory: &Path) -> io::Result<Vec<Child>> {
    let mut children = Vec::new();
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        // Comme `path.is_symlink()` en Python : une erreur équivaut à « non ».
        let is_symlink = entry
            .file_type()
            .map(|kind| kind.is_symlink())
            .unwrap_or(false);
        let is_dir = path.is_dir() && !is_symlink;
        if is_dir || is_visible_file(&path) {
            children.push(Child { path, is_dir });
        }
    }
    Ok(children)
}

/// Un fichier affichable est un document Markdown/texte ou un fichier de code
/// reconnu par le module `coding`, sans tenir compte de la casse.
fn is_visible_file(path: &Path) -> bool {
    crate::coding::is_code_or_text_path(path)
}

/// Nom commençant par un point (fichier ou dossier caché).
fn has_hidden_name(path: &Path) -> bool {
    path.file_name()
        .map(|name| name.to_string_lossy().starts_with('.'))
        .unwrap_or(false)
}

/// Nom replié pour le tri alphabétique : minuscules, accents décomposés puis
/// marques combinantes retirées.
fn fold_name(child: &Child) -> String {
    let name = child
        .path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let lower = name.to_lowercase();
    lower
        .nfkd()
        .filter(|character| !is_combining_mark(*character))
        .collect()
}

/// Clé de tri pour `mtime` et `size` : négative afin que les valeurs les plus
/// récentes ou les plus grandes arrivent en premier, 0 pour une erreur `stat`.
fn stat_sort_key(child: &Child, field: &str) -> i128 {
    let Ok(metadata) = fs::metadata(&child.path) else {
        return 0;
    };
    if field == "mtime" {
        metadata
            .modified()
            .ok()
            .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
            .map(|duration| -(duration.as_nanos() as i128))
            .unwrap_or(0)
    } else {
        -(metadata.len() as i128)
    }
}

/// Un nom simple ne contient ni séparateur, ni `.`/`..`, ni slash final.
fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name == "." || name == ".." {
        return Err(SIMPLE_NAME_ERROR.to_string());
    }
    let path = Path::new(name);
    if path.file_name() != Some(std::ffi::OsStr::new(name)) {
        return Err(SIMPLE_NAME_ERROR.to_string());
    }
    Ok(())
}

/// Convertit une erreur d'E/S, en gardant le message historique pour les
/// collisions (le chemin cible).
fn io_error(target: &Path, error: io::Error) -> String {
    if error.kind() == io::ErrorKind::AlreadyExists {
        target.display().to_string()
    } else {
        error.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{Duration, SystemTime};

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(label: &str) -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0);
            let path = std::env::temp_dir().join(format!(
                "gunterdown-treeview-{label}-{}-{id}-{nanos}",
                std::process::id()
            ));
            fs::create_dir_all(&path).unwrap();
            Self { path }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn names(tree: &TreeView) -> Vec<String> {
        tree.visible_nodes
            .iter()
            .map(|node| {
                node.path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect()
    }

    fn assert_names(tree: &TreeView, expected: &[&str]) {
        assert_eq!(
            names(tree),
            expected
                .iter()
                .map(|name| (*name).to_owned())
                .collect::<Vec<_>>()
        );
    }

    fn set_modified(path: &Path, time: SystemTime) {
        let file = fs::OpenOptions::new().write(true).open(path).unwrap();
        file.set_modified(time).unwrap();
    }

    #[test]
    fn lazy_accordion_filter_sort_and_symlink_cycle() {
        let temp = TempDir::new("cycle");
        let root = temp.path.as_path();
        fs::create_dir(root.join("folder")).unwrap();
        fs::write(root.join("folder").join("écriture.md"), "hello").unwrap();
        fs::write(root.join("a.md"), "A").unwrap();
        fs::write(root.join(".hidden.md"), "secret").unwrap();
        fs::write(root.join("ignored.png"), "x").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(root, root.join("folder").join("loop")).unwrap();

        let mut tree = TreeView::new(root, false, "alpha");
        assert_names(&tree, &["folder", "a.md"]);

        // Chargement paresseux : le contenu du dossier n'apparaît qu'après
        // son expansion (le lien symbolique vers la racine n'est pas suivi).
        tree.toggle_expand();
        assert_eq!(tree.visible_nodes.len(), 3);
        assert_eq!(
            tree.visible_nodes[1]
                .path
                .file_name()
                .unwrap()
                .to_string_lossy(),
            "écriture.md"
        );
        assert_eq!(tree.visible_nodes[1].depth, 1);
        assert_eq!(
            tree.visible_nodes[0].path,
            root.join("folder").canonicalize().unwrap()
        );
        assert!(tree.visible_nodes[0].expanded);

        // Un filtre conserve les ancêtres des fichiers correspondants.
        tree.filter("écriture").unwrap();
        assert_names(&tree, &["folder", "écriture.md"]);
        assert!(tree.filter("[").is_err());
        assert_names(&tree, &["folder", "écriture.md"]);

        tree.filter("").unwrap();
        tree.cursor_index = 2;
        let path = tree.create("new.md", false).unwrap();
        let index = tree
            .visible_nodes
            .iter()
            .position(|node| node.path == path)
            .unwrap();
        tree.cursor_index = index;
        tree.rename("renamed.md").unwrap();
        assert!(root.join("renamed.md").exists());
        let index = tree
            .visible_nodes
            .iter()
            .position(|node| {
                node.path.file_name().and_then(|name| name.to_str()) == Some("renamed.md")
            })
            .unwrap();
        tree.cursor_index = index;
        assert!(tree.rename("a.md").is_err());
        tree.delete().unwrap();
        assert!(!root.join("renamed.md").exists());
        assert!(tree.create("../escape.md", false).is_err());
        assert!(!root.join("escape.md").exists());
        assert!(!root.parent().unwrap().join("escape.md").exists());

        for sort in ["reverse", "mtime", "size"] {
            tree.sort = sort.to_string();
            tree.refresh();
        }
        tree.hidden = true;
        tree.refresh();
        assert!(names(&tree).iter().any(|name| name == ".hidden.md"));
        tree.move_cursor(999);
        tree.move_cursor(-999);
        assert_eq!(tree.cursor_index, 0);
    }

    #[test]
    fn code_files_are_visible_but_images_stay_hidden() {
        let temp = TempDir::new("extensions");
        let root = temp.path.as_path();
        fs::write(root.join("main.rs"), "fn main() {}").unwrap();
        fs::write(root.join("notes.md"), "# Notes").unwrap();
        fs::write(root.join("config.json"), "{}").unwrap();
        fs::write(root.join("photo.png"), "x").unwrap();

        let tree = TreeView::new(root, false, "alpha");
        assert_names(&tree, &["config.json", "main.rs", "notes.md"]);
        assert!(!names(&tree).iter().any(|name| name == "photo.png"));
    }

    #[test]
    fn sort_alpha_reverse_mtime_size_and_fold_accents() {
        let temp = TempDir::new("sort");
        let root = temp.path.as_path();
        fs::create_dir(root.join("Dossier")).unwrap();
        fs::write(root.join("zebra.md"), "zzzzz").unwrap();
        fs::write(root.join("apple.md"), "a").unwrap();
        fs::write(root.join("été.md"), "eeeeeeeeee").unwrap();
        fs::write(root.join("Éclair.md"), "ccc").unwrap();

        let mut tree = TreeView::new(root, false, "alpha");
        // Accents repliés, casse ignorée, dossiers d'abord.
        assert_names(
            &tree,
            &["Dossier", "apple.md", "Éclair.md", "été.md", "zebra.md"],
        );

        // La sélection est conservée par chemin au rafraîchissement.
        tree.cursor_index = 2;
        let selected = tree.visible_nodes[2].path.clone();
        tree.refresh();
        assert_eq!(tree.current().unwrap().path, selected);

        tree.sort = "reverse".to_string();
        tree.refresh();
        assert_names(
            &tree,
            &["Dossier", "zebra.md", "été.md", "Éclair.md", "apple.md"],
        );

        tree.sort = "size".to_string();
        tree.refresh();
        assert_names(
            &tree,
            &["Dossier", "été.md", "zebra.md", "Éclair.md", "apple.md"],
        );

        let base = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        set_modified(&root.join("apple.md"), base + Duration::from_secs(10));
        set_modified(&root.join("zebra.md"), base + Duration::from_secs(30));
        set_modified(&root.join("été.md"), base + Duration::from_secs(20));
        set_modified(&root.join("Éclair.md"), base + Duration::from_secs(40));
        tree.sort = "mtime".to_string();
        tree.refresh();
        assert_names(
            &tree,
            &["Dossier", "Éclair.md", "zebra.md", "été.md", "apple.md"],
        );
    }

    #[test]
    fn create_rename_delete_refuse_traversal_and_collisions() {
        let temp = TempDir::new("safety");
        let root = temp.path.as_path();
        fs::create_dir(root.join("folder")).unwrap();
        fs::write(root.join("folder").join("inside.md"), "inside").unwrap();
        fs::write(root.join("existing.md"), "keep").unwrap();
        fs::create_dir(root.join("existing-dir")).unwrap();

        let mut tree = TreeView::new(root, false, "alpha");
        let folder = tree.root.join("folder");
        let existing = tree.root.join("existing.md");

        for invalid in [
            "",
            ".",
            "..",
            "../escape.md",
            "sub/escape.md",
            "folder/child.md",
            "trailing/",
        ] {
            assert!(tree.create(invalid, false).is_err(), "create {invalid:?}");
            assert!(tree.rename(invalid).is_err(), "rename {invalid:?}");
        }

        // Aucune collision n'écrase l'existant, pour un fichier comme un dossier.
        // La sélection courante est un fichier : la création se fait à la racine.
        tree.cursor_index = tree
            .visible_nodes
            .iter()
            .position(|node| node.path == existing)
            .unwrap();
        assert!(tree.create("existing.md", false).is_err());
        assert_eq!(fs::read_to_string(&existing).unwrap(), "keep");
        assert!(tree.create("existing.md", true).is_err());
        assert!(tree.create("existing-dir", false).is_err());
        assert!(tree.create("existing-dir", true).is_err());

        // Un dossier courant reçoit ses enfants ; un fichier, ses frères.
        tree.cursor_index = tree
            .visible_nodes
            .iter()
            .position(|node| node.path == folder)
            .unwrap();
        let nested = tree.create("nested.md", false).unwrap();
        assert_eq!(nested, folder.join("nested.md"));
        assert!(nested.exists());

        tree.cursor_index = tree
            .visible_nodes
            .iter()
            .position(|node| node.path == existing)
            .unwrap();
        let sibling = tree.create("sibling.md", false).unwrap();
        assert_eq!(sibling.parent().unwrap(), tree.root);

        // Renommer vers un nom déjà utilisé échoue.
        tree.cursor_index = tree
            .visible_nodes
            .iter()
            .position(|node| node.path == existing)
            .unwrap();
        assert!(tree.rename("folder").is_err());
        assert!(tree.rename("existing-dir").is_err());
        assert!(existing.exists());
        tree.rename("renamed.md").unwrap();
        assert!(!existing.exists());
        assert!(root.join("renamed.md").exists());

        // Un dossier non vide ne peut pas être supprimé.
        tree.cursor_index = tree
            .visible_nodes
            .iter()
            .position(|node| node.path == folder)
            .unwrap();
        assert!(tree.delete().is_err());
        assert!(folder.join("inside.md").exists());

        // Après expansion, le dossier vide imbriqué peut l'être.
        tree.toggle_expand();
        let nested_file = folder.join("nested.md");
        tree.cursor_index = tree
            .visible_nodes
            .iter()
            .position(|node| node.path == nested_file)
            .unwrap();
        tree.delete().unwrap();
        assert!(!nested_file.exists());
    }

    #[test]
    fn empty_tree_uses_root_and_records_errors() {
        let temp = TempDir::new("empty");
        let mut tree = TreeView::new(&temp.path, false, "alpha");
        assert!(tree.current().is_none());
        assert!(tree.visible_nodes.is_empty());
        tree.move_cursor(5);
        assert_eq!(tree.cursor_index, 0);
        tree.toggle_expand();
        assert!(tree.current().is_none());

        // Sans sélection visible, la création se fait à la racine.
        let first = tree.create("first.md", false).unwrap();
        assert_eq!(first, tree.root.join("first.md"));
        assert_eq!(tree.current().unwrap().path, first);

        tree.delete().unwrap();
        assert!(tree.current().is_none());

        // Un dossier racine disparu produit une erreur sans paniquer.
        let missing = TempDir::new("missing");
        fs::write(missing.path.join("a.md"), "a").unwrap();
        let mut broken = TreeView::new(&missing.path, false, "alpha");
        fs::remove_dir_all(&missing.path).unwrap();
        broken.refresh();
        assert!(!broken.errors.is_empty());
        assert!(broken.visible_nodes.is_empty());
        assert!(broken.current().is_none());
    }

    #[test]
    fn parent_moves_root_and_keeps_old_root_collapsed() {
        let outer = TempDir::new("parent");
        let workspace = outer.path.join("workspace");
        fs::create_dir(&workspace).unwrap();
        fs::write(workspace.join("inside.md"), "x").unwrap();

        let mut tree = TreeView::new(&workspace, false, "alpha");
        assert_names(&tree, &["inside.md"]);
        tree.parent();
        assert_eq!(tree.root, fs::canonicalize(&outer.path).unwrap());
        assert_names(&tree, &["workspace"]);
        assert_eq!(
            tree.current().unwrap().path,
            fs::canonicalize(&workspace).unwrap()
        );
        assert!(!tree.current().unwrap().expanded);
    }

    #[test]
    fn traversal_stops_at_depth_64() {
        let temp = TempDir::new("depth");
        let root = temp.path.as_path();
        let mut dirs = Vec::new();
        let mut current = root.to_path_buf();
        for level in 0..65 {
            current = current.join(format!("d{level:02}"));
            fs::create_dir(&current).unwrap();
            dirs.push(current.clone());
        }
        // d63 a une profondeur visible 63 ; son enfant est visible à 64.
        fs::write(dirs[63].join("shallow-target.md"), "x").unwrap();
        // L'enfant de d64 (profondeur 65) ne doit jamais être visité.
        fs::write(dirs[64].join("deep-target.md"), "x").unwrap();

        let mut tree = TreeView::new(root, false, "alpha");
        tree.filter("target").unwrap();
        let visible = names(&tree);
        assert!(visible.iter().any(|name| name == "shallow-target.md"));
        assert!(!visible.iter().any(|name| name == "deep-target.md"));
        assert_eq!(visible.len(), 65);
    }
}
