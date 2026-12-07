//! Shared bilingual dictionary search and persistence matching original `i2e` (`i2e.c`).

use molinux_core::{home_dir, resolve_asset};
use regex::RegexBuilder;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    SpanishToEnglish = 0,
    EnglishToSpanish = 1,
}

impl Direction {
    pub fn flip(self) -> Self {
        match self {
            Self::SpanishToEnglish => Self::EnglishToSpanish,
            Self::EnglishToSpanish => Self::SpanishToEnglish,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::SpanishToEnglish => "Español → Inglés",
            Self::EnglishToSpanish => "Inglés → Español",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchMode {
    Raw = 0,
    Exact = 1,
}

impl MatchMode {
    pub fn flip(self) -> Self {
        match self {
            Self::Raw => Self::Exact,
            Self::Exact => Self::Raw,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Raw => "Parcial (Raw)",
            Self::Exact => "Exacta",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictEntry {
    pub english: String,
    pub spanish: String,
    pub user_added: bool,
}

#[derive(Debug, Clone)]
pub struct Dictionary {
    pub entries: Vec<DictEntry>,
}

impl Dictionary {
    /// Load system `/usr/share/i2e/i2e.dict` (or repo asset) merged with `~/.i2e.dict`.
    pub fn load_default() -> Self {
        let mut entries = Vec::with_capacity(25_000);
        if let Some(sys_path) = resolve_asset(&[
            "/usr/share/i2e/i2e.dict",
            "assets/apps/i2e/i2e.dict",
        ]) {
            if let Ok(bytes) = fs::read(&sys_path) {
                let text = decode_dict_bytes(&bytes);
                parse_dict_lines(&text, false, &mut entries);
            }
        }
        let user_path = user_dict_path();
        if let Ok(bytes) = fs::read(&user_path) {
            let text = decode_dict_bytes(&bytes);
            parse_dict_lines(&text, true, &mut entries);
        }
        Self { entries }
    }

    pub fn from_str_for_test(content: &str) -> Self {
        let mut entries = Vec::new();
        parse_dict_lines(content, false, &mut entries);
        Self { entries }
    }

    /// Translate query using accent-insensitive Spanish regex rules from `i2e.c`.
    pub fn search(&self, query: &str, dir: Direction, mode: MatchMode) -> Vec<&DictEntry> {
        let q = query.trim();
        if q.is_empty() {
            return Vec::new();
        }
        let pattern = build_accent_regex(q, mode);
        let Ok(re) = RegexBuilder::new(&pattern).case_insensitive(true).build() else {
            return Vec::new();
        };

        self.entries
            .iter()
            .filter(|e| {
                let field = match dir {
                    Direction::EnglishToSpanish => &e.english,
                    Direction::SpanishToEnglish => &e.spanish,
                };
                re.is_match(field)
            })
            .collect()
    }

    /// Append a new bilingual entry to `~/.i2e.dict` unless an exact duplicate exists.
    pub fn learn(&mut self, english: &str, spanish: &str) -> Result<bool, String> {
        let en = english.trim();
        let es = spanish.trim();
        if en.is_empty() || es.is_empty() {
            return Err("Ambos campos (Inglés y Español) son obligatorios.".to_string());
        }
        let exists = self.entries.iter().any(|e| {
            e.english.eq_ignore_ascii_case(en) && e.spanish.eq_ignore_ascii_case(es)
        });
        if exists {
            return Ok(false);
        }

        let path = user_dict_path();
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| format!("No se pudo escribir {}: {e}", path.display()))?;
        writeln!(file, "{en} : {es}").map_err(|e| e.to_string())?;

        self.entries.push(DictEntry {
            english: en.to_string(),
            spanish: es.to_string(),
            user_added: true,
        });
        Ok(true)
    }
}

fn decode_dict_bytes(bytes: &[u8]) -> String {
    match String::from_utf8(bytes.to_vec()) {
        Ok(s) => s,
        // Original 2010 i2e.dict is ISO-8859-1 encoded
        Err(_) => bytes.iter().map(|&b| b as char).collect(),
    }
}

fn parse_dict_lines(text: &str, user_added: bool, out: &mut Vec<DictEntry>) {
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((en, es)) = trimmed.split_once(':') {
            let en = en.trim();
            let es = es.trim();
            if !en.is_empty() && !es.is_empty() {
                out.push(DictEntry {
                    english: en.to_string(),
                    spanish: es.to_string(),
                    user_added,
                });
            }
        }
    }
}

/// Expand plain vowels/n into accent classes matching original `i2e.c` vowel normalization.
pub fn build_accent_regex(query: &str, mode: MatchMode) -> String {
    let escaped = regex::escape(query);
    let mut pat = String::with_capacity(escaped.len() * 2);
    for ch in escaped.chars() {
        match ch {
            'a' | 'A' | 'á' | 'Á' => pat.push_str("[aáàä]"),
            'e' | 'E' | 'é' | 'É' => pat.push_str("[eéèë]"),
            'i' | 'I' | 'í' | 'Í' => pat.push_str("[iíìï]"),
            'o' | 'O' | 'ó' | 'Ó' => pat.push_str("[oóòö]"),
            'u' | 'U' | 'ú' | 'Ú' | 'ü' | 'Ü' => pat.push_str("[uúùü]"),
            'n' | 'N' | 'ñ' | 'Ñ' => pat.push_str("[nñ]"),
            other => pat.push(other),
        }
    }
    match mode {
        MatchMode::Exact => format!(r"(^|[\s,;/\(]){pat}($|[\s,;.\)/])"),
        MatchMode::Raw => pat,
    }
}

pub fn user_dict_path() -> PathBuf {
    home_dir().join(".i2e.dict")
}

pub fn rc_path() -> PathBuf {
    home_dir().join(".i2erc")
}

/// Load saved direction & exactness preferences from `~/.i2erc`.
pub fn load_rc() -> (Direction, MatchMode) {
    let Ok(text) = fs::read_to_string(rc_path()) else {
        return (Direction::EnglishToSpanish, MatchMode::Raw);
    };
    let mut nums = text
        .split_whitespace()
        .filter_map(|t| t.parse::<u8>().ok());
    let dir = match nums.next() {
        Some(0) => Direction::SpanishToEnglish,
        _ => Direction::EnglishToSpanish,
    };
    let mode = match nums.next() {
        Some(1) => MatchMode::Exact,
        _ => MatchMode::Raw,
    };
    (dir, mode)
}

/// Save direction & exactness preferences to `~/.i2erc`.
pub fn save_rc(dir: Direction, mode: MatchMode) {
    let _ = fs::write(rc_path(), format!("{}\n{}\n", dir as u8, mode as u8));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_accent_insensitive_both_directions() {
        let dict = Dictionary::from_str_for_test(
            "house : casa\ncommunication : comunicación\ntree : árbol\n",
        );
        let hits = dict.search("comunicacion", Direction::SpanishToEnglish, MatchMode::Exact);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].english, "communication");

        let hits_en = dict.search("arbol", Direction::SpanishToEnglish, MatchMode::Exact);
        assert_eq!(hits_en.len(), 1);
        assert_eq!(hits_en[0].english, "tree");

        let raw_hits = dict.search("ous", Direction::EnglishToSpanish, MatchMode::Raw);
        assert_eq!(raw_hits.len(), 1);
    }

    #[test]
    fn loads_real_molinux_dictionary_asset() {
        let dict = Dictionary::load_default();
        assert!(
            dict.entries.len() > 20_000,
            "Expected >20k entries from i2e.dict, got {}",
            dict.entries.len()
        );
    }
}
