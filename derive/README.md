# static-l10n

Procedural macros for `static-l10n`.

## Macros

- `main!()` initializes the language state with the default (`base`) language.
- `lang!("xx")` switches the current language. The name must be listed in `langs`.
- `try_lang!(expr)` switches the current language from a runtime string, returning `Result<(), &'static str>` and leaving the current language unchanged on error.
- `current_lang!()` returns the current language name as a canonical `&'static str`.
- `l10n!("text")` / `l10n!(namespace."text")` returns a localized string.
- `f16n!("fmt: {}", arg)` / `f16n!(namespace."fmt: {}", arg)` returns a localized formatted string.
- `l10n_print!("text")` prints a localized string.
- `l10n_println!("text")` prints a localized string with newline.
- `l10n_eprint!("text")` prints a localized string to stderr.
- `l10n_eprintln!("text")` prints a localized string to stderr with newline.
- `l10n_write!(writer, "text")` writes a localized string to a writer.
- `l10n_writeln!(writer, "text")` writes a localized string to a writer with newline.
- `l10n_panic!("text")` panics with a localized string.
- `l10n_args!("text")` returns `core::fmt::Arguments` (also available as `std::fmt::Arguments`) for formatting APIs.
- `l10n_assert!(cond, "text")` asserts a condition with a localized message.
- `l10n_assert_eq!(left, right, "text")` asserts equality with a localized message.
- `l10n_assert_ne!(left, right, "text")` asserts inequality with a localized message.
- `l10n_debug_assert!(cond, "text")` debug-asserts a condition with a localized message.
- `l10n_debug_assert_eq!(left, right, "text")` debug-asserts equality with a localized message.
- `l10n_debug_assert_ne!(left, right, "text")` debug-asserts inequality with a localized message.
- `f16n_print!("fmt: {}", arg)` prints a localized formatted string.
- `f16n_println!("fmt: {}", arg)` prints a localized formatted string with newline.
- `f16n_eprint!("fmt: {}", arg)` prints a localized formatted string to stderr.
- `f16n_eprintln!("fmt: {}", arg)` prints a localized formatted string to stderr with newline.
- `f16n_write!(writer, "fmt: {}", arg)` writes a localized formatted string to a writer.
- `f16n_writeln!(writer, "fmt: {}", arg)` writes a localized formatted string to a writer with newline.
- `f16n_panic!("fmt: {}", arg)` panics with a localized formatted string.
- `f16n_args!("fmt: {}", arg)` returns a localized formatted `String` (kept for symmetry with `l10n_args!`).
- `f16n_assert!(cond, "fmt: {}", arg)` asserts a condition with a localized formatted message.
- `f16n_assert_eq!(left, right, "fmt: {}", arg)` asserts equality with a localized formatted message.
- `f16n_assert_ne!(left, right, "fmt: {}", arg)` asserts inequality with a localized formatted message.
- `f16n_debug_assert!(cond, "fmt: {}", arg)` debug-asserts a condition with a localized formatted message.
- `f16n_debug_assert_eq!(left, right, "fmt: {}", arg)` debug-asserts equality with a localized formatted message.
- `f16n_debug_assert_ne!(left, right, "fmt: {}", arg)` debug-asserts inequality with a localized formatted message.
- `debug_print_metadata!()` prints resolved metadata and loaded translations at compile time.

All message macros accept the same message path syntax: a final string literal
containing the base-language text, optionally preceded by namespace segments,
for example `l10n!(greeting."Hello, world!")` or
`f16n!(ui.button."Open {}.", 3)`.

Every message macro also has an `_in` variant that takes the language as its
first argument instead of using the current language, for example
`l10n_in!(lang, "text")` or `f16n_in!(lang, "fmt: {}", arg)`. See
[Explicit Language Variants](#explicit-language-variants).

## Usage

Add metadata to your crate `Cargo.toml` (this is read at compile time):

```toml
[package.metadata.static-l10n]
path = "i18n"
base = "en"
langs = ["en", { name = "zh", fallback = "en" }, { name = "ja-jp", aliases = ["ja"], fallback = "en" }]
# import_alloc = true # emit `extern crate alloc as __static_l10n_alloc;` for no_std formatted macros
# print_macro = "my_print" # defaults to `::std::print`
# println_macro = "my_println" # defaults to `::std::println`
# eprint_macro = "my_eprint" # defaults to `::std::eprint`
# eprintln_macro = "my_eprintln" # defaults to `::std::eprintln`
```

Create translation files under the `path` directory. Each file is TOML and can contain multiple message paths:

```toml
["Hello, world!"]
zh = "你好，世界！"

[greeting."Hello, world!"]
zh = "问候：你好，世界！"

[greeting."Hello, {}!"]
zh = "问候：你好，{}！"
```

The TOML table path mirrors the macro path: `[greeting."Hello, {}!"]` is looked
up by `l10n!(greeting."Hello, {}!")` and `f16n!(greeting."Hello, {}!", "Rust")`.
Namespaces can be nested (`[ui.button."Open"]`), and the base-language text is
taken from the string literal in the macro call, so it must not be defined in
TOML. You can split paths across multiple files and nested folders under `path`.
Duplicate translations for the same path and language cause a compile error.

Then use the macros in your crate:

```rust
static_l10n::main!();

static_l10n::lang!("zh");
let msg = static_l10n::l10n!("Hello, world!");
let greeting = static_l10n::l10n!(greeting."Hello, world!");
let formatted = static_l10n::f16n!(greeting."Hello, {}!", "Rust");
static_l10n::l10n_println!(greeting."Hello, world!");
```

## Language Aliases

A language table in `langs` can declare `aliases = ["ja"]` so the language can
also be referred to by another name, for example `ja-jp` with alias `ja`.
Aliases are accepted anywhere a language name is accepted:

- `lang!("ja")`, `try_lang!("ja")`, and the `_in` macros (`l10n_in!("ja", ...)`).
- TOML translation keys (`ja = "..."` is stored under the canonical `ja-jp`).
- `fallback = "ja"` and `base = "ja"` are resolved to the canonical name.

Translations are always stored under the canonical name, so defining both the
canonical name and an alias for the same message is reported as a duplicate
translation. Aliases must be non-empty and must not conflict with any other
language name or alias.

## Explicit Language Variants

Every message macro has an `_in` variant that takes the language as its first
argument instead of reading the current language. The language can be any
`AsRef<str>` expression (for example `&str` or `String`). These macros do not
modify the current language and return `Result<_, &'static str>`; an
unsupported language returns `Err("unsupported language")` without panicking.

```rust
static_l10n::l10n_in!("es", "Hello, world!"); // Result<&'static str, &'static str>
static_l10n::f16n_in!("es", "Hello, {}!", "Rust"); // Result<String, &'static str>
static_l10n::l10n_args_in!("es", "Hello, world!"); // Result<std::fmt::Arguments<'_>, &'static str>
static_l10n::f16n_args_in!("es", "Hello, {}!", "Rust"); // Result<String, &'static str>
static_l10n::l10n_println_in!("es", "Hello, world!"); // Result<(), &'static str>
static_l10n::l10n_write_in!("es", &mut buf, "Hello, world!"); // Result<(), &'static str>
static_l10n::l10n_assert_eq_in!("es", 2 + 2, 4, "Hello, world!"); // Result<(), &'static str>
```

The `_in` variants are: `l10n_in!`, `f16n_in!`, `l10n_args_in!`, `f16n_args_in!`,
`l10n_print_in!`, `l10n_println_in!`, `l10n_eprint_in!`, `l10n_eprintln_in!`,
`l10n_write_in!`, `l10n_writeln_in!`, `l10n_panic_in!`, `l10n_assert_in!`,
`l10n_assert_eq_in!`, `l10n_assert_ne_in!`, `l10n_debug_assert_in!`,
`l10n_debug_assert_eq_in!`, `l10n_debug_assert_ne_in!`, and the corresponding
`f16n_*_in!` variants.

For statement macros (`print`, `write`, `assert`, `panic`), an unsupported
language returns `Err` without performing the side effect. `l10n_panic_in!` and
`f16n_panic_in!` panic with the localized message when the language is valid and
return `Err` when it is not.

## Custom Print Macros

The `l10n_print*!`, `f16n_print*!`, `l10n_eprint*!`, and `f16n_eprint*!` macros
expand to `::std::print!`, `::std::println!`, `::std::eprint!`, and
`::std::eprintln!` by default. You can redirect them to custom macros with the
`print_macro`, `println_macro`, `eprint_macro`, and `eprintln_macro` metadata
options:

```toml
[package.metadata.static-l10n]
print_macro = "my_print"
println_macro = "my_println"
eprint_macro = "my_eprint"
eprintln_macro = "my_eprintln"
```

Each value is a macro path (with or without a trailing `!`), for example
`"my_print"`, `"crate::io::println"`, or `"defmt::println"`. The custom macro is
called with the same arguments as the standard macro: `my_println!("text")` for
`l10n_println!` and `my_println!("fmt {}", arg)` for `f16n_println!`. This is
useful for `#![no_std]` logging or routing output through a custom logger.

## no_std

The generated code uses `core` instead of `std`:

- `l10n!`, `l10n_args!`, `l10n_write!`/`l10n_writeln!`, `l10n_panic!`, `l10n_assert*!`, `lang!`, `try_lang!`, `current_lang!`, and all `_in!` variants work in `#![no_std]` crates.
- By default `main!()` does not import `alloc`, and `f16n!`/`f16n_args!` and the other `f16n_*` macros expand to `::std::format!`, so they require `std`. For `#![no_std]` crates that need the formatted macros, set `import_alloc = true` in `[package.metadata.static-l10n]`; `main!()` then emits `extern crate alloc as __static_l10n_alloc;` and the formatted macros use it. Adding your own `extern crate alloc;` is also fine.
- The `l10n_print*!`, `f16n_print*!`, `l10n_eprint*!`, and `f16n_eprint*!` macros write to stdout/stderr and require `std` by default; in `#![no_std]` crates, redirect them to custom macros with the `*_macro` options described in [Custom Print Macros](#custom-print-macros).
- The language state uses `core::sync::atomic::AtomicU8`, so the target must support 8-bit atomics (`target_has_atomic = "8"`).
- A `#![no_std]` crate still needs a panic handler (and a global allocator if it uses `alloc`) at link time, as usual.

## Message Paths and Fallback

- `"Hello, world!"` is a single-segment path; `greeting."Hello, world!"` adds a namespace; `ui.button."Open"` nests namespaces.
- Namespace segments are Rust identifiers (keywords are allowed, e.g. `type."Kind"`).
- Language names can have aliases declared with `aliases = [...]`; aliases work in `lang!`, `try_lang!`, `_in` macros, TOML keys, `base`, and `fallback`.
- The base-language text comes from the literal in the macro call and is not read from TOML. Defining the base language in TOML is a compile error.
- Grepping the base text finds both the macro call and the TOML table header. Changing the base text changes the lookup path, so the build fails until the TOML header is renamed.
- Languages with `fallback` fall back along the chain when a translation is missing; falling back to the base language uses the literal text. Missing translations without a usable fallback produce a compile error listing the missing languages.
- A namespaced path that does not appear in any TOML file is a compile error, which catches typos in the namespace.

## How It Works

- `main!()` defines a global atomic holding the current language and includes every `.toml` translation file so edits trigger a rebuild. Call it once at crate root.
- `lang!("xx")` switches the current language for subsequent lookups. The language name is validated against `langs` at compile time.
- `try_lang!(expr)` switches the language from a runtime string; unsupported names return an error and leave the current language unchanged.
- `current_lang!()` reads the global atomic and returns the canonical language name (aliases resolve to the canonical name).
- `l10n!` looks up a message path and returns the localized `&'static str`.
- `l10n_in!` and the other `_in` variants resolve the language from their first argument at runtime and return `Result<_, &'static str>` instead of using the global language.
- `f16n!` looks up a format string and returns a `String` built with `format!`.
- `l10n_args!` returns `core::fmt::Arguments` for zero-allocation formatting (use with `write!`, `format!`, etc.).
- `f16n_args!` returns a formatted `String`; a runtime-selected format string cannot be stored as `std::fmt::Arguments`.

## Common Patterns

Print to stdout or stderr:

```rust
static_l10n::l10n_print!("Hello, world!");
static_l10n::l10n_eprintln!(greeting."Hello, world!");
static_l10n::f16n_println!(greeting."Hello, {}!", "Rust");
```

Write into a buffer or writer:

```rust
let mut buf = String::new();
static_l10n::l10n_write!(&mut buf, "Hello, world!");
static_l10n::f16n_writeln!(&mut buf, greeting."Hello, {}!", "Rust");
```

Use `l10n_args!` / `f16n_args!` with formatting APIs:

```rust
use std::fmt::Write;

let mut buf = String::new();
let args = static_l10n::f16n_args!(greeting."Hello, {}!", "Rust");
let _ = write!(&mut buf, "{}", args);
```

Localized assertions:

```rust
static_l10n::l10n_assert!(1 + 1 == 2, "Hello, world!");
static_l10n::f16n_assert_eq!(2 + 2, 4, greeting."Hello, {}!", "Rust");
static_l10n::l10n_debug_assert_ne!(3, 4, "Hello, world!");
```

Localized panic:

```rust
static_l10n::l10n_panic!("Hello, world!");
static_l10n::f16n_panic!(greeting."Hello, {}!", "Rust");
```

## Notes

- All translations are loaded at compile time from `path`; only `.toml` files are read.
- TOML syntax errors, unknown language names, duplicate translations, and base-language entries are reported as compile errors with the file path.
- Fallback cycles and fallbacks to undeclared languages are rejected when metadata is parsed.
- `debug_print_metadata!()` can help inspect loaded metadata and translations during compilation.
