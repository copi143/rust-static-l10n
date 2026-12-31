//! Translation file discovery, TOML loading, and lookup/fallback resolution.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use crate::config::{config, translation_path};

pub(crate) type TranslationMap = HashMap<Vec<String>, HashMap<String, String>>;
static TRANSLATIONS: OnceLock<TranslationMap> = OnceLock::new();

pub(crate) fn translations() -> &'static TranslationMap {
    TRANSLATIONS.get_or_init(parse_translations)
}

fn read_translate_files() -> Vec<(String, String)> {
    let file_paths = list_translate_file_paths();
    let mut files = Vec::new();
    for path in file_paths {
        let content = fs::read_to_string(&path)
            .unwrap_or_else(|err| panic!("Failed to read translation file '{}': {}", path, err));
        files.push((path, content));
    }
    files
}

pub(crate) fn list_translate_file_paths() -> Vec<String> {
    let mut files = Vec::new();

    let base_path = Path::new(translation_path()).to_path_buf();
    if !base_path.exists() || !base_path.is_dir() {
        return files;
    }

    let mut stack = vec![base_path];
    while let Some(current_dir) = stack.pop() {
        if let Ok(entries) = fs::read_dir(current_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.is_file()
                    && path
                        .extension()
                        .is_some_and(|extension| extension == "toml")
                {
                    files.push(path.to_string_lossy().to_string());
                }
            }
        }
    }

    files.sort();
    files
}

fn parse_translations() -> TranslationMap {
    let files = read_translate_files();
    let mut translations = TranslationMap::new();

    for (file_path, content) in files {
        let toml_value = toml::from_str::<toml::Value>(&content).unwrap_or_else(|err| {
            panic!("Failed to parse translation file '{}': {}", file_path, err)
        });
        let Some(table) = toml_value.as_table() else {
            panic!(
                "Translation file '{}' must contain a TOML table at the top level",
                file_path
            );
        };
        for (key, value) in table {
            let Some(subtable) = value.as_table() else {
                panic!(
                    "Translation key {} in file '{}' must be a table of translations",
                    format_path(std::slice::from_ref(key)),
                    file_path
                );
            };
            let mut path = vec![key.clone()];
            collect_translations(&file_path, subtable, &mut path, &mut translations);
        }
    }

    translations
}

fn collect_translations(
    file_path: &str,
    table: &toml::Table,
    path: &mut Vec<String>,
    translations: &mut TranslationMap,
) {
    if table.is_empty() {
        return;
    }

    let mut has_strings = false;
    let mut has_tables = false;
    for value in table.values() {
        if value.is_str() {
            has_strings = true;
        } else if value.is_table() {
            has_tables = true;
        } else {
            panic!(
                "Invalid translation value at {} in file '{}': expected a string or a nested table",
                format_path(path),
                file_path
            );
        }
    }

    if has_strings && has_tables {
        panic!(
            "Invalid translation table at {} in file '{}': cannot mix translations and nested tables",
            format_path(path),
            file_path
        );
    }

    if has_tables {
        for (segment, value) in table {
            let Some(subtable) = value.as_table() else {
                unreachable!();
            };
            path.push(segment.clone());
            collect_translations(file_path, subtable, path, translations);
            path.pop();
        }
        return;
    }

    for (lang, value) in table {
        let Some(translation) = value.as_str() else {
            unreachable!();
        };
        if lang == &config().base {
            panic!(
                "Base language '{}' must not be defined in TOML (file '{}', key {}); base text comes from the macro string literal",
                config().base,
                file_path,
                format_path(path)
            );
        }
        if !config().langs.iter().any(|l| &l.name == lang) {
            let expected = config()
                .langs
                .iter()
                .map(|l| l.name.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            panic!(
                "Unknown language '{}' at {} in file '{}'; configured languages: {}",
                lang,
                format_path(path),
                file_path,
                expected
            );
        }
        let entry = translations.entry(path.clone()).or_default();
        if entry
            .insert(lang.clone(), translation.to_string())
            .is_some()
        {
            panic!(
                "Duplicate translation for {} and language '{}' in file '{}'",
                format_path(path),
                lang,
                file_path
            );
        }
    }
}

pub(crate) fn format_path(path: &[String]) -> String {
    path.iter()
        .map(|segment| format_segment(segment))
        .collect::<Vec<_>>()
        .join(".")
}

fn format_segment(segment: &str) -> String {
    let is_bare = !segment.is_empty()
        && segment
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-');
    if is_bare {
        return segment.to_string();
    }

    let mut escaped = String::with_capacity(segment.len() + 2);
    escaped.push('"');
    for ch in segment.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            '\u{8}' => escaped.push_str("\\b"),
            '\u{c}' => escaped.push_str("\\f"),
            ch if ch.is_control() => {
                let _ = write!(escaped, "\\u{:04X}", ch as u32);
            }
            ch => escaped.push(ch),
        }
    }
    escaped.push('"');
    escaped
}

fn get_translations(path: &[String], base_value: &str) -> HashMap<String, Option<String>> {
    let mut result = HashMap::new();
    for lang in &config().langs {
        let mut lookup = lang.name.clone();
        let translation = loop {
            if lookup == config().base {
                break Some(base_value.to_string());
            }
            if let Some(translation) = translations()
                .get(path)
                .and_then(|langs| langs.get(&lookup))
            {
                break Some(translation.clone());
            }
            let fallback = config()
                .langs
                .iter()
                .find(|other| other.name == lookup)
                .and_then(|other| other.fallback.clone());
            match fallback {
                Some(fallback) => lookup = fallback,
                None => break None,
            }
        };
        result.insert(lang.name.clone(), translation);
    }
    result
}

pub(crate) fn resolve_translations(
    path: &[String],
    base_value: &str,
) -> Result<Vec<(String, String)>, String> {
    if path.len() > 1 && !translations().contains_key(path) {
        return Err(format!(
            "Translation key {} not found in any translation file under '{}'",
            format_path(path),
            config().path
        ));
    }

    let resolved = get_translations(path, base_value);
    let mut missing: Vec<&str> = resolved
        .iter()
        .filter(|(_, translation)| translation.is_none())
        .map(|(lang, _)| lang.as_str())
        .collect();
    if !missing.is_empty() {
        missing.sort_unstable();
        return Err(format!(
            "Missing translation for {} in language(s): {} (translation path: '{}')",
            format_path(path),
            missing.join(", "),
            config().path
        ));
    }

    let mut entries: Vec<(String, String)> = resolved
        .into_iter()
        .filter_map(|(lang, translation)| translation.map(|text| (lang, text)))
        .collect();
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(entries)
}
