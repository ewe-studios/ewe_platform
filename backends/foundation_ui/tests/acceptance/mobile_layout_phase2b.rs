//! Verify pure-Rust mobile layout adaptations for Form, DescriptionList, Stepper, DatePicker,
//! Calendar, and Pagination while keeping Desktop and Web rendering unchanged.

use std::num::NonZeroUsize;

use foundation_ui::components::{
    collections::{Pagination, PaginationOptions, PaginationWindow},
    fields::{
        Calendar, CalendarDate, CalendarMonth, CalendarMonthSection, CalendarMonthStyle,
        DatePicker, DatePickerDropdownLabels, DatePickerPreset, TimeFieldLabels,
    },
    visuals::{DescriptionEntry, DescriptionItem, DescriptionList},
    Form, FormField, FormLabelPlacement, Step, Stepper, TextInput,
};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn classes(node: &Html) -> Vec<&str> {
    attr(node, "class").map_or_default(|value| value.split_ascii_whitespace().collect())
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
}

fn find_by_class<'a>(node: &'a Html, class: &str) -> Option<&'a Html> {
    if classes(node).contains(&class) {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find_by_class(child, class))
}

fn sample_dropdown_labels() -> DatePickerDropdownLabels {
    DatePickerDropdownLabels {
        months: [
            "January".into(),
            "February".into(),
            "March".into(),
            "April".into(),
            "May".into(),
            "June".into(),
            "July".into(),
            "August".into(),
            "September".into(),
            "October".into(),
            "November".into(),
            "December".into(),
        ],
        weekdays: [
            "Su".into(),
            "Mo".into(),
            "Tu".into(),
            "We".into(),
            "Th".into(),
            "Fr".into(),
            "Sa".into(),
        ],
        previous: "Previous".into(),
        next: "Next".into(),
        choose_month: "Choose month".into(),
        choose_year: "Choose year".into(),
        time_label: "Time".into(),
        time_fields: TimeFieldLabels {
            hour: "Hours".into(),
            minute: "Minutes".into(),
            second: "Seconds".into(),
        },
        clear: "Clear".into(),
        year_first: false,
        rtl: false,
    }
}

#[test]
fn form_and_form_field_collapse_to_single_column_and_stacked_labels_on_mobile() {
    let field_control = TextInput::new("email", "Email").render("");

    let desktop_field = FormField::new("email-field", "Email")
        .with_label_placement(FormLabelPlacement::Horizontal)
        .with_label_width(140)
        .render(field_control.clone());
    assert!(classes(&desktop_field).contains(&"form-field-horizontal"));
    assert!(find_by_class(&desktop_field, "form-field-horizontal-row").is_some());

    let mobile_field = FormField::new("email-field", "Email")
        .with_label_placement(FormLabelPlacement::Horizontal)
        .with_label_width(140)
        .with_mobile_layout(true)
        .render(field_control);
    assert!(!classes(&mobile_field).contains(&"form-field-horizontal"));
    assert!(find_by_class(&mobile_field, "form-field-horizontal-row").is_none());
    assert_eq!(
        attr(&mobile_field.children[0], "id"),
        Some("email-field-label")
    );

    let desktop_form = Form::new("signup")
        .with_columns(2)
        .with_field(desktop_field.clone())
        .with_field(desktop_field)
        .render();
    assert!(classes(&desktop_form).contains(&"form-multi-column"));
    assert!(find_by_class(&desktop_form, "form-row").is_some());

    let mobile_form = Form::new("signup")
        .with_columns(2)
        .with_mobile_layout(true)
        .with_field(mobile_field.clone())
        .with_field(mobile_field)
        .render();
    assert!(!classes(&mobile_form).contains(&"form-multi-column"));
    assert!(find_by_class(&mobile_form, "form-row").is_none());
    assert_eq!(mobile_form.children.len(), 2);
}

#[test]
fn description_list_collapses_multi_column_to_single_column_on_mobile() {
    let entries = [
        DescriptionEntry::Pair {
            name: "dl-a".into(),
            label: "Name".into(),
            value: "Ewe".into(),
            span: NonZeroUsize::MIN,
        },
        DescriptionEntry::Pair {
            name: "dl-b".into(),
            label: "Version".into(),
            value: "0.1.0".into(),
            span: NonZeroUsize::MIN,
        },
        DescriptionEntry::Pair {
            name: "dl-c".into(),
            label: "License".into(),
            value: "MIT".into(),
            span: NonZeroUsize::MIN,
        },
    ];

    let desktop = DescriptionList::new("dl", NonZeroUsize::new(3).unwrap()).render(&entries);
    assert_eq!(desktop.children.len(), 1);
    assert_eq!(desktop.children[0].children.len(), 3);
    assert_eq!(
        attr(&desktop.children[0].children[0], "width"),
        Some("33.33%")
    );

    let mobile = DescriptionList::new("dl", NonZeroUsize::new(3).unwrap())
        .with_mobile_layout(true)
        .render(&entries);
    assert_eq!(mobile.children.len(), 3);
    for row in &mobile.children {
        assert_eq!(row.children.len(), 1);
        assert_eq!(attr(&row.children[0], "width"), Some("100.00%"));
    }

    let items = [
        DescriptionItem::Field {
            name: "cell-a".into(),
            label: "Name".into(),
            value: Html::view_element("Text", vec![], false),
            span: NonZeroUsize::MIN,
        },
        DescriptionItem::Field {
            name: "cell-b".into(),
            label: "Version".into(),
            value: Html::view_element("Text", vec![], false),
            span: NonZeroUsize::MIN,
        },
    ];
    let desktop_content = DescriptionList::new("dl-content", NonZeroUsize::new(3).unwrap())
        .render_content(&items, "md");
    assert_eq!(desktop_content.children.len(), 1);
    assert_eq!(
        attr(&desktop_content.children[0].children[0], "width"),
        Some("33.33%")
    );

    let mobile_content = DescriptionList::new("dl-content", NonZeroUsize::new(3).unwrap())
        .with_mobile_layout(true)
        .render_content(&items, "md");
    assert_eq!(mobile_content.children.len(), 2);
    assert_eq!(
        attr(&mobile_content.children[0].children[0], "width"),
        Some("100.00%")
    );
}

#[test]
fn stepper_renders_vertically_on_mobile_and_preserves_horizontal_on_desktop() {
    let steps = vec![
        Step::new("step-1", "Account", true),
        Step::new("step-2", "Profile", true),
        Step::new("step-3", "Review", true),
    ];

    let desktop = Stepper::new("checkout", "Checkout", "pick_step", steps.clone())
        .with_text_center(true)
        .render_steps("step-2", false);
    assert_eq!(attr(&desktop, "axis"), Some("horizontal"));
    assert!(classes(&desktop).contains(&"stepper-horizontal"));
    assert!(!classes(&desktop).contains(&"stepper-vertical"));

    let mobile = Stepper::new("checkout", "Checkout", "pick_step", steps)
        .with_text_center(true)
        .with_mobile_layout(true)
        .render_steps("step-2", false);
    assert_eq!(attr(&mobile, "axis"), Some("vertical"));
    assert!(classes(&mobile).contains(&"stepper-vertical"));
    assert!(!classes(&mobile).contains(&"stepper-horizontal"));
}

#[test]
fn date_picker_and_calendar_stack_months_and_presets_vertically_on_mobile() {
    let today = CalendarDate::new(2026, 4, 15).expect("Valid date");
    let labels = sample_dropdown_labels();

    let mut desktop_picker = DatePicker::range("range-dp", "Date range", "pick_date")
        .with_number_of_months(2)
        .with_presets([
            DatePickerPreset::last_days(7, "Last 7 days"),
            DatePickerPreset::last_days(30, "Last 30 days"),
        ]);
    desktop_picker.toggle(today);
    let desktop_html = desktop_picker.render_dropdown(&labels, today);
    let desktop_row = find_by_id(&desktop_html, "range-dp-popup-row").expect("Desktop popup row");
    assert_eq!(attr(desktop_row, "axis"), Some("horizontal"));
    let desktop_grids = find_by_class(&desktop_html, "kit-calendar-grids").expect("Desktop grids");
    assert_eq!(attr(desktop_grids, "axis"), Some("horizontal"));
    assert!(classes(desktop_grids).contains(&"kit-dp-grids-2"));

    let mobile_picker = desktop_picker.with_mobile_layout(true);
    let mobile_html = mobile_picker.render_dropdown(&labels, today);
    let mobile_row = find_by_id(&mobile_html, "range-dp-popup-row").expect("Mobile popup row");
    assert_eq!(attr(mobile_row, "axis"), Some("vertical"));
    let mobile_grids = find_by_class(&mobile_html, "kit-calendar-grids").expect("Mobile grids");
    assert_eq!(attr(mobile_grids, "axis"), Some("vertical"));
    assert!(!classes(mobile_grids).contains(&"kit-dp-grids-2"));

    let m1 = CalendarMonth::new(2026, 4).expect("Valid month");
    let m2 = CalendarMonth::new(2026, 5).expect("Valid month");
    let sections = [
        CalendarMonthSection::new(m1, "April 2026"),
        CalendarMonthSection::new(m2, "May 2026"),
    ];
    let style = CalendarMonthStyle::detail();
    let desktop_cal = Calendar::new("cal", "Travel", "pick_day");
    let desktop_grid = desktop_cal.render_month_grid(&labels.weekdays, &sections, &style);
    assert_eq!(attr(&desktop_grid, "axis"), None);

    let mobile_cal = desktop_cal.with_mobile_layout(true);
    let mobile_grid = mobile_cal.render_month_grid(&labels.weekdays, &sections, &style);
    assert_eq!(attr(&mobile_grid, "axis"), Some("vertical"));

    let desktop_row_grids = Calendar::new("cal-g", "Travel", "pick_day")
        .render_month_grids(vec![Html::view_element("Stack", vec![], false)], "16");
    assert_eq!(attr(&desktop_row_grids, "axis"), Some("horizontal"));

    let mobile_row_grids =
        mobile_cal.render_month_grids(vec![Html::view_element("Stack", vec![], false)], "16");
    assert_eq!(attr(&mobile_row_grids, "axis"), Some("vertical"));
}

#[test]
fn pagination_uses_compact_window_on_mobile_and_preserves_desktop_window() {
    let pager = Pagination::new(24, 50).expect("Valid page");
    let desktop_window = PaginationWindow::Adaptive {
        edge: NonZeroUsize::new(5).unwrap(),
        middle: NonZeroUsize::new(7).unwrap(),
    };
    let desktop_opts = PaginationOptions {
        window: desktop_window,
        ..PaginationOptions::default()
    };
    let mobile_opts = desktop_opts.clone().with_mobile_layout(true);

    assert_eq!(
        mobile_opts.effective_window(),
        PaginationWindow::mobile_compact()
    );
    assert_eq!(
        pager.visible_pages(desktop_window),
        vec![1, 22, 23, 24, 25, 26, 27, 28, 50]
    );
    assert_eq!(
        pager.visible_pages(mobile_opts.effective_window()),
        vec![1, 25, 50]
    );

    let desktop_bar = pager.render_controls("pg", "page_act", &desktop_opts);
    let mobile_bar = pager.render_controls("pg", "page_act", &mobile_opts);
    assert!(desktop_bar.children.len() > mobile_bar.children.len());
    // Mobile bar: Previous, 1, ellipsis, 25, ellipsis, 50, Next = 7 items.
    assert_eq!(mobile_bar.children.len(), 7);
    assert!(find_by_id(&mobile_bar, "pg-page-25").is_some());
    assert!(find_by_id(&mobile_bar, "pg-page-24").is_none());
}

#[cfg(feature = "stories")]
mod explorer_platforms {
    use std::collections::BTreeMap;

    use foundation_context::Ctx;
    use foundation_core::valtron::block_on_future_scoped;
    use foundation_ui::stories::explorer;
    use foundation_ui_runtime::action::{
        prepare_messages, ActionRef, ActionRegistry, Context, RawInput, RawInteraction, Surface,
    };
    use foundation_ui_wire::{
        Axis, LengthUnit, MountSurface, PlacementKind, Platform, PropId, PropValueT, SelectorKind,
        UiOperationT,
    };

    #[derive(Default)]
    struct Node {
        props: BTreeMap<PropId, String>,
        actions: BTreeMap<String, String>,
        children: Vec<u32>,
        parent: Option<u32>,
    }

    struct PlatformHarness {
        ctx: Ctx,
        registry: ActionRegistry,
        surface: MountSurface,
        platform: Platform,
        nodes: BTreeMap<u32, Node>,
    }

    impl PlatformHarness {
        fn new(surface: MountSurface, platform: Platform) -> Self {
            let ctx = foundation_core::env::host();
            explorer::install(&ctx);
            let registry = explorer::registry::<false>().expect("Build Explorer registry");
            let mut nodes = BTreeMap::new();
            nodes.insert(1, Node::default());
            let mut harness = Self {
                ctx,
                registry,
                surface,
                platform,
                nodes,
            };
            harness.run_request(
                "host:component_catalog",
                1,
                String::new(),
                RawInput::Text(String::new()),
            );
            harness
        }

        fn open(surface: MountSurface, platform: Platform, key: &str) -> Self {
            let mut harness = Self::new(surface, platform);
            let node_id = harness
                .find_id(key)
                .or_else(|| harness.find_id(&format!("gallery-side-{key}")))
                .unwrap_or(1);
            let value = harness
                .nodes
                .get(&node_id)
                .and_then(|n| n.props.get(&PropId::VALUE))
                .cloned()
                .unwrap_or_else(|| key.to_string());
            harness.run_request(
                "host:select_explorer_panel",
                node_id,
                "tap".to_string(),
                RawInput::Text(value),
            );
            harness
        }

        fn tap(&mut self, id: &str) {
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing node {id:?} on {:?}", self.platform));
            let action = self.nodes[&node_id]
                .actions
                .get("TAP")
                .or_else(|| self.nodes[&node_id].actions.get("tap"))
                .cloned()
                .unwrap_or_else(|| panic!("Node {id:?} has no TAP action on {:?}", self.platform));
            let value = self.nodes[&node_id]
                .props
                .get(&PropId::VALUE)
                .cloned()
                .unwrap_or_default();
            self.run_request(&action, node_id, "tap".to_string(), RawInput::Text(value));
        }

        fn change(&mut self, id: &str, value: &str) {
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing node {id:?} on {:?}", self.platform));
            let action = self.nodes[&node_id]
                .actions
                .get("CHANGE")
                .or_else(|| self.nodes[&node_id].actions.get("change"))
                .cloned()
                .unwrap_or_else(|| {
                    panic!("Node {id:?} has no CHANGE action on {:?}", self.platform)
                });
            self.run_request(
                &action,
                node_id,
                "change".to_string(),
                RawInput::Text(value.to_string()),
            );
        }

        fn find_id(&self, id: &str) -> Option<u32> {
            self.nodes.iter().find_map(|(&node_id, node)| {
                (node.props.get(&PropId::ID).map(String::as_str) == Some(id)).then_some(node_id)
            })
        }

        fn prop(&self, id: &str, prop: PropId) -> Option<&str> {
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing node {id:?} on {:?}", self.platform));
            self.nodes[&node_id].props.get(&prop).map(String::as_str)
        }

        fn children_of(&self, id: &str) -> &[u32] {
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing node {id:?} on {:?}", self.platform));
            &self.nodes[&node_id].children
        }

        fn has_class(&self, id: &str, class: &str) -> bool {
            self.prop(id, PropId::UTILITY_CLASSES)
                .is_some_and(|value| value.split_ascii_whitespace().any(|token| token == class))
        }

        fn find_descendant_with_class(&self, root_id: &str, class: &str) -> Option<u32> {
            let start = self.find_id(root_id)?;
            let mut stack = vec![start];
            while let Some(node_id) = stack.pop() {
                if let Some(node) = self.nodes.get(&node_id) {
                    if node
                        .props
                        .get(&PropId::UTILITY_CLASSES)
                        .is_some_and(|v| v.split_ascii_whitespace().any(|c| c == class))
                    {
                        return Some(node_id);
                    }
                    stack.extend(node.children.iter().copied());
                }
            }
            None
        }

        fn run_request(
            &mut self,
            action: &str,
            root_node: u32,
            event_name: String,
            input_value: RawInput,
        ) {
            let parsed = ActionRef::parse(action).expect("Parse action");
            let runtime_surface = match self.surface {
                MountSurface::Web => Surface::Web,
                _ => Surface::Native,
            };
            let entry = self
                .registry
                .get(parsed.origin, parsed.name, runtime_surface)
                .expect("Lookup action");
            let call = Context::for_action_on_platform(
                self.ctx.clone(),
                self.surface,
                self.platform,
                Some(root_node),
            );
            let event = RawInteraction {
                node_id: root_node,
                event_name,
                input_value,
                state_body: None,
            };
            block_on_future_scoped(entry.call_raw(&call, event))
                .unwrap_or_else(|err| panic!("Action {action} failed: {err}"));
            let items = call.into_receiver().drain();
            let messages = prepare_messages(&self.ctx, items).expect("Prepare wire messages");
            for message in messages {
                if let Some(op) = message.operation {
                    self.apply_ui_op(op.ui);
                }
            }
        }

        fn insert_child(&mut self, parent_id: u32, child_id: u32, before_id: Option<u32>) {
            if child_id == 0 || !self.nodes.contains_key(&child_id) {
                return;
            }
            if let Some(child) = self.nodes.get_mut(&child_id) {
                child.parent = Some(parent_id);
            }
            if let Some(parent) = self.nodes.get_mut(&parent_id) {
                if !parent.children.contains(&child_id) {
                    let pos = before_id
                        .and_then(|target| parent.children.iter().position(|&c| c == target))
                        .unwrap_or(parent.children.len());
                    parent.children.insert(pos, child_id);
                }
            }
        }

        fn remove_subtree(&mut self, node_id: u32) {
            if let Some(node) = self.nodes.remove(&node_id) {
                if let Some(parent) = node.parent.and_then(|pid| self.nodes.get_mut(&pid)) {
                    parent.children.retain(|&child| child != node_id);
                }
                for child in node.children {
                    self.remove_subtree(child);
                }
            }
        }

        fn apply_ui_op(&mut self, op: UiOperationT) {
            match op {
                UiOperationT::CreateNode(v) => {
                    self.remove_subtree(v.node_id);
                    self.nodes.insert(v.node_id, Node::default());
                }
                UiOperationT::SetProp(v) => {
                    if let Some(node) = self.nodes.get_mut(&v.node_id) {
                        if let Some(text) = prop_value_text(&v.value) {
                            node.props.insert(v.prop, text);
                        } else {
                            node.props.remove(&v.prop);
                        }
                    }
                }
                UiOperationT::AppendChild(v) => {
                    self.insert_child(v.parent_id, v.child_id, None);
                }
                UiOperationT::InsertBefore(v) => {
                    self.insert_child(v.parent_id, v.child_id, Some(v.before_id));
                }
                UiOperationT::Remove(v) => self.remove_subtree(v.node_id),
                UiOperationT::BindAction(v) => {
                    if let Some(node) = self.nodes.get_mut(&v.node_id) {
                        if let (Some(event), Some(action)) = (v.event.variant_name(), v.action) {
                            node.actions.insert(event.to_owned(), action);
                        }
                    }
                }
                UiOperationT::UnbindAction(v) => {
                    if let Some(node) = self.nodes.get_mut(&v.node_id) {
                        if let Some(event) = v.event.variant_name() {
                            node.actions.remove(event);
                        }
                    }
                }
                UiOperationT::ReplaceSubtree(v) => {
                    let children = self
                        .nodes
                        .get_mut(&v.node_id)
                        .map(|n| std::mem::take(&mut n.children))
                        .unwrap_or_default();
                    for child in children {
                        self.remove_subtree(child);
                    }
                    for nested in v.operations.unwrap_or_default() {
                        self.apply_ui_op(nested.ui);
                    }
                }
                UiOperationT::Place(place) => {
                    if place.kind == PlacementKind::FullView {
                        let children = self
                            .nodes
                            .get_mut(&1)
                            .map(|n| std::mem::take(&mut n.children))
                            .unwrap_or_default();
                        for child in children {
                            self.remove_subtree(child);
                        }
                        for nested in place.operations.unwrap_or_default() {
                            self.apply_ui_op(nested.ui);
                        }
                        self.insert_child(1, place.root_node, None);
                        return;
                    }
                    let target_id = match place.target.as_ref().map(|t| t.kind) {
                        Some(SelectorKind::Receiving) | None => 1,
                        Some(SelectorKind::Id | SelectorKind::TypedId) => {
                            let name = place
                                .target
                                .as_ref()
                                .and_then(|t| t.text.as_deref())
                                .unwrap_or_default();
                            self.find_id(name).unwrap_or(1)
                        }
                        Some(SelectorKind::NodeId) => {
                            place.target.as_ref().map_or(1, |t| t.node_id)
                        }
                        _ => 1,
                    };
                    if place.kind == PlacementKind::Remove {
                        self.remove_subtree(target_id);
                        return;
                    }
                    let parent = if place.kind == PlacementKind::Swap {
                        self.nodes.get(&target_id).and_then(|n| n.parent)
                    } else {
                        Some(target_id)
                    }
                    .unwrap_or(1);
                    let before = if place.kind == PlacementKind::Swap {
                        self.nodes.get(&parent).and_then(|p| {
                            p.children
                                .iter()
                                .position(|&c| c == target_id)
                                .and_then(|idx| p.children.get(idx + 1).copied())
                        })
                    } else {
                        None
                    };
                    if place.kind == PlacementKind::Swap {
                        self.remove_subtree(target_id);
                    }
                    for nested in place.operations.unwrap_or_default() {
                        self.apply_ui_op(nested.ui);
                    }
                    self.insert_child(parent, place.root_node, before);
                }
                _ => {}
            }
        }
    }

    fn prop_value_text(value: &PropValueT) -> Option<String> {
        match value {
            PropValueT::Text(v) => v.v.clone(),
            PropValueT::Bool(v) => Some(v.v.to_string()),
            PropValueT::Axis(v) => Some(match v.v {
                Axis::Horizontal => "horizontal".to_string(),
                _ => "vertical".to_string(),
            }),
            PropValueT::Length(v) => v.v.as_ref().map(|len| {
                if len.unit == LengthUnit::Percent {
                    format!("{:.2}%", len.value)
                } else {
                    format!("{}", len.value)
                }
            }),
            _ => None,
        }
    }

    #[test]
    fn explorer_panels_adapt_for_ios_and_android_and_keep_desktop_and_web_unchanged() {
        for (surface, platform, mobile) in [
            (MountSurface::Native, Platform::Ios, true),
            (MountSurface::Native, Platform::Android, true),
            (MountSurface::Native, Platform::Desktop, false),
            (MountSurface::Web, Platform::Web, false),
        ] {
            // 1. DescriptionList: 3-column desktop vs 1-column mobile.
            let harness = PlatformHarness::open(surface, platform, "DescriptionList");
            assert_eq!(
                harness.prop("description-list-name", PropId::WIDTH),
                Some(if mobile { "100.00%" } else { "33.33%" }),
                "DescriptionList width mismatch on {platform:?}"
            );

            // 2. Stepper: horizontal on desktop/web vs vertical on mobile.
            let harness = PlatformHarness::open(surface, platform, "Stepper");
            assert_eq!(
                harness.prop("stepper-steps", PropId::AXIS),
                Some(if mobile { "vertical" } else { "horizontal" }),
                "Stepper axis mismatch on {platform:?}"
            );
            assert_eq!(
                harness.has_class("stepper-steps", "stepper-vertical"),
                mobile,
                "Stepper class mismatch on {platform:?}"
            );

            // 3. Form and FormField: multi-column and horizontal labels collapse on mobile.
            let mut harness = PlatformHarness::open(surface, platform, "Form");
            harness.tap("form-options");
            harness.change("form-option-horizontal", "true");
            harness.tap("form-options");
            harness.change("form-option-columns", "true");
            assert_eq!(
                harness.has_class("form-sample", "form-multi-column"),
                !mobile,
                "Form multi-column class mismatch on {platform:?}"
            );
            assert_eq!(
                harness.has_class("form-email-field", "form-field-horizontal"),
                !mobile,
                "FormField horizontal class mismatch on {platform:?}"
            );

            // 4. Calendar: multi-month grids stack vertically on mobile.
            let harness = PlatformHarness::open(surface, platform, "Calendar");
            let cal_grids = harness
                .find_descendant_with_class("calendar-multiple", "kit-calendar-grids")
                .expect("Calendar multi-month grids");
            assert_eq!(
                harness.nodes[&cal_grids]
                    .props
                    .get(&PropId::AXIS)
                    .map(String::as_str),
                Some(if mobile { "vertical" } else { "horizontal" }),
                "Calendar multi-month axis mismatch on {platform:?}"
            );

            // 5. DatePicker: presets and multi-month grids stack vertically on mobile.
            let mut harness = PlatformHarness::open(surface, platform, "DatePicker");
            harness.tap("date-picker-filled-open");
            assert_eq!(
                harness.prop("date-picker-filled-popup-row", PropId::AXIS),
                Some(if mobile { "vertical" } else { "horizontal" }),
                "DatePicker preset row axis mismatch on {platform:?}"
            );
            let dp_grids = harness
                .find_descendant_with_class("date-picker-filled-calendar", "kit-calendar-grids")
                .expect("DatePicker multi-month grids");
            assert_eq!(
                harness.nodes[&dp_grids]
                    .props
                    .get(&PropId::AXIS)
                    .map(String::as_str),
                Some(if mobile { "vertical" } else { "horizontal" }),
                "DatePicker multi-month axis mismatch on {platform:?}"
            );

            // 6. Pagination: compact window on mobile vs full 50-page window on desktop/web.
            let harness = PlatformHarness::open(surface, platform, "Pagination");
            let page_bar_children = harness.children_of("pagination").len();
            if mobile {
                assert_eq!(
                    page_bar_children, 5,
                    "Mobile pagination page-1-of-50 should render Prev, 1, ellipsis, 50, Next on {platform:?}"
                );
            } else {
                assert!(
                    page_bar_children >= 8,
                    "Desktop/Web pagination should keep full edge=5 window on {platform:?}"
                );
            }
        }
    }
}
