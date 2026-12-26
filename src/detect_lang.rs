//! Heuristiques déterministes de détection de langue, sans appel réseau.
//!
//! Portage de `gunterdown/detect_lang.py`.
use std::sync::OnceLock;

use regex::Regex;
use unicode_normalization::UnicodeNormalization;

pub const LANGUAGES: [&str; 5] = ["fr", "en", "ja", "zh", "ko"];

pub const FR: &[&str] = &[
    "le", "la", "les", "et", "de", "un", "une", "des", "que", "qui", "dans", "pour", "avec", "sur",
    "par", "pas", "ne", "ce", "se", "son", "sa", "ses", "mon", "ma", "mes", "nous", "vous", "ils",
    "elles", "est",
];

pub const EN: &[&str] = &[
    "the", "and", "of", "to", "a", "an", "in", "for", "with", "on", "by", "not", "is", "this",
    "that", "his", "her", "their", "my", "your", "we", "you", "they", "are", "be", "have", "has",
    "from", "as",
];

pub const ZH: &[&str] = &[
    "的", "一", "是", "不", "了", "人", "我", "在", "有", "他", "这", "为", "之", "大", "来", "以",
    "个", "中", "上", "们", "到", "说", "国", "和", "地", "也", "子", "时", "道", "出", "而", "要",
    "于", "就", "下", "得", "可", "你", "年", "生", "自", "会", "那", "后", "能", "对", "着", "事",
    "其", "里", "所", "去", "行", "过", "家", "十", "用", "发", "天", "如", "然", "作", "方", "成",
    "者", "多", "日", "都", "三", "小", "二", "无", "同", "经", "法", "当", "起", "与", "好", "看",
    "学",
];

pub const JA: &[&str] = &[
    "日", "一", "国", "会", "人", "年", "大", "十", "二", "本", "中", "長", "出", "三", "時", "行",
    "見", "月", "分", "後", "前", "生", "五", "間", "上", "東", "四", "今", "金", "九", "入", "学",
    "高", "円", "子", "外", "八", "六", "下", "来", "気", "小", "七", "山", "話", "女", "北", "午",
    "百", "書", "先", "名", "川", "千", "水", "半", "男", "西", "電", "校", "語", "土", "木", "聞",
    "食", "車", "何", "南", "万", "毎", "白", "天", "母", "火", "右", "読", "友", "左", "休", "父",
    "雨",
];

/// Regex d'un mot Unicode (lettres uniquement, sans chiffres ni `_`).
fn word_regex() -> &'static Regex {
    static WORDS: OnceLock<Regex> = OnceLock::new();
    WORDS.get_or_init(|| Regex::new(r"[^\W\d_]+").expect("regex des mots valide"))
}

/// Teste l'appartenance d'un caractère à un ensemble de chaînes d'un caractère.
fn contains_char(set: &[&str], ch: char) -> bool {
    set.iter().any(|item| item.starts_with(ch))
}

/// Recherche un caractère d'un ensemble, insensible à la casse (comme `re.I`).
fn contains_case_insensitive(text: &str, chars: &[char]) -> bool {
    text.chars()
        .any(|ch| ch.to_lowercase().any(|lower| chars.contains(&lower)))
}

/// Vrai si le texte contient une lettre accentuée française (cf. `re.I`).
pub(crate) fn has_french_accent(text: &str) -> bool {
    contains_case_insensitive(
        text,
        &[
            'à', 'â', 'ç', 'é', 'è', 'ê', 'ë', 'î', 'ï', 'ô', 'û', 'ù', 'œ',
        ],
    )
}

fn is_korean(ch: char) -> bool {
    matches!(ch as u32, 0xAC00..=0xD7AF | 0x1100..=0x11FF | 0x3130..=0x318F)
}

fn is_kana(ch: char) -> bool {
    matches!(ch as u32, 0x3040..=0x30FF)
}

fn is_han(ch: char) -> bool {
    matches!(ch as u32, 0x3400..=0x9FFF | 0x20000..=0x3134F)
}

/// Détecte FR/EN/JA/ZH/KO en conservant `fallback` pour un texte ambigu.
pub fn detect(paragraph: &str, fallback: &str, forced: &str) -> String {
    if LANGUAGES.contains(&forced) {
        return forced.to_string();
    }
    let text: String = paragraph.nfkc().collect();
    let letters: Vec<char> = text.chars().filter(|ch| ch.is_alphabetic()).collect();
    if letters.is_empty() {
        return fallback.to_string();
    }
    let korean = letters.iter().filter(|ch| is_korean(**ch)).count();
    if korean as f64 / letters.len() as f64 >= 0.3 {
        return "ko".to_string();
    }
    if letters.iter().any(|ch| is_kana(*ch)) {
        return "ja".to_string();
    }
    let han: Vec<char> = letters.iter().copied().filter(|ch| is_han(*ch)).collect();
    if !han.is_empty() {
        if han.len() < 50 {
            return if fallback == "ja" || fallback == "zh" {
                fallback.to_string()
            } else {
                "zh".to_string()
            };
        }
        let ja = han.iter().filter(|ch| contains_char(JA, **ch)).count();
        let zh = han.iter().filter(|ch| contains_char(ZH, **ch)).count();
        return if ja > zh { "ja" } else { "zh" }.to_string();
    }
    let folded = text.to_lowercase();
    let mut fr = 0usize;
    let mut en = 0usize;
    for word in word_regex().find_iter(&folded).map(|m| m.as_str()) {
        if FR.contains(&word) {
            fr += 1;
        }
        if EN.contains(&word) {
            en += 1;
        }
    }
    if has_french_accent(&text)
        && !contains_case_insensitive(&text, &['ä', 'ö', 'ü', 'ß', 'ñ', '¿'])
    {
        return "fr".to_string();
    }
    if fr + en < 10 {
        return fallback.to_string();
    }
    if fr > en {
        "fr".to_string()
    } else if en > fr {
        "en".to_string()
    } else {
        fallback.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_japanese_korean_and_chinese() {
        assert_eq!(detect("日本語で書きます", "fr", "auto"), "ja");
        assert_eq!(detect("한국어 문서", "fr", "auto"), "ko");
        assert_eq!(detect("中文文章", "fr", "auto"), "zh");
        assert_eq!(detect("漢字", "ja", "auto"), "ja");
        assert_eq!(detect("漢字", "zh", "auto"), "zh");
        assert_eq!(detect("漢字", "en", "auto"), "zh");
        assert_eq!(detect("あいうえお", "zh", "auto"), "ja");
    }

    #[test]
    fn detects_french_and_english_with_fallback() {
        assert_eq!(detect("Ceci est rédigé en français", "en", "auto"), "fr");
        assert_eq!(
            detect("the and of to a an in for with on by is", "fr", "auto"),
            "en"
        );
        assert_eq!(detect("hello", "fr", "auto"), "fr");
        assert_eq!(detect("", "en", "auto"), "en");
        assert_eq!(detect("café", "en", "auto"), "fr");
        assert_eq!(detect("café über", "en", "auto"), "en");
        // Égalité FR/EN : le fallback l'emporte.
        assert_eq!(
            detect("le la les et de the and of to a", "en", "auto"),
            "en"
        );
        assert_eq!(
            detect("le la les et de the and of to a", "fr", "auto"),
            "fr"
        );
        // Vrais mots-outils mais moins de dix occurrences : fallback.
        assert_eq!(detect("bonjour le monde", "en", "auto"), "en");
    }

    #[test]
    fn honors_forced_and_fallback_arguments() {
        assert_eq!(detect("日本語", "fr", "en"), "en");
        assert_eq!(detect("日本語", "fr", "ja"), "ja");
        assert_eq!(
            detect("the and of to a an in for with on by is", "fr", "en"),
            "en"
        );
        assert_eq!(detect("hello", "xx", "xx"), "xx");
        assert_eq!(detect("hello", "fr", "xx"), "fr");
        assert_eq!(detect("Hello, world!", "fr", "auto"), "fr");
    }

    #[test]
    fn korean_ratio_threshold_is_thirty_percent() {
        // 3 Hangul sur 10 lettres : exactement 30 %, donc coréen.
        assert_eq!(
            detect(&format!("{}가나다", "a".repeat(7)), "fr", "auto"),
            "ko"
        );
        // 3 sur 11 : sous le seuil, on retombe sur le fallback.
        assert_eq!(
            detect(&format!("{}가나다", "a".repeat(8)), "fr", "auto"),
            "fr"
        );
        assert_eq!(detect("가나다", "fr", "auto"), "ko");
    }

    #[test]
    fn kana_takes_precedence_over_han() {
        assert_eq!(detect("あ漢", "fr", "auto"), "ja");
        assert_eq!(detect("カタカナ", "zh", "auto"), "ja");
    }

    #[test]
    fn han_only_text_uses_fallback_below_fifty_characters() {
        assert_eq!(detect("中文", "en", "auto"), "zh");
        assert_eq!(detect("中文", "ja", "auto"), "ja");
        assert_eq!(detect("中文", "zh", "auto"), "zh");
    }

    #[test]
    fn han_only_text_uses_japanese_and_chinese_character_heuristics() {
        // 50 caractères : 円 est japonais, 的 est chinois.
        assert_eq!(detect(&"的".repeat(50), "fr", "auto"), "zh");
        assert_eq!(detect(&"円".repeat(50), "fr", "auto"), "ja");
        // Égalité des scores : le chinois l'emporte.
        assert_eq!(detect(&"的円".repeat(25), "fr", "auto"), "zh");
        // 日本 est majoritairement japonais.
        assert_eq!(detect(&"日本".repeat(25), "fr", "auto"), "ja");
        // Les Han hors BMP comptent dans le seuil de 50.
        assert_eq!(detect(&"𠀀".repeat(49), "ja", "auto"), "ja");
        assert_eq!(detect(&"𠀀".repeat(50), "fr", "auto"), "zh");
    }
}
