//! Verify component options, state, and composite helpers extracted from Explorer panels.

use foundation_ui::components::{
    charts::{
        CartesianChart, ChartCard, ChartCardHeaderLayout, ChartCategory, ChartEntrance,
        ChartReplayState, ChartSeries, LineShape,
    },
    editor::{CodeEditorSurface, CodeFoldState, CompletionPopup, DecorationTrackState},
    matches_settings_query, Dialog, DialogEntrance, DialogOptions, ResettableSetting,
    SettingsGroup, SettingsGroupSize, SettingsGroupVariant, SettingsItem, SettingsNavigationState,
    TabBarState,
};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn classes(node: &Html) -> Vec<&str> {
    node.attributes
        .iter()
        .filter(|(name, _)| name.name() == Some("class"))
        .flat_map(|(_, value)| value.split_ascii_whitespace())
        .collect()
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
}

#[test]
fn dialog_typed_options_emit_overlay_and_entrance_state() {
    let options = DialogOptions {
        overlay: false,
        overlay_closable: false,
        entrance: DialogEntrance::FadeSlide,
        ..DialogOptions::default()
    };
    let builder = Dialog::new("sample-modal", "Sample dialog")
        .with_style_class("kit-dialog-modal")
        .with_options(options);
    assert_eq!(builder.entrance(), Some(DialogEntrance::FadeSlide));

    let rendered = builder.render(Html::view_element("Text", vec![], false));
    let cls = classes(&rendered);
    assert!(cls.contains(&"kit-dialog-modal"));
    assert!(cls.contains(&"sheet-no-overlay"));
    assert!(cls.contains(&"sheet-overlay-locked"));
    assert!(!cls.contains(&"sheet-overlay-closable"));

    let closable = Dialog::new("closable-modal", "Closable")
        .with_overlay(true)
        .with_overlay_closable(true)
        .with_entrance(DialogEntrance::None)
        .render(Html::view_element("Text", vec![], false));
    let closable_cls = classes(&closable);
    assert!(!closable_cls.contains(&"sheet-no-overlay"));
    assert!(closable_cls.contains(&"sheet-overlay-closable"));
    assert!(!closable_cls.contains(&"sheet-overlay-locked"));
}

#[test]
fn tab_bar_state_manages_reorder_close_and_context_menu() {
    let mut state = TabBarState::new(["0", "1", "2"]);
    assert_eq!(state.selected(), Some("0"));
    assert_eq!(state.add_tab(), "3");
    assert_eq!(state.selected(), Some("3"));
    assert_eq!(state.keys(), &["0", "1", "2", "3"]);

    // Drag tab "3" before tab "1".
    assert!(state.move_tab("before", "3", |key| key == "1", |_| true));
    assert_eq!(state.keys(), &["0", "3", "1", "2"]);

    // Keyboard reorder tab "3" forward by one slot.
    assert!(state.move_tab("next", "3", |key| key == "3", |_| true));
    assert_eq!(state.keys(), &["0", "1", "3", "2"]);

    // Open context menu on "1" and close tabs to its right.
    assert!(state.move_tab("context", "1", |key| key == "1", |_| true));
    assert_eq!(state.context_target(), Some("1"));
    assert_eq!(state.context_index(), Some(1));
    assert!(state.edit("close-right"));
    assert_eq!(state.keys(), &["0", "1"]);
    assert_eq!(state.context_target(), None);

    // Apply overflow toggle and selection through menu ownership.
    assert!(state.apply("more", false, |k| k == "more", |_| false, |_| true));
    assert!(state.is_more_open());
    assert!(state.apply("1", false, |_| false, |k| k == "1", |_| true));
    assert_eq!(state.selected(), Some("1"));
    assert!(!state.is_more_open());
}

#[test]
fn settings_navigation_resettable_and_group_builders_work() {
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Page {
        General,
        Updates,
    }

    assert!(matches_settings_query(
        &["auto update", "install"],
        "update"
    ));
    assert!(!matches_settings_query(&["dark mode"], "update"));
    assert!(matches_settings_query(&[], ""));

    let mut nav = SettingsNavigationState::new(Page::General).with_expanded(Page::General);
    assert!(nav.is_expanded(Page::General));
    nav.select_group(Page::General, "font");
    assert_eq!(nav.active_group(), Some("font"));
    assert_eq!(nav.effective_group(), Some("font"));

    nav.set_query("  UPDATE ");
    assert_eq!(nav.normalized_query(), "update");
    assert_eq!(nav.effective_group(), None);
    let shown = nav.displayed_page(&[Page::General, Page::Updates], |page, q| {
        page == Page::Updates && matches_settings_query(&["auto update"], q)
    });
    assert_eq!(shown, Page::Updates);

    nav.clear_query();
    nav.select_page(Page::General, true);
    assert!(!nav.is_expanded(Page::General));

    let mut font_size = ResettableSetting::new(14_u64);
    assert!(!font_size.is_modified());
    assert!(!font_size.can_reset(true));
    font_size.set(18);
    assert!(font_size.is_modified());
    assert!(font_size.can_reset(true));
    assert!(!font_size.can_reset(false));
    assert!(font_size.reset());
    assert_eq!(*font_size.value(), 14);

    let row = SettingsItem::new("row-line-height", "Line Height")
        .with_utility_classes("settings-row-stack")
        .with_highlighted(true)
        .with_dimmed(true)
        .render(Html::view_element("Text", vec![], false));
    let row_cls = classes(&row);
    assert!(row_cls.contains(&"settings-row-stack"));
    assert!(row_cls.contains(&"kit-combo-highlight"));
    assert!(row_cls.contains(&"kit-carousel-dim"));

    let group = SettingsGroup::new("grp-font", "Font")
        .with_variant(SettingsGroupVariant::Fill)
        .with_size(SettingsGroupSize::Small)
        .with_box_classes("settings-group-box-gap")
        .render(vec![row]);
    let box_node = find_by_id(&group, "grp-font-box").expect("group box");
    let box_cls = classes(box_node);
    assert!(box_cls.contains(&"settings-group-fill"));
    assert!(box_cls.contains(&"settings-group-size-small"));
    assert!(box_cls.contains(&"settings-group-box-gap"));
}

#[test]
fn code_editor_fold_decoration_surface_and_completion_popup_compose() {
    let source = "fn demo() {\n    let x = 1;\n}\n";
    let mut folds = CodeFoldState::new();
    assert!(folds.toggle(source, 0));
    assert!(folds.is_folded(0));
    assert!(!folds.toggle(source, 1));
    assert_eq!(folds.classes(), vec!["editor-folded-line-0"]);

    folds.sync_with_source("let flat = 1;\n");
    assert!(!folds.is_folded(0));

    let baseline = "Color highlights important text.";
    let mut decorations = DecorationTrackState::from_baseline(baseline, &[("color", "Color")]);
    decorations.apply_edit(baseline, "New Color highlights important text.");
    assert_eq!(decorations.marks()[0].range, 4..9);
    assert_eq!(decorations.classes(), vec!["editor-mark-color-4-9"]);

    let surface = CodeEditorSurface::new("editor-content", "Code", source, "act")
        .with_extra_class("editor-font-menlo")
        .with_decorations(&decorations)
        .with_completion_bindings(
            "editor-up",
            "editor-down",
            "editor-complete-flag",
            "editor-dismiss",
        );
    let html = surface.render_live("act");
    let cls = classes(&html);
    assert!(cls.contains(&"editor-code-surface"));
    assert!(cls.contains(&"editor-font-menlo"));
    assert!(cls.contains(&"editor-decorated-view"));
    assert!(cls.contains(&"editor-mark-color-4-9"));
    assert!(cls.contains(&"editor-accept-editor-complete-flag"));

    let popup = CompletionPopup::new("editor-completion-examples")
        .with_hint("Type fl to filter.")
        .render(
            vec![Html::view_element(
                "Button",
                vec![("id".into(), "cmd-up".into())],
                false,
            )],
            vec![Html::view_element(
                "Button",
                vec![("id".into(), "sug-flag".into())],
                false,
            )],
        );
    assert_eq!(attr(&popup, "id"), Some("editor-completion-examples"));
    assert!(find_by_id(&popup, "cmd-up").is_some());
    assert!(find_by_id(&popup, "sug-flag").is_some());
}

#[test]
fn chart_card_and_replay_respect_typed_entrance_policies() {
    let categories = vec![
        ChartCategory::new("jan", "Jan"),
        ChartCategory::new("feb", "Feb"),
    ];
    let series = [ChartSeries::new("rev", "Revenue", vec![10.0, 20.0])];
    let sample = CartesianChart::new("chart-line", "Revenue", categories)
        .line(&series, LineShape::Straight)
        .expect("valid line chart");

    // Resting generation 0 with OnReplay keeps guide classes and omits entrance classes.
    let resting = ChartCard::new(
        "chart-line-card",
        "chart-line-heading",
        "Revenue",
        "chart-line-period",
        "2025",
        "chart-line-finding",
        "Up",
        "chart-line-note",
        "Note",
    )
    .with_header_layout(ChartCardHeaderLayout::Split)
    .with_plot_height("240")
    .with_plot_classes("chart-flex-plot")
    .with_entrance(ChartEntrance::OnReplay)
    .with_replay_generation(0)
    .render_chart(sample.clone())
    .expect("rendered card");

    let plot = find_by_id(&resting, "chart-line-plot").expect("extracted drawing surface");
    assert_eq!(attr(plot, "height"), Some("240"));
    let resting_cls = classes(plot);
    assert!(resting_cls.contains(&"chart-flex-plot"));
    assert!(resting_cls.contains(&"shared-x-guide"));
    assert!(!resting_cls.contains(&"draw-reveal"));
    assert!(!resting_cls.contains(&"draw-cycle-0"));

    // Generation 1 with OnReplay emits entrance animation and cycle classes.
    let mut replayed = ChartCard::new(
        "chart-line-card",
        "chart-line-heading",
        "Revenue",
        "chart-line-period",
        "2025",
        "chart-line-finding",
        "Up",
        "chart-line-note",
        "Note",
    )
    .with_plot_height("240")
    .render_chart(sample.clone())
    .expect("rendered card");
    ChartReplayState::with_generation(1)
        .with_entrance(ChartEntrance::OnReplay)
        .animate(&mut replayed);
    let replayed_plot = find_by_id(&replayed, "chart-line-plot").expect("replayed plot");
    let replayed_cls = classes(replayed_plot);
    assert!(replayed_cls.contains(&"draw-reveal"));
    assert!(replayed_cls.contains(&"draw-cycle-1"));

    // Disabled policy suppresses entrance classes even on generation 2.
    let mut disabled = ChartCard::new(
        "chart-line-card",
        "chart-line-heading",
        "Revenue",
        "chart-line-period",
        "2025",
        "chart-line-finding",
        "Up",
        "chart-line-note",
        "Note",
    )
    .render_chart(sample)
    .expect("rendered card");
    ChartReplayState::with_generation(2)
        .with_entrance(ChartEntrance::Disabled)
        .animate(&mut disabled);
    let disabled_plot = find_by_id(&disabled, "chart-line-plot").expect("disabled plot");
    let disabled_cls = classes(disabled_plot);
    assert!(disabled_cls.contains(&"shared-x-guide"));
    assert!(!disabled_cls.contains(&"draw-reveal"));
    assert!(!disabled_cls.contains(&"draw-cycle-2"));
}
