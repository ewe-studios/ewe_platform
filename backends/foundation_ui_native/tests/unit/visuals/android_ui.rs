//! Unit tests for Android UI hierarchy parsing, bounds math, input escaping, and configuration.

use std::time::Duration;

use foundation_ui_native::inspect::visual::{
    encode_adb_input_text, AndroidBounds, AndroidUiConfig, AndroidUiHierarchy,
};

#[test]
fn android_ui_config_defaults_and_builders() {
    let config = AndroidUiConfig::default();
    assert_eq!(config.serial, None);
    assert_eq!(config.command_timeout, Duration::from_secs(15));
    assert_eq!(config.wait_timeout, Duration::from_secs(15));
    assert_eq!(config.poll_interval, Duration::from_millis(250));
    assert_eq!(config.settle_interval, Duration::from_millis(250));
    assert_eq!(config.settle_stable_dumps, 2);
    assert_eq!(config.max_scroll_steps, 10);
    assert_eq!(config.scroll_duration_ms, 300);
    assert_eq!(config.clear_text_max_deletes, 64);

    let custom = config
        .with_serial("emulator-5554")
        .with_command_timeout(Duration::from_secs(20))
        .with_wait_timeout(Duration::from_secs(10))
        .with_poll_interval(Duration::from_millis(100))
        .with_settle_interval(Duration::from_millis(150))
        .with_settle_stable_dumps(3)
        .with_max_scroll_steps(6)
        .with_scroll_duration_ms(200)
        .with_dump_remote_path("/data/local/tmp/custom.xml")
        .with_clear_text_max_deletes(32);

    assert_eq!(custom.serial.as_deref(), Some("emulator-5554"));
    assert_eq!(custom.command_timeout, Duration::from_secs(20));
    assert_eq!(custom.wait_timeout, Duration::from_secs(10));
    assert_eq!(custom.poll_interval, Duration::from_millis(100));
    assert_eq!(custom.settle_interval, Duration::from_millis(150));
    assert_eq!(custom.settle_stable_dumps, 3);
    assert_eq!(custom.max_scroll_steps, 6);
    assert_eq!(custom.scroll_duration_ms, 200);
    assert_eq!(custom.dump_remote_path, "/data/local/tmp/custom.xml");
    assert_eq!(custom.clear_text_max_deletes, 32);
}

#[test]
fn android_bounds_parse_and_geometry() {
    let bounds = AndroidBounds::parse("[173,727][908,853]").expect("parse valid bounds");
    assert_eq!(bounds.left, 173);
    assert_eq!(bounds.top, 727);
    assert_eq!(bounds.right, 908);
    assert_eq!(bounds.bottom, 853);
    assert_eq!(bounds.width(), 735);
    assert_eq!(bounds.height(), 126);
    assert!(bounds.is_visible());
    assert_eq!(bounds.center(), (540, 790));

    let crop = bounds.to_visual_crop().expect("convert to visual crop");
    assert_eq!(crop.x, 173);
    assert_eq!(crop.y, 727);
    assert_eq!(crop.width, 735);
    assert_eq!(crop.height, 126);

    let empty = AndroidBounds::parse("[10,20][10,20]").expect("parse empty bounds");
    assert!(!empty.is_visible());
    assert_eq!(empty.to_visual_crop(), None);

    assert!(AndroidBounds::parse("bad-bounds").is_err());
}

#[test]
fn android_bounds_overlaps_checks_positive_area_intersection() {
    let top_bar = AndroidBounds {
        left: 0,
        top: 63,
        right: 1080,
        bottom: 231,
    };
    let overlapping = AndroidBounds {
        left: 200,
        top: 100,
        right: 880,
        bottom: 200,
    };
    let touching_below = AndroidBounds {
        left: 48,
        top: 231,
        right: 1032,
        bottom: 360,
    };
    let separated_below = AndroidBounds {
        left: 48,
        top: 252,
        right: 1032,
        bottom: 380,
    };
    let empty = AndroidBounds {
        left: 200,
        top: 100,
        right: 200,
        bottom: 100,
    };

    assert!(top_bar.overlaps(&overlapping));
    assert!(overlapping.overlaps(&top_bar));
    assert!(!top_bar.overlaps(&touching_below));
    assert!(!top_bar.overlaps(&separated_below));
    assert!(!top_bar.overlaps(&empty));
    assert!(!empty.overlaps(&top_bar));
}

#[test]
fn android_hierarchy_parses_compose_nodes_entities_and_descendant_text() {
    let xml = r#"<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>
<hierarchy rotation="0">
  <node index="0" text="" resource-id="android:id/content" class="android.widget.FrameLayout" package="io.ewe.examples.componentexplorer" content-desc="" checkable="false" checked="false" clickable="false" enabled="true" focusable="false" focused="false" scrollable="false" selected="false" bounds="[0,0][1080,2400]">
    <node index="0" text="" resource-id="combobox-default-trigger" class="android.view.View" package="io.ewe.examples.componentexplorer" content-desc="Choose &amp; filter" checkable="false" checked="false" clickable="true" enabled="true" focusable="true" focused="false" scrollable="false" selected="false" bounds="[173,727][908,853]">
      <node index="0" text="SvelteKit &lt;v2&gt;" resource-id="combobox-default-label" class="android.widget.TextView" package="io.ewe.examples.componentexplorer" content-desc="" checkable="false" checked="false" clickable="false" enabled="true" focusable="false" focused="false" scrollable="false" selected="false" bounds="[199,766][535,814]" />
    </node>
    <node index="1" text="Disabled Option" resource-id="io.ewe.examples.componentexplorer:id/combobox-groups-row-4" class="android.view.View" package="io.ewe.examples.componentexplorer" content-desc="" checkable="true" checked="true" clickable="false" enabled="false" focusable="false" focused="false" scrollable="false" selected="true" bounds="[85,1200][798,1280]" />
    <node index="2" text="Other App" resource-id="other-node" class="android.widget.TextView" package="com.android.systemui" content-desc="" checkable="false" checked="false" clickable="false" enabled="true" focusable="false" focused="false" scrollable="false" selected="false" bounds="[0,0][100,50]" />
  </node>
</hierarchy>"#;

    let hierarchy = AndroidUiHierarchy::parse_xml(xml, Some("io.ewe.examples.componentexplorer"))
        .expect("parse hierarchy");

    assert!(hierarchy.by_id("other-node").is_none());

    let trigger = hierarchy
        .by_id("combobox-default-trigger")
        .expect("find trigger by testTag");
    assert_eq!(trigger.text, "");
    assert_eq!(trigger.descendant_text, "SvelteKit <v2>");
    assert_eq!(trigger.effective_text(), "SvelteKit <v2>");
    assert_eq!(trigger.content_desc, "Choose & filter");
    assert!(trigger.clickable);
    assert!(!trigger.is_disabled());

    let label = hierarchy
        .by_id("combobox-default-label")
        .expect("find label");
    assert_eq!(label.text, "SvelteKit <v2>");

    let disabled_row = hierarchy
        .by_id("combobox-groups-row-4")
        .expect("find normalized package:id/ resource-id");
    assert!(disabled_row.is_disabled());
    assert!(disabled_row.checked);
    assert!(disabled_row.selected);
    assert!(disabled_row.checkable);

    assert_eq!(
        hierarchy.viewport_bounds(),
        Some(AndroidBounds {
            left: 0,
            top: 0,
            right: 1080,
            bottom: 2400,
        })
    );
}

#[test]
fn encode_adb_input_text_escapes_spaces_and_quotes() {
    assert_eq!(encode_adb_input_text("sVeLtE"), "'sVeLtE'");
    assert_eq!(encode_adb_input_text("Next js"), "'Next%sjs'");
    assert_eq!(encode_adb_input_text("O'Brien"), "'O'\"'\"'Brien'");
}
