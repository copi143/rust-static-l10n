//! Procedural macros for compile-time static localization.
//!
//! Messages are addressed by a path ending in the base-language text, for
//! example `l10n!("Hello, world!")` or `l10n!(greeting."Hello, world!")`.

mod config;
mod expand;
mod input;
mod translations;

use proc_macro::TokenStream;
use quote::{quote, quote_spanned};
use syn::{LitStr, parse_macro_input};

use config::{config, lang_variant, manifest_dir};
use expand::{
    expand_f16n_args_expr, expand_f16n_assert_cmp_stmt, expand_f16n_assert_stmt,
    expand_f16n_debug_assert_stmt, expand_f16n_expr, expand_f16n_panic_stmt,
    expand_f16n_print_stmt, expand_f16n_write_stmt, expand_l10n_args_expr,
    expand_l10n_assert_cmp_stmt, expand_l10n_assert_stmt, expand_l10n_debug_assert_stmt,
    expand_l10n_expr, expand_l10n_panic_stmt, expand_l10n_print_stmt, expand_l10n_write_stmt,
    generate_lang_enum, generate_try_from_impl,
};
use input::{
    F16nAssertCmpInput, F16nAssertInput, F16nInput, L10nAssertCmpInput, L10nAssertInput, L10nInput,
    WriteF16nInput, WriteL10nInput,
};
use translations::{format_path, list_translate_file_paths, translations};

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
    println!("Manifest dir: {}", manifest_dir());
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

macro_rules! l10n_print_x {
    ($($name:ident $doc:literal -> $printer:expr)*) => {
        $(
            #[doc = $doc]
            #[proc_macro]
            pub fn $name(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
                let input = parse_macro_input!(item as L10nInput);
                expand_l10n_print_stmt(input, $printer).into()
            }
        )*
    };
}

l10n_print_x! {
    l10n_print "Prints a localized message to stdout without a trailing newline." -> quote!(::std::print!)
    l10n_println "Prints a localized message to stdout with a trailing newline." -> quote!(::std::println!)
    l10n_eprint "Prints a localized message to stderr without a trailing newline." -> quote!(::std::eprint!)
    l10n_eprintln "Prints a localized message to stderr with a trailing newline." -> quote!(::std::eprintln!)
}

macro_rules! l10n_write_x {
    ($($name:ident $doc:literal -> $writer:expr)*) => {
        $(
            #[doc = $doc]
            #[proc_macro]
            pub fn $name(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
                let input = parse_macro_input!(item as WriteL10nInput);
                expand_l10n_write_stmt(input, $writer).into()
            }
        )*
    };
}

l10n_write_x! {
    l10n_write "Writes a localized message to a writer." -> quote!(::std::write!)
    l10n_writeln "Writes a localized message to a writer with a trailing newline." -> quote!(::std::writeln!)
}

macro_rules! l10n_stmt_x {
    ($($name:ident $doc:literal -> $input:ident, $expand:ident)*) => {
        $(
            #[doc = $doc]
            #[proc_macro]
            pub fn $name(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
                let input = parse_macro_input!(item as $input);
                $expand(input).into()
            }
        )*
    };
}

l10n_stmt_x! {
    l10n_panic "Panics with a localized message." -> L10nInput, expand_l10n_panic_stmt
    l10n_assert "Asserts a condition with a localized message." -> L10nAssertInput, expand_l10n_assert_stmt
    l10n_debug_assert "Debug-asserts a condition with a localized message." -> L10nAssertInput, expand_l10n_debug_assert_stmt
}

macro_rules! l10n_assert_cmp_x {
    ($($name:ident $doc:literal -> $assert_macro:expr)*) => {
        $(
            #[doc = $doc]
            #[proc_macro]
            pub fn $name(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
                let input = parse_macro_input!(item as L10nAssertCmpInput);
                expand_l10n_assert_cmp_stmt(input, $assert_macro).into()
            }
        )*
    };
}

l10n_assert_cmp_x! {
    l10n_assert_eq "Asserts equality with a localized message." -> quote!(::std::assert_eq!)
    l10n_assert_ne "Asserts inequality with a localized message." -> quote!(::std::assert_ne!)
    l10n_debug_assert_eq "Debug-asserts equality with a localized message." -> quote!(::std::debug_assert_eq!)
    l10n_debug_assert_ne "Debug-asserts inequality with a localized message." -> quote!(::std::debug_assert_ne!)
}

macro_rules! f16n_x {
    ($($name:ident $doc:literal -> $printer:expr)*) => {
        $(
            #[doc = $doc]
            #[proc_macro]
            pub fn $name(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
                let input = parse_macro_input!(item as F16nInput);
                expand_f16n_print_stmt(input, $printer).into()
            }
        )*
    };
}

f16n_x! {
    f16n_print "Prints a localized formatted message to stdout without a trailing newline." -> quote!(::std::print!)
    f16n_println "Prints a localized formatted message to stdout with a trailing newline." -> quote!(::std::println!)
    f16n_eprint "Prints a localized formatted message to stderr without a trailing newline." -> quote!(::std::eprint!)
    f16n_eprintln "Prints a localized formatted message to stderr with a trailing newline." -> quote!(::std::eprintln!)
}

macro_rules! f16n_write_x {
    ($($name:ident $doc:literal -> $writer:expr)*) => {
        $(
            #[doc = $doc]
            #[proc_macro]
            pub fn $name(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
                let input = parse_macro_input!(item as WriteF16nInput);
                expand_f16n_write_stmt(input, $writer).into()
            }
        )*
    };
}

f16n_write_x! {
    f16n_write "Writes a localized formatted message to a writer." -> quote!(::std::write!)
    f16n_writeln "Writes a localized formatted message to a writer with a trailing newline." -> quote!(::std::writeln!)
}

macro_rules! f16n_stmt_x {
    ($($name:ident $doc:literal -> $input:ident, $expand:ident)*) => {
        $(
            #[doc = $doc]
            #[proc_macro]
            pub fn $name(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
                let input = parse_macro_input!(item as $input);
                $expand(input).into()
            }
        )*
    };
}

f16n_stmt_x! {
    f16n_panic "Panics with a localized formatted message." -> F16nInput, expand_f16n_panic_stmt
    f16n_assert "Asserts a condition with a localized formatted message." -> F16nAssertInput, expand_f16n_assert_stmt
    f16n_debug_assert "Debug-asserts a condition with a localized formatted message." -> F16nAssertInput, expand_f16n_debug_assert_stmt
}

macro_rules! f16n_assert_cmp_x {
    ($($name:ident $doc:literal -> $assert_macro:expr)*) => {
        $(
            #[doc = $doc]
            #[proc_macro]
            pub fn $name(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
                let input = parse_macro_input!(item as F16nAssertCmpInput);
                expand_f16n_assert_cmp_stmt(input, $assert_macro).into()
            }
        )*
    };
}

f16n_assert_cmp_x! {
    f16n_assert_eq "Asserts equality with a localized formatted message." -> quote!(::std::assert_eq!)
    f16n_assert_ne "Asserts inequality with a localized formatted message." -> quote!(::std::assert_ne!)
    f16n_debug_assert_eq "Debug-asserts equality with a localized formatted message." -> quote!(::std::debug_assert_eq!)
    f16n_debug_assert_ne "Debug-asserts inequality with a localized formatted message." -> quote!(::std::debug_assert_ne!)
}
