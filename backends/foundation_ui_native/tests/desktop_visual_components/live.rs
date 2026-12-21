//! Check the lifetime and isolation of desktop refresh requests.

use foundation_ui_native::desktop::LiveDesktopConfig;

#[test]
fn live_reload_requests_belong_to_one_window() {
    let first = LiveDesktopConfig::new("/action", "/live", "reload");
    let second = LiveDesktopConfig::new("/action", "/live", "reload");
    let request = first.reload_handle();
    request.reload_catalog().unwrap();
    request.clone().reload_catalog().unwrap();
    drop(first);
    assert!(request.reload_catalog().is_err());
    second.reload_handle().reload_catalog().unwrap();
}

#[test]
fn live_navigation_only_accepts_public_segments() {
    use foundation_ui_native::desktop::LiveDesktopRoute;
    for valid in ["catalog", "component/Accordion", "story/a-b_3"] {
        assert_eq!(LiveDesktopRoute::parse(valid).unwrap().as_str(), valid);
    }
    for invalid in [
        "",
        "//host",
        "path/",
        "path//name",
        "..",
        "a/../b",
        "https://host",
        "a?b",
        "a#b",
        "a%20b",
        "a\\b",
        "a\nb",
    ] {
        assert!(LiveDesktopRoute::parse(invalid).is_none(), "{invalid}");
    }
}
