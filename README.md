# rust-static-l10n

Static localization for Rust using procedural macros.

`static-l10n` loads translations at compile time and generates match-based
lookups, so missing translations fail the build rather than at runtime
(languages with a `fallback` chain fall back instead).

## Workspace Layout

- `derive/`: proc-macro crate that provides all macros.
- `test/`: example crate used for manual/testing.

## Quick Start

Add metadata in your crate's `Cargo.toml`:

```toml
[package.metadata.static-l10n]
path = "i18n"
base = "en"
langs = ["en", { name = "zh", fallback = "en" }, { name = "ja-jp", aliases = ["ja"], fallback = "en" }]
```

A language table can declare `aliases = [...]`; aliases are accepted by
`lang!`, `try_lang!`, the `_in` macros, TOML translation keys, `base`, and
`fallback`, and resolve to the canonical language name.

Put translations under the `path` directory (TOML). A message is addressed by
a path whose final segment is the base-language text, optionally preceded by
namespace segments:

```toml
["Hello, world!"]
zh = "你好，世界！"

[greeting."Hello, world!"]
zh = "问候：你好，世界！"

[greeting."Hello, {}!"]
zh = "问候：你好，{}！"
```

Then use the macros in your crate:

```rust
static_l10n::main!();

static_l10n::lang!("zh");
let msg = static_l10n::l10n!("Hello, world!");
let greeting = static_l10n::l10n!(greeting."Hello, world!");
let formatted = static_l10n::f16n!(greeting."Hello, {}!", "Rust");
```

The base language's text is the string literal in the macro call, so it does
not need to (and must not) be defined in the TOML files. Namespaced paths keep
the base text in the TOML key as well, so grepping the text finds both the code
and the translation entry. Changing the base text changes the lookup path and
fails the build until the TOML key is renamed, which prevents stale
translations from silently applying to changed copy.

## Message Paths

- `l10n!("Hello, world!")` looks up the single-segment path `["Hello, world!"]`.
- `l10n!(greeting."Hello, world!")` looks up `["greeting", "Hello, world!"]`.
- Namespaces can be nested and may use keywords: `ui.button."Open"`,
  `type."Kind"`.
- The TOML table path mirrors the macro path exactly, so
  `l10n!(greeting."Hello, world!")` reads `[greeting."Hello, world!"]`.
- Languages with a `fallback` chain use the next language when a translation
  is missing, ending at the base-language literal. Languages without a usable
  translation fail at compile time with the missing language list and the
  translation directory.
- A namespaced path that does not exist in any translation file is a compile
  error, which catches typos in the namespace.

## no_std

Generated code uses `core` instead of `std`, so the macros work in `#![no_std]`
crates. By default `main!()` does not import `alloc` and `f16n!` uses
`::std::format!`; set `import_alloc = true` in `[package.metadata.static-l10n]`
to have `main!()` emit `extern crate alloc as __static_l10n_alloc;` and make the
formatted macros use it. The `print`/`eprint` macros require `std` by default;
they can be redirected to custom macros with `print_macro`, `println_macro`,
`eprint_macro`, and `eprintln_macro` in `[package.metadata.static-l10n]`. The
language state uses `core::sync::atomic::AtomicU8`, so the target must support
8-bit atomics.

## Rebuild on Translation Changes

`static_l10n::main!()` expands `include_str!` for every `.toml` translation
file, so editing an existing file triggers a rebuild automatically. New files
are not picked up unless you rebuild or add a `build.rs` that watches the
directory.

## Docs

- Macro reference and detailed usage: `derive/README.md`

## Development

Run tests in the example crate:

```bash
cargo test -p static-l10n-test
```

## License

See `LICENSE`.
