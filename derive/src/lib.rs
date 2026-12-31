//! Procedural macros for compile-time static localization.
//!
//! Messages are addressed by a path ending in the base-language text, for
//! example `l10n!("Hello, world!")` or `l10n!(greeting."Hello, world!")`.

use proc_macro::TokenStream;
use quote::{quote, quote_spanned};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::sync::{LazyLock, OnceLock};
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Expr, Ident, LitStr, Token, parse_macro_input};

struct LangConfig {
    name: String,
    fallback: Option<String>,
}

struct Config {
    path: String,
    base: String,
    langs: Vec<LangConfig>,
}

struct KeyPath {
    namespaces: Vec<String>,
    lit: LitStr,
}

impl KeyPath {
    fn base_value(&self) -> String {
        self.lit.value()
    }

    fn path(&self) -> Vec<String> {
        let mut path = self.namespaces.clone();
        path.push(self.lit.value());
        path
    }

    fn span(&self) -> proc_macro2::Span {
        self.lit.span()
    }
}

impl Parse for KeyPath {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut namespaces = Vec::new();
        while !input.peek(LitStr) {
            if input.is_empty() {
                return Err(input.error("expected a string literal or `namespace.\"text\"`"));
            }
            let ident = input.call(Ident::parse_any)?;
            namespaces.push(ident.unraw().to_string());
            if !input.peek(Token![.]) {
                return Err(syn::Error::new(
                    ident.span(),
                    "expected `.` followed by a string literal, e.g. `namespace.\"text\"`",
                ));
            }
            input.parse::<Token![.]>()?;
        }
        let lit: LitStr = input.parse()?;
        Ok(KeyPath { namespaces, lit })
    }
}

struct L10nInput {
    key: KeyPath,
}

struct F16nInput {
    key: KeyPath,
    args: Punctuated<Expr, Token![,]>,
}

struct WriteL10nInput {
    target: Expr,
    key: KeyPath,
}

struct WriteF16nInput {
    target: Expr,
    key: KeyPath,
    args: Punctuated<Expr, Token![,]>,
}

struct L10nAssertInput {
    cond: Expr,
    key: KeyPath,
}

struct L10nAssertEqInput {
    left: Expr,
    right: Expr,
    key: KeyPath,
}

struct L10nAssertNeInput {
    left: Expr,
    right: Expr,
    key: KeyPath,
}

struct F16nAssertInput {
    cond: Expr,
    key: KeyPath,
    args: Punctuated<Expr, Token![,]>,
}

struct F16nAssertEqInput {
    left: Expr,
    right: Expr,
    key: KeyPath,
    args: Punctuated<Expr, Token![,]>,
}

struct F16nAssertNeInput {
    left: Expr,
    right: Expr,
    key: KeyPath,
    args: Punctuated<Expr, Token![,]>,
}

impl Parse for L10nInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Ok(L10nInput {
            key: input.parse()?,
        })
    }
}

impl Parse for F16nInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let key: KeyPath = input.parse()?;
        let args = if input.is_empty() {
            Punctuated::new()
        } else {
            input.parse::<Token![,]>()?;
            Punctuated::parse_terminated(input)?
        };
        Ok(F16nInput { key, args })
    }
}

impl Parse for WriteL10nInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let target: Expr = input.parse()?;
        input.parse::<Token![,]>()?;
        let key: KeyPath = input.parse()?;
        Ok(WriteL10nInput { target, key })
    }
}

impl Parse for WriteF16nInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let target: Expr = input.parse()?;
        input.parse::<Token![,]>()?;
        let key: KeyPath = input.parse()?;
        let args = if input.is_empty() {
            Punctuated::new()
        } else {
            input.parse::<Token![,]>()?;
            Punctuated::parse_terminated(input)?
        };
        Ok(WriteF16nInput { target, key, args })
    }
}

impl Parse for L10nAssertInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let cond: Expr = input.parse()?;
        input.parse::<Token![,]>()?;
        let key: KeyPath = input.parse()?;
        Ok(L10nAssertInput { cond, key })
    }
}

impl Parse for L10nAssertEqInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let left: Expr = input.parse()?;
        input.parse::<Token![,]>()?;
        let right: Expr = input.parse()?;
        input.parse::<Token![,]>()?;
        let key: KeyPath = input.parse()?;
        Ok(L10nAssertEqInput { left, right, key })
    }
}

impl Parse for L10nAssertNeInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let left: Expr = input.parse()?;
        input.parse::<Token![,]>()?;
        let right: Expr = input.parse()?;
        input.parse::<Token![,]>()?;
        let key: KeyPath = input.parse()?;
        Ok(L10nAssertNeInput { left, right, key })
    }
}

impl Parse for F16nAssertInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let cond: Expr = input.parse()?;
        input.parse::<Token![,]>()?;
        let key: KeyPath = input.parse()?;
        let args = if input.is_empty() {
            Punctuated::new()
        } else {
            input.parse::<Token![,]>()?;
            Punctuated::parse_terminated(input)?
        };
        Ok(F16nAssertInput { cond, key, args })
    }
}

impl Parse for F16nAssertEqInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let left: Expr = input.parse()?;
        input.parse::<Token![,]>()?;
        let right: Expr = input.parse()?;
        input.parse::<Token![,]>()?;
        let key: KeyPath = input.parse()?;
        let args = if input.is_empty() {
            Punctuated::new()
        } else {
            input.parse::<Token![,]>()?;
            Punctuated::parse_terminated(input)?
        };
        Ok(F16nAssertEqInput {
            left,
            right,
            key,
            args,
        })
    }
}

impl Parse for F16nAssertNeInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let left: Expr = input.parse()?;
        input.parse::<Token![,]>()?;
        let right: Expr = input.parse()?;
        input.parse::<Token![,]>()?;
        let key: KeyPath = input.parse()?;
        let args = if input.is_empty() {
            Punctuated::new()
        } else {
            input.parse::<Token![,]>()?;
            Punctuated::parse_terminated(input)?
        };
        Ok(F16nAssertNeInput {
            left,
            right,
            key,
            args,
        })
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
type TranslationMap = HashMap<Vec<String>, HashMap<String, String>>;
static TRANSLATIONS: OnceLock<TranslationMap> = OnceLock::new();

fn config() -> &'static Config {
    CONFIG.get_or_init(get_metadata)
}

fn translation_path() -> &'static str {
    TRANSLATION_PATH.get_or_init(|| {
        let base_path = Path::new(&*MANIFEST_DIR).join(&config().path);
        base_path.to_string_lossy().to_string()
    })
}

fn translations() -> &'static TranslationMap {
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

fn list_translate_file_paths() -> Vec<String> {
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

fn format_path(path: &[String]) -> String {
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

fn resolve_translations(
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

/// Prints the resolved metadata and all loaded translations at compile time.
#[proc_macro]
pub fn debug_print_metadata(item: TokenStream) -> TokenStream {
    if !item.is_empty() {
        return quote! {
            compile_error!("debug_print_metadata does not take any arguments");
        }
        .into();
    }
    let span = proc_macro::Span::call_site();
    println!("Manifest dir: {}", *MANIFEST_DIR);
    println!("Debug info from file: {}", span.file());
    println!("static-l10n metadata:");
    println!("  path: {}", config().path);
    println!("  base: {}", config().base);
    println!("  langs:");
    for lang in &config().langs {
        if let Some(fallback) = &lang.fallback {
            println!("    - name: {}, fallback: {}", lang.name, fallback);
        } else {
            println!("    - name: {}", lang.name);
        }
    }
    println!("Loaded translations:");
    let mut paths: Vec<&Vec<String>> = translations().keys().collect();
    paths.sort();
    for path in paths {
        let langs = &translations()[path];
        let mut lang_names: Vec<&String> = langs.keys().collect();
        lang_names.sort();
        for lang in lang_names {
            println!(
                "  - key: {}, lang: {}, translation: {}",
                format_path(path),
                lang,
                langs[lang]
            );
        }
    }
    quote! {}.into()
}

/// Initializes the global language state with the configured `base` language.
///
/// Call once at the crate root.
#[proc_macro]
pub fn main(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    if !item.is_empty() {
        return quote! {
            compile_error!("main does not take any arguments");
        }
        .into();
    }
    let include_paths = list_translate_file_paths();
    let include_files = include_paths
        .iter()
        .map(|path| LitStr::new(path, proc_macro2::Span::call_site()))
        .map(|path| {
            quote! {
                const _: &str = include_str!(#path);
            }
        });
    let default_variant = lang_variant(&config().base, proc_macro2::Span::call_site());
    let lang_enum = generate_lang_enum();
    let try_from_impl = generate_try_from_impl();
    quote! {
        #(#include_files)*

        #lang_enum

        #try_from_impl

        static __STATIC_L10N_LANG__: ::std::sync::Mutex<__StaticL10nLang> =
            ::std::sync::Mutex::new(__StaticL10nLang::#default_variant);
    }
    .into()
}

fn generate_lang_enum() -> proc_macro2::TokenStream {
    let enum_variants = generate_enum_variants();
    quote! {
        #[repr(u8)]
        #[allow(non_camel_case_types)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        enum __StaticL10nLang {
            #(#enum_variants,)*
        }
    }
}

fn generate_try_from_impl() -> proc_macro2::TokenStream {
    let try_from_arms: Vec<_> = config()
        .langs
        .iter()
        .map(|lang_config| {
            let name = &lang_config.name;
            let ident = lang_variant(&lang_config.name, proc_macro2::Span::call_site());
            quote! { #name => ::std::result::Result::Ok(__StaticL10nLang::#ident) }
        })
        .collect();

    quote! {
        impl ::std::convert::TryFrom<&str> for __StaticL10nLang {
            type Error = &'static str;

            fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
                match value {
                    #(#try_from_arms,)*
                    _ => ::std::result::Result::Err("unsupported language"),
                }
            }
        }
    }
}

fn generate_enum_variants() -> Vec<Ident> {
    config()
        .langs
        .iter()
        .map(|lang_config| lang_variant(&lang_config.name, proc_macro2::Span::call_site()))
        .collect()
}

fn lang_ident(name: &str) -> String {
    name.replace('-', "_")
}

fn lang_variant(name: &str, span: proc_macro2::Span) -> Ident {
    Ident::new(&lang_ident(name), span)
}

/// Switches the current language. The name must be listed in `langs`.
///
/// ```ignore
/// static_l10n::lang!("zh");
/// ```
#[proc_macro]
pub fn lang(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let lang = parse_macro_input!(item as LitStr);
    let value = lang.value();
    if !config().langs.iter().any(|l| l.name == value) {
        let expected = config()
            .langs
            .iter()
            .map(|l| l.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let message = format!(
            "Unsupported language '{}'; configured languages: {}",
            value, expected
        );
        return quote_spanned! {lang.span()=>
            compile_error!(#message)
        }
        .into();
    }
    quote! {
        {
            let lang: crate::__StaticL10nLang =
                ::std::convert::TryInto::try_into(#lang).unwrap();
            *crate::__STATIC_L10N_LANG__.lock().unwrap() = lang;
        }
    }
    .into()
}

/// Returns the localized string for a message path.
///
/// The base-language text is the final string literal, optionally preceded by
/// namespace segments: `l10n!("Hello, world!")` or
/// `l10n!(greeting."Hello, world!")`.
#[proc_macro]
pub fn l10n(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as L10nInput);
    expand_l10n_expr(input).into()
}

/// Returns a localized formatted string for a message path.
///
/// Supports `f16n!("Hello, {}!", name)` and
/// `f16n!(greeting."Hello, {}!", name)`.
#[proc_macro]
pub fn f16n(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as F16nInput);
    expand_f16n_expr(input).into()
}

/// Returns `std::fmt::Arguments` for a message path, for use with formatting APIs.
#[proc_macro]
pub fn l10n_args(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as L10nInput);
    expand_l10n_args_expr(input).into()
}

/// Returns a localized formatted string for a message path.
///
/// Unlike `l10n_args!`, this returns `String` because the format string is
/// selected per language at runtime, which cannot be stored as
/// `std::fmt::Arguments`.
#[proc_macro]
pub fn f16n_args(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as F16nInput);
    expand_f16n_args_expr(input).into()
}

/// Prints a localized message to stdout without a trailing newline.
#[proc_macro]
pub fn l10n_print(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as L10nInput);
    expand_l10n_print_stmt(input, quote!(::std::print!)).into()
}

/// Prints a localized message to stdout with a trailing newline.
#[proc_macro]
pub fn l10n_println(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as L10nInput);
    expand_l10n_print_stmt(input, quote!(::std::println!)).into()
}

/// Prints a localized message to stderr without a trailing newline.
#[proc_macro]
pub fn l10n_eprint(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as L10nInput);
    expand_l10n_print_stmt(input, quote!(::std::eprint!)).into()
}

/// Prints a localized message to stderr with a trailing newline.
#[proc_macro]
pub fn l10n_eprintln(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as L10nInput);
    expand_l10n_print_stmt(input, quote!(::std::eprintln!)).into()
}

/// Writes a localized message to a writer.
#[proc_macro]
pub fn l10n_write(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as WriteL10nInput);
    expand_l10n_write_stmt(input, quote!(::std::write!)).into()
}

/// Writes a localized message to a writer with a trailing newline.
#[proc_macro]
pub fn l10n_writeln(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as WriteL10nInput);
    expand_l10n_write_stmt(input, quote!(::std::writeln!)).into()
}

/// Panics with a localized message.
#[proc_macro]
pub fn l10n_panic(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as L10nInput);
    expand_l10n_panic_stmt(input).into()
}

/// Asserts a condition with a localized message.
#[proc_macro]
pub fn l10n_assert(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as L10nAssertInput);
    expand_l10n_assert_stmt(input).into()
}

/// Asserts equality with a localized message.
#[proc_macro]
pub fn l10n_assert_eq(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as L10nAssertEqInput);
    expand_l10n_assert_eq_stmt(input).into()
}

/// Asserts inequality with a localized message.
#[proc_macro]
pub fn l10n_assert_ne(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as L10nAssertNeInput);
    expand_l10n_assert_ne_stmt(input).into()
}

/// Debug-asserts a condition with a localized message.
#[proc_macro]
pub fn l10n_debug_assert(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as L10nAssertInput);
    expand_l10n_debug_assert_stmt(input).into()
}

/// Debug-asserts equality with a localized message.
#[proc_macro]
pub fn l10n_debug_assert_eq(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as L10nAssertEqInput);
    expand_l10n_debug_assert_eq_stmt(input).into()
}

/// Debug-asserts inequality with a localized message.
#[proc_macro]
pub fn l10n_debug_assert_ne(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as L10nAssertNeInput);
    expand_l10n_debug_assert_ne_stmt(input).into()
}

/// Prints a localized formatted message to stdout without a trailing newline.
#[proc_macro]
pub fn f16n_print(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as F16nInput);
    expand_f16n_print_stmt(input, quote!(::std::print!)).into()
}

/// Prints a localized formatted message to stdout with a trailing newline.
#[proc_macro]
pub fn f16n_println(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as F16nInput);
    expand_f16n_print_stmt(input, quote!(::std::println!)).into()
}

/// Prints a localized formatted message to stderr without a trailing newline.
#[proc_macro]
pub fn f16n_eprint(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as F16nInput);
    expand_f16n_print_stmt(input, quote!(::std::eprint!)).into()
}

/// Prints a localized formatted message to stderr with a trailing newline.
#[proc_macro]
pub fn f16n_eprintln(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as F16nInput);
    expand_f16n_print_stmt(input, quote!(::std::eprintln!)).into()
}

/// Writes a localized formatted message to a writer.
#[proc_macro]
pub fn f16n_write(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as WriteF16nInput);
    expand_f16n_write_stmt(input, quote!(::std::write!)).into()
}

/// Writes a localized formatted message to a writer with a trailing newline.
#[proc_macro]
pub fn f16n_writeln(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as WriteF16nInput);
    expand_f16n_write_stmt(input, quote!(::std::writeln!)).into()
}

/// Panics with a localized formatted message.
#[proc_macro]
pub fn f16n_panic(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as F16nInput);
    expand_f16n_panic_stmt(input).into()
}

/// Asserts a condition with a localized formatted message.
#[proc_macro]
pub fn f16n_assert(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as F16nAssertInput);
    expand_f16n_assert_stmt(input).into()
}

/// Asserts equality with a localized formatted message.
#[proc_macro]
pub fn f16n_assert_eq(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as F16nAssertEqInput);
    expand_f16n_assert_eq_stmt(input).into()
}

/// Asserts inequality with a localized formatted message.
#[proc_macro]
pub fn f16n_assert_ne(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as F16nAssertNeInput);
    expand_f16n_assert_ne_stmt(input).into()
}

/// Debug-asserts a condition with a localized formatted message.
#[proc_macro]
pub fn f16n_debug_assert(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as F16nAssertInput);
    expand_f16n_debug_assert_stmt(input).into()
}

/// Debug-asserts equality with a localized formatted message.
#[proc_macro]
pub fn f16n_debug_assert_eq(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as F16nAssertEqInput);
    expand_f16n_debug_assert_eq_stmt(input).into()
}

/// Debug-asserts inequality with a localized formatted message.
#[proc_macro]
pub fn f16n_debug_assert_ne(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(item as F16nAssertNeInput);
    expand_f16n_debug_assert_ne_stmt(input).into()
}

fn expand_l10n_with(
    key: KeyPath,
    make_arm: impl FnMut(&Ident, &str, proc_macro2::Span) -> proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    if let Some(err) = ensure_nonempty_lit(&key.lit, "l10n key") {
        return err;
    }
    let span = key.span();
    let base_value = key.base_value();
    let path = key.path();
    match build_l10n_arms(&path, &base_value, span, make_arm) {
        Ok(translations) => expand_match_expr(span, translations),
        Err(message) => compile_error_at(span, &message),
    }
}

fn expand_f16n_with(
    key: KeyPath,
    args: &Punctuated<Expr, Token![,]>,
    make_arm: impl FnMut(&Ident, &str, proc_macro2::Span, &[&Expr]) -> proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    if let Some(err) = ensure_nonempty_lit(&key.lit, "f16n format string") {
        return err;
    }
    let span = key.span();
    let base_value = key.base_value();
    let path = key.path();
    match build_f16n_arms(&path, &base_value, span, args, make_arm) {
        Ok(translations) => expand_match_expr(span, translations),
        Err(message) => compile_error_at(span, &message),
    }
}

fn expand_l10n_expr(input: L10nInput) -> proc_macro2::TokenStream {
    expand_l10n_with(input.key, |lang, translation, span| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => #translation
        }
    })
}

fn expand_l10n_args_expr(input: L10nInput) -> proc_macro2::TokenStream {
    expand_l10n_with(input.key, |lang, translation, span| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => ::std::format_args!(#translation)
        }
    })
}

fn expand_l10n_print_stmt(
    input: L10nInput,
    printer: proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    expand_l10n_with(input.key, move |lang, translation, span| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => { #printer(#translation); }
        }
    })
}

fn expand_l10n_write_stmt(
    input: WriteL10nInput,
    writer: proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    let target = input.target;
    expand_l10n_with(input.key, move |lang, translation, span| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => { let _ = #writer(#target, #translation); }
        }
    })
}

fn expand_l10n_panic_stmt(input: L10nInput) -> proc_macro2::TokenStream {
    expand_l10n_with(input.key, |lang, translation, span| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => ::std::panic!(#translation)
        }
    })
}

fn expand_l10n_assert_stmt(input: L10nAssertInput) -> proc_macro2::TokenStream {
    let cond = input.cond;
    let span = input.key.span();
    let message = expand_l10n_expr(L10nInput { key: input.key });
    quote_spanned! {span=>
        ::std::assert!(#cond, "{}", #message);
    }
}

fn expand_l10n_assert_eq_stmt(input: L10nAssertEqInput) -> proc_macro2::TokenStream {
    let left = input.left;
    let right = input.right;
    let span = input.key.span();
    let message = expand_l10n_expr(L10nInput { key: input.key });
    quote_spanned! {span=>
        ::std::assert_eq!(#left, #right, "{}", #message);
    }
}

fn expand_l10n_assert_ne_stmt(input: L10nAssertNeInput) -> proc_macro2::TokenStream {
    let left = input.left;
    let right = input.right;
    let span = input.key.span();
    let message = expand_l10n_expr(L10nInput { key: input.key });
    quote_spanned! {span=>
        ::std::assert_ne!(#left, #right, "{}", #message);
    }
}

fn expand_l10n_debug_assert_stmt(input: L10nAssertInput) -> proc_macro2::TokenStream {
    let cond = input.cond;
    let span = input.key.span();
    let message = expand_l10n_expr(L10nInput { key: input.key });
    quote_spanned! {span=>
        ::std::debug_assert!(#cond, "{}", #message);
    }
}

fn expand_l10n_debug_assert_eq_stmt(input: L10nAssertEqInput) -> proc_macro2::TokenStream {
    let left = input.left;
    let right = input.right;
    let span = input.key.span();
    let message = expand_l10n_expr(L10nInput { key: input.key });
    quote_spanned! {span=>
        ::std::debug_assert_eq!(#left, #right, "{}", #message);
    }
}

fn expand_l10n_debug_assert_ne_stmt(input: L10nAssertNeInput) -> proc_macro2::TokenStream {
    let left = input.left;
    let right = input.right;
    let span = input.key.span();
    let message = expand_l10n_expr(L10nInput { key: input.key });
    quote_spanned! {span=>
        ::std::debug_assert_ne!(#left, #right, "{}", #message);
    }
}

fn expand_f16n_expr(input: F16nInput) -> proc_macro2::TokenStream {
    let args = input.args;
    expand_f16n_with(input.key, &args, |lang, translation, span, args| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => format!(#translation, #(#args),*)
        }
    })
}

fn expand_f16n_args_expr(input: F16nInput) -> proc_macro2::TokenStream {
    expand_f16n_expr(input)
}

fn expand_f16n_print_stmt(
    input: F16nInput,
    printer: proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    let args = input.args;
    expand_f16n_with(input.key, &args, move |lang, translation, span, args| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => { #printer(#translation, #(#args),*); }
        }
    })
}

fn expand_f16n_write_stmt(
    input: WriteF16nInput,
    writer: proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    let target = input.target;
    let args = input.args;
    expand_f16n_with(input.key, &args, move |lang, translation, span, args| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => { let _ = #writer(#target, #translation, #(#args),*); }
        }
    })
}

fn expand_f16n_panic_stmt(input: F16nInput) -> proc_macro2::TokenStream {
    let args = input.args;
    expand_f16n_with(input.key, &args, |lang, translation, span, args| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => ::std::panic!(#translation, #(#args),*)
        }
    })
}

fn expand_f16n_assert_stmt(input: F16nAssertInput) -> proc_macro2::TokenStream {
    let cond = input.cond;
    let args = input.args;
    expand_f16n_with(input.key, &args, move |lang, translation, span, args| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => { ::std::assert!(#cond, #translation, #(#args),*); }
        }
    })
}

fn expand_f16n_assert_eq_stmt(input: F16nAssertEqInput) -> proc_macro2::TokenStream {
    let left = input.left;
    let right = input.right;
    let args = input.args;
    expand_f16n_with(input.key, &args, move |lang, translation, span, args| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => { ::std::assert_eq!(#left, #right, #translation, #(#args),*); }
        }
    })
}

fn expand_f16n_assert_ne_stmt(input: F16nAssertNeInput) -> proc_macro2::TokenStream {
    let left = input.left;
    let right = input.right;
    let args = input.args;
    expand_f16n_with(input.key, &args, move |lang, translation, span, args| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => { ::std::assert_ne!(#left, #right, #translation, #(#args),*); }
        }
    })
}

fn expand_f16n_debug_assert_stmt(input: F16nAssertInput) -> proc_macro2::TokenStream {
    let cond = input.cond;
    let args = input.args;
    expand_f16n_with(input.key, &args, move |lang, translation, span, args| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => { ::std::debug_assert!(#cond, #translation, #(#args),*); }
        }
    })
}

fn expand_f16n_debug_assert_eq_stmt(input: F16nAssertEqInput) -> proc_macro2::TokenStream {
    let left = input.left;
    let right = input.right;
    let args = input.args;
    expand_f16n_with(input.key, &args, move |lang, translation, span, args| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => { ::std::debug_assert_eq!(#left, #right, #translation, #(#args),*); }
        }
    })
}

fn expand_f16n_debug_assert_ne_stmt(input: F16nAssertNeInput) -> proc_macro2::TokenStream {
    let left = input.left;
    let right = input.right;
    let args = input.args;
    expand_f16n_with(input.key, &args, move |lang, translation, span, args| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => { ::std::debug_assert_ne!(#left, #right, #translation, #(#args),*); }
        }
    })
}

fn expand_match_expr(
    span: proc_macro2::Span,
    translations: Vec<proc_macro2::TokenStream>,
) -> proc_macro2::TokenStream {
    quote_spanned! {span=>
        match *crate::__STATIC_L10N_LANG__.lock().unwrap() {
            #(#translations,)*
        }
    }
}

fn build_l10n_arms(
    path: &[String],
    base_value: &str,
    span: proc_macro2::Span,
    mut make_arm: impl FnMut(&Ident, &str, proc_macro2::Span) -> proc_macro2::TokenStream,
) -> Result<Vec<proc_macro2::TokenStream>, String> {
    let translations = resolve_translations(path, base_value)?;
    Ok(translations
        .into_iter()
        .map(|(lang, translation)| {
            let ident = lang_variant(&lang, span);
            make_arm(&ident, &translation, span)
        })
        .collect())
}

fn build_f16n_arms(
    path: &[String],
    base_value: &str,
    span: proc_macro2::Span,
    args: &Punctuated<Expr, Token![,]>,
    mut make_arm: impl FnMut(&Ident, &str, proc_macro2::Span, &[&Expr]) -> proc_macro2::TokenStream,
) -> Result<Vec<proc_macro2::TokenStream>, String> {
    let translations = resolve_translations(path, base_value)?;
    let args_vec: Vec<_> = args.iter().collect();
    Ok(translations
        .into_iter()
        .map(|(lang, translation)| {
            let ident = lang_variant(&lang, span);
            make_arm(&ident, &translation, span, &args_vec)
        })
        .collect())
}

fn compile_error_at(span: proc_macro2::Span, message: &str) -> proc_macro2::TokenStream {
    quote_spanned! {span=>
        compile_error!(#message)
    }
}

/// 保证字符串字面量不为空，否则返回编译错误的 TokenStream
fn ensure_nonempty_lit(lit: &LitStr, what: &str) -> Option<proc_macro2::TokenStream> {
    if lit.value().is_empty() {
        let msg = format!("{} must not be empty", what);
        return Some(compile_error_at(lit.span(), &msg));
    }
    None
}
