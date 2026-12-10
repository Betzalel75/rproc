use super::ThemeMode;

#[test]
fn appearance_preferences_round_trip() {
    for mode in [ThemeMode::System, ThemeMode::Light, ThemeMode::Dark] {
        assert_eq!(ThemeMode::from_config(mode.as_str()), mode);
    }
}

#[test]
fn falls_back_to_system_for_invalid_preferences() {
    assert_eq!(ThemeMode::from_config("unknown"), ThemeMode::System);
    assert_eq!(ThemeMode::from_config(""), ThemeMode::System);
}
