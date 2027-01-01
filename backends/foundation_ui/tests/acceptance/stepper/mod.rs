//! Verify `Stepper` and `Step` rendering, sizes, axes, icons, descriptions, and directionality.

use foundation_ui::components::{RadioSize, Step, Stepper};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn has_class(node: &Html, expected: &str) -> bool {
    attr(node, "class").is_some_and(|classes| classes.split_whitespace().any(|c| c == expected))
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    for child in &node.children {
        if let Some(found) = find_by_id(child, id) {
            return Some(found);
        }
    }
    None
}

fn collect_text(node: &Html, out: &mut String) {
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        collect_text(child, out);
    }
}

fn node_text(node: &Html) -> String {
    let mut out = String::new();
    collect_text(node, &mut out);
    out
}

#[test]
fn stepper_render_keeps_current_step_and_layout_axis() {
    let steps = vec![
        Step::new("step-a", "Account", true).with_description("Create credentials."),
        Step::new("step-b", "Billing", true),
        Step::new("step-c", "Review", false),
    ];
    let stepper = Stepper::new("checkout-stepper", "Checkout", "choose_step", steps)
        .with_size(RadioSize::Large)
        .with_utility_classes("custom-stepper");

    let horizontal = stepper.render("step-b", false);
    assert_eq!(attr(&horizontal, "id"), Some("checkout-stepper"));
    assert_eq!(attr(&horizontal, "a11y_label"), Some("Checkout"));
    assert_eq!(attr(&horizontal, "axis"), Some("horizontal"));
    assert!(has_class(&horizontal, "custom-stepper"));
    assert_eq!(horizontal.children.len(), 3);

    let step_b = find_by_id(&horizontal, "step-b").expect("step-b rendered");
    assert_eq!(attr(step_b, "checked"), Some("true"));
    let step_c = find_by_id(&horizontal, "step-c").expect("step-c rendered");
    assert_eq!(attr(step_c, "enabled"), Some("false"));

    let vertical = stepper.render("step-b", true);
    assert_eq!(attr(&vertical, "axis"), Some("vertical"));
    let step_b_v = find_by_id(&vertical, "step-b").expect("step-b rendered vertically");
    assert_eq!(attr(step_b_v, "checked"), Some("true"));
}

#[test]
fn stepper_render_steps_horizontal_numbered_and_passed_connectors() {
    let steps = vec![
        Step::new("s1", "Step 1", true),
        Step::new("s2", "Step 2", true),
        Step::new("s3", "Step 3", true),
    ];
    let html = Stepper::new("h-stepper", "Horizontal Stepper", "pick_step", steps)
        .with_action_state()
        .render_steps("s2", false);

    assert_eq!(attr(&html, "id"), Some("h-stepper"));
    assert_eq!(attr(&html, "axis"), Some("horizontal"));
    assert!(has_class(&html, "stepper"));
    assert!(has_class(&html, "stepper-md"));
    assert!(has_class(&html, "stepper-horizontal"));

    // Steps 1 and 2 are active (index <= current_index); step 3 is upcoming.
    let c1 = find_by_id(&html, "s1-circle").expect("s1 circle");
    let c2 = find_by_id(&html, "s2-circle").expect("s2 circle");
    let c3 = find_by_id(&html, "s3-circle").expect("s3 circle");
    assert!(has_class(c1, "stepper-circle-active"));
    assert!(has_class(c2, "stepper-circle-active"));
    assert!(has_class(c3, "stepper-circle-enabled"));
    assert!(!has_class(c3, "stepper-circle-active"));

    // Numbers 1, 2, 3 render inside circles.
    assert_eq!(node_text(find_by_id(&html, "s1-num").expect("s1 num")), "1");
    assert_eq!(node_text(find_by_id(&html, "s2-num").expect("s2 num")), "2");
    assert_eq!(node_text(find_by_id(&html, "s3-num").expect("s3 num")), "3");

    // Line after step 1 is passed; line after step 2 is not passed; last step has no line.
    let l1 = find_by_id(&html, "s1-line").expect("s1 connector");
    let l2 = find_by_id(&html, "s2-line").expect("s2 connector");
    assert!(has_class(l1, "stepper-line-passed"));
    assert!(!has_class(l2, "stepper-line-passed"));
    assert!(find_by_id(&html, "s3-line").is_none());

    // Action state flag and checked state are attached when with_action_state() is enabled.
    let btn2 = find_by_id(&html, "s2").expect("s2 button");
    assert_eq!(btn2.parts.len(), 1);
    assert_eq!(attr(btn2, "checked"), Some("true"));
    assert_eq!(attr(btn2, "ewe:on:tap"), Some("pick_step"));
}

#[test]
fn stepper_render_steps_vertical_icons_and_descriptions() {
    let steps = vec![
        Step::new("v1", "Order", true)
            .with_icon("/explorer-media/calendar.svg")
            .with_description("Order details."),
        Step::new("v2", "Ship", false)
            .with_icon("/explorer-media/inbox.svg")
            .with_description("Shipping method."),
    ];
    let html = Stepper::new("v-stepper", "Vertical Stepper", "pick_step", steps)
        .with_size(RadioSize::Large)
        .render_steps("v1", true);

    assert_eq!(attr(&html, "axis"), Some("vertical"));
    assert!(has_class(&html, "stepper-vertical"));
    assert!(has_class(&html, "stepper-lg"));

    let icon1 = find_by_id(&html, "v1-icon").expect("v1 icon");
    assert_eq!(attr(icon1, "source"), Some("/explorer-media/calendar.svg"));
    assert_eq!(attr(icon1, "width"), Some("16"));
    assert_eq!(attr(icon1, "height"), Some("16"));
    assert!(has_class(icon1, "stepper-icon-active"));

    let desc1 = find_by_id(&html, "v1-description").expect("v1 description");
    assert_eq!(node_text(desc1), "Order details.");
    assert!(find_by_id(&html, "v1-line").is_some());
    assert!(find_by_id(&html, "v2-line").is_none());

    let c2 = find_by_id(&html, "v2-circle").expect("v2 circle");
    assert!(has_class(c2, "stepper-circle-disabled"));
    let b2 = find_by_id(&html, "v2").expect("v2 button");
    assert!(has_class(b2, "stepper-trigger-disabled"));
    assert_eq!(attr(b2, "enabled"), Some("false"));
    assert_eq!(attr(b2, "ewe:on:tap"), None);
}

#[test]
fn stepper_render_steps_text_center_and_sizes() {
    for (size, suffix, expects_inner) in [
        (RadioSize::XSmall, "xs", false),
        (RadioSize::Small, "sm", true),
        (RadioSize::Medium, "md", true),
        (RadioSize::Large, "lg", true),
    ] {
        let steps = vec![
            Step::new("c1", "One", true).with_description("Desc 1."),
            Step::new("c2", "Two", true).with_description("Desc 2."),
        ];
        let html = Stepper::new("centered", "Text Center", "pick_step", steps)
            .with_size(size)
            .with_text_center(true)
            .with_utility_classes("")
            .render_steps("c1", false);

        assert!(has_class(&html, &format!("stepper-{suffix}")));
        assert!(has_class(&html, "stepper-centered"));
        let class_str = attr(&html, "class").expect("class attribute");
        assert!(!class_str.contains("  "));
        assert!(!class_str.ends_with(' '));

        assert_eq!(find_by_id(&html, "c1-num").is_some(), expects_inner);
        assert!(find_by_id(&html, "c1-line-left").is_some());
        assert!(find_by_id(&html, "c1-line").is_some());
        let label = find_by_id(&html, "c1-label").expect("c1 label");
        assert!(has_class(label, "stepper-text-center"));
    }
}

#[test]
fn stepper_preserves_direction_neutral_element_inside_ltr_and_rtl_containers() {
    for dir in ["ltr", "rtl"] {
        let steps = vec![
            Step::new("d1", "First", true),
            Step::new("d2", "Second", true),
        ];
        let rendered =
            Stepper::new("dir-stepper", "Steps", "pick_step", steps).render_steps("d1", false);
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(rendered);

        assert_eq!(attr(&container, "dir"), Some(dir));
        let child = &container.children[0];
        assert_eq!(attr(child, "id"), Some("dir-stepper"));
        assert_eq!(attr(child, "dir"), None);
        assert_eq!(attr(child, "a11y_label"), Some("Steps"));
    }
}
