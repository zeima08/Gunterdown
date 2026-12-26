//! Palettes et conversion xterm-256 vers les couleurs ANSI disponibles.
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::Value;

#[derive(Clone, Debug)]
pub struct Theme {
    pub name: String,
    pub fg: u8,
    pub bg: u8,
    pub accent: u8,
    pub heading: u8,
    pub code: u8,
    pub link: u8,
    pub comment: u8,
    pub quote: u8,
    pub yaml: u8,
    pub gutter: u8,
    pub selection_fg: u8,
    pub selection_bg: u8,
    pub header_bg: u8,
}

pub const COLOR_KEYS: [&str; 13] = [
    "fg",
    "bg",
    "accent",
    "heading",
    "code",
    "link",
    "comment",
    "quote",
    "yaml",
    "gutter",
    "selection_fg",
    "selection_bg",
    "header_bg",
];

fn builtin(name: &str) -> Option<Theme> {
    let (label, colors): (&str, [u8; 13]) = match name {
        "dark" => (
            "Sombre classique",
            [
                252, 234, 114, 114, 180, 81, 244, 109, 176, 244, 234, 114, 237,
            ],
        ),
        "light" => (
            "Clair papier",
            [235, 255, 25, 25, 130, 26, 242, 30, 90, 242, 255, 25, 252],
        ),
        "solarized" => (
            "Solarized sombre",
            [
                245, 234, 136, 136, 166, 33, 242, 37, 125, 242, 234, 136, 235,
            ],
        ),
        "nord" => (
            "Nord boréal",
            [
                254, 236, 110, 153, 180, 117, 109, 108, 139, 109, 236, 110, 238,
            ],
        ),
        "dracula" => (
            "Dracula violet",
            [
                255, 235, 141, 212, 228, 117, 103, 84, 215, 103, 235, 141, 238,
            ],
        ),
        "ocean" => (
            "Océan bleu",
            [153, 17, 81, 159, 222, 87, 110, 116, 183, 110, 17, 81, 18],
        ),
        "contrast" => (
            "Contraste élevé",
            [15, 0, 14, 11, 10, 14, 7, 15, 13, 15, 0, 15, 4],
        ),
        "catppuccin" => return builtin("catppuccin-mocha"),
        "catppuccin-latte" => (
            "Catppuccin Latte",
            [240, 255, 99, 27, 70, 37, 246, 30, 202, 248, 255, 99, 254],
        ),
        "catppuccin-frappe" => (
            "Catppuccin Frappé",
            [
                189, 237, 182, 111, 150, 110, 103, 115, 216, 8, 237, 182, 236,
            ],
        ),
        "catppuccin-macchiato" => (
            "Catppuccin Macchiato",
            [
                189, 236, 183, 111, 150, 116, 103, 116, 216, 243, 236, 183, 235,
            ],
        ),
        "catppuccin-mocha" => (
            "Catppuccin Mocha",
            [
                189, 235, 183, 111, 151, 117, 103, 116, 216, 243, 235, 183, 234,
            ],
        ),
        _ => return None,
    };
    Some(Theme {
        name: label.into(),
        fg: colors[0],
        bg: colors[1],
        accent: colors[2],
        heading: colors[3],
        code: colors[4],
        link: colors[5],
        comment: colors[6],
        quote: colors[7],
        yaml: colors[8],
        gutter: colors[9],
        selection_fg: colors[10],
        selection_bg: colors[11],
        header_bg: colors[12],
    })
}

pub fn builtin_names() -> Vec<String> {
    [
        "dark",
        "light",
        "solarized",
        "nord",
        "dracula",
        "ocean",
        "contrast",
        "catppuccin-latte",
        "catppuccin-frappe",
        "catppuccin-macchiato",
        "catppuccin-mocha",
    ]
    .iter()
    .map(|name| (*name).to_string())
    .collect()
}

/// Charge un thème intégré ou personnalisé validé.
pub fn load(name: &str, directory: &Path) -> Result<Theme, String> {
    if let Some(theme) = builtin(name) {
        return Ok(theme);
    }
    if name.is_empty()
        || name == "."
        || name == ".."
        || Path::new(name).file_name() != Some(std::ffi::OsStr::new(name))
    {
        return Err("Invalid theme name".into());
    }
    let path = directory.join(format!("{name}.json"));
    if !path.is_file() {
        return Err(format!("Thème introuvable : {}", path.display()));
    }
    let raw = fs::read_to_string(&path).map_err(|error| error.to_string())?;
    let values: Value = serde_json::from_str(&raw).map_err(|error| error.to_string())?;
    let object = values.as_object().ok_or("Theme must be a JSON object")?;
    let mut result = builtin("dark").expect("thème intégré");
    for (key, value) in object {
        let number = value
            .as_u64()
            .filter(|number| *number <= 255 && value.is_number())
            .ok_or_else(|| format!("Invalid theme color: {key}"))? as u8;
        match key.as_str() {
            "fg" => result.fg = number,
            "bg" => result.bg = number,
            "accent" => result.accent = number,
            "heading" => result.heading = number,
            "code" => result.code = number,
            "link" => result.link = number,
            "comment" => result.comment = number,
            "quote" => result.quote = number,
            "yaml" => result.yaml = number,
            "gutter" => result.gutter = number,
            "selection_fg" => result.selection_fg = number,
            "selection_bg" => result.selection_bg = number,
            "header_bg" => result.header_bg = number,
            _ => return Err(format!("Invalid theme color: {key}")),
        }
    }
    result.name = name.into();
    Ok(result)
}

/// Liste les thèmes intégrés puis les thèmes personnels valides.
pub fn available(directory: &Path) -> Vec<String> {
    let mut result = builtin_names();
    if directory.is_dir() {
        let mut files: Vec<_> = fs::read_dir(directory)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                (path.extension()? == "json").then_some(path)
            })
            .collect();
        files.sort();
        for path in files {
            if let Some(stem) = path.file_stem().and_then(|name| name.to_str()) {
                if !result.iter().any(|known| known == stem) && load(stem, directory).is_ok() {
                    result.push(stem.to_string());
                }
            }
        }
    }
    result
}

pub fn rgb(color: u8) -> (u8, u8, u8) {
    const ANSI: [(u8, u8, u8); 16] = [
        (0, 0, 0),
        (128, 0, 0),
        (0, 128, 0),
        (128, 128, 0),
        (0, 0, 128),
        (128, 0, 128),
        (0, 128, 128),
        (192, 192, 192),
        (128, 128, 128),
        (255, 0, 0),
        (0, 255, 0),
        (255, 255, 0),
        (0, 0, 255),
        (255, 0, 255),
        (0, 255, 255),
        (255, 255, 255),
    ];
    if color < 16 {
        return ANSI[color as usize];
    }
    if color >= 232 {
        let level = 8 + (color - 232) * 10;
        return (level, level, level);
    }
    let index = color - 16;
    let levels = [0u8, 95, 135, 175, 215, 255];
    (
        levels[(index / 36) as usize],
        levels[(index / 6 % 6) as usize],
        levels[(index % 6) as usize],
    )
}

pub fn terminal_color(color: u8, colors: u16) -> u8 {
    if colors == 0 {
        return 0;
    }
    if (color as u16) < colors {
        return color;
    }
    let target = rgb(color);
    let limit = colors.min(16);
    (0..limit)
        .min_by_key(|candidate| {
            let other = rgb(*candidate as u8);
            let distance = |a: u8, b: u8| (a as i32 - b as i32).pow(2);
            distance(target.0, other.0) + distance(target.1, other.1) + distance(target.2, other.2)
        })
        .unwrap_or(0) as u8
}

pub fn builtin_map() -> BTreeMap<String, String> {
    builtin_names()
        .into_iter()
        .filter_map(|name| builtin(&name).map(|theme| (name, theme.name)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn color(theme: &Theme, key: &str) -> u8 {
        match key {
            "fg" => theme.fg,
            "bg" => theme.bg,
            "accent" => theme.accent,
            "heading" => theme.heading,
            "code" => theme.code,
            "link" => theme.link,
            "comment" => theme.comment,
            "quote" => theme.quote,
            "yaml" => theme.yaml,
            "gutter" => theme.gutter,
            "selection_fg" => theme.selection_fg,
            "selection_bg" => theme.selection_bg,
            "header_bg" => theme.header_bg,
            _ => panic!("clé inconnue : {key}"),
        }
    }

    #[test]
    fn builtin_palettes_fit_8_16_and_256_colors() {
        for name in builtin_names() {
            let theme = load(&name, Path::new("/unused")).expect("thème intégré");
            for count in [8u16, 16, 256] {
                for key in COLOR_KEYS {
                    assert!((terminal_color(color(&theme, key), count) as u16) < count);
                }
                assert_ne!(
                    terminal_color(theme.fg, count),
                    terminal_color(theme.bg, count),
                    "{name} en {count} couleurs"
                );
            }
        }
        assert_eq!(terminal_color(255, 0), 0);
        assert_eq!(builtin_names().len(), 11);
        assert_eq!(
            load("catppuccin", Path::new("/unused")).unwrap().name,
            "Catppuccin Mocha"
        );
    }

    #[test]
    fn custom_themes_are_validated() {
        let directory = std::env::temp_dir().join(format!(
            "gunterdown-themes-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join("custom.json");
        fs::write(&path, r#"{"fg":255,"bg":17,"accent":81}"#).unwrap();
        let theme = load("custom", &directory).unwrap();
        assert_eq!(theme.bg, 17);
        assert!(available(&directory).iter().any(|name| name == "custom"));
        for content in ["[]", r#"{"bg":256}"#, r#"{"bg":true}"#, r#"{"unknown":1}"#] {
            fs::write(&path, content).unwrap();
            assert!(load("custom", &directory).is_err());
            assert!(!available(&directory).iter().any(|name| name == "custom"));
        }
        for name in ["../escape", "", "..", "missing"] {
            assert!(load(name, &directory).is_err());
        }
        let _ = fs::remove_dir_all(directory);
    }
}
