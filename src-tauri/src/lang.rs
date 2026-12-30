//! L'anglais par défaut, le français si l'ordinateur est en français.
use std::sync::LazyLock;

pub static FRENCH: LazyLock<bool> = LazyLock::new(|| sys_locale::get_locale().is_some_and(|l| is_french(&l)));

/// « fr », « fr-FR », « fr_CA », mais pas « frr » (le frison) ni « fro ».
fn is_french(locale: &str) -> bool {
    locale.split(['-', '_']).next().is_some_and(|l| l.eq_ignore_ascii_case("fr"))
}

pub fn tr(en: &'static str, fr: &'static str) -> &'static str {
    if *FRENCH { fr } else { en }
}

#[cfg(test)]
mod tests {
    #[test]
    fn picks_french_only_for_french() {
        for l in ["fr", "fr-FR", "fr_CA", "FR-be"] {
            assert!(super::is_french(l), "{l}");
        }
        for l in ["en-US", "frr-DE", "de-DE", ""] {
            assert!(!super::is_french(l), "{l}");
        }
    }
}
