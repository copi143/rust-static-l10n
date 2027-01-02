use static_l10n::{f16n, l10n};

static_l10n::main!();

pub static PRINT_OUTPUT: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

#[macro_export]
macro_rules! test_print {
    ($($arg:tt)*) => {{
        use std::fmt::Write as _;
        let mut out = $crate::PRINT_OUTPUT.lock().unwrap();
        let _ = write!(out, "P:");
        let _ = write!(out, $($arg)*);
    }};
}

#[macro_export]
macro_rules! test_println {
    ($($arg:tt)*) => {{
        use std::fmt::Write as _;
        let mut out = $crate::PRINT_OUTPUT.lock().unwrap();
        let _ = write!(out, "PL:");
        let _ = writeln!(out, $($arg)*);
    }};
}

#[macro_export]
macro_rules! test_eprint {
    ($($arg:tt)*) => {{
        use std::fmt::Write as _;
        let mut out = $crate::PRINT_OUTPUT.lock().unwrap();
        let _ = write!(out, "E:");
        let _ = write!(out, $($arg)*);
    }};
}

#[macro_export]
macro_rules! test_eprintln {
    ($($arg:tt)*) => {{
        use std::fmt::Write as _;
        let mut out = $crate::PRINT_OUTPUT.lock().unwrap();
        let _ = write!(out, "EL:");
        let _ = writeln!(out, $($arg)*);
    }};
}

fn main() {
    static_l10n::debug_print_metadata!();
    static_l10n::lang!("zh-cn");
    println!("{}", l10n!("Hello, world!"));
    println!("{}", f16n!("Hello, {}!", "Rust"));
    println!("{}", f16n!("Hello, {name}!", name = "World"));
    println!("{}", l10n!(greeting."Hello, world!"));
    println!("{}", f16n!(greeting."Hello, {}!", "Rust"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write;

    #[test]
    fn l10n_basic_lookup() {
        static_l10n::lang!("es");
        assert_eq!(l10n!("Hello, world!"), "¡Hola, mundo!");
        static_l10n::lang!("fr");
        assert_eq!(l10n!("Hello, world!"), "Bonjour le monde!");
    }

    #[test]
    fn f16n_formatting() {
        static_l10n::lang!("zh-cn");
        assert_eq!(f16n!("Hello, {}!", "Rust"), "你好，Rust！");
        assert_eq!(f16n!("Hello, {name}!", name = "World"), "你好，World！");
    }

    #[test]
    fn args_macros() {
        static_l10n::lang!("en");
        let msg = format!("{}", static_l10n::l10n_args!("Hello, world!"));
        assert_eq!(msg, "Hello, world!");
        let msg = format!("{}", static_l10n::f16n_args!("Hello, {}!", "Rust"));
        assert_eq!(msg, "Hello, Rust!");
    }

    #[test]
    fn write_macros() {
        static_l10n::lang!("es");
        let mut buf = String::new();
        static_l10n::l10n_write!(&mut buf, "Hello, world!");
        assert_eq!(buf, "¡Hola, mundo!");

        let mut buf = String::new();
        static_l10n::l10n_writeln!(&mut buf, "Hello, world!");
        assert_eq!(buf, "¡Hola, mundo!\n");

        let mut buf = String::new();
        static_l10n::f16n_write!(&mut buf, "Hello, {}!", "Rust");
        assert_eq!(buf, "¡Hola, Rust!");

        let mut buf = String::new();
        static_l10n::f16n_writeln!(&mut buf, "Hello, {}!", "Rust");
        assert_eq!(buf, "¡Hola, Rust!\n");
    }

    #[test]
    fn assert_macros() {
        static_l10n::lang!("en");
        static_l10n::l10n_assert!(1 + 1 == 2, "Hello, world!");
        static_l10n::l10n_assert_eq!(2 + 2, 4, "Hello, world!");
        static_l10n::l10n_assert_ne!(2 + 2, 5, "Hello, world!");
        static_l10n::l10n_debug_assert!(true, "Hello, world!");
        static_l10n::l10n_debug_assert_eq!(3, 3, "Hello, world!");
        static_l10n::l10n_debug_assert_ne!(3, 4, "Hello, world!");

        static_l10n::f16n_assert!(1 + 1 == 2, "Hello, {}!", "Rust");
        static_l10n::f16n_assert_eq!(2 + 2, 4, "Hello, {}!", "Rust");
        static_l10n::f16n_assert_ne!(2 + 2, 5, "Hello, {}!", "Rust");
        static_l10n::f16n_debug_assert!(true, "Hello, {}!", "Rust");
        static_l10n::f16n_debug_assert_eq!(3, 3, "Hello, {}!", "Rust");
        static_l10n::f16n_debug_assert_ne!(3, 4, "Hello, {}!", "Rust");
    }

    #[test]
    fn try_lang_macro() {
        static_l10n::lang!("en");
        assert!(static_l10n::try_lang!("es").is_ok());
        assert_eq!(l10n!("Hello, world!"), "¡Hola, mundo!");
        assert!(static_l10n::try_lang!("xx").is_err());
        assert_eq!(l10n!("Hello, world!"), "¡Hola, mundo!");
        let name = String::from("fr");
        assert!(static_l10n::try_lang!(name).is_ok());
        assert_eq!(l10n!("Hello, world!"), "Bonjour le monde!");
        assert!(static_l10n::try_lang!(String::from("zh-cn")).is_ok());
        assert_eq!(l10n!("Hello, world!"), "你好，世界！");
        static_l10n::lang!("en");
    }

    #[test]
    fn explicit_lang_macros() {
        assert_eq!(
            static_l10n::l10n_in!("es", "Hello, world!").unwrap(),
            "¡Hola, mundo!"
        );
        assert_eq!(
            static_l10n::l10n_in!("zh-cn", "Hello, world!").unwrap(),
            "你好，世界！"
        );
        assert!(static_l10n::l10n_in!("xx", "Hello, world!").is_err());
        assert_eq!(
            static_l10n::f16n_in!("es", "Hello, {}!", "Rust").unwrap(),
            "¡Hola, Rust!"
        );
        assert!(static_l10n::f16n_in!("xx", "Hello, {}!", "Rust").is_err());
        let lang = String::from("fr");
        assert_eq!(
            static_l10n::l10n_in!(lang, "Hello, world!").unwrap(),
            "Bonjour le monde!"
        );
        assert_eq!(
            static_l10n::l10n_in!(String::from("es"), greeting."Hello, world!").unwrap(),
            "Saludo: ¡Hola, mundo!"
        );
        let args = static_l10n::l10n_args_in!("es", "Hello, world!").unwrap();
        assert_eq!(format!("{}", args), "¡Hola, mundo!");
        assert!(static_l10n::l10n_args_in!("xx", "Hello, world!").is_err());
        assert_eq!(
            static_l10n::f16n_args_in!("es", "Hello, {}!", "Rust").unwrap(),
            "¡Hola, Rust!"
        );
        assert!(static_l10n::f16n_args_in!("xx", "Hello, {}!", "Rust").is_err());
    }

    #[test]
    fn explicit_lang_write_macros() {
        let mut buf = String::new();
        assert!(static_l10n::l10n_write_in!("es", &mut buf, "Hello, world!").is_ok());
        assert_eq!(buf, "¡Hola, mundo!");

        let mut buf = String::new();
        assert!(static_l10n::l10n_writeln_in!("es", &mut buf, "Hello, world!").is_ok());
        assert_eq!(buf, "¡Hola, mundo!\n");

        let mut buf = String::new();
        assert!(static_l10n::f16n_write_in!("es", &mut buf, "Hello, {}!", "Rust").is_ok());
        assert_eq!(buf, "¡Hola, Rust!");

        let mut buf = String::new();
        assert!(static_l10n::f16n_writeln_in!("es", &mut buf, "Hello, {}!", "Rust").is_ok());
        assert_eq!(buf, "¡Hola, Rust!\n");

        let mut buf = String::new();
        assert!(static_l10n::l10n_write_in!("xx", &mut buf, "Hello, world!").is_err());
        assert!(buf.is_empty());
    }

    #[test]
    fn explicit_lang_print_macros() {
        assert!(static_l10n::l10n_print_in!("xx", "Hello, world!").is_err());
        assert!(static_l10n::f16n_print_in!("xx", "Hello, {}!", "Rust").is_err());
    }

    #[test]
    fn custom_print_macros() {
        static_l10n::lang!("es");
        PRINT_OUTPUT.lock().unwrap().clear();
        static_l10n::l10n_print!("Hello, world!");
        static_l10n::l10n_println!("Hello, world!");
        static_l10n::l10n_eprint!("Hello, world!");
        static_l10n::l10n_eprintln!("Hello, world!");
        static_l10n::f16n_print!("Hello, {}!", "Rust");
        static_l10n::f16n_println!("Hello, {}!", "Rust");
        static_l10n::f16n_eprint!("Hello, {}!", "Rust");
        static_l10n::f16n_eprintln!("Hello, {}!", "Rust");
        assert!(static_l10n::l10n_print_in!("es", "Hello, world!").is_ok());
        assert!(static_l10n::l10n_println_in!("es", "Hello, world!").is_ok());
        assert!(static_l10n::l10n_eprint_in!("es", "Hello, world!").is_ok());
        assert!(static_l10n::l10n_eprintln_in!("es", "Hello, world!").is_ok());
        assert!(static_l10n::f16n_print_in!("es", "Hello, {}!", "Rust").is_ok());
        assert!(static_l10n::f16n_println_in!("es", "Hello, {}!", "Rust").is_ok());
        assert!(static_l10n::f16n_eprint_in!("es", "Hello, {}!", "Rust").is_ok());
        assert!(static_l10n::f16n_eprintln_in!("es", "Hello, {}!", "Rust").is_ok());
        let out = PRINT_OUTPUT.lock().unwrap().clone();
        assert_eq!(
            out,
            "P:¡Hola, mundo!PL:¡Hola, mundo!\nE:¡Hola, mundo!EL:¡Hola, mundo!\n\
             P:¡Hola, Rust!PL:¡Hola, Rust!\nE:¡Hola, Rust!EL:¡Hola, Rust!\n\
             P:¡Hola, mundo!PL:¡Hola, mundo!\nE:¡Hola, mundo!EL:¡Hola, mundo!\n\
             P:¡Hola, Rust!PL:¡Hola, Rust!\nE:¡Hola, Rust!EL:¡Hola, Rust!\n"
        );
    }

    #[test]
    fn explicit_lang_assert_macros() {
        assert!(static_l10n::l10n_assert_in!("es", 1 + 1 == 2, "Hello, world!").is_ok());
        assert!(static_l10n::l10n_assert_eq_in!("es", 2 + 2, 4, "Hello, world!").is_ok());
        assert!(static_l10n::l10n_assert_ne_in!("es", 2 + 2, 5, "Hello, world!").is_ok());
        assert!(static_l10n::l10n_debug_assert_in!("es", true, "Hello, world!").is_ok());
        assert!(static_l10n::l10n_debug_assert_eq_in!("es", 3, 3, "Hello, world!").is_ok());
        assert!(static_l10n::l10n_debug_assert_ne_in!("es", 3, 4, "Hello, world!").is_ok());
        assert!(static_l10n::f16n_assert_in!("es", 1 + 1 == 2, "Hello, {}!", "Rust").is_ok());
        assert!(static_l10n::f16n_assert_eq_in!("es", 2 + 2, 4, "Hello, {}!", "Rust").is_ok());
        assert!(static_l10n::f16n_assert_ne_in!("es", 2 + 2, 5, "Hello, {}!", "Rust").is_ok());
        assert!(static_l10n::f16n_debug_assert_in!("es", true, "Hello, {}!", "Rust").is_ok());
        assert!(static_l10n::f16n_debug_assert_eq_in!("es", 3, 3, "Hello, {}!", "Rust").is_ok());
        assert!(static_l10n::f16n_debug_assert_ne_in!("es", 3, 4, "Hello, {}!", "Rust").is_ok());
        assert!(static_l10n::l10n_assert_in!("xx", false, "Hello, world!").is_err());
        assert!(static_l10n::l10n_assert_eq_in!("xx", 1, 2, "Hello, world!").is_err());
        assert!(static_l10n::f16n_assert_in!("xx", false, "Hello, {}!", "Rust").is_err());
    }

    #[test]
    fn explicit_lang_panic_invalid() {
        assert!(static_l10n::l10n_panic_in!("xx", "Hello, world!").is_err());
        assert!(static_l10n::f16n_panic_in!("xx", "Hello, {}!", "Rust").is_err());
    }

    #[test]
    #[should_panic(expected = "¡Hola, mundo!")]
    fn explicit_lang_panic_macro() {
        let _ = static_l10n::l10n_panic_in!("es", "Hello, world!");
    }

    #[test]
    #[should_panic(expected = "¡Hola, Rust!")]
    fn explicit_lang_f16n_panic_macro() {
        let _ = static_l10n::f16n_panic_in!("es", "Hello, {}!", "Rust");
    }

    #[test]
    fn language_aliases() {
        static_l10n::lang!("ja");
        assert_eq!(l10n!("Hello, world!"), "こんにちは、世界！");
        assert_eq!(f16n!("Hello, {}!", "Rust"), "こんにちは、Rust！");
        assert_eq!(l10n!(greeting."Hello, world!"), "挨拶：こんにちは、世界！");
        assert_eq!(l10n!(ui.button."Open"), "Open");
        assert!(static_l10n::try_lang!("ja").is_ok());
        assert_eq!(l10n!("Hello, world!"), "こんにちは、世界！");
        assert_eq!(
            static_l10n::l10n_in!("ja", "Hello, world!").unwrap(),
            "こんにちは、世界！"
        );
        assert_eq!(
            static_l10n::l10n_in!("ja-jp", "Hello, world!").unwrap(),
            "こんにちは、世界！"
        );
        static_l10n::lang!("en");
    }

    #[test]
    fn current_lang_macro() {
        static_l10n::lang!("en");
        assert_eq!(static_l10n::current_lang!(), "en");
        static_l10n::lang!("zh-cn");
        assert_eq!(static_l10n::current_lang!(), "zh-cn");
        assert!(static_l10n::try_lang!("ja").is_ok());
        assert_eq!(static_l10n::current_lang!(), "ja-jp");
        static_l10n::lang!("en");
    }

    #[test]
    fn f16n_runtime_args() {
        static_l10n::lang!("es");
        let name = String::from("Rust");
        let msg = format!("{}", static_l10n::f16n_args!("Hello, {}!", name));
        assert_eq!(msg, "¡Hola, Rust!");
        static_l10n::lang!("es");
        let ok = name.len() == 4;
        static_l10n::f16n_assert!(ok, "Hello, {}!", name);
        static_l10n::lang!("es");
        static_l10n::f16n_assert_eq!(name.len(), 4, "Hello, {}!", name);
        static_l10n::lang!("es");
        let mut buf = String::new();
        static_l10n::f16n_write!(&mut buf, "Hello, {}!", name);
        assert_eq!(buf, "¡Hola, Rust!");
        static_l10n::lang!("zh-cn");
        let ok = !name.is_empty();
        static_l10n::f16n_assert!(ok, "Hello, {name}!", name = name);
    }

    #[test]
    fn namespaced_paths() {
        static_l10n::lang!("zh-cn");
        assert_eq!(l10n!(greeting."Hello, world!"), "问候：你好，世界！");
        static_l10n::lang!("zh-cn");
        assert_eq!(f16n!(greeting."Hello, {}!", "Rust"), "问候：你好，Rust！");
        static_l10n::lang!("zh-cn");
        assert_eq!(
            f16n!(greeting."Hello, {name}!", name = "World"),
            "问候：你好，World！"
        );
        static_l10n::lang!("zh-cn");
        assert_eq!(l10n!(ui.button."Open"), "打开");
        static_l10n::lang!("zh-cn");
        assert_eq!(l10n!(type."Kind"), "种类");
        static_l10n::lang!("es");
        assert_eq!(l10n!(greeting."Hello, world!"), "Saludo: ¡Hola, mundo!");
        static_l10n::lang!("fr");
        assert_eq!(l10n!(greeting."Hello, {}!"), "Salutation : Bonjour, {} !");
        static_l10n::lang!("en");
        assert_eq!(l10n!(greeting."Hello, world!"), "Hello, world!");
        static_l10n::lang!("en");
        assert_eq!(l10n!(type."Kind"), "Kind");
    }

    #[test]
    fn fallback_to_base_literal() {
        static_l10n::lang!("fr");
        assert_eq!(l10n!(fallback_only."Fallback text"), "Fallback text");
        static_l10n::lang!("fr");
        assert_eq!(l10n!(ui.button."Open"), "Open");
        static_l10n::lang!("es");
        assert_eq!(l10n!(fallback_only."Fallback text"), "Texto de respaldo");
    }

    #[test]
    fn namespaced_other_macros() {
        static_l10n::lang!("es");
        let mut buf = String::new();
        static_l10n::l10n_write!(&mut buf, greeting."Hello, world!");
        assert_eq!(buf, "Saludo: ¡Hola, mundo!");

        static_l10n::lang!("es");
        let mut buf = String::new();
        static_l10n::f16n_write!(&mut buf, greeting."Hello, {}!", "Rust");
        assert_eq!(buf, "Saludo: ¡Hola, Rust!");

        static_l10n::lang!("es");
        let args = static_l10n::l10n_args!(greeting."Hello, world!");
        assert_eq!(format!("{}", args), "Saludo: ¡Hola, mundo!");

        static_l10n::lang!("es");
        static_l10n::l10n_assert!(1 + 1 == 2, greeting."Hello, world!");
        static_l10n::lang!("es");
        static_l10n::f16n_assert_eq!(2 + 2, 4, greeting."Hello, {}!", "Rust");
    }
}
