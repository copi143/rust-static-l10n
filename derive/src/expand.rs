//! Token generation for message macros and the generated language enum.

use quote::{quote, quote_spanned};
use syn::punctuated::Punctuated;
use syn::{Expr, Ident, LitStr, Token};

use crate::config::{config, lang_variant};
use crate::input::{
    F16nAssertEqInput, F16nAssertInput, F16nAssertNeInput, F16nInput, KeyPath, L10nAssertEqInput,
    L10nAssertInput, L10nAssertNeInput, L10nInput, WriteF16nInput, WriteL10nInput,
};
use crate::translations::resolve_translations;

pub(crate) fn generate_lang_enum() -> proc_macro2::TokenStream {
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

pub(crate) fn generate_try_from_impl() -> proc_macro2::TokenStream {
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

pub(crate) fn expand_l10n_expr(input: L10nInput) -> proc_macro2::TokenStream {
    expand_l10n_with(input.key, |lang, translation, span| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => #translation
        }
    })
}

pub(crate) fn expand_l10n_args_expr(input: L10nInput) -> proc_macro2::TokenStream {
    expand_l10n_with(input.key, |lang, translation, span| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => ::std::format_args!(#translation)
        }
    })
}

pub(crate) fn expand_l10n_print_stmt(
    input: L10nInput,
    printer: proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    expand_l10n_with(input.key, move |lang, translation, span| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => { #printer(#translation); }
        }
    })
}

pub(crate) fn expand_l10n_write_stmt(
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

pub(crate) fn expand_l10n_panic_stmt(input: L10nInput) -> proc_macro2::TokenStream {
    expand_l10n_with(input.key, |lang, translation, span| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => ::std::panic!(#translation)
        }
    })
}

pub(crate) fn expand_l10n_assert_stmt(input: L10nAssertInput) -> proc_macro2::TokenStream {
    let cond = input.cond;
    let span = input.key.span();
    let message = expand_l10n_expr(L10nInput { key: input.key });
    quote_spanned! {span=>
        ::std::assert!(#cond, "{}", #message);
    }
}

pub(crate) fn expand_l10n_assert_eq_stmt(input: L10nAssertEqInput) -> proc_macro2::TokenStream {
    let left = input.left;
    let right = input.right;
    let span = input.key.span();
    let message = expand_l10n_expr(L10nInput { key: input.key });
    quote_spanned! {span=>
        ::std::assert_eq!(#left, #right, "{}", #message);
    }
}

pub(crate) fn expand_l10n_assert_ne_stmt(input: L10nAssertNeInput) -> proc_macro2::TokenStream {
    let left = input.left;
    let right = input.right;
    let span = input.key.span();
    let message = expand_l10n_expr(L10nInput { key: input.key });
    quote_spanned! {span=>
        ::std::assert_ne!(#left, #right, "{}", #message);
    }
}

pub(crate) fn expand_l10n_debug_assert_stmt(input: L10nAssertInput) -> proc_macro2::TokenStream {
    let cond = input.cond;
    let span = input.key.span();
    let message = expand_l10n_expr(L10nInput { key: input.key });
    quote_spanned! {span=>
        ::std::debug_assert!(#cond, "{}", #message);
    }
}

pub(crate) fn expand_l10n_debug_assert_eq_stmt(
    input: L10nAssertEqInput,
) -> proc_macro2::TokenStream {
    let left = input.left;
    let right = input.right;
    let span = input.key.span();
    let message = expand_l10n_expr(L10nInput { key: input.key });
    quote_spanned! {span=>
        ::std::debug_assert_eq!(#left, #right, "{}", #message);
    }
}

pub(crate) fn expand_l10n_debug_assert_ne_stmt(
    input: L10nAssertNeInput,
) -> proc_macro2::TokenStream {
    let left = input.left;
    let right = input.right;
    let span = input.key.span();
    let message = expand_l10n_expr(L10nInput { key: input.key });
    quote_spanned! {span=>
        ::std::debug_assert_ne!(#left, #right, "{}", #message);
    }
}

pub(crate) fn expand_f16n_expr(input: F16nInput) -> proc_macro2::TokenStream {
    let args = input.args;
    expand_f16n_with(input.key, &args, |lang, translation, span, args| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => format!(#translation, #(#args),*)
        }
    })
}

pub(crate) fn expand_f16n_args_expr(input: F16nInput) -> proc_macro2::TokenStream {
    expand_f16n_expr(input)
}

pub(crate) fn expand_f16n_print_stmt(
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

pub(crate) fn expand_f16n_write_stmt(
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

pub(crate) fn expand_f16n_panic_stmt(input: F16nInput) -> proc_macro2::TokenStream {
    let args = input.args;
    expand_f16n_with(input.key, &args, |lang, translation, span, args| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => ::std::panic!(#translation, #(#args),*)
        }
    })
}

pub(crate) fn expand_f16n_assert_stmt(input: F16nAssertInput) -> proc_macro2::TokenStream {
    let cond = input.cond;
    let args = input.args;
    expand_f16n_with(input.key, &args, move |lang, translation, span, args| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => { ::std::assert!(#cond, #translation, #(#args),*); }
        }
    })
}

pub(crate) fn expand_f16n_assert_eq_stmt(input: F16nAssertEqInput) -> proc_macro2::TokenStream {
    let left = input.left;
    let right = input.right;
    let args = input.args;
    expand_f16n_with(input.key, &args, move |lang, translation, span, args| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => { ::std::assert_eq!(#left, #right, #translation, #(#args),*); }
        }
    })
}

pub(crate) fn expand_f16n_assert_ne_stmt(input: F16nAssertNeInput) -> proc_macro2::TokenStream {
    let left = input.left;
    let right = input.right;
    let args = input.args;
    expand_f16n_with(input.key, &args, move |lang, translation, span, args| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => { ::std::assert_ne!(#left, #right, #translation, #(#args),*); }
        }
    })
}

pub(crate) fn expand_f16n_debug_assert_stmt(input: F16nAssertInput) -> proc_macro2::TokenStream {
    let cond = input.cond;
    let args = input.args;
    expand_f16n_with(input.key, &args, move |lang, translation, span, args| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => { ::std::debug_assert!(#cond, #translation, #(#args),*); }
        }
    })
}

pub(crate) fn expand_f16n_debug_assert_eq_stmt(
    input: F16nAssertEqInput,
) -> proc_macro2::TokenStream {
    let left = input.left;
    let right = input.right;
    let args = input.args;
    expand_f16n_with(input.key, &args, move |lang, translation, span, args| {
        quote_spanned! {span=>
            crate::__StaticL10nLang::#lang => { ::std::debug_assert_eq!(#left, #right, #translation, #(#args),*); }
        }
    })
}

pub(crate) fn expand_f16n_debug_assert_ne_stmt(
    input: F16nAssertNeInput,
) -> proc_macro2::TokenStream {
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
