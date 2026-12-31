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
                    _ => ::std::unreachable!("invalid language discriminant"),
                }
            }
        }
    }
}

pub fn generate_try_from_impl() -> TokenStream {
    let name = &*ENUMCLASSNAME;
    let try_from_arms: Vec<_> = config()
        .langs
        .iter()
        .map(|lang_config| {
            let name = &lang_config.name;
            let ident = lang_variant(&lang_config.name, proc_macro2::Span::call_site());
            quote! { #name => ::std::result::Result::Ok(Self::#ident) }
        })
        .collect();
    quote! {
        impl ::std::convert::TryFrom<&str> for #name {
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

pub fn generate_static_field(default_variant: Ident) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let static_ = &*STATICNAME;
    quote! {
        static #static_: ::std::sync::atomic::AtomicU8 = ::std::sync::atomic::AtomicU8::new(#path::#default_variant as u8);
    }
}

fn expand_l10n_with(
    key: KeyPath,
    make_arm: impl FnMut(&Ident, &str) -> TokenStream,
) -> TokenStream {
    if let Some(err) = ensure_nonempty_lit(&key.lit, "l10n key") {
        return err;
    }
    let span = key.span();
    let base_value = key.base_value();
    let path = key.path();
    match build_l10n_arms(&path, &base_value, make_arm) {
        Ok(translations) => expand_match_expr(translations),
        Err(message) => compile_error_at(span, &message),
    }
}

fn expand_f16n_with(
    key: KeyPath,
    args: &Punctuated<Expr, Token![,]>,
    make_arm: impl FnMut(&Ident, &LitStr, &[&Expr]) -> TokenStream,
) -> TokenStream {
    if let Some(err) = ensure_nonempty_lit(&key.lit, "f16n format string") {
        return err;
    }
    let span = key.span();
    let base_value = key.base_value();
    let path = key.path();
    match build_f16n_arms(&path, &base_value, span, args, make_arm) {
        Ok(translations) => expand_match_expr(translations),
        Err(message) => compile_error_at(span, &message),
    }
}

pub fn expand_l10n_expr(input: L10nInput) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    expand_l10n_with(input.key, |lang, translation| {
        quote! {
            #path::#lang => #translation
        }
    })
}

pub fn expand_l10n_args_expr(input: L10nInput) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    expand_l10n_with(input.key, |lang, translation| {
        quote! {
            #path::#lang => ::std::format_args!(#translation)
        }
    })
}

pub fn expand_l10n_print_stmt(input: L10nInput, printer: TokenStream) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    expand_l10n_with(input.key, move |lang, translation| {
        quote! {
            #path::#lang => { #printer(#translation); }
        }
    })
}

pub fn expand_l10n_write_stmt(input: WriteL10nInput, writer: TokenStream) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let target = input.target;
    expand_l10n_with(input.key, move |lang, translation| {
        quote! {
            #path::#lang => { let _ = #writer(#target, #translation); }
        }
    })
}

pub fn expand_l10n_panic_stmt(input: L10nInput) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    expand_l10n_with(input.key, |lang, translation| {
        quote! {
            #path::#lang => ::std::panic!(#translation)
        }
    })
}

pub fn expand_l10n_assert_stmt(input: L10nAssertInput) -> TokenStream {
    let cond = input.cond;
    let message = expand_l10n_expr(L10nInput { key: input.key });
    quote! {
        ::std::assert!(#cond, "{}", #message);
    }
}

pub fn expand_l10n_assert_cmp_stmt(
    input: L10nAssertCmpInput,
    assert_macro: TokenStream,
) -> TokenStream {
    let left = input.left;
    let right = input.right;
    let message = expand_l10n_expr(L10nInput { key: input.key });
    quote! {
        #assert_macro(#left, #right, "{}", #message);
    }
}

pub fn expand_l10n_debug_assert_stmt(input: L10nAssertInput) -> TokenStream {
    let cond = input.cond;
    let message = expand_l10n_expr(L10nInput { key: input.key });
    quote! {
        ::std::debug_assert!(#cond, "{}", #message);
    }
}

pub fn expand_f16n_expr(input: F16nInput) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let args = input.args;
    expand_f16n_with(input.key, &args, |lang, translation, args| {
        quote! {
            #path::#lang => format!(#translation, #(#args),*)
        }
    })
}

pub fn expand_f16n_args_expr(input: F16nInput) -> TokenStream {
    expand_f16n_expr(input)
}

pub fn expand_f16n_print_stmt(input: F16nInput, printer: TokenStream) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let args = input.args;
    expand_f16n_with(input.key, &args, move |lang, translation, args| {
        quote! {
            #path::#lang => { #printer(#translation, #(#args),*); }
        }
    })
}

pub fn expand_f16n_write_stmt(input: WriteF16nInput, writer: TokenStream) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let target = input.target;
    let args = input.args;
    expand_f16n_with(input.key, &args, move |lang, translation, args| {
        quote! {
            #path::#lang => { let _ = #writer(#target, #translation, #(#args),*); }
        }
    })
}

pub fn expand_f16n_panic_stmt(input: F16nInput) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let args = input.args;
    expand_f16n_with(input.key, &args, |lang, translation, args| {
        quote! {
            #path::#lang => ::std::panic!(#translation, #(#args),*)
        }
    })
}

pub fn expand_f16n_assert_stmt(input: F16nAssertInput) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let cond = input.cond;
    let args = input.args;
    expand_f16n_with(input.key, &args, move |lang, translation, args| {
        quote! {
            #path::#lang => { ::std::assert!(#cond, #translation, #(#args),*); }
        }
    })
}

pub fn expand_f16n_assert_cmp_stmt(
    input: F16nAssertCmpInput,
    assert_macro: TokenStream,
) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let left = input.left;
    let right = input.right;
    let args = input.args;
    expand_f16n_with(input.key, &args, move |lang, translation, args| {
        quote! {
            #path::#lang => { #assert_macro(#left, #right, #translation, #(#args),*); }
        }
    })
}

pub fn expand_f16n_debug_assert_stmt(input: F16nAssertInput) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let cond = input.cond;
    let args = input.args;
    expand_f16n_with(input.key, &args, move |lang, translation, args| {
        quote! {
            #path::#lang => { ::std::debug_assert!(#cond, #translation, #(#args),*); }
        }
    })
}

fn expand_match_expr(translations: Vec<TokenStream>) -> TokenStream {
    let path = &*ENUMCLASSPATH;
    let static_ = &*STATICPATH;
    quote! {
        match #path::from_u8(#static_.load(::std::sync::atomic::Ordering::Relaxed)) {
            #(#translations,)*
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
