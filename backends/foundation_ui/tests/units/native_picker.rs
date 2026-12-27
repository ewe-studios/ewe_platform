//! Unit tests for the headless `NativePicker` control.

use foundation_ui::components::pickers::{
    NATIVE_DROPDOWN_CLASS, NATIVE_PICKER_CLASS, NATIVE_PICKER_COLOR_CLASS,
    NATIVE_PICKER_FONT_CLASS, NATIVE_PICKER_OPEN_FILE_CLASS, NATIVE_PICKER_OPEN_FILES_CLASS,
    NATIVE_PICKER_OPEN_FOLDER_CLASS, NATIVE_PICKER_OPEN_IMAGE_CLASS, NATIVE_PICKER_SAVE_FILE_CLASS,
    NativePicker, NativePickerKind,
};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

// WHY: Every NativePickerKind must emit its semantic host class with zero baked-in theme classes.
#[test]
fn native_picker_renders_semantic_classes_without_theme_classes() {
    let cases = [
        (NativePickerKind::OpenFile, NATIVE_PICKER_OPEN_FILE_CLASS),
        (NativePickerKind::OpenFiles, NATIVE_PICKER_OPEN_FILES_CLASS),
        (
            NativePickerKind::OpenFolder,
            NATIVE_PICKER_OPEN_FOLDER_CLASS,
        ),
        (NativePickerKind::SaveFile, NATIVE_PICKER_SAVE_FILE_CLASS),
        (NativePickerKind::OpenImage, NATIVE_PICKER_OPEN_IMAGE_CLASS),
        (NativePickerKind::ColorPanel, NATIVE_PICKER_COLOR_CLASS),
        (NativePickerKind::FontPanel, NATIVE_PICKER_FONT_CLASS),
        (NativePickerKind::Dropdown, NATIVE_DROPDOWN_CLASS),
    ];

    for (kind, expected_class) in cases {
        let picker = NativePicker::new("pick-item", "Choose", kind, "host:pick");
        assert_eq!(picker.kind(), kind);
        let node = picker.render(true);
        assert_eq!(node.tag.as_ref().and_then(|t| t.name()), Some("Button"));
        assert_eq!(attr(&node, "id"), Some("pick-item"));
        assert_eq!(attr(&node, "value"), Some("pick-item"));
        assert_eq!(attr(&node, "ewe:on:tap"), Some("host:pick"));

        let classes = attr(&node, "class").unwrap_or_default();
        let tokens: Vec<&str> = classes.split_ascii_whitespace().collect();
        assert!(tokens.contains(&NATIVE_PICKER_CLASS));
        assert!(tokens.contains(&expected_class));
        assert!(
            tokens
                .iter()
                .all(|token| !token.starts_with("kit-") && !token.starts_with("explorer-")),
            "Headless NativePicker must not bake in theme classes: {classes}"
        );
    }
}

// WHY: Caller value, utility classes, action state, and disabled state must flow through Button.
#[test]
fn native_picker_preserves_caller_value_classes_and_disabled_state() {
    let enabled_node = NativePicker::new(
        "save-doc",
        "Save document",
        NativePickerKind::SaveFile,
        "host:save",
    )
    .with_value("report.pdf")
    .with_utility_classes("custom-btn")
    .with_action_state()
    .render(true);

    assert_eq!(attr(&enabled_node, "value"), Some("report.pdf"));
    let classes = attr(&enabled_node, "class").unwrap_or_default();
    assert!(classes.contains("native-picker"));
    assert!(classes.contains("native-picker-save-file"));
    assert!(classes.contains("custom-btn"));
    assert_ne!(enabled_node.parts.len(), 0);

    let disabled_node = NativePicker::new(
        "pick-color",
        "Color",
        NativePickerKind::ColorPanel,
        "host:color",
    )
    .render(false);
    assert_eq!(attr(&disabled_node, "enabled"), Some("false"));
    assert_eq!(attr(&disabled_node, "ewe:on:tap"), None);
}
