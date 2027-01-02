#![no_std]
extern crate alloc;

static_l10n::main!();

pub fn check() -> bool {
    static_l10n::lang!("es");
    let _ = static_l10n::try_lang!("en");
    let _ = static_l10n::current_lang!();
    let _ = static_l10n::l10n!("Hello, world!");
    let _ = static_l10n::l10n!("no_std only");
    let _ = static_l10n::l10n_in!("es", "Hello, world!");
    let _ = static_l10n::l10n_args!("Hello, world!");
    let _ = static_l10n::l10n_args_in!("es", "Hello, world!");
    let _ = static_l10n::f16n!("Hello, {}!", "Rust");
    let _ = static_l10n::f16n_in!("es", "Hello, {}!", "Rust");
    let _ = static_l10n::f16n_args!("Hello, {}!", "Rust");
    let _ = static_l10n::f16n_args_in!("es", "Hello, {}!", "Rust");
    let mut buf = alloc::string::String::new();
    use core::fmt::Write;
    static_l10n::l10n_write!(&mut buf, "Hello, world!");
    static_l10n::l10n_writeln!(&mut buf, "Hello, world!");
    let _ = static_l10n::l10n_write_in!("es", &mut buf, "Hello, world!");
    static_l10n::f16n_write!(&mut buf, "Hello, {}!", "Rust");
    let _ = static_l10n::f16n_writeln_in!("es", &mut buf, "Hello, {}!", "Rust");
    static_l10n::l10n_assert!(true, "Hello, world!");
    static_l10n::l10n_assert_eq!(1, 1, "Hello, world!");
    static_l10n::l10n_assert_ne!(1, 2, "Hello, world!");
    static_l10n::l10n_debug_assert!(true, "Hello, world!");
    static_l10n::l10n_debug_assert_eq!(1, 1, "Hello, world!");
    static_l10n::l10n_debug_assert_ne!(1, 2, "Hello, world!");
    let _ = static_l10n::l10n_assert_in!("es", true, "Hello, world!");
    let _ = static_l10n::l10n_assert_eq_in!("es", 1, 1, "Hello, world!");
    static_l10n::f16n_assert!(true, "Hello, {}!", "Rust");
    static_l10n::f16n_assert_eq!(1, 1, "Hello, {}!", "Rust");
    static_l10n::f16n_assert_ne!(1, 2, "Hello, {}!", "Rust");
    static_l10n::f16n_debug_assert!(true, "Hello, {}!", "Rust");
    static_l10n::f16n_debug_assert_eq!(1, 1, "Hello, {}!", "Rust");
    static_l10n::f16n_debug_assert_ne!(1, 2, "Hello, {}!", "Rust");
    let _ = static_l10n::f16n_assert_in!("es", true, "Hello, {}!", "Rust");
    if false {
        static_l10n::l10n_panic!("Hello, world!");
    }
    if false {
        static_l10n::f16n_panic!("Hello, {}!", "Rust");
    }
    if false {
        let _ = static_l10n::l10n_panic_in!("es", "Hello, world!");
    }
    if false {
        let _ = static_l10n::f16n_panic_in!("es", "Hello, {}!", "Rust");
    }
    !buf.is_empty()
}
