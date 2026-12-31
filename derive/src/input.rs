//! Macro input parsing: message paths and per-macro argument structs.

use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Expr, Ident, LitStr, Token};

pub struct KeyPath {
    pub namespaces: Vec<String>,
    pub lit: LitStr,
}

impl KeyPath {
    pub fn base_value(&self) -> String {
        self.lit.value()
    }

    pub fn path(&self) -> Vec<String> {
        let mut path = self.namespaces.clone();
        path.push(self.lit.value());
        path
    }

    pub fn span(&self) -> proc_macro2::Span {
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

pub struct LangInput<T> {
    pub lang: Expr,
    pub rest: T,
}

pub struct L10nInput {
    pub key: KeyPath,
}

pub struct F16nInput {
    pub key: KeyPath,
    pub args: Punctuated<Expr, Token![,]>,
}

pub struct WriteL10nInput {
    pub target: Expr,
    pub key: KeyPath,
}

pub struct WriteF16nInput {
    pub target: Expr,
    pub key: KeyPath,
    pub args: Punctuated<Expr, Token![,]>,
}

pub struct L10nAssertInput {
    pub cond: Expr,
    pub key: KeyPath,
}

pub struct L10nAssertCmpInput {
    pub left: Expr,
    pub right: Expr,
    pub key: KeyPath,
}

pub struct F16nAssertInput {
    pub cond: Expr,
    pub key: KeyPath,
    pub args: Punctuated<Expr, Token![,]>,
}

pub struct F16nAssertCmpInput {
    pub left: Expr,
    pub right: Expr,
    pub key: KeyPath,
    pub args: Punctuated<Expr, Token![,]>,
}

impl<T: Parse> Parse for LangInput<T> {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let lang: Expr = input.parse()?;
        input.parse::<Token![,]>()?;
        let rest: T = input.parse()?;
        Ok(LangInput { lang, rest })
    }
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

impl Parse for L10nAssertCmpInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let left: Expr = input.parse()?;
        input.parse::<Token![,]>()?;
        let right: Expr = input.parse()?;
        input.parse::<Token![,]>()?;
        let key: KeyPath = input.parse()?;
        Ok(L10nAssertCmpInput { left, right, key })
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

impl Parse for F16nAssertCmpInput {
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
        Ok(F16nAssertCmpInput {
            left,
            right,
            key,
            args,
        })
    }
}
