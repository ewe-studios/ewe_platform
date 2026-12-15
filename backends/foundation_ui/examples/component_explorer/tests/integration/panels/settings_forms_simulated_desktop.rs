//! Check desktop window measurements, accessibility and same-session routes.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use crate::{
    settings_workflows::protocol::{Preference, QuantityCase},
    simulated_settings_forms::{click, enter, erase, preference_name, quantity_name},
};

fn activate(host: &mut HeadlessDesktop, target: &str) {
    assert!(enter(host, target), "Activate {target}");
}

fn expect_text(host: &mut HeadlessDesktop, target: &str, text: &str) {
    assert_eq!(host.named_text(target).as_deref(), Some(text), "{target}");
}

#[valtron_test]
async fn empty_stock_search_keeps_the_original_320_pixel_result_height() {
    for server in [false, true] {
        let mut desktop = crate::explorer(server).await;
        assert!(desktop.enter_named("catalog-components"));
        crate::type_into(&mut desktop, "component-search", "command");
        assert!(desktop.enter_named("Command"));
        assert!(desktop.focus_named("command-stock-trigger"));
        desktop.press_key("down");
        desktop.redraw();
        let original = desktop
            .named_bounds("command-stock-results")
            .expect("Lay out stock results");
        assert_eq!(original.size.height, px(320.));
        crate::type_into(&mut desktop, "command-stock-query", "zzz");
        let empty = desktop
            .named_bounds("command-stock-results")
            .expect("Lay out empty stock results");
        assert_eq!(empty.size.height, original.size.height);
    }
}

#[valtron_test]
async fn filtered_food_results_lay_out_broccoli_without_carrot() {
    for server in [false, true] {
        let mut desktop = crate::explorer(server).await;
        assert!(desktop.enter_named("catalog-components"));
        assert!(desktop.enter_named("Combobox"));
        activate(&mut desktop, "combobox-food-trigger");
        crate::type_into(&mut desktop, "combobox-food-query", "bro");
        assert!(desktop.named_bounds("combobox-food-broccoli").is_some());
        assert!(desktop.named_bounds("combobox-food-carrot").is_none());
    }
}

#[valtron_test]
async fn visiting_all_six_workflows_in_one_session_keeps_their_results_independent() {
    use Preference::{Editable, LockedOff, LockedOn};
    use QuantityCase::{Correction, Range, TrailingText};

    for server in [false, true] {
        let mut desktop = crate::explorer(server).await;
        activate(&mut desktop, "catalog-stories");
        for (example, expected) in [
            (Editable, "Accepted changes: 1"),
            (LockedOff, "Accepted changes: 0"),
            (LockedOn, "Accepted changes: 0"),
        ] {
            activate(&mut desktop, preference_name(example));
            assert!(click(&mut desktop, "product-updates-switch"));
            expect_text(&mut desktop, "accepted-setting-changes", expected);
            activate(&mut desktop, "show-catalog");
        }
        for (example, invalid, message) in [
            (Range, "2001", "Quantity must be between 1 and 2000."),
            (Correction, "2001", "Quantity must be between 1 and 2000."),
            (TrailingText, "15x", "Quantity must contain a whole number."),
        ] {
            activate(&mut desktop, quantity_name(example));
            let customer = desktop.named_value("customer-name");
            assert!(erase(&mut desktop, "order-quantity"));
            crate::type_into(&mut desktop, "order-quantity", invalid);
            expect_text(&mut desktop, "quantity-feedback", message);
            assert_eq!(desktop.named_value("customer-name"), customer);
            for _ in invalid.chars() {
                desktop.press_key("backspace");
            }
            crate::type_into(&mut desktop, "order-quantity", "1250");
            expect_text(&mut desktop, "order-receipt", "Order quantity: 1250");
            expect_text(&mut desktop, "accepted-order-count", "Accepted orders: 1");
            activate(&mut desktop, "show-catalog");
        }
    }
}

#[valtron_test]
async fn returning_from_related_settings_exposes_the_mixed_accessible_checkbox() {
    for server in [false, true] {
        let mut desktop = crate::explorer(server).await;
        activate(&mut desktop, "catalog-components");
        crate::type_into(&mut desktop, "component-search", "check");
        assert!(click(&mut desktop, "Checkbox"));
        assert!(click(&mut desktop, "checkbox-notes"));
        activate(&mut desktop, "related-product-updates");
        assert!(click(&mut desktop, "product-updates-switch"));
        expect_text(
            &mut desktop,
            "accepted-setting-changes",
            "Accepted changes: 1",
        );
        activate(&mut desktop, "show-catalog");
        expect_text(&mut desktop, "checkbox-selected-count", "Selected 1 of 2");
        assert_eq!(desktop.checked_flag("checkbox-notes"), Some(true));
        assert_eq!(desktop.checked_flag("checkbox-photos"), Some(false));
        let tree: serde_json::Value = serde_json::from_str(
            &desktop
                .current_accessibility_tree()
                .expect("Read the accessibility tree"),
        )
        .expect("Decode the accessibility tree");
        let mixed = tree["nodes"]
            .as_object()
            .expect("Read the accessible nodes")
            .values()
            .map(|node| &node["aria"])
            .find(|aria| aria["label"] == "All files" && aria["role"] == "CheckBox")
            .expect("Find the accessible All files checkbox");
        if cfg!(target_os = "macos") {
            assert_eq!(mixed["numeric_value"], 2.0);
        } else {
            assert_eq!(mixed["toggled"], "Mixed");
        }
        activate(&mut desktop, "panel-back");
        assert_eq!(
            desktop.named_value("component-search").as_deref(),
            Some("check")
        );
        assert_eq!(desktop.focused_name().as_deref(), Some("Checkbox"));
    }
}

#[valtron_test]
async fn form_and_order_fields_stay_readable_across_the_desktop_widths() {
    for server in [false, true] {
        let mut desktop = crate::explorer(server).await;
        assert!(desktop.enter_named("catalog-components"));
        assert!(desktop.enter_named("Form"));
        desktop.resize(size(px(1320.), px(1000.)));
        expect_readable_field(&desktop, "form-email");
        activate(&mut desktop, "panel-back");
        activate(&mut desktop, "catalog-stories");
        activate(&mut desktop, "quantity-range");
        expect_readable_field(&desktop, "customer-name");
        expect_readable_field(&desktop, "order-quantity");
        desktop.resize(size(px(390.), px(740.)));
        let name = desktop
            .named_bounds("customer-name")
            .expect("Lay out the narrow Customer name field");
        assert!(
            name.size.width >= px(250.) && name.right() <= px(390.),
            "{name:?}"
        );
    }
}

fn expect_readable_field(desktop: &HeadlessDesktop, field: &str) {
    let bounds = desktop
        .named_bounds(field)
        .unwrap_or_else(|| panic!("Lay out {field}"));
    assert!(
        (px(280.)..=px(400.)).contains(&bounds.size.width),
        "{field}: {bounds:?}"
    );
    assert!(bounds.size.height >= px(44.), "{field}: {bounds:?}");
}
