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
use syn::{Expr, LitStr, parse_macro_input};

use config::{config, lang_variant, manifest_dir};
use expand::{
    expand_f16n_args_expr, expand_f16n_assert_cmp_stmt, expand_f16n_assert_stmt,
    expand_f16n_debug_assert_stmt, expand_f16n_expr, expand_f16n_panic_stmt,
    expand_f16n_print_stmt, expand_f16n_write_stmt, expand_l10n_args_expr,
    expand_l10n_assert_cmp_stmt, expand_l10n_assert_stmt, expand_l10n_debug_assert_stmt,
    expand_l10n_expr, expand_l10n_panic_stmt, expand_l10n_print_stmt, expand_l10n_write_stmt,
    generate_lang_enum, generate_static_field, generate_try_from_impl,
};
use input::{
    F16nAssertCmpInput, F16nAssertInput, F16nInput, L10nAssertCmpInput, L10nAssertInput, L10nInput,
    LangInput, WriteF16nInput, WriteL10nInput,
};
use translations::{format_path, list_translate_file_paths, translations};

fn macro_tokens(path: &str) -> proc_macro2::TokenStream {
    let path = syn::parse_str::<syn::Path>(path).expect("validated macro path");
    quote! { #path! }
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
    println!("Manifest dir: {}", manifest_dir());
    println!("Debug info from file: {}", span.file());
    println!("static-l10n metadata:");
    println!("  path: {}", config().path);
    println!("  base: {}", config().base);
    println!("  langs:");
    for lang in &config().langs {
        let mut line = format!("    - name: {}", lang.name);
        if !lang.aliases.is_empty() {
            line.push_str(&format!(", aliases: {}", lang.aliases.join(", ")));
        }
        if let Some(fallback) = &lang.fallback {
            line.push_str(&format!(", fallback: {}", fallback));
        }
        println!("{}", line);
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
pub fn main(item: TokenStream) -> TokenStream {
    if !item.is_empty() {
        return quote! {
            compile_error!("main does not take any arguments");
        }
        .into();
    }
    let include_paths = list_translate_file_paths();
    let include_files = include_paths.iter().map(|path| {
        let path = LitStr::new(path, proc_macro2::Span::call_site());
        quote! {
            /// These imports are in place to ensure that the compilation cache is automatically invalidated whenever an l10n file is modified.
            const _: &str = include_str!(#path);
        }
    });
    let alloc_import = if config().import_alloc {
        quote! {
            #[allow(unused_extern_crates)]
            extern crate alloc as __static_l10n_alloc;
        }
    } else {
        quote! {}
    };
    let default_variant = lang_variant(&config().base, proc_macro2::Span::call_site());
    let lang_enum = generate_lang_enum();
    let try_from_impl = generate_try_from_impl();
    let static_field = generate_static_field(default_variant);
    quote! {
        #(#include_files)*
        #alloc_import
        #lang_enum
        #try_from_impl
        #static_field
    }
    .into()
}

/// Switches the current language. The name must be listed in `langs`.
///
/// ```ignore
/// static_l10n::lang!("zh");
/// ```
#[proc_macro]
pub fn lang(item: TokenStream) -> TokenStream {
    let static_ = &*expand::STATICPATH;
    let path = &*expand::ENUMCLASSPATH;
    let lang = parse_macro_input!(item as LitStr);
    let value = lang.value();
    if config().resolve_lang(&value).is_none() {
        let expected = config()
            .langs
            .iter()
            .map(|l| {
                if l.aliases.is_empty() {
                    l.name.clone()
                } else {
                    format!("{} (aliases: {})", l.name, l.aliases.join(", "))
                }
            })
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
            let lang: #path = ::core::convert::TryInto::try_into(#lang).unwrap();
            #static_.store(lang as u8,::core::sync::atomic::Ordering::Relaxed);
        }
    }
    .into()
}

/// Switches the current language from a runtime string without panicking.
///
/// Returns `Ok(())` when the language is configured and `Err("unsupported
/// language")` otherwise, leaving the current language unchanged on error.
///
/// ```ignore
/// static_l10n::try_lang!("zh")?;
/// ```
#[proc_macro]
pub fn try_lang(item: TokenStream) -> TokenStream {
    let static_ = &*expand::STATICPATH;
    let path = &*expand::ENUMCLASSPATH;
    let expr = parse_macro_input!(item as Expr);
    quote! {
        {
            let lang_value = &(#expr);
            let lang_name: &str = ::core::convert::AsRef::<str>::as_ref(lang_value);
            match <#path as ::core::convert::TryFrom<&str>>::try_from(lang_name) {
                ::core::result::Result::Ok(lang) => {
                    #static_.store(lang as u8, ::core::sync::atomic::Ordering::Relaxed);
                    ::core::result::Result::Ok(())
                }
                ::core::result::Result::Err(err) => ::core::result::Result::Err(err),
            }
        }
    }
    .into()
}

/// Returns the current language name as a canonical string.
///
/// ```ignore
/// let lang = static_l10n::current_lang!();
/// ```
#[proc_macro]
pub fn current_lang(item: TokenStream) -> TokenStream {
    if !item.is_empty() {
        return quote! {
            compile_error!("current_lang does not take any arguments");
        }
        .into();
    }
    let path = &*expand::ENUMCLASSPATH;
    let static_ = &*expand::STATICPATH;
    quote! {
        #path::from_u8(#static_.load(::core::sync::atomic::Ordering::Relaxed)).as_str()
    }
    .into()
}

/// Returns the localized string for a message path.
///
/// The base-language text is the final string literal, optionally preceded by
/// namespace segments: `l10n!("Hello, world!")` or
/// `l10n!(greeting."Hello, world!")`.
#[proc_macro]
pub fn l10n(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as L10nInput);
    expand_l10n_expr(input, None).into()
}

/// Returns the localized string for a message path in the specified language.
///
/// Returns `Result<&'static str, &'static str>`; an unsupported language
/// returns `Err("unsupported language")` without changing the current language.
#[proc_macro]
pub fn l10n_in(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as LangInput<L10nInput>);
    expand_l10n_expr(input.rest, Some(input.lang)).into()
}

/// Returns a localized formatted string for a message path.
///
/// Supports `f16n!("Hello, {}!", name)` and
/// `f16n!(greeting."Hello, {}!", name)`.
#[proc_macro]
pub fn f16n(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as F16nInput);
    expand_f16n_expr(input, None).into()
}

/// Returns a localized formatted string for a message path in the specified language.
///
/// Returns `Result<String, &'static str>`; an unsupported language returns
/// `Err("unsupported language")` without changing the current language.
#[proc_macro]
pub fn f16n_in(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as LangInput<F16nInput>);
    expand_f16n_expr(input.rest, Some(input.lang)).into()
}

/// Returns `core::fmt::Arguments` for a message path, for use with formatting APIs.
#[proc_macro]
pub fn l10n_args(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as L10nInput);
    expand_l10n_args_expr(input, None).into()
}

/// Returns `core::fmt::Arguments` for a message path in the specified language.
///
/// Returns `Result<core::fmt::Arguments<'_>, &'static str>`; an unsupported
/// language returns `Err("unsupported language")`.
#[proc_macro]
pub fn l10n_args_in(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as LangInput<L10nInput>);
    expand_l10n_args_expr(input.rest, Some(input.lang)).into()
}

/// Returns a localized formatted string for a message path.
///
/// Unlike `l10n_args!`, this returns `String` because the format string is
/// selected per language at runtime, which cannot be stored as
/// `core::fmt::Arguments`.
#[proc_macro]
pub fn f16n_args(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as F16nInput);
    expand_f16n_args_expr(input, None).into()
}

/// Returns a localized formatted string for a message path in the specified language.
///
/// Returns `Result<String, &'static str>`; an unsupported language returns
/// `Err("unsupported language")`.
#[proc_macro]
pub fn f16n_args_in(item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as LangInput<F16nInput>);
    expand_f16n_args_expr(input.rest, Some(input.lang)).into()
}

macro_rules! l10n_print_x {
    ($($name:ident $in_name:ident $doc:literal -> $printer:expr)*) => {
        $(
            #[doc = $doc]
            #[proc_macro]
            pub fn $name(item: TokenStream) -> TokenStream {
                let input = parse_macro_input!(item as L10nInput);
                expand_l10n_print_stmt(input, $printer, None).into()
            }

            #[doc = concat!($doc, " (in a specified language)")]
            #[proc_macro]
            pub fn $in_name(item: TokenStream) -> TokenStream {
                let input = parse_macro_input!(item as LangInput<L10nInput>);
                expand_l10n_print_stmt(input.rest, $printer, Some(input.lang)).into()
            }
        )*
    };
}

l10n_print_x! {
    l10n_print l10n_print_in "Prints a localized message to stdout without a trailing newline." -> macro_tokens(&config().print_macro)
    l10n_println l10n_println_in "Prints a localized message to stdout with a trailing newline." -> macro_tokens(&config().println_macro)
    l10n_eprint l10n_eprint_in "Prints a localized message to stderr without a trailing newline." -> macro_tokens(&config().eprint_macro)
    l10n_eprintln l10n_eprintln_in "Prints a localized message to stderr with a trailing newline." -> macro_tokens(&config().eprintln_macro)
}

macro_rules! l10n_write_x {
    ($($name:ident $in_name:ident $doc:literal -> $writer:expr)*) => {
        $(
            #[doc = $doc]
            #[proc_macro]
            pub fn $name(item: TokenStream) -> TokenStream {
                let input = parse_macro_input!(item as WriteL10nInput);
                expand_l10n_write_stmt(input, $writer, None).into()
            }

            #[doc = concat!($doc, " (in a specified language)")]
            #[proc_macro]
            pub fn $in_name(item: TokenStream) -> TokenStream {
                let input = parse_macro_input!(item as LangInput<WriteL10nInput>);
                expand_l10n_write_stmt(input.rest, $writer, Some(input.lang)).into()
            }
        )*
    };
}

l10n_write_x! {
    l10n_write l10n_write_in "Writes a localized message to a writer." -> quote!(::core::write!)
    l10n_writeln l10n_writeln_in "Writes a localized message to a writer with a trailing newline." -> quote!(::core::writeln!)
}

macro_rules! l10n_stmt_x {
    ($($name:ident $in_name:ident $doc:literal -> $input:ident, $expand:ident)*) => {
        $(
            #[doc = $doc]
            #[proc_macro]
            pub fn $name(item: TokenStream) -> TokenStream {
                let input = parse_macro_input!(item as $input);
                $expand(input, None).into()
            }

            #[doc = concat!($doc, " (in a specified language)")]
            #[proc_macro]
            pub fn $in_name(item: TokenStream) -> TokenStream {
                let input = parse_macro_input!(item as LangInput<$input>);
                $expand(input.rest, Some(input.lang)).into()
            }
        )*
    };
}

l10n_stmt_x! {
    l10n_panic l10n_panic_in "Panics with a localized message." -> L10nInput, expand_l10n_panic_stmt
    l10n_assert l10n_assert_in "Asserts a condition with a localized message." -> L10nAssertInput, expand_l10n_assert_stmt
    l10n_debug_assert l10n_debug_assert_in "Debug-asserts a condition with a localized message." -> L10nAssertInput, expand_l10n_debug_assert_stmt
}

macro_rules! l10n_assert_cmp_x {
    ($($name:ident $in_name:ident $doc:literal -> $assert_macro:expr)*) => {
        $(
            #[doc = $doc]
            #[proc_macro]
            pub fn $name(item: TokenStream) -> TokenStream {
                let input = parse_macro_input!(item as L10nAssertCmpInput);
                expand_l10n_assert_cmp_stmt(input, $assert_macro, None).into()
            }

            #[doc = concat!($doc, " (in a specified language)")]
            #[proc_macro]
            pub fn $in_name(item: TokenStream) -> TokenStream {
                let input = parse_macro_input!(item as LangInput<L10nAssertCmpInput>);
                expand_l10n_assert_cmp_stmt(input.rest, $assert_macro, Some(input.lang)).into()
            }
        )*
    };
}

l10n_assert_cmp_x! {
    l10n_assert_eq l10n_assert_eq_in "Asserts equality with a localized message." -> quote!(::core::assert_eq!)
    l10n_assert_ne l10n_assert_ne_in "Asserts inequality with a localized message." -> quote!(::core::assert_ne!)
    l10n_debug_assert_eq l10n_debug_assert_eq_in "Debug-asserts equality with a localized message." -> quote!(::core::debug_assert_eq!)
    l10n_debug_assert_ne l10n_debug_assert_ne_in "Debug-asserts inequality with a localized message." -> quote!(::core::debug_assert_ne!)
}

macro_rules! f16n_x {
    ($($name:ident $in_name:ident $doc:literal -> $printer:expr)*) => {
        $(
            #[doc = $doc]
            #[proc_macro]
            pub fn $name(item: TokenStream) -> TokenStream {
                let input = parse_macro_input!(item as F16nInput);
                expand_f16n_print_stmt(input, $printer, None).into()
            }

            #[doc = concat!($doc, " (in a specified language)")]
            #[proc_macro]
            pub fn $in_name(item: TokenStream) -> TokenStream {
                let input = parse_macro_input!(item as LangInput<F16nInput>);
                expand_f16n_print_stmt(input.rest, $printer, Some(input.lang)).into()
            }
        )*
    };
}

f16n_x! {
    f16n_print f16n_print_in "Prints a localized formatted message to stdout without a trailing newline." -> macro_tokens(&config().print_macro)
    f16n_println f16n_println_in "Prints a localized formatted message to stdout with a trailing newline." -> macro_tokens(&config().println_macro)
    f16n_eprint f16n_eprint_in "Prints a localized formatted message to stderr without a trailing newline." -> macro_tokens(&config().eprint_macro)
    f16n_eprintln f16n_eprintln_in "Prints a localized formatted message to stderr with a trailing newline." -> macro_tokens(&config().eprintln_macro)
}

macro_rules! f16n_write_x {
    ($($name:ident $in_name:ident $doc:literal -> $writer:expr)*) => {
        $(
            #[doc = $doc]
            #[proc_macro]
            pub fn $name(item: TokenStream) -> TokenStream {
                let input = parse_macro_input!(item as WriteF16nInput);
                expand_f16n_write_stmt(input, $writer, None).into()
            }

            #[doc = concat!($doc, " (in a specified language)")]
            #[proc_macro]
            pub fn $in_name(item: TokenStream) -> TokenStream {
                let input = parse_macro_input!(item as LangInput<WriteF16nInput>);
                expand_f16n_write_stmt(input.rest, $writer, Some(input.lang)).into()
            }
        )*
    };
}

f16n_write_x! {
    f16n_write f16n_write_in "Writes a localized formatted message to a writer." -> quote!(::core::write!)
    f16n_writeln f16n_writeln_in "Writes a localized formatted message to a writer with a trailing newline." -> quote!(::core::writeln!)
}

macro_rules! f16n_stmt_x {
    ($($name:ident $in_name:ident $doc:literal -> $input:ident, $expand:ident)*) => {
        $(
            #[doc = $doc]
            #[proc_macro]
            pub fn $name(item: TokenStream) -> TokenStream {
                let input = parse_macro_input!(item as $input);
                $expand(input, None).into()
            }

            #[doc = concat!($doc, " (in a specified language)")]
            #[proc_macro]
            pub fn $in_name(item: TokenStream) -> TokenStream {
                let input = parse_macro_input!(item as LangInput<$input>);
                $expand(input.rest, Some(input.lang)).into()
            }
        )*
    };
}

f16n_stmt_x! {
    f16n_panic f16n_panic_in "Panics with a localized formatted message." -> F16nInput, expand_f16n_panic_stmt
    f16n_assert f16n_assert_in "Asserts a condition with a localized formatted message." -> F16nAssertInput, expand_f16n_assert_stmt
    f16n_debug_assert f16n_debug_assert_in "Debug-asserts a condition with a localized formatted message." -> F16nAssertInput, expand_f16n_debug_assert_stmt
}

macro_rules! f16n_assert_cmp_x {
    ($($name:ident $in_name:ident $doc:literal -> $assert_macro:expr)*) => {
        $(
            #[doc = $doc]
            #[proc_macro]
            pub fn $name(item: TokenStream) -> TokenStream {
                let input = parse_macro_input!(item as F16nAssertCmpInput);
                expand_f16n_assert_cmp_stmt(input, $assert_macro, None).into()
            }

            #[doc = concat!($doc, " (in a specified language)")]
            #[proc_macro]
            pub fn $in_name(item: TokenStream) -> TokenStream {
                let input = parse_macro_input!(item as LangInput<F16nAssertCmpInput>);
                expand_f16n_assert_cmp_stmt(input.rest, $assert_macro, Some(input.lang)).into()
            }
        )*
    };
}

f16n_assert_cmp_x! {
    f16n_assert_eq f16n_assert_eq_in "Asserts equality with a localized formatted message." -> quote!(::core::assert_eq!)
    f16n_assert_ne f16n_assert_ne_in "Asserts inequality with a localized formatted message." -> quote!(::core::assert_ne!)
    f16n_debug_assert_eq f16n_debug_assert_eq_in "Debug-asserts equality with a localized formatted message." -> quote!(::core::debug_assert_eq!)
    f16n_debug_assert_ne f16n_debug_assert_ne_in "Debug-asserts inequality with a localized formatted message." -> quote!(::core::debug_assert_ne!)
}
