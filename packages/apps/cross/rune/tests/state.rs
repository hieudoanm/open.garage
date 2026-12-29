use garage_rune::state::ThemeMode;

#[test]
fn theme_mode_cycles() {
    assert_eq!(ThemeMode::System.cycle(), ThemeMode::Light);
    assert_eq!(ThemeMode::Light.cycle(), ThemeMode::Dark);
    assert_eq!(ThemeMode::Dark.cycle(), ThemeMode::System);
}

#[test]
fn theme_mode_effective() {
    assert!(!ThemeMode::System.effective(false));
    assert!(ThemeMode::System.effective(true));
    assert!(!ThemeMode::Light.effective(true));
    assert!(ThemeMode::Dark.effective(false));
}

#[test]
fn theme_labels() {
    assert_eq!(ThemeMode::System.label(), "Auto");
    assert_eq!(ThemeMode::Light.label(), "Light");
    assert_eq!(ThemeMode::Dark.label(), "Dark");
}

#[test]
fn state_detects_host_platform() {
    let state = garage_rune::state::State::new();
    assert!(!state.host.is_empty());
    assert_eq!(state.host, garage_core::host_summary());
}

#[test]
fn initial_selection_has_assets_when_available() {
    let state = garage_rune::state::State::new();
    let project = state.selected_project().expect("initial project selected");
    assert!(garage_rune::control::installable(project));
}
