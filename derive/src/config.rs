//! Crate metadata parsing, validation, and cached configuration.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::{LazyLock, Mutex};
use syn::Ident;

pub struct LangConfig {
    pub name: String,
    pub aliases: Vec<String>,
    pub fallback: Option<String>,
}

pub struct Config {
    pub path: String,
    pub base: String,
    pub langs: Vec<LangConfig>,
    pub import_alloc: bool,
    pub print_macro: String,
    pub println_macro: String,
    pub eprint_macro: String,
    pub eprintln_macro: String,
}

impl Config {
    pub fn resolve_lang(&self, name: &str) -> Option<&LangConfig> {
        self.langs
            .iter()
            .find(|lang| lang.name == name || lang.aliases.iter().any(|alias| alias == name))
    }

    pub fn resolve_lang_name(&self, name: &str) -> Option<&str> {
        self.resolve_lang(name).map(|lang| lang.name.as_str())
    }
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
                aliases: Vec::new(),
                fallback: None,
            });
        } else if let Some(table) = lang.as_table() {
            let name = table
                .get("name")
                .and_then(|value| value.as_str())
                .ok_or_else(|| format!("`langs[{index}]` is missing string field `name`"))?
                .to_string();
            let aliases = match table.get("aliases") {
                Some(value) => value
                    .as_array()
                    .ok_or_else(|| format!("`langs[{index}].aliases` must be an array of strings"))?
                    .iter()
                    .map(|alias| {
                        alias.as_str().map(str::to_string).ok_or_else(|| {
                            format!("`langs[{index}].aliases` must be an array of strings")
                        })
                    })
                    .collect::<Result<Vec<_>, _>>()?,
                None => Vec::new(),
            };
            let fallback = match table.get("fallback") {
                Some(value) => Some(
                    value
                        .as_str()
                        .ok_or_else(|| format!("`langs[{index}].fallback` must be a string"))?
                        .to_string(),
                ),
                None => None,
            };
            langs.push(LangConfig {
                name,
                aliases,
                fallback,
            });
        } else {
            return Err(format!(
                "`langs[{index}]` must be a string or a table with `name` and optional `aliases`/`fallback`"
            ));
        }
    }

    if langs.is_empty() {
        return Err("`langs` must not be empty".to_string());
    }

    let import_alloc = match cfg.get("import_alloc") {
        Some(value) => value
            .as_bool()
            .ok_or_else(|| "`import_alloc` must be a boolean".to_string())?,
        None => false,
    };

    let print_macro = parse_macro_path(cfg, "print_macro", "::std::print")?;
    let println_macro = parse_macro_path(cfg, "println_macro", "::std::println")?;
    let eprint_macro = parse_macro_path(cfg, "eprint_macro", "::std::eprint")?;
    let eprintln_macro = parse_macro_path(cfg, "eprintln_macro", "::std::eprintln")?;

    Ok(Config {
        path,
        base,
        langs,
        import_alloc,
        print_macro,
        println_macro,
        eprint_macro,
        eprintln_macro,
    })
}

fn parse_macro_path(cfg: &toml::Value, key: &str, default: &str) -> Result<String, String> {
    let value = match cfg.get(key) {
        Some(value) => value
            .as_str()
            .ok_or_else(|| format!("`{key}` must be a string"))?,
        None => default,
    };
    let path = value.trim().trim_end_matches('!').trim();
    if path.is_empty() {
        return Err(format!("`{key}` must not be empty"));
    }
    syn::parse_str::<syn::Path>(path)
        .map_err(|err| format!("`{key}` must be a valid macro path: {err}"))?;
    Ok(path.to_string())
}

fn validate_config(config: &mut Config) {
    let mut identifiers: Vec<(&str, &str)> = Vec::new();
    for lang in &config.langs {
        identifiers.push((&lang.name, &lang.name));
        for alias in &lang.aliases {
            if alias.is_empty() {
                panic!("Language '{}' has an empty alias in `langs`", lang.name);
            }
            identifiers.push((alias, &lang.name));
        }
    }
    for (index, (identifier, owner)) in identifiers.iter().enumerate() {
        if let Some((_, previous_owner)) = identifiers[..index]
            .iter()
            .find(|(previous, _)| previous == identifier)
        {
            if previous_owner == owner {
                panic!(
                    "Duplicate language or alias '{}' for '{}' in `langs`",
                    identifier, owner
                );
            }
            panic!(
                "Language or alias '{}' for '{}' conflicts with '{}' in `langs`",
                identifier, owner, previous_owner
            );
        }
    }

    for (index, lang) in config.langs.iter().enumerate() {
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

    let base = match config.resolve_lang_name(&config.base) {
        Some(name) => name.to_string(),
        None => panic!("Base language '{}' must be listed in `langs`", config.base),
    };
    config.base = base;

    let resolved_fallbacks: Vec<Option<String>> = config
        .langs
        .iter()
        .map(|lang| {
            lang.fallback
                .as_ref()
                .map(|fallback| match config.resolve_lang_name(fallback) {
                    Some(name) => name.to_string(),
                    None => panic!(
                        "Language '{}' falls back to unknown language '{}'",
                        lang.name, fallback
                    ),
                })
        })
        .collect();
    for (lang, fallback) in config.langs.iter_mut().zip(resolved_fallbacks) {
        lang.fallback = fallback;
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

fn get_metadata(manifest_dir: &str) -> Config {
    let manifest_path = Path::new(manifest_dir).join("Cargo.toml");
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
    let mut config = parse_metadata(cfg)
        .unwrap_or_else(|err| panic!("Invalid [package.metadata.static-l10n]: {}", err));
    validate_config(&mut config);
    config
}

static CONFIGS: LazyLock<Mutex<HashMap<String, &'static Config>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn manifest_dir() -> String {
    std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR is not set; static-l10n requires Cargo or rust-analyzer")
}

pub fn config_for(manifest_dir: &str) -> &'static Config {
    if let Some(config) = CONFIGS.lock().unwrap().get(manifest_dir) {
        return config;
    }
    let config: &'static Config = Box::leak(Box::new(get_metadata(manifest_dir)));
    let mut configs = CONFIGS.lock().unwrap();
    configs.entry(manifest_dir.to_string()).or_insert(config)
}

pub fn config() -> &'static Config {
    config_for(&manifest_dir())
}

pub fn translation_path_for(manifest_dir: &str) -> String {
    Path::new(manifest_dir)
        .join(&config_for(manifest_dir).path)
        .to_string_lossy()
        .to_string()
}

pub fn lang_ident(name: &str) -> String {
    name.replace('-', "_")
}

pub fn lang_variant(name: &str, span: proc_macro2::Span) -> Ident {
    Ident::new(&lang_ident(name), span)
}
