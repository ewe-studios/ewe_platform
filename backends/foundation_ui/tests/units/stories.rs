use foundation_ui::stories::{explorer, EmbeddedDirectory, ExplorerMedia, EXPLORER_MEDIA};

const PNG_SIGNATURE: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

#[test]
fn explorer_media_lists_embedded_assets() {
    let media = ExplorerMedia::directory();
    let paths: Vec<&str> = media.list().collect();

    assert!(!media.is_empty());
    assert_eq!(paths.len(), media.len());
    assert!(paths.contains(&"visits.png"));
    assert!(paths.contains(&"check.svg"));
    assert!(paths.contains(&"avatar-jason.png"));
    assert!(paths.contains(&"avatar-20092316.jpg"));
    assert!(paths.iter().all(|path| !path.is_empty()));
}

#[test]
fn explorer_media_returns_real_svg_and_png_bytes() {
    let media = ExplorerMedia::directory();

    let svg = media.get("check.svg").expect("check.svg is embedded");
    let svg_text = core::str::from_utf8(svg).expect("SVG asset is valid UTF-8");
    assert!(svg_text.contains("<svg"));

    let png = media.get("visits.png").expect("visits.png is embedded");
    assert!(png.starts_with(PNG_SIGNATURE));

    // Leading slash and parent directory prefix resolve to the same bytes.
    assert_eq!(media.get("/check.svg"), Some(svg));
    assert_eq!(media.get("explorer-media/check.svg"), Some(svg));
    assert_eq!(media.get("/explorer-media/visits.png"), Some(png));
    assert!(media.contains("visits.png"));
    assert!(media.contains("/explorer-media/check.svg"));
}

#[test]
fn embedded_directory_returns_none_for_missing_and_empty_paths() {
    let directory: EmbeddedDirectory = ExplorerMedia::directory();

    assert_eq!(directory.get("does-not-exist.svg"), None);
    assert_eq!(directory.get(""), None);
    assert_eq!(directory.get("/"), None);
    assert!(!directory.contains("does-not-exist.svg"));
    assert!(!directory.contains(""));
    assert!(directory.info("does-not-exist.svg").is_none());
}

#[test]
fn explorer_entry_point_exposes_same_media_directory() {
    let from_explorer = explorer::media();
    assert_eq!(from_explorer.len(), EXPLORER_MEDIA.len());
    assert_eq!(
        from_explorer.get("visits.png"),
        EXPLORER_MEDIA.get("visits.png")
    );
    assert!(from_explorer.entries().all(|(path, bytes)| {
        !path.is_empty() && !bytes.is_empty() && EXPLORER_MEDIA.get(path) == Some(bytes)
    }));
}

#[test]
fn explorer_exposes_registry_theme_and_panels() {
    assert_ne!(explorer::NATIVE_THEME_JSON, "");
    assert!(explorer::NATIVE_THEME_JSON.trim_start().starts_with('{'));
    assert_ne!(explorer::REFERENCE_PANELS.len(), 0);
    let local_actions = explorer::registry::<false>().expect("local explorer registry");
    let server_actions = explorer::registry::<true>().expect("server explorer registry");
    let local_count = local_actions.declarations().count();
    let server_count = server_actions.declarations().count();
    assert!(local_count > 0);
    assert_eq!(local_count, server_count);
}
