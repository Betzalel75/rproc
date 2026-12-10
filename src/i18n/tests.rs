use super::{Lang, lang_from_locale};

#[test]
fn detects_french_from_common_locale_formats() {
    for locale in ["fr", "fr_FR.UTF-8", "fr-CA", "fr@euro"] {
        assert_eq!(lang_from_locale(locale), Lang::Fr, "{locale}");
    }
}

#[test]
fn defaults_to_english_for_unsupported_locales() {
    for locale in ["en_GB.UTF-8", "C.UTF-8", "de_DE", ""] {
        assert_eq!(lang_from_locale(locale), Lang::En, "{locale}");
    }
}
