use garage_rune::control::{
    cycle_kind, format_size, keep_selection_visible, select, select_next, select_previous,
    visible_projects,
};
use garage_rune::state::{KindFilter, State};

#[test]
fn catalog_loads_and_selects_first_project() {
    let state = State::new();
    assert!(state.error.is_empty(), "unexpected error: {}", state.error);
    assert!(state.selected.is_some());
    assert!(!visible_projects(&state).is_empty());
}

#[test]
fn query_filter_narrows_the_list() {
    let mut state = State::new();
    let full = visible_projects(&state).len();
    state.query.text = "zz-no-such-app".into();
    keep_selection_visible(&mut state);
    assert!(visible_projects(&state).is_empty());
    assert!(
        visible_projects(&state).len() <= full,
        "filter must not grow the list"
    );
}

#[test]
fn query_filter_matches_known_project() {
    let mut state = State::new();
    let first = visible_projects(&state)
        .first()
        .expect("catalog should not be empty")
        .slug
        .clone();
    state.query.text = first.clone();
    keep_selection_visible(&mut state);
    let visible = visible_projects(&state);
    assert!(visible.iter().any(|p| p.slug == first));
}

#[test]
fn kind_filter_cycles_and_restricts() {
    let mut state = State::new();
    assert_eq!(state.kind, KindFilter::All);
    cycle_kind(&mut state);
    assert_eq!(state.kind, KindFilter::Desktop);
    for project in visible_projects(&state) {
        assert!(
            project
                .assets
                .iter()
                .any(|a| a.kind == garage_core::AssetKind::Desktop)
        );
    }
    cycle_kind(&mut state);
    assert_eq!(state.kind, KindFilter::Cli);
    cycle_kind(&mut state);
    assert_eq!(state.kind, KindFilter::Mobile);
    cycle_kind(&mut state);
    assert_eq!(state.kind, KindFilter::All);
}

#[test]
fn selection_steps_wrap_around() {
    let mut state = State::new();
    let visible = visible_projects(&state);
    if visible.len() < 2 {
        return; // degenerate catalog — nothing to step through
    }
    let first = visible[0].slug.clone();
    state.selected = Some(first.clone());
    select_previous(&mut state);
    assert_ne!(state.selected.as_deref(), Some(first.as_str()));
    select_next(&mut state);
    assert_eq!(state.selected.as_deref(), Some(first.as_str()));
}

#[test]
fn selecting_clears_status() {
    let mut state = State::new();
    state.notice = "old".into();
    state.error = "bad".into();
    let slug = visible_projects(&state)
        .first()
        .expect("catalog should not be empty")
        .slug
        .clone();
    select(&mut state, &slug);
    assert_eq!(state.selected.as_deref(), Some(slug.as_str()));
    assert!(state.notice.is_empty());
    assert!(state.error.is_empty());
}

#[test]
fn selection_follows_filter_visibility() {
    let mut state = State::new();
    let hidden = visible_projects(&state)
        .first()
        .expect("catalog should not be empty")
        .slug
        .clone();
    state.selected = Some(hidden);
    state.query.text = "zz-no-such-app".into();
    keep_selection_visible(&mut state);
    // No visible project → selection cleared rather than pointing off-list.
    assert!(state.selected.is_none());
}

#[test]
fn formats_sizes() {
    assert_eq!(format_size(0), "0 B");
    assert_eq!(format_size(512), "512 B");
    assert_eq!(format_size(2048), "2.0 KB");
    assert_eq!(format_size(5 * 1024 * 1024), "5.0 MB");
    assert_eq!(format_size(3 * 1024 * 1024 * 1024), "3.0 GB");
    assert_eq!(format_size(1536), "1.5 KB");
}

#[test]
fn installable_requires_host_compatibility() {
    let project = garage_core::Project {
        slug: "test".into(),
        title: "Test".into(),
        description: String::new(),
        url: String::new(),
        repo: String::new(),
        section: String::new(),
        assets: vec![garage_core::Asset {
            app: "test".into(),
            platform: "cli".into(),
            label: "cli-test-no-known-operating-system".into(),
            size: 1,
            url: "https://example.com/asset".into(),
            kind: garage_core::AssetKind::Cli,
        }],
    };
    assert!(!garage_rune::control::installable(&project));
}
