//! Verify `Form` and `FormField` layouts, labels, validation states, actions, and disabled controls.

use foundation_ui::{
    components::{
        Button, CancelButton, Checkbox, Form, FormField, FormLabelPlacement, InputGroup,
        SubmitButton, Switch, TextInput, TextInputSize, Textarea,
    },
    shared::ui_base::{CheckState, SwitchState},
};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
}

fn has_class(node: &Html, expected: &str) -> bool {
    attr(node, "class")
        .is_some_and(|classes| classes.split_whitespace().any(|class| class == expected))
}

fn text_content(node: &Html) -> Option<&str> {
    node.children.iter().find_map(|child| child.text.as_deref())
}

#[test]
fn form_field_renders_above_below_and_horizontal_label_placements() {
    let input = TextInput::new("profile-name", "Name").render("Jason Lee");

    // Verify default Above placement puts the label before the control.
    let above = FormField::new("profile-name-field", "Name")
        .with_utility_classes("custom-field")
        .render(input.clone());
    assert_eq!(above.tag, Some("Stack".into()));
    assert_eq!(attr(&above, "id"), Some("profile-name-field"));
    assert_eq!(attr(&above, "class"), Some("form-field custom-field"));
    assert_eq!(above.children.len(), 2);
    assert_eq!(
        attr(&above.children[0], "id"),
        Some("profile-name-field-label")
    );
    assert_eq!(text_content(&above.children[0]), Some("Name"));
    assert_eq!(attr(&above.children[1], "id"), Some("profile-name"));

    // Verify Below placement puts the control before the label.
    let below = FormField::new("profile-name-field", "Name")
        .with_label_placement(FormLabelPlacement::Below)
        .render(input.clone());
    assert_eq!(attr(&below, "class"), Some("form-field"));
    assert_eq!(below.children.len(), 2);
    assert_eq!(attr(&below.children[0], "id"), Some("profile-name"));
    assert_eq!(
        attr(&below.children[1], "id"),
        Some("profile-name-field-label")
    );

    // Verify Horizontal placement builds a row with sized label and control columns.
    let horizontal = FormField::new("profile-name-field", "Name")
        .with_label_placement(FormLabelPlacement::Horizontal)
        .with_label_width(140)
        .with_helper("Enter your full legal name.")
        .render(input);
    assert!(has_class(&horizontal, "form-field"));
    assert!(has_class(&horizontal, "form-field-horizontal"));
    assert_eq!(horizontal.children.len(), 1);

    let row = &horizontal.children[0];
    assert_eq!(attr(row, "axis"), Some("horizontal"));
    assert_eq!(attr(row, "align"), Some("start"));
    assert!(has_class(row, "form-field-horizontal-row"));

    let label_slot =
        find_by_id(row, "profile-name-field-label-slot").expect("Label slot must exist");
    assert_eq!(attr(label_slot, "width"), Some("140"));
    assert!(has_class(label_slot, "form-field-label-col"));
    assert_eq!(
        text_content(
            find_by_id(label_slot, "profile-name-field-label").expect("Label text must exist")
        ),
        Some("Name")
    );

    let control_col =
        find_by_id(row, "profile-name-field-control-col").expect("Control column must exist");
    assert!(has_class(control_col, "form-field-control-col"));
    assert!(find_by_id(control_col, "profile-name").is_some());
    assert_eq!(
        text_content(
            find_by_id(control_col, "profile-name-field-helper").expect("Helper text must exist")
        ),
        Some("Enter your full legal name.")
    );

    // Verify an empty horizontal label keeps its alignment width without a label node.
    let choice = FormField::new("newsletter-field", "")
        .with_label_placement(FormLabelPlacement::Horizontal)
        .with_label_width(140)
        .render(
            Checkbox::new("newsletter", "Subscribe", "host:toggle")
                .render(CheckState::Unchecked, true),
        );
    let empty_slot =
        find_by_id(&choice, "newsletter-field-label-slot").expect("Empty label slot must exist");
    assert_eq!(attr(empty_slot, "width"), Some("140"));
    assert!(empty_slot.children.is_empty());
}

#[test]
fn form_field_renders_required_indicator_descriptions_and_validation_errors() {
    let valid_input = TextInput::new("email-input", "Email")
        .with_placeholder("name@example.test")
        .render("");

    // Verify required state wraps the label and asterisk inside one row.
    let required_with_helper = FormField::new("email-field", "Email")
        .with_required(true)
        .with_helper("We send account alerts here.")
        .render(valid_input);
    assert!(!has_class(&required_with_helper, "form-field-invalid"));
    let label_row =
        find_by_id(&required_with_helper, "email-field-label-row").expect("Label row must render");
    assert_eq!(attr(label_row, "axis"), Some("horizontal"));
    assert!(has_class(label_row, "form-field-label-row"));
    assert_eq!(
        text_content(find_by_id(label_row, "email-field-label").expect("Label must render")),
        Some("Email")
    );
    assert_eq!(
        text_content(
            find_by_id(label_row, "email-field-required").expect("Required marker must render")
        ),
        Some("*")
    );
    assert_eq!(
        text_content(
            find_by_id(&required_with_helper, "email-field-helper").expect("Helper must render")
        ),
        Some("We send account alerts here.")
    );
    assert!(find_by_id(&required_with_helper, "email-field-error").is_none());

    // Verify an error icon without an error message stays hidden.
    let icon_without_error = FormField::new("notes-field", "Notes")
        .with_error_icon("/explorer-media/circle-x.svg")
        .with_helper("Optional summary.")
        .render(Textarea::new("notes-input", "Notes").render("", true));
    assert!(!has_class(&icon_without_error, "form-field-invalid"));
    assert!(find_by_id(&icon_without_error, "notes-field-error-row").is_none());
    assert!(find_by_id(&icon_without_error, "notes-field-error-icon").is_none());
    assert!(find_by_id(&icon_without_error, "notes-field-helper").is_some());

    // Verify an error message overrides helper text and displays the error icon.
    let invalid_input = TextInput::new("email-input", "Email")
        .with_invalid(true)
        .render("bad-email");
    let invalid_field = FormField::new("email-field", "Email")
        .with_required(true)
        .with_label_placement(FormLabelPlacement::Horizontal)
        .with_label_width(120)
        .with_helper("We send account alerts here.")
        .with_error("Enter a valid email address.")
        .with_error_icon("/explorer-media/circle-x.svg")
        .render(invalid_input);

    assert!(has_class(&invalid_field, "form-field-invalid"));
    assert!(has_class(&invalid_field, "form-field-horizontal"));
    assert!(find_by_id(&invalid_field, "email-field-helper").is_none());

    let error_row =
        find_by_id(&invalid_field, "email-field-error-row").expect("Error row must render");
    assert_eq!(attr(error_row, "axis"), Some("horizontal"));
    assert!(has_class(error_row, "form-field-error-row"));

    let error_icon =
        find_by_id(error_row, "email-field-error-icon").expect("Error icon must render");
    assert_eq!(attr(error_icon, "width"), Some("14"));
    assert_eq!(attr(error_icon, "height"), Some("14"));
    assert!(has_class(error_icon, "form-field-error-icon"));

    let error_text = find_by_id(error_row, "email-field-error").expect("Error text must render");
    assert!(has_class(error_text, "form-field-error"));
    assert_eq!(
        text_content(error_text),
        Some("Enter a valid email address.")
    );
}

#[test]
fn form_renders_vertical_grid_full_width_sizes_and_footer_layouts() {
    let f1 = FormField::new("f1", "First").render(TextInput::new("i1", "First").render("A"));
    let f2 = FormField::new("f2", "Second").render(TextInput::new("i2", "Second").render("B"));
    let f3 = FormField::new("f3", "Third").render(TextInput::new("i3", "Third").render("C"));
    let banner = Html::view_element("Stack", vec![("id".into(), "full-banner".into())], false);
    let footer = Html::view_element("Stack", vec![("id".into(), "form-actions".into())], false);

    // Verify column counts below two render as a single vertical column.
    let single = Form::new("single-form")
        .with_columns(0)
        .with_utility_classes("")
        .with_fields([f1.clone(), f2.clone()])
        .with_full_width_field(banner.clone())
        .with_footer(footer.clone())
        .render();
    assert_eq!(attr(&single, "id"), Some("single-form"));
    assert_eq!(attr(&single, "class"), Some("form"));
    assert!(!has_class(&single, "form-multi-column"));
    assert_eq!(single.children.len(), 4);
    assert_eq!(attr(&single.children[0], "id"), Some("f1"));
    assert_eq!(attr(&single.children[1], "id"), Some("f2"));
    assert_eq!(attr(&single.children[2], "id"), Some("full-banner"));
    assert_eq!(attr(&single.children[3], "id"), Some("single-form-footer"));
    assert!(has_class(&single.children[3], "form-footer"));

    // Verify every size class maps to its expected utility class.
    for (size, expected_class) in [
        (TextInputSize::XSmall, "form-xsmall"),
        (TextInputSize::Small, "form-small"),
        (TextInputSize::Medium, "form-medium"),
        (TextInputSize::Large, "form-large"),
    ] {
        let sized = Form::new("sized-form")
            .with_size(size)
            .with_utility_classes("custom-grid")
            .render();
        assert!(has_class(&sized, "form"));
        assert!(has_class(&sized, expected_class));
        assert!(has_class(&sized, "custom-grid"));
    }

    // Verify multi-column grid packs rows, flushes partial rows before full-width items, and pads trailing columns.
    let grid = Form::new("grid-form")
        .with_columns(3)
        .with_size(TextInputSize::Large)
        .with_field(f1.clone())
        .with_full_width_field(banner)
        .with_fields([f1, f2, f3.clone(), f3])
        .with_footer(footer)
        .render();

    assert!(has_class(&grid, "form"));
    assert!(has_class(&grid, "form-multi-column"));
    assert!(has_class(&grid, "form-large"));
    assert_eq!(grid.children.len(), 5);

    // Row 0 has one field plus two empty padding columns.
    let row0 = find_by_id(&grid, "grid-form-row-0").expect("Row 0 must exist");
    assert!(has_class(row0, "form-row"));
    assert_eq!(row0.children.len(), 3);
    assert!(row0.children.iter().all(|cell| has_class(cell, "form-col")));
    assert!(!row0.children[0].children.is_empty());
    assert!(row0.children[1].children.is_empty());
    assert!(row0.children[2].children.is_empty());

    // Row 1 holds the full-width field.
    let row1 = find_by_id(&grid, "grid-form-row-1").expect("Row 1 must exist");
    assert!(has_class(row1, "form-row-full"));
    assert!(find_by_id(row1, "full-banner").is_some());

    // Row 2 packs three fields cleanly.
    let row2 = find_by_id(&grid, "grid-form-row-2").expect("Row 2 must exist");
    assert_eq!(row2.children.len(), 3);
    assert!(row2.children.iter().all(|cell| cell.children.len() == 1));

    // Row 3 holds one trailing field and two empty padding columns.
    let row3 = find_by_id(&grid, "grid-form-row-3").expect("Row 3 must exist");
    assert_eq!(row3.children.len(), 3);
    assert_eq!(row3.children[0].children.len(), 1);
    assert!(row3.children[1].children.is_empty());
    assert!(row3.children[2].children.is_empty());

    // Footer follows all grid rows.
    let footer_row = find_by_id(&grid, "grid-form-footer").expect("Footer must exist");
    assert!(has_class(footer_row, "form-footer"));
    assert!(find_by_id(footer_row, "form-actions").is_some());
}

#[test]
fn form_submit_reset_and_disabled_states_gate_interactions() {
    let disabled_name = FormField::new("name-field", "Name")
        .with_helper("Locked by administrator.")
        .render(TextInput::new("name-input", "Name").render_enabled("Jason Lee", false));

    let disabled_bio = FormField::new("bio-field", "Bio")
        .with_error("Read-only draft.")
        .render(
            Textarea::new("bio-input", "Bio")
                .with_change("host:bio_change")
                .render("Locked bio", false),
        );

    let disabled_group = InputGroup::new(
        "handle-group",
        TextInput::new("handle-input", "Handle").with_change("host:handle_change"),
    )
    .with_inline_start(InputGroup::addon_text("handle-prefix", "@"))
    .render_frame("jason", false);

    let disabled_switch =
        Switch::new("notify-switch", "Notifications", "host:notify").render(SwitchState {
            checked: true,
            enabled: false,
        });

    let disabled_checkbox = Checkbox::new("terms-check", "Accept terms", "host:terms")
        .with_visible_label()
        .render(CheckState::Checked, false);

    let enabled_footer = Html::view_element(
        "Stack",
        vec![
            ("id".into(), "enabled-actions".into()),
            ("axis".into(), "horizontal".into()),
        ],
        false,
    );
    let mut enabled_actions = enabled_footer;
    enabled_actions.children = vec![
        SubmitButton::new("form-submit", "Save", "host:save")
            .with_value("submit")
            .render(true),
        Button::new("form-reset", "Reset", "host:reset")
            .with_value("reset")
            .render(true),
        CancelButton::new("form-cancel", "Cancel", "host:cancel").render(true),
    ];

    let active_form = Form::new("account-form")
        .with_field(disabled_name)
        .with_field(disabled_bio)
        .with_field(disabled_group)
        .with_field(disabled_switch)
        .with_field(disabled_checkbox)
        .with_footer(enabled_actions)
        .render();

    // Verify disabled controls preserve values while omitting active handlers.
    let name_node = find_by_id(&active_form, "name-input").expect("Name input must render");
    assert_eq!(attr(name_node, "enabled"), Some("false"));
    assert_eq!(attr(name_node, "value"), Some("Jason Lee"));

    let bio_node = find_by_id(&active_form, "bio-input").expect("Bio textarea must render");
    assert_eq!(attr(bio_node, "enabled"), Some("false"));
    assert!(attr(bio_node, "ewe:on:change").is_none());

    let group_node = find_by_id(&active_form, "handle-group").expect("Input group must render");
    assert!(has_class(group_node, "input-group-disabled"));
    let handle_node = find_by_id(group_node, "handle-input").expect("Handle input must render");
    assert_eq!(attr(handle_node, "enabled"), Some("false"));
    assert!(attr(handle_node, "ewe:on:change").is_none());

    let switch_node = find_by_id(&active_form, "notify-switch").expect("Switch must render");
    assert_eq!(attr(switch_node, "enabled"), Some("false"));
    assert!(attr(switch_node, "ewe:on:change").is_none());

    let checkbox_node = find_by_id(&active_form, "terms-check").expect("Checkbox must render");
    assert_eq!(attr(checkbox_node, "enabled"), Some("false"));
    assert!(attr(checkbox_node, "ewe:on:change").is_none());

    // Verify enabled submit, reset, and cancel actions bind tap handlers.
    let submit_btn = find_by_id(&active_form, "form-submit").expect("Submit button must render");
    assert_eq!(submit_btn.tag, Some("SubmitButton".into()));
    assert_eq!(attr(submit_btn, "enabled"), Some("true"));
    assert_eq!(attr(submit_btn, "value"), Some("submit"));
    assert_eq!(attr(submit_btn, "ewe:on:tap"), Some("host:save"));

    let reset_btn = find_by_id(&active_form, "form-reset").expect("Reset button must render");
    assert_eq!(reset_btn.tag, Some("Button".into()));
    assert_eq!(attr(reset_btn, "enabled"), Some("true"));
    assert_eq!(attr(reset_btn, "value"), Some("reset"));
    assert_eq!(attr(reset_btn, "ewe:on:tap"), Some("host:reset"));

    let cancel_btn = find_by_id(&active_form, "form-cancel").expect("Cancel button must render");
    assert_eq!(cancel_btn.tag, Some("CancelButton".into()));
    assert_eq!(attr(cancel_btn, "enabled"), Some("true"));
    assert_eq!(attr(cancel_btn, "ewe:on:tap"), Some("host:cancel"));

    // Verify disabled submit and reset buttons suppress tap handlers.
    let mut disabled_actions = Html::view_element(
        "Stack",
        vec![("id".into(), "disabled-actions".into())],
        false,
    );
    disabled_actions.children = vec![
        Button::submit("form-submit-off", "Save", "host:save").render(false),
        Button::new("form-reset-off", "Reset", "host:reset")
            .with_value("reset")
            .render(false),
    ];
    let locked_form = Form::new("locked-form")
        .with_footer(disabled_actions)
        .render();

    let submit_off =
        find_by_id(&locked_form, "form-submit-off").expect("Disabled submit must render");
    assert_eq!(submit_off.tag, Some("SubmitButton".into()));
    assert_eq!(attr(submit_off, "enabled"), Some("false"));
    assert!(attr(submit_off, "ewe:on:tap").is_none());

    let reset_off = find_by_id(&locked_form, "form-reset-off").expect("Disabled reset must render");
    assert_eq!(attr(reset_off, "enabled"), Some("false"));
    assert!(attr(reset_off, "ewe:on:tap").is_none());
}
