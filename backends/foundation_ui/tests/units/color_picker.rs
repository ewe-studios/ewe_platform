//! Verify `ColorSelect` and `ColorPicker` desktop rendering, palette resolution, and sizing.

use foundation_ui::components::{
    fields::{
        ColorCardLabels, ColorChannels, ColorPalette, ColorPicker, ColorPickerPanel,
        ColorPickerPanelConfig, ColorPickerPopup, ColorPickerSize, ColorPickerTab, ColorSelect,
        ColorSelectOptions, ColorSwatch, ColorSwatchRow, RgbColor,
    },
    Button,
};
use foundation_ui_traits::Html;

fn attribute<'a>(node: &'a Html, name: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(key, _)| key.name() == Some(name))
        .map(|(_, value)| &**value)
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attribute(node, "id") == Some(id) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
}

fn text_content(node: &Html) -> Option<&str> {
    node.children.iter().find_map(|child| child.text.as_deref())
}

#[test]
fn color_picker_sizes_and_kit_palette_resolve_expected_values() {
    assert_eq!(
        ColorPickerSize::all(),
        [
            ColorPickerSize::XSmall,
            ColorPickerSize::Small,
            ColorPickerSize::Medium,
            ColorPickerSize::Large,
        ]
    );
    assert_eq!(
        ColorPickerSize::from_key("size-xs"),
        Some(ColorPickerSize::XSmall)
    );
    assert_eq!(
        ColorPickerSize::from_key("size-sm"),
        Some(ColorPickerSize::Small)
    );
    assert_eq!(
        ColorPickerSize::from_key("size-md"),
        Some(ColorPickerSize::Medium)
    );
    assert_eq!(
        ColorPickerSize::from_key("size-lg"),
        Some(ColorPickerSize::Large)
    );
    assert_eq!(ColorPickerSize::from_key("size-xl"), None);
    assert_eq!(
        (
            ColorPickerSize::Large.trigger_side(),
            ColorPickerSize::Large.field_height(),
            ColorPickerSize::Large.swatch_side(),
        ),
        (44, 44, 20)
    );

    let palette = ColorPalette::kit();
    assert_eq!(
        palette.resolve_swatch("color-picker", "color-picker-swatch-dc2626"),
        Some(RgbColor::new(0x00dc_2626))
    );
    assert_eq!(
        palette.resolve_swatch("color-picker", "color-picker-swatch-dc2626/dark"),
        Some(RgbColor::new(0x00f8_7171))
    );
    assert_eq!(
        palette.resolve_swatch("color-picker", "color-picker-shade-ef4444"),
        Some(RgbColor::new(0x00ef_4444))
    );
    assert_eq!(
        palette.resolve_swatch("color-picker", "color-picker-swatch-#dc2626"),
        None
    );
    assert_eq!(
        palette.resolve_swatch("color-picker", "other-shade-ef4444"),
        None
    );
}

#[test]
fn color_select_trigger_renders_filled_and_empty_states() {
    let indigo = RgbColor::parse("#6366F1").expect("Valid indigo color");
    let filled = ColorSelect::new(Some(indigo));
    let options = ColorSelectOptions {
        size: ColorPickerSize::Small,
        attach_state: true,
        ..ColorSelectOptions::default()
    };
    let tree = filled.render_trigger("color-picker-first", "on_change", &options);
    let trigger = find_by_id(&tree, "color-picker-first").expect("Trigger button exists");
    assert_eq!(attribute(trigger, "value"), Some("#6366F1"));
    assert_eq!(
        attribute(trigger, "class"),
        Some("picker-field picker-height-24 center-face button-with-content-trigger")
    );
    assert_ne!(trigger.parts.len(), 0);

    let swatch = find_by_id(&tree, "color-picker-first-swatch").expect("Swatch chip exists");
    assert_eq!(
        attribute(swatch, "class"),
        Some("picker-chip picker-square-14 color-fill-6366f1ff")
    );
    let label = find_by_id(&tree, "color-picker-first-value").expect("Value text exists");
    assert_eq!(
        attribute(label, "class"),
        Some("kit-combo-label picker-value")
    );
    assert_eq!(text_content(label), Some("#6366F1"));
    let caret = find_by_id(&tree, "color-picker-first-caret").expect("Caret icon exists");
    assert_eq!(attribute(caret, "width"), Some("14"));
    assert_eq!(attribute(caret, "height"), Some("14"));

    let empty = ColorSelect::new(None);
    let empty_tree = empty.render_trigger(
        "color-picker-second",
        "on_change",
        &ColorSelectOptions {
            size: ColorPickerSize::Large,
            enabled: false,
            ..ColorSelectOptions::default()
        },
    );
    let empty_trigger = find_by_id(&empty_tree, "color-picker-second").expect("Empty trigger");
    assert_eq!(attribute(empty_trigger, "value"), None);
    assert_eq!(attribute(empty_trigger, "enabled"), Some("false"));
    assert_eq!(attribute(empty_trigger, "ewe:on:tap"), None);

    let empty_swatch = find_by_id(&empty_tree, "color-picker-second-swatch").expect("Empty swatch");
    assert_eq!(
        attribute(empty_swatch, "class"),
        Some("picker-chip picker-square-20 picker-empty")
    );
    let empty_caret = find_by_id(&empty_tree, "color-picker-second-caret").expect("Empty caret");
    assert_eq!(attribute(empty_caret, "width"), Some("16"));
    assert_eq!(attribute(empty_caret, "height"), Some("16"));
}

#[test]
fn color_card_renders_committed_color_and_opacity() {
    let indigo = RgbColor::new(0x0063_66f1);
    let picker = ColorPicker::new("color-picker-accent", "Accent color", indigo, "on_change")
        .with_opacity(50);
    assert_eq!(picker.opacity(), 50);

    let labels = ColorCardLabels {
        title: "Accent color".into(),
        help: "Used for primary actions and highlights.".into(),
        selected: "Selected color".into(),
        placeholder: "Pick a color".into(),
    };
    let card = picker.render_card(
        "color-picker",
        Button::new("color-picker-accent", "Accent color", "on_cmd").with_action_state(),
        &labels,
        ColorPickerSize::XSmall,
    );

    assert!(find_by_id(&card, "color-picker-card").is_some());
    assert_eq!(
        text_content(find_by_id(&card, "color-picker-accent-label").expect("Title")),
        Some("Accent color")
    );
    assert_eq!(
        text_content(find_by_id(&card, "color-picker-accent-help").expect("Help")),
        Some("Used for primary actions and highlights.")
    );
    assert_eq!(
        text_content(find_by_id(&card, "color-picker-selected-label").expect("Selected")),
        Some("Selected color")
    );
    assert_eq!(
        text_content(find_by_id(&card, "color-picker-accent-value").expect("Hex readout")),
        Some("#6366F180")
    );

    let accent = find_by_id(&card, "color-picker-accent").expect("Accent button");
    assert_eq!(
        attribute(accent, "class"),
        Some("picker-accent picker-square-16 color-fill-6366f180 button-with-content-trigger")
    );
    let sample = find_by_id(&card, "color-picker-sample").expect("Sample box");
    assert_eq!(
        attribute(sample, "class"),
        Some("picker-sample color-fill-6366f180")
    );
}

#[test]
fn color_panel_and_popover_render_palette_hsla_and_conditional_hex_footer() {
    let config = ColorPickerPanelConfig::new(
        "color-picker",
        "on_change",
        Button::new("color-picker-palette", "Palette", "on_cmd"),
        Button::new("color-picker-hsla", "HSLA", "on_cmd"),
    )
    .with_action_state(true);

    let empty = ColorSelect::new(None);
    let empty_palette = empty.render_panel(&config, ColorPickerTab::Palette, false);
    assert!(find_by_id(&empty_palette, "color-picker-row-featured").is_some());
    assert!(find_by_id(&empty_palette, "color-picker-row-last").is_none());
    assert!(find_by_id(&empty_palette, "color-picker-row-stone").is_some());
    assert!(find_by_id(&empty_palette, "color-picker-hex").is_none());
    assert!(find_by_id(&empty_palette, "color-picker-preview").is_none());

    let themed = find_by_id(&empty_palette, "color-picker-swatch-dc2626").expect("Featured swatch");
    assert_eq!(
        attribute(themed, "class"),
        Some("picker-tile preview-on-hover themed-swatch color-fill-dc2626ff-f87171ff")
    );
    assert_ne!(themed.parts.len(), 0);

    let mut selected = ColorSelect::new(Some(RgbColor::new(0x0063_66f1)));
    assert!(selected.adjust(ColorChannels {
        hue: 213,
        saturation: 94,
        lightness: 68,
        alpha: 80,
    }));
    let popup = selected
        .render_popover(
            "color-picker-popup",
            "Choose a value",
            "color-picker-first",
            &config,
            ColorPickerTab::Hsla,
            true,
        )
        .expect("Open popover renders");
    assert_eq!(
        attribute(&popup, "class"),
        Some("popover popup-anchor-color-picker-first picker-popover popup-gap-4 popup-bounded dismiss-on-trigger")
    );
    assert_eq!(
        attribute(
            find_by_id(&popup, "color-picker-hsla").expect("HSLA tab"),
            "class"
        ),
        Some("picker-tab picker-current center-face")
    );
    assert_eq!(
        attribute(
            find_by_id(&popup, "color-picker-palette").expect("Palette tab"),
            "class"
        ),
        Some("picker-tab center-face")
    );
    assert_eq!(
        text_content(find_by_id(&popup, "color-picker-alpha-value").expect("Alpha value")),
        Some("80")
    );
    assert!(find_by_id(&popup, "color-picker-hue").is_some());
    assert!(find_by_id(&popup, "color-picker-saturation").is_some());
    assert!(find_by_id(&popup, "color-picker-lightness").is_some());
    assert!(find_by_id(&popup, "color-picker-alpha").is_some());
    assert_eq!(
        attribute(
            find_by_id(&popup, "color-picker-hue").expect("Hue slider"),
            "class"
        ),
        Some("picker-channel-slider picker-slider-hue")
    );
    assert_eq!(
        attribute(
            find_by_id(&popup, "color-picker-alpha").expect("Alpha slider"),
            "class"
        ),
        Some("picker-channel-slider picker-slider-alpha picker-hsla-h-213 picker-hsla-s-94 picker-hsla-l-68")
    );

    let hex_input = find_by_id(&popup, "color-picker-hex").expect("Hex input");
    assert_eq!(
        attribute(hex_input, "class"),
        Some("text-input selectable-input picker-hex input-uppercase-ascii focus-on-update")
    );
}

#[test]
fn custom_palette_renders_through_color_picker() {
    const FEATURED: [ColorSwatch; 2] = [
        ColorSwatch::new(RgbColor::new(0x0011_2233)),
        ColorSwatch::themed(RgbColor::new(0x0044_5566), RgbColor::new(0x0077_8899)),
    ];
    const SHADES: [RgbColor; 2] = [RgbColor::new(0x00aa_bbcc), RgbColor::new(0x00dd_eeff)];
    const ROWS: [ColorSwatchRow<'static>; 1] = [ColorSwatchRow {
        name: "custom",
        colors: &SHADES,
    }];
    let palette = ColorPalette::new(&FEATURED, &ROWS);
    let grid = ColorPicker::render_swatch_grid("brand", &palette, "brand_pick", false);

    assert!(find_by_id(&grid, "brand-row-featured").is_some());
    assert!(find_by_id(&grid, "brand-row-last").is_none());
    assert!(find_by_id(&grid, "brand-row-custom").is_some());
    let plain = find_by_id(&grid, "brand-swatch-112233").expect("Plain swatch");
    assert_eq!(
        attribute(plain, "class"),
        Some("picker-tile preview-on-hover color-fill-112233ff")
    );
    assert_eq!(plain.parts.len(), 0);
    assert_eq!(
        attribute(
            find_by_id(&grid, "brand-swatch-445566").expect("Themed swatch"),
            "class"
        ),
        Some("picker-tile preview-on-hover themed-swatch color-fill-445566ff-778899ff")
    );
    assert!(find_by_id(&grid, "brand-shade-ddeeff").is_some());
}

#[test]
fn standalone_color_picker_panel_and_popup_render_independently() {
    let config = ColorPickerPanelConfig::new(
        "standalone",
        "pick_color",
        Button::new("standalone-palette", "Palette", "pick_tab"),
        Button::new("standalone-hsla", "HSLA", "pick_tab"),
    );
    let panel = ColorPickerPanel::new(config)
        .with_displayed(Some(RgbColor::new(0x0063_66f1)))
        .with_channels(ColorChannels {
            hue: 239,
            saturation: 84,
            lightness: 67,
            alpha: 100,
        })
        .with_draft("#6366F1")
        .with_tab(ColorPickerTab::Hsla)
        .with_utility_classes("custom-panel");

    let panel_tree = panel.render();
    assert_eq!(attribute(&panel_tree, "class"), Some("custom-panel"));
    assert!(find_by_id(&panel_tree, "standalone-hue").is_some());
    assert!(find_by_id(&panel_tree, "standalone-hex").is_some());

    let popup_tree = ColorPickerPopup::new(
        "standalone-popup",
        "Choose a color",
        "standalone-trigger",
        panel,
    )
    .with_utility_classes("custom-popup")
    .render()
    .expect("Popup renders");
    assert_eq!(
        attribute(&popup_tree, "class"),
        Some("popover popup-anchor-standalone-trigger picker-popover popup-gap-4 popup-bounded dismiss-on-trigger custom-popup")
    );
    assert!(find_by_id(&popup_tree, "standalone-alpha").is_some());
}
