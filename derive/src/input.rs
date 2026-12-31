//! Macro input parsing: message paths and per-macro argument structs.

use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Expr, Ident, LitStr, Token};

pub(crate) struct KeyPath {
    pub(crate) namespaces: Vec<String>,
    pub(crate) lit: LitStr,
}

impl KeyPath {
    pub(crate) fn base_value(&self) -> String {
        self.lit.value()
    }

    pub(crate) fn path(&self) -> Vec<String> {
        let mut path = self.namespaces.clone();
        path.push(self.lit.value());
        path
    }

    pub(crate) fn span(&self) -> proc_macro2::Span {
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

pub(crate) struct L10nInput {
    pub(crate) key: KeyPath,
}

pub(crate) struct F16nInput {
    pub(crate) key: KeyPath,
    pub(crate) args: Punctuated<Expr, Token![,]>,
}

pub(crate) struct WriteL10nInput {
    pub(crate) target: Expr,
    pub(crate) key: KeyPath,
}

pub(crate) struct WriteF16nInput {
    pub(crate) target: Expr,
    pub(crate) key: KeyPath,
    pub(crate) args: Punctuated<Expr, Token![,]>,
}

pub(crate) struct L10nAssertInput {
    pub(crate) cond: Expr,
    pub(crate) key: KeyPath,
}

pub(crate) struct L10nAssertEqInput {
    pub(crate) left: Expr,
    pub(crate) right: Expr,
    pub(crate) key: KeyPath,
}

pub(crate) struct L10nAssertNeInput {
    pub(crate) left: Expr,
    pub(crate) right: Expr,
    pub(crate) key: KeyPath,
}

pub(crate) struct F16nAssertInput {
    pub(crate) cond: Expr,
    pub(crate) key: KeyPath,
    pub(crate) args: Punctuated<Expr, Token![,]>,
}

pub(crate) struct F16nAssertEqInput {
    pub(crate) left: Expr,
    pub(crate) right: Expr,
    pub(crate) key: KeyPath,
    pub(crate) args: Punctuated<Expr, Token![,]>,
}

pub(crate) struct F16nAssertNeInput {
    pub(crate) left: Expr,
    pub(crate) right: Expr,
    pub(crate) key: KeyPath,
    pub(crate) args: Punctuated<Expr, Token![,]>,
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
