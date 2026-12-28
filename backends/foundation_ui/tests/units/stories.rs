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

#[test]
fn wave_d2_label_match_ranges_and_rendering() {
    use foundation_ui::components::language::{Label, LabelAlignment};

    assert_eq!(Label::match_ranges("AAA中文BB", "中文", false), vec![3..9]);
    assert_eq!(
        Label::match_ranges("Design system", "system", true),
        Vec::<std::ops::Range<usize>>::new()
    );
    assert_eq!(Label::match_ranges("Design system", "Design", true), vec![0..6]);

    let highlighted = Label::new("lbl", "Design system")
        .with_alignment(LabelAlignment::Center)
        .with_match_classes("kit-label-match")
        .render_highlighted_with_options("AAA中文BB", "中文", false);
    assert_eq!(highlighted.children.len(), 3);
    let class = highlighted
        .attributes
        .iter()
        .find(|(k, _)| k.name() == Some("class"))
        .map_or_default(|(_, v)| v.as_ref());
    assert!(class.contains("label-highlighted"));
    assert!(class.contains("label-align-center"));
}

#[test]
fn wave_d2_live_region_and_layout_direction() {
    use foundation_ui::components::language::{
        AnnouncementPriority, LayoutDirection, LiveRegion,
    };
    use foundation_ui_traits::HtmlText;

    let mut polite = LiveRegion::new("status", AnnouncementPriority::Polite)
        .with_initial_message("Not saved");
    assert_eq!(polite.message(), "Not saved");
    assert_eq!(polite.announcement_count(), 0);
    assert!(!polite.update("Not saved"));
    assert!(polite.update("Saved 1 time"));
    assert_eq!(polite.announcements(), &[HtmlText::from("Saved 1 time")]);
    assert!(polite.clear_silently());
    assert_eq!(polite.message(), "");
    assert_eq!(polite.announcement_count(), 1);

    let ltr = LayoutDirection::LeftToRight;
    assert!(!ltr.is_rtl());
    assert_eq!(ltr.as_str(), "ltr");
    assert_eq!(ltr.status_label(), "Left to right");
    assert_eq!(ltr.toggle_button_label(), "Switch to Right to Left");
    let rtl = ltr.toggle();
    assert!(rtl.is_rtl());
    assert_eq!(rtl.as_str(), "rtl");
    assert_eq!(rtl.status_label(), "Right to left");
    assert_eq!(rtl.toggle_button_label(), "Switch to Left to Right");
}

#[test]
fn wave_d2_theme_colors_catalog_and_surfaces() {
    use foundation_ui::components::language::{
        checkerboard_surface, format_truncated_hex, rounded_channel_bytes, RgbaColor,
        ThemeColorCatalog, BUILTIN_THEMES, THEME_CATEGORIES,
    };

    assert_eq!(THEME_CATEGORIES.len(), 20);
    assert_eq!(BUILTIN_THEMES.len(), 2);

    let mut catalog = ThemeColorCatalog::default();
    let initial_groups = catalog.filtered_groups();
    assert_eq!(initial_groups.len(), 20);
    let explicit_count: usize = initial_groups.iter().map(|g| g.entries.len()).sum();
    assert_eq!(explicit_count, 81);
    assert!(catalog.is_expanded("Global"));
    assert!(!catalog.is_expanded("Primary"));

    catalog.set_query("#000000");
    let zero_alpha = catalog.filtered_groups();
    assert_eq!(zero_alpha.len(), 2);
    assert_eq!(zero_alpha[0].entries[0].slug, "global-overlay");
    assert_eq!(zero_alpha[1].entries[0].slug, "tab-background");

    catalog.set_query("0000000d");
    let overlay_only = catalog.filtered_groups();
    assert_eq!(overlay_only.len(), 1);
    assert_eq!(overlay_only[0].entries[0].slug, "global-overlay");

    catalog.set_query("switch");
    assert_eq!(catalog.filtered_groups()[0].entries.len(), 1);
    catalog.toggle_inherited_colors();
    assert_eq!(catalog.filtered_groups()[0].entries.len(), 2);
    assert!(catalog.filtered_groups()[0].entries[1].inherited);

    catalog.filter_by_value(RgbaColor::rgba(0x00, 0x00, 0x00, 0x0d).rounded_bytes());
    catalog.set_query("");
    let filtered = catalog.filtered_groups();
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].entries[0].slug, "global-overlay");
    catalog.show_all_values();
    assert_eq!(catalog.filtered_groups().len(), 20);

    assert_eq!(format_truncated_hex(1.0, 1.0, 1.0, 0.05), "#ffffff0c");
    assert_eq!(rounded_channel_bytes(1.0, 1.0, 1.0, 0.05), [255, 255, 255, 13]);

    let board = checkerboard_surface("cb", false, 4, 4, 12, "kit-theme-checkerboard");
    assert_eq!(
        board.tag.as_ref().and_then(foundation_ui_traits::HtmlTag::name),
        Some("DrawingSurface")
    );
}

#[test]
fn wave_d2_icon_and_marker_builders() {
    use foundation_ui::components::visuals::{
        DrawingCommand, Icon, Marker, MarkerAlignment, MarkerVariant,
    };
    use foundation_ui_traits::Html;

    let search = Icon::search_marks(0x1717_17FF);
    assert_eq!(search.len(), 2);
    assert_eq!(search[0].name, "search-lens");
    assert_eq!(search[1].name, "search-handle");

    let arrow = Icon::arrow_up_marks(0x1717_17FF);
    let rotated = Icon::rotate_marks(&arrow, 90.0);
    if let [DrawingCommand::Move(start), DrawingCommand::Line(end)] =
        rotated[1].commands.as_slice()
    {
        assert!(end[0] > start[0]);
        assert!((end[1] - start[1]).abs() < 1e-4);
    } else {
        panic!("Expected rotated arrow shaft line");
    }

    let retry = Html::view_element("Button", vec![("id".into(), "retry".into())], false);
    let sep_end = Marker::new("m-end", "m-end-text")
        .with_appearance(MarkerAlignment::End, MarkerVariant::Separator)
        .with_trailing(retry)
        .render("Today", None, None);
    let ids: Vec<&str> = sep_end
        .children
        .iter()
        .filter_map(|child| {
            child
                .attributes
                .iter()
                .find(|(k, _)| k.name() == Some("id"))
                .map(|(_, v)| v.as_ref())
        })
        .collect();
    assert_eq!(ids, vec!["m-end-line-before", "m-end-text", "retry"]);
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn explorer_desktop_sidebar_uses_stacked_vertical_tabs_and_excludes_welcome() {
    use foundation_ui_runtime::action::Context;
    use foundation_ui_traits::Html;
    use foundation_ui_wire::{MountSurface, Platform};

    fn find_by_id<'a>(node: &'a Html, target: &str) -> Option<&'a Html> {
        if node
            .attributes
            .iter()
            .any(|(k, v)| k.name() == Some("id") && v.as_ref() == target)
        {
            return Some(node);
        }
        node.children
            .iter()
            .find_map(|child| find_by_id(child, target))
    }

    fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
        node.attributes
            .iter()
            .find(|(k, _)| k.name() == Some(key))
            .map(|(_, v)| v.as_ref())
    }

    fn collect_ids<'a>(node: &'a Html, out: &mut Vec<&'a str>) {
        if let Some(id) = attr(node, "id") {
            out.push(id);
        }
        for child in &node.children {
            collect_ids(child, out);
        }
    }

    let ctx = foundation_core::env::host();
    explorer::document::install_server(&ctx);
    let render = Context::for_render_on_platform(ctx, MountSurface::Native, Platform::Desktop);
    let view = explorer::catalog::initial_catalog(&render).expect("initial desktop catalog");

    assert!(find_by_id(&view, "gallery-card-Welcome").is_none());
    assert!(find_by_id(&view, "gallery-side-Welcome").is_none());
    assert!(find_by_id(&view, "gallery-cat-item-Welcome").is_none());

    assert!(find_by_id(&view, "gallery-sidebar-tabs").is_some());
    let components_tab =
        find_by_id(&view, "gallery-tab-components").expect("Components tab trigger");
    assert_eq!(attr(components_tab, "checked"), Some("true"));
    let components_body =
        find_by_id(&view, "gallery-tab-components-body").expect("Components tab body");
    assert_eq!(attr(components_body, "hidden"), Some("false"));

    assert!(find_by_id(&view, "gallery-sidebar-separator").is_some());

    let categories_tab =
        find_by_id(&view, "gallery-tab-categories").expect("Categories tab trigger");
    assert_eq!(attr(categories_tab, "checked"), Some("false"));
    let categories_body =
        find_by_id(&view, "gallery-tab-categories-body").expect("Categories tab body");
    assert_eq!(attr(categories_body, "hidden"), Some("true"));

    let side_scroll = find_by_id(&view, "gallery-side-scroll").expect("Components scroll list");
    let mut side_ids = Vec::new();
    for child in &side_scroll.children {
        collect_ids(child, &mut side_ids);
    }
    assert_eq!(side_ids.first().copied(), Some("gallery-side-Accordion"));
    assert!(!side_ids.contains(&"gallery-side-Welcome"));

    let settings_panel =
        find_by_id(&view, "gallery-cat-panel-settings").expect("Settings category panel");
    assert_eq!(attr(settings_panel, "hidden"), Some("true"));
}

#[cfg(not(target_family = "wasm"))]
#[foundation_core::valtron::valtron_test]
async fn explorer_sidebar_tabs_toggle_mutually_exclusively_and_reject_welcome() {
    use foundation_ui_runtime::action::{Context, Origin, RawInput, RawInteraction};
    use foundation_ui_wire::{MountSurface, Platform};

    let ctx = foundation_core::env::host();
    explorer::install(&ctx);
    let actions = explorer::registry::<false>().expect("local explorer actions");

    let run = |name: &str, value: &str| {
        let ctx = ctx.clone();
        let entry = actions
            .get(Origin::Host, name, MountSurface::Native)
            .expect("registered action");
        let value = value.to_owned();
        async move {
            let call =
                Context::for_action_on_platform(ctx, MountSurface::Native, Platform::Desktop, None);
            let event = RawInteraction {
                node_id: 0,
                event_name: String::new(),
                input_value: RawInput::Text(value),
                state_body: None,
            };
            entry.call_raw(&call, event).await
        }
    };

    run("component_catalog", "").await.expect("open catalog");

    assert!(
        run("select_explorer_panel", "gallery-side-Welcome")
            .await
            .is_err(),
        "Welcome must not be selectable in Explorer"
    );

    run("toggle_explorer_sidebar_tab", "gallery-tab-categories")
        .await
        .expect("open Categories tab");
    run("toggle_explorer_sidebar_tab", "gallery-cat-tab-actions")
        .await
        .expect("expand Actions category");
    run("toggle_explorer_sidebar_tab", "gallery-cat-tab-forms")
        .await
        .expect("switch to Forms category");
    run("toggle_explorer_sidebar_tab", "gallery-tab-components")
        .await
        .expect("return to Components tab");

    run("select_explorer_panel", "gallery-side-Accordion")
        .await
        .expect("open Accordion detail panel");
    run("toggle_explorer_sidebar_tab", "panel-tab-categories")
        .await
        .expect("open detail Categories tab");
    run("toggle_explorer_sidebar_tab", "panel-cat-tab-actions")
        .await
        .expect("expand detail Actions category");
    run("toggle_explorer_sidebar_tab", "panel-tab-components")
        .await
        .expect("return to detail Components tab");
}
