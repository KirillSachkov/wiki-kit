//! Both languages stand side by side in the code. The choice is in the settings, without it the language of the system.
use std::sync::OnceLock;

static NOW: OnceLock<bool> = OnceLock::new();

pub fn set(choice: Option<&str>) {
    let _ = NOW.set(match choice {
        Some(l) => l == "ru",
        None => system().starts_with("ru"),
    });
}
pub fn russian() -> bool { *NOW.get_or_init(|| system().starts_with("ru")) }
pub fn code() -> &'static str { if russian() { "ru" } else { "en" } }

fn system() -> String {
    for name in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(name) && !v.is_empty() && !v.starts_with('C') && v != "POSIX" { return v.to_lowercase() }
    }
    let out = if cfg!(target_os = "macos") { crate::system::output("defaults", &["read", "-g", "AppleLocale"]) }
        else if cfg!(windows) { crate::system::output("powershell", &["-NoProfile", "-Command", "(Get-UICulture).Name"]) }
        else { None };
    out.unwrap_or_default().trim().to_lowercase()
}

/// The words in the language of the person: `l!("Done", "Готово")`, `l!("{n} pages", "страниц: {n}")`.
#[macro_export]
macro_rules! l {
    ($en:literal, $ru:literal) => { if $crate::lang::russian() { format!($ru) } else { format!($en) } };
}
