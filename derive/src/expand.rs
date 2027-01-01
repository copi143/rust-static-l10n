//! Token generation for message macros and the generated language enum.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use std::sync::LazyLock;
use syn::punctuated::Punctuated;
use syn::{Expr, Ident, LitStr, Token};

use crate::config::{config, lang_variant};
use crate::input::{
    F16nAssertCmpInput, F16nAssertInput, F16nInput, KeyPath, L10nAssertCmpInput, L10nAssertInput,
    L10nInput, WriteF16nInput, WriteL10nInput,
};
use crate::translations::resolve_translations;

pub const ENUMCLASSNAME: LazyLock<TokenStream> = LazyLock::new(|| quote! { __StaticL10nLang });
pub const ENUMCLASSPATH: LazyLock<TokenStream> = LazyLock::new(|| {
    let name = &*ENUMCLASSNAME;
    quote! { crate::#name }
});
pub const STATICNAME: LazyLock<TokenStream> = LazyLock::new(|| quote! { __STATIC_L10N_LANG__ });
pub const STATICPATH: LazyLock<TokenStream> = LazyLock::new(|| {
    let name = &*STATICNAME;
    quote! { crate::#name }
});

pub fn generate_lang_enum() -> TokenStream {
    let name = &*ENUMCLASSNAME;
    let langs = &config().langs;
    let enum_variants: Vec<_> = langs
        .iter()
        .enumerate()
        .map(|(index, lang_config)| {
            let ident = lang_variant(&lang_config.name, proc_macro2::Span::call_site());
            let index = index as u8;
            quote! { #ident = #index }
        })
        .collect();
    let from_u8_arms: Vec<_> = langs
        .iter()
        .enumerate()
        .map(|(index, lang_config)| {
            let ident = lang_variant(&lang_config.name, proc_macro2::Span::call_site());
            let index = index as u8;
            quote! { #index => Self::#ident }
        })
        .collect();
    let as_str_arms: Vec<_> = langs
        .iter()
        .map(|lang_config| {
            let ident = lang_variant(&lang_config.name, proc_macro2::Span::call_site());
            let lang_name = &lang_config.name;
            quote! { Self::#ident => #lang_name }
        })
        .collect();
    quote! {
        #[repr(u8)]
        #[allow(non_camel_case_types)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        enum #name {
            #(#enum_variants,)*
        }

        impl #name {
            #[inline]
            #[allow(dead_code)]
            fn from_u8(value: u8) -> Self {
                match value {
                    #(#from_u8_arms,)*
                    _ => ::core::unreachable!("invalid language discriminant"),
                }
            }

            #[inline]
            #[allow(dead_code)]
            fn as_str(self) -> &'static str {
                match self {
                    #(#as_str_arms,)*
                }
            }
        }
    }
}

pub fn generate_try_from_impl() -> TokenStream {
    let name = &*ENUMCLASSNAME;
    let mut try_from_arms = Vec::new();
    for lang_config in &config().langs {
        let ident = lang_variant(&lang_config.name, proc_macro2::Span::call_site());
        let lang_name = &lang_config.name;
        try_from_arms.push(quote! { #lang_name => ::core::result::Result::Ok(Self::#ident) });
        for alias in &lang_config.aliases {
            try_from_arms.push(quote! { #alias => ::core::result::Result::Ok(Self::#ident) });
        }
    }
    quote! {
        impl ::core::convert::TryFrom<&str> for #name {
            type Error = &'static str;

            fn try_from(value: &str) -> ::core::result::Result<Self, Self::Error> {
                match value {
                    #(#try_from_arms,)*
                    _ => ::core::result::Result::Err("unsupported language"),
                }
            }
        }
    }
}

pub fn generate_static_field(default_variant: Ident) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let static_ = &*STATICNAME;
    quote! {
        static #static_: ::core::sync::atomic::AtomicU8 = ::core::sync::atomic::AtomicU8::new(#path::#default_variant as u8);
    }
}

fn expand_l10n_arms(
    key: KeyPath,
    make_arm: impl FnMut(&Ident, &str) -> TokenStream,
) -> Result<Vec<TokenStream>, TokenStream> {
    if let Some(err) = ensure_nonempty_lit(&key.lit, "l10n key") {
        return Err(err);
    }
    let span = key.span();
    let base_value = key.base_value();
    let path = key.path();
    build_l10n_arms(&path, &base_value, make_arm)
        .map_err(|message| compile_error_at(span, &message))
}

fn expand_f16n_arms(
    key: KeyPath,
    args: &Punctuated<Expr, Token![,]>,
    make_arm: impl FnMut(&Ident, &LitStr, &[&Expr]) -> TokenStream,
) -> Result<Vec<TokenStream>, TokenStream> {
    if let Some(err) = ensure_nonempty_lit(&key.lit, "f16n format string") {
        return Err(err);
    }
    let span = key.span();
    let base_value = key.base_value();
    let path = key.path();
    build_f16n_arms(&path, &base_value, span, args, make_arm)
        .map_err(|message| compile_error_at(span, &message))
}

fn expand_l10n_with(
    key: KeyPath,
    lang: Option<Expr>,
    make_arm: impl FnMut(&Ident, &str) -> TokenStream,
) -> TokenStream {
    match expand_l10n_arms(key, make_arm) {
        Ok(arms) => expand_match_expr(arms, lang),
        Err(err) => err,
    }
}

fn expand_l10n_panic_with(
    key: KeyPath,
    lang: Expr,
    make_arm: impl FnMut(&Ident, &str) -> TokenStream,
) -> TokenStream {
    match expand_l10n_arms(key, make_arm) {
        Ok(arms) => expand_panic_match_expr(arms, lang),
        Err(err) => err,
    }
}

fn expand_f16n_with(
    key: KeyPath,
    lang: Option<Expr>,
    args: &Punctuated<Expr, Token![,]>,
    make_arm: impl FnMut(&Ident, &LitStr, &[&Expr]) -> TokenStream,
) -> TokenStream {
    match expand_f16n_arms(key, args, make_arm) {
        Ok(arms) => expand_match_expr(arms, lang),
        Err(err) => err,
    }
}

fn expand_f16n_panic_with(
    key: KeyPath,
    lang: Expr,
    args: &Punctuated<Expr, Token![,]>,
    make_arm: impl FnMut(&Ident, &LitStr, &[&Expr]) -> TokenStream,
) -> TokenStream {
    match expand_f16n_arms(key, args, make_arm) {
        Ok(arms) => expand_panic_match_expr(arms, lang),
        Err(err) => err,
    }
}

pub fn expand_l10n_expr(input: L10nInput, lang: Option<Expr>) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    expand_l10n_with(input.key, lang, |lang_ident, translation| {
        quote! {
            #path::#lang_ident => #translation
        }
    })
}

pub fn expand_l10n_args_expr(input: L10nInput, lang: Option<Expr>) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    expand_l10n_with(input.key, lang, |lang_ident, translation| {
        quote! {
            #path::#lang_ident => ::core::format_args!(#translation)
        }
    })
}

pub fn expand_l10n_print_stmt(
    input: L10nInput,
    printer: TokenStream,
    lang: Option<Expr>,
) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    expand_l10n_with(input.key, lang, move |lang_ident, translation| {
        quote! {
            #path::#lang_ident => { #printer(#translation); }
        }
    })
}

pub fn expand_l10n_write_stmt(
    input: WriteL10nInput,
    writer: TokenStream,
    lang: Option<Expr>,
) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let target = input.target;
    expand_l10n_with(input.key, lang, move |lang_ident, translation| {
        quote! {
            #path::#lang_ident => { let _ = #writer(#target, #translation); }
        }
    })
}

pub fn expand_l10n_panic_stmt(input: L10nInput, lang: Option<Expr>) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    match lang {
        None => expand_l10n_with(input.key, None, |lang_ident, translation| {
            quote! {
                #path::#lang_ident => ::core::panic!(#translation)
            }
        }),
        Some(lang) => expand_l10n_panic_with(input.key, lang, |lang_ident, translation| {
            quote! {
                #path::#lang_ident => ::core::panic!(#translation)
            }
        }),
    }
}

pub fn expand_l10n_assert_stmt(input: L10nAssertInput, lang: Option<Expr>) -> TokenStream {
    let cond = input.cond;
    match lang {
        None => {
            let message = expand_l10n_expr(L10nInput { key: input.key }, None);
            quote! {
                ::core::assert!(#cond, "{}", #message);
            }
        }
        Some(lang) => {
            let path = &*ENUMCLASSPATH;
            expand_l10n_with(input.key, Some(lang), move |lang_ident, translation| {
                quote! {
                    #path::#lang_ident => { ::core::assert!(#cond, "{}", #translation); }
                }
            })
        }
    }
}

pub fn expand_l10n_assert_cmp_stmt(
    input: L10nAssertCmpInput,
    assert_macro: TokenStream,
    lang: Option<Expr>,
) -> TokenStream {
    let left = input.left;
    let right = input.right;
    match lang {
        None => {
            let message = expand_l10n_expr(L10nInput { key: input.key }, None);
            quote! {
                #assert_macro(#left, #right, "{}", #message);
            }
        }
        Some(lang) => {
            let path = &*ENUMCLASSPATH;
            expand_l10n_with(input.key, Some(lang), move |lang_ident, translation| {
                quote! {
                    #path::#lang_ident => { #assert_macro(#left, #right, "{}", #translation); }
                }
            })
        }
    }
}

pub fn expand_l10n_debug_assert_stmt(input: L10nAssertInput, lang: Option<Expr>) -> TokenStream {
    let cond = input.cond;
    match lang {
        None => {
            let message = expand_l10n_expr(L10nInput { key: input.key }, None);
            quote! {
                ::core::debug_assert!(#cond, "{}", #message);
            }
        }
        Some(lang) => {
            let path = &*ENUMCLASSPATH;
            expand_l10n_with(input.key, Some(lang), move |lang_ident, translation| {
                quote! {
                    #path::#lang_ident => { ::core::debug_assert!(#cond, "{}", #translation); }
                }
            })
        }
    }
}

pub fn expand_f16n_expr(input: F16nInput, lang: Option<Expr>) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let args = input.args;
    let format_macro = if config().import_alloc {
        quote! { ::__static_l10n_alloc::format! }
    } else {
        quote! { ::std::format! }
    };
    expand_f16n_with(input.key, lang, &args, |lang_ident, translation, args| {
        quote! {
            #path::#lang_ident => #format_macro(#translation, #(#args),*)
        }
    })
}

pub fn expand_f16n_args_expr(input: F16nInput, lang: Option<Expr>) -> TokenStream {
    expand_f16n_expr(input, lang)
}

pub fn expand_f16n_print_stmt(
    input: F16nInput,
    printer: TokenStream,
    lang: Option<Expr>,
) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let args = input.args;
    expand_f16n_with(
        input.key,
        lang,
        &args,
        move |lang_ident, translation, args| {
            quote! {
                #path::#lang_ident => { #printer(#translation, #(#args),*); }
            }
        },
    )
}

pub fn expand_f16n_write_stmt(
    input: WriteF16nInput,
    writer: TokenStream,
    lang: Option<Expr>,
) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let target = input.target;
    let args = input.args;
    expand_f16n_with(
        input.key,
        lang,
        &args,
        move |lang_ident, translation, args| {
            quote! {
                #path::#lang_ident => { let _ = #writer(#target, #translation, #(#args),*); }
            }
        },
    )
}

pub fn expand_f16n_panic_stmt(input: F16nInput, lang: Option<Expr>) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let args = input.args;
    match lang {
        None => expand_f16n_with(input.key, None, &args, |lang_ident, translation, args| {
            quote! {
                #path::#lang_ident => ::core::panic!(#translation, #(#args),*)
            }
        }),
        Some(lang) => {
            expand_f16n_panic_with(input.key, lang, &args, |lang_ident, translation, args| {
                quote! {
                    #path::#lang_ident => ::core::panic!(#translation, #(#args),*)
                }
            })
        }
    }
}

pub fn expand_f16n_assert_stmt(input: F16nAssertInput, lang: Option<Expr>) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let cond = input.cond;
    let args = input.args;
    expand_f16n_with(
        input.key,
        lang,
        &args,
        move |lang_ident, translation, args| {
            quote! {
                #path::#lang_ident => { ::core::assert!(#cond, #translation, #(#args),*); }
            }
        },
    )
}

pub fn expand_f16n_assert_cmp_stmt(
    input: F16nAssertCmpInput,
    assert_macro: TokenStream,
    lang: Option<Expr>,
) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let left = input.left;
    let right = input.right;
    let args = input.args;
    expand_f16n_with(
        input.key,
        lang,
        &args,
        move |lang_ident, translation, args| {
            quote! {
                #path::#lang_ident => { #assert_macro(#left, #right, #translation, #(#args),*); }
            }
        },
    )
}

pub fn expand_f16n_debug_assert_stmt(input: F16nAssertInput, lang: Option<Expr>) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let cond = input.cond;
    let args = input.args;
    expand_f16n_with(
        input.key,
        lang,
        &args,
        move |lang_ident, translation, args| {
            quote! {
                #path::#lang_ident => { ::core::debug_assert!(#cond, #translation, #(#args),*); }
            }
        },
    )
}

fn expand_match_expr(arms: Vec<TokenStream>, lang: Option<Expr>) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    match lang {
        None => expand_global_match(arms),
        Some(lang) => {
            quote! {
                {
                    let lang_value = &(#lang);
                    let lang_name: &str = ::core::convert::AsRef::<str>::as_ref(lang_value);
                    match <#path as ::core::convert::TryFrom<&str>>::try_from(lang_name) {
                        ::core::result::Result::Ok(lang) => ::core::result::Result::Ok(match lang {
                            #(#arms,)*
                        }),
                        ::core::result::Result::Err(err) => ::core::result::Result::Err(err),
                    }
                }
            }
        }
    }
}

fn expand_panic_match_expr(arms: Vec<TokenStream>, lang: Expr) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    quote! {
        {
            let lang_value = &(#lang);
            let lang_name: &str = ::core::convert::AsRef::<str>::as_ref(lang_value);
            match <#path as ::core::convert::TryFrom<&str>>::try_from(lang_name) {
                ::core::result::Result::Ok(lang) => match lang {
                    #(#arms,)*
                },
                ::core::result::Result::Err(err) => ::core::result::Result::Err::<(), &'static str>(err),
            }
        }
    }
}

fn expand_global_match(arms: Vec<TokenStream>) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let static_ = &*STATICPATH;
    quote! {
        match #path::from_u8(#static_.load(::core::sync::atomic::Ordering::Relaxed)) {
            #(#arms,)*
        }
    }
}

fn build_l10n_arms(
    path: &[String],
    base_value: &str,
    mut make_arm: impl FnMut(&Ident, &str) -> TokenStream,
) -> Result<Vec<TokenStream>, String> {
    let translations = resolve_translations(path, base_value)?;
    Ok(translations
        .into_iter()
        .map(|(lang, translation)| {
            let ident = lang_variant(&lang, proc_macro2::Span::call_site());
            make_arm(&ident, &translation)
        })
        .collect())
}

fn build_f16n_arms(
    path: &[String],
    base_value: &str,
    span: proc_macro2::Span,
    args: &Punctuated<Expr, Token![,]>,
    mut make_arm: impl FnMut(&Ident, &LitStr, &[&Expr]) -> TokenStream,
) -> Result<Vec<TokenStream>, String> {
    let translations = resolve_translations(path, base_value)?;
    let args_vec: Vec<_> = args.iter().collect();
    let base = &config().base;
    Ok(translations
        .into_iter()
        .map(|(lang, translation)| {
            let ident = lang_variant(&lang, proc_macro2::Span::call_site());
            let lit_span = if &lang == base {
                span
            } else {
                proc_macro2::Span::call_site()
            };
            let translation = LitStr::new(&translation, lit_span);
            make_arm(&ident, &translation, &args_vec)
        })
        .collect())
}

fn compile_error_at(span: proc_macro2::Span, message: &str) -> TokenStream {
    quote_spanned! {span=>
        compile_error!(#message)
    }
}

/// 保证字符串字面量不为空，否则返回编译错误的 TokenStream
fn ensure_nonempty_lit(lit: &LitStr, what: &str) -> Option<TokenStream> {
    if lit.value().is_empty() {
        let msg = format!("{} must not be empty", what);
        return Some(compile_error_at(lit.span(), &msg));
    }
    None
}
