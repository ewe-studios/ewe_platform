use foundation_ui::shared::tabs::TabState;

#[test]
fn selected_tab_keeps_its_key_in_the_overflow() {
    let open = ["photos", "notes", "calendar", "archive"];
    let mut tabs = TabState::new("notes");
    let (visible, overflow) = TabState::layout(&open, 1);
    assert_eq!(visible, ["photos"]);
    assert_eq!(overflow, ["notes", "calendar", "archive"]);
    assert_eq!(tabs.selected(), "notes");
    assert!(!tabs.select(&open, "notes"));
    assert!(!tabs.select(&open, "closed"));
    assert!(tabs.select(&open, "photos"));
    assert!(tabs.select(&open, "notes"));
    let (visible, overflow) = TabState::layout(&open, 9);
    assert_eq!(visible, open);
    assert_eq!(overflow, [] as [&str; 0]);
    assert_eq!(tabs.selected(), "notes");
}
