//! Crate metadata parsing, validation, and cached configuration.

use std::fs;
use std::path::Path;
use std::sync::{LazyLock, OnceLock};
use syn::Ident;

pub(crate) struct LangConfig {
    pub(crate) name: String,
    pub(crate) fallback: Option<String>,
}

pub(crate) struct Config {
    pub(crate) path: String,
    pub(crate) base: String,
    pub(crate) langs: Vec<LangConfig>,
}

fn parse_metadata(cfg: &toml::Value) -> Result<Config, String> {
    let path = cfg
        .get("path")
        .and_then(|value| value.as_str())
        .ok_or_else(|| "missing or invalid `path` (expected a string)".to_string())?
        .to_string();
    let base = cfg
        .get("base")
        .and_then(|value| value.as_str())
        .ok_or_else(|| "missing or invalid `base` (expected a string)".to_string())?
        .to_string();

    let langs_value = cfg
        .get("langs")
        .ok_or_else(|| "missing `langs`".to_string())?;
    let langs_array = langs_value
        .as_array()
        .ok_or_else(|| "`langs` must be an array".to_string())?;

    let mut langs = Vec::new();
    for (index, lang) in langs_array.iter().enumerate() {
        if let Some(name) = lang.as_str() {
            langs.push(LangConfig {
                name: name.to_string(),
                fallback: None,
            });
        } else if let Some(table) = lang.as_table() {
            let name = table
                .get("name")
                .and_then(|value| value.as_str())
                .ok_or_else(|| format!("`langs[{index}]` is missing string field `name`"))?
                .to_string();
            let fallback = match table.get("fallback") {
                Some(value) => Some(
                    value
                        .as_str()
                        .ok_or_else(|| format!("`langs[{index}].fallback` must be a string"))?
                        .to_string(),
                ),
                None => None,
            };
            langs.push(LangConfig { name, fallback });
        } else {
            return Err(format!(
                "`langs[{index}]` must be a string or a table with `name` and optional `fallback`"
            ));
        }
    }

    if langs.is_empty() {
        return Err("`langs` must not be empty".to_string());
    }

    Ok(Config { path, base, langs })
}

fn validate_config(config: &Config) {
    if !config.langs.iter().any(|lang| lang.name == config.base) {
        panic!("Base language '{}' must be listed in `langs`", config.base);
    }

    for (index, lang) in config.langs.iter().enumerate() {
        if config.langs[..index]
            .iter()
            .any(|other| other.name == lang.name)
        {
            panic!("Duplicate language '{}' in `langs`", lang.name);
        }
        let variant = lang_ident(&lang.name);
        if let Some(previous) = config.langs[..index]
            .iter()
            .find(|other| lang_ident(&other.name) == variant)
        {
            panic!(
                "Languages '{}' and '{}' both map to enum variant '{}'",
                previous.name, lang.name, variant
            );
        }
        if syn::parse_str::<Ident>(&variant).is_err() {
            panic!(
                "Language '{}' cannot be represented as an enum variant ('{}')",
                lang.name, variant
            );
        }
    }

    for lang in &config.langs {
        if let Some(fallback) = &lang.fallback
            && !config.langs.iter().any(|other| &other.name == fallback)
        {
            panic!(
                "Language '{}' falls back to unknown language '{}'",
                lang.name, fallback
            );
        }
    }

    for lang in &config.langs {
        let mut seen = Vec::new();
        let mut current = Some(lang.name.clone());
        while let Some(name) = current {
            if seen.contains(&name) {
                seen.push(name);
                panic!("Fallback cycle detected in `langs`: {}", seen.join(" -> "));
            }
            seen.push(name.clone());
            current = config
                .langs
                .iter()
                .find(|other| other.name == name)
                .and_then(|other| other.fallback.clone());
        }
    }
}

fn get_metadata() -> Config {
    let manifest_path = Path::new(&*MANIFEST_DIR).join("Cargo.toml");
    let manifest_content = fs::read_to_string(&manifest_path)
        .unwrap_or_else(|err| panic!("Failed to read '{}': {}", manifest_path.display(), err));
    let manifest = toml::from_str::<toml::Value>(&manifest_content)
        .unwrap_or_else(|err| panic!("Failed to parse '{}': {}", manifest_path.display(), err));

    let cfg = manifest
        .get("package")
        .and_then(|pkg| pkg.get("metadata"))
        .and_then(|meta| meta.get("static-l10n"))
        .expect(
            "static-l10n metadata not found in Cargo.toml under [package.metadata.static-l10n]",
        );
    let config = parse_metadata(cfg)
        .unwrap_or_else(|err| panic!("Invalid [package.metadata.static-l10n]: {}", err));
    validate_config(&config);
    config
}

static MANIFEST_DIR: LazyLock<String> =
    LazyLock::new(|| std::env::var("CARGO_MANIFEST_DIR").unwrap());
static CONFIG: OnceLock<Config> = OnceLock::new();
static TRANSLATION_PATH: OnceLock<String> = OnceLock::new();

pub(crate) fn config() -> &'static Config {
    CONFIG.get_or_init(get_metadata)
}

pub(crate) fn manifest_dir() -> &'static str {
    MANIFEST_DIR.as_str()
}

pub(crate) fn translation_path() -> &'static str {
    TRANSLATION_PATH.get_or_init(|| {
        let base_path = Path::new(&*MANIFEST_DIR).join(&config().path);
        base_path.to_string_lossy().to_string()
    })
}

pub(crate) fn lang_ident(name: &str) -> String {
    name.replace('-', "_")
}

pub(crate) fn lang_variant(name: &str, span: proc_macro2::Span) -> Ident {
    Ident::new(&lang_ident(name), span)
}
