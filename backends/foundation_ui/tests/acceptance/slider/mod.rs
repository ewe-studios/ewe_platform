//! Verify `Slider`, `RangeSlider`, `SliderRange`, `SliderScale`, and Explorer flows.

use core::num::NonZeroU32;

use foundation_ui::{
    components::{
        fields::{ColorChannels, ColorPickerPanelConfig, ColorPickerTab, ColorSelect},
        Button, RangeSlider, Slider,
    },
    shared::slider::{
        SliderDrag, SliderKey, SliderRange, SliderScale, SliderSelection, SliderThumb,
    },
};
use foundation_ui_traits::{Html, HtmlTag};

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
    node.children.iter().find_map(|child| find_by_id(child, id))
}

fn child_text(node: &Html) -> Option<&str> {
    node.children
        .iter()
        .find_map(|child| child.text.as_deref())
        .or(node.text.as_deref())
}

#[test]
fn slider_single_value_bounds_step_vertical_and_disabled_contracts() {
    assert!(SliderRange::new(10, 10, NonZeroU32::MIN).is_none());
    assert!(SliderRange::new(20, 10, NonZeroU32::MIN).is_none());
    assert!(SliderRange::including_fixed(10, 10, NonZeroU32::MIN).is_some());

    let step = NonZeroU32::new(15).expect("Non-zero step");
    let range = SliderRange::new(0, 510, step).expect("Valid volume range");
    assert_eq!(range.min(), 0);
    assert_eq!(range.max(), 510);
    assert_eq!(range.step(), step);
    assert_eq!(range.snap(0), 0);
    assert_eq!(range.snap(7), 0);
    assert_eq!(range.snap(8), 15);
    assert_eq!(range.snap(330), 330);
    assert_eq!(range.snap(999), 510);

    // Verify uneven step endpoints stay reachable.
    let uneven = SliderRange::new(0, 10, NonZeroU32::new(3).expect("Step 3")).expect("Range");
    assert_eq!(uneven.advance(0, false), 0);
    assert_eq!(uneven.advance(9, true), 10);
    assert_eq!(uneven.advance(10, false), 9);
    assert_eq!(uneven.key_value(10, SliderKey::Increase), None);
    assert_eq!(uneven.key_value(0, SliderKey::Home), None);
    assert_eq!(uneven.key_value(0, SliderKey::End), Some(10));

    // Verify enabled horizontal slider attributes and value text.
    let enabled = Slider::new("slider-volume", "Output volume", range, "host:volume")
        .with_value_text("75")
        .with_utility_classes("kit-slider-neutral")
        .render(332, true);
    assert_eq!(enabled.tag, Some(HtmlTag::from_name("Slider")));
    assert_eq!(attr(&enabled, "id"), Some("slider-volume"));
    assert_eq!(attr(&enabled, "a11y_label"), Some("Output volume"));
    assert_eq!(attr(&enabled, "range_min"), Some("0"));
    assert_eq!(attr(&enabled, "range_max"), Some("510"));
    assert_eq!(attr(&enabled, "range_step"), Some("15"));
    assert_eq!(attr(&enabled, "slider_scale"), Some("linear"));
    assert_eq!(attr(&enabled, "value"), Some("330"));
    assert_eq!(attr(&enabled, "enabled"), Some("true"));
    assert_eq!(attr(&enabled, "ewe:on:change"), Some("host:volume"));
    assert!(has_class(&enabled, "kit-slider-neutral"));
    assert!(!has_class(&enabled, "slider-vertical"));
    assert_eq!(child_text(&enabled), Some("75"));

    // Verify vertical orientation class composition with and without extra classes.
    let vertical_plain = Slider::new("v-plain", "Hue", uneven, "host:hue")
        .vertical()
        .render(4, true);
    assert_eq!(attr(&vertical_plain, "class"), Some("slider-vertical"));

    let vertical_styled = Slider::new("v-styled", "Hue", uneven, "host:hue")
        .vertical()
        .with_utility_classes("kit-slider-neutral")
        .render(4, true);
    assert!(has_class(&vertical_styled, "slider-vertical"));
    assert!(has_class(&vertical_styled, "kit-slider-neutral"));

    // Verify disabled slider preserves snapped value and omits change binding.
    let disabled = Slider::new("slider-locked", "Locked", range, "host:locked")
        .vertical()
        .with_value_text("75")
        .render(330, false);
    assert_eq!(attr(&disabled, "enabled"), Some("false"));
    assert_eq!(attr(&disabled, "value"), Some("330"));
    assert_eq!(attr(&disabled, "ewe:on:change"), None);
    assert_eq!(child_text(&disabled), Some("75"));
    assert!(has_class(&disabled, "slider-vertical"));
}

#[test]
fn slider_scales_range_selection_drag_and_hsla_variants() {
    // Logarithmic and reversed-logarithmic require strictly positive lower bounds.
    let zero_based = SliderRange::new(0, 100, NonZeroU32::MIN).expect("Range");
    assert!(!SliderScale::Logarithmic.is_valid(zero_based));
    assert!(!SliderScale::ReversedLogarithmic.is_valid(zero_based));
    assert!(SliderScale::Linear.is_valid(zero_based));
    assert!(SliderScale::Reversed.is_valid(zero_based));
    assert!(Slider::new("bad-log", "Speed", zero_based, "host:speed")
        .with_scale(SliderScale::Logarithmic)
        .is_none());

    let speed_range =
        SliderRange::new(25, 400, NonZeroU32::new(5).expect("Step 5")).expect("Speed range");
    assert_eq!(SliderScale::Logarithmic.at_fraction(speed_range, 0.0), 25);
    assert_eq!(SliderScale::Logarithmic.at_fraction(speed_range, 0.25), 50);
    assert_eq!(SliderScale::Logarithmic.at_fraction(speed_range, 0.5), 100);
    assert_eq!(SliderScale::Logarithmic.at_fraction(speed_range, 0.75), 200);
    assert_eq!(SliderScale::Logarithmic.at_fraction(speed_range, 1.0), 400);
    assert_eq!(
        SliderScale::Logarithmic.at_fraction(speed_range, f64::NAN),
        25
    );
    assert!(
        (SliderScale::Logarithmic.position(speed_range, 100) - 0.5).abs() < 1e-6,
        "Midpoint of 25..400 log scale must be 100"
    );
    assert_eq!(
        SliderScale::Reversed.at_fraction(zero_based, 0.2),
        80,
        "Reversed scale maps 0.2 fraction to 80"
    );
    assert_eq!(
        SliderScale::ReversedLogarithmic.at_fraction(speed_range, 0.5),
        100
    );
    for scale in [
        SliderScale::Linear,
        SliderScale::Reversed,
        SliderScale::Logarithmic,
        SliderScale::ReversedLogarithmic,
    ] {
        assert_eq!(SliderScale::from_name(scale.name()), Some(scale));
    }
    assert_eq!(SliderScale::from_name("unknown"), None);

    let speed = Slider::new("slider-logarithmic", "Speed", speed_range, "host:speed")
        .with_scale(SliderScale::Logarithmic)
        .expect("Positive bounds accept logarithmic scale")
        .with_value_text("1.00×")
        .render(100, true);
    assert_eq!(attr(&speed, "slider_scale"), Some("logarithmic"));
    assert_eq!(attr(&speed, "value"), Some("100"));

    // Verify SliderDrag previews without duplicate commits and emits once on release.
    let mut drag = SliderDrag::begin_scaled(speed_range, SliderScale::Logarithmic, 100, 0.25);
    assert_eq!(drag.preview(), Some(50));
    assert_eq!(drag.move_to(0.75), Some(200));
    drag.set_committed(100);
    assert_eq!(drag.release(0.75), Some(200));
    assert_eq!(drag.preview(), None);
    assert_eq!(drag.release(0.5), None);

    let mut cancelled = SliderDrag::begin(zero_based, 20, 0.6);
    cancelled.cancel();
    assert_eq!(cancelled.release(0.8), None);

    // Verify RangeSlider endpoints clamp without crossing and support coincident bounds.
    assert!(SliderSelection::new(zero_based, 60, 40).is_none());
    let selection = SliderSelection::new(zero_based, 12, 45).expect("Ordered selection");
    assert_eq!(
        selection.nearest_thumb(zero_based, SliderScale::Linear, 0.2),
        SliderThumb::Lower
    );
    assert_eq!(
        selection.nearest_thumb(zero_based, SliderScale::Linear, 0.7),
        SliderThumb::Upper
    );
    let coincident = SliderSelection::new(zero_based, 50, 50).expect("Coincident selection");
    assert_eq!(
        coincident.nearest_thumb(zero_based, SliderScale::Linear, 0.45),
        SliderThumb::Lower
    );
    assert_eq!(
        coincident.nearest_thumb(zero_based, SliderScale::Linear, 0.55),
        SliderThumb::Upper
    );

    let range_slider = RangeSlider::new(
        "slider-price",
        "Price range",
        zero_based,
        ("Minimum price".into(), "host:lower".into()),
        ("Maximum price".into(), "host:upper".into()),
    )
    .with_utility_classes("kit-slider-neutral")
    .with_scale(SliderScale::Linear)
    .expect("Valid scale")
    .render(selection, true);
    assert_eq!(range_slider.tag, Some(HtmlTag::from_name("RangeSlider")));
    assert_eq!(attr(&range_slider, "id"), Some("slider-price"));
    assert_eq!(attr(&range_slider, "range_min"), Some("0"));
    assert_eq!(attr(&range_slider, "range_max"), Some("100"));
    assert_eq!(attr(&range_slider, "enabled"), Some("true"));
    assert!(has_class(&range_slider, "kit-slider-neutral"));

    let lower = find_by_id(&range_slider, "slider-price-lower").expect("Lower endpoint");
    let upper = find_by_id(&range_slider, "slider-price-upper").expect("Upper endpoint");
    assert_eq!(attr(lower, "range_min"), Some("0"));
    assert_eq!(attr(lower, "range_max"), Some("45"));
    assert_eq!(attr(lower, "value"), Some("12"));
    assert_eq!(attr(lower, "ewe:on:change"), Some("host:lower"));
    assert_eq!(attr(upper, "range_min"), Some("12"));
    assert_eq!(attr(upper, "range_max"), Some("100"));
    assert_eq!(attr(upper, "value"), Some("45"));
    assert_eq!(attr(upper, "ewe:on:change"), Some("host:upper"));

    let locked_range = RangeSlider::new(
        "slider-price",
        "Price range",
        zero_based,
        ("Minimum price".into(), "host:lower".into()),
        ("Maximum price".into(), "host:upper".into()),
    )
    .render(coincident, false);
    let locked_lower = find_by_id(&locked_range, "slider-price-lower").expect("Locked lower");
    let locked_upper = find_by_id(&locked_range, "slider-price-upper").expect("Locked upper");
    assert_eq!(attr(locked_lower, "enabled"), Some("false"));
    assert_eq!(attr(locked_lower, "ewe:on:change"), None);
    assert_eq!(attr(locked_upper, "range_min"), Some("50"));
    assert_eq!(attr(locked_upper, "range_max"), Some("100"));
    assert_eq!(attr(locked_upper, "ewe:on:change"), None);

    // Verify HSLA color channel sliders rendered through ColorSelect.
    let mut select = ColorSelect::new(None);
    assert!(select.adjust(ColorChannels {
        hue: 180,
        saturation: 75,
        lightness: 40,
        alpha: 60,
    }));
    let config = ColorPickerPanelConfig::new(
        "picker",
        "host:pick",
        Button::new("picker-palette", "Palette", "host:tab"),
        Button::new("picker-hsla", "HSLA", "host:tab"),
    );
    let hsla_panel = select.render_panel(&config, ColorPickerTab::Hsla, false);
    for (id, channel_class, max_val, val) in [
        ("picker-hue", "picker-slider-hue", "360", "180"),
        ("picker-saturation", "picker-slider-saturation", "100", "75"),
        ("picker-lightness", "picker-slider-lightness", "100", "40"),
        ("picker-alpha", "picker-slider-alpha", "100", "60"),
    ] {
        let node = find_by_id(&hsla_panel, id).unwrap_or_else(|| panic!("Missing {id}"));
        assert_eq!(node.tag, Some(HtmlTag::from_name("Slider")));
        assert!(has_class(node, "picker-channel-slider"));
        assert!(has_class(node, channel_class));
        assert_eq!(attr(node, "range_min"), Some("0"));
        assert_eq!(attr(node, "range_max"), Some(max_val));
        assert_eq!(attr(node, "value"), Some(val));
        assert_eq!(attr(node, "ewe:on:change"), Some("host:pick"));
    }
}

#[cfg(feature = "web")]
mod web_slider {
    use std::{cell::RefCell, rc::Rc};

    use foundation_ui::web::{slider, toggle_group::Orientation, SliderConfig};
    use foundation_ui_wire::{OperationT, WebOperationT as Web};
    use foundation_wasm_ui::App;

    fn wire_name<'a>(
        id: u16,
        custom: Option<&'a str>,
        names: &'static [&'static str],
    ) -> Option<&'a str> {
        if id == 0 {
            custom
        } else {
            names.get(usize::from(id) - 1).copied()
        }
    }

    fn all_ops(sent: &Rc<RefCell<Vec<Vec<OperationT>>>>) -> Vec<OperationT> {
        sent.borrow().iter().flatten().cloned().collect()
    }

    #[test]
    fn web_slider_signals_orientation_and_disabled_attributes() {
        let (app, sent) = App::mock();
        let (ctx, rcv) = app.context();

        let (value, set_value) = ctx.signal(25.0);
        let root = slider(
            &ctx,
            &rcv,
            SliderConfig {
                min: 0.0,
                max: 100.0,
                step: 5.0,
                large_step: 20.0,
                orientation: Orientation::Vertical,
                disabled: false,
                name: Some("volume".into()),
                class: Some("custom-slider".into()),
                aria_label: Some("Output volume".into()),
            },
            &value,
            set_value.clone(),
        );
        assert_eq!(root.tag.as_ref().and_then(|t| t.name()), Some("div"));
        app.stabilize().unwrap();

        let has_attr = |list: &[OperationT], attr_name: &str, expected: Option<&str>| {
            list.iter().any(|op| {
                matches!(
                    op,
                    OperationT {
                        web: Web::WebSetAttribute(ref row),
                        ..
                    } if wire_name(
                        row.attr_id,
                        row.custom_attr.as_deref(),
                        foundation_ui_traits::ATTR_NAMES,
                    ) == Some(attr_name)
                        && row.value.as_deref() == expected
                )
            })
        };

        let ops = all_ops(&sent);
        assert!(has_attr(&ops, "data-orientation", Some("vertical")));
        assert!(has_attr(&ops, "data-min", Some("0")));
        assert!(has_attr(&ops, "data-max", Some("100")));
        assert!(has_attr(&ops, "data-step", Some("5")));
        assert!(has_attr(&ops, "data-large-step", Some("20")));
        assert!(has_attr(&ops, "aria-label", Some("Output volume")));
        assert!(has_attr(
            &ops,
            "style",
            Some("--slider-value:25;--slider-percent:25")
        ));

        set_value.set(75.0);
        app.stabilize().unwrap();
        let updated = all_ops(&sent);
        assert!(has_attr(
            &updated,
            "style",
            Some("--slider-value:75;--slider-percent:75")
        ));
    }
}

#[cfg(feature = "stories")]
mod explorer_stories {
    use std::{collections::BTreeMap, sync::Arc};

    use foundation_context::{
        env::{EntropySourceExt, Env},
        Ctx,
    };
    use foundation_core::valtron::block_on_future_scoped;
    use foundation_ui::stories::explorer;
    use foundation_ui_runtime::{
        action::{
            prepare_messages, ActionRef, ActionRegistry, Context, RawInput, RawInteraction, Surface,
        },
        state::{install_state_signer, verify_state, HmacStateSigner, StateConfig},
    };
    use foundation_ui_wire::{
        LengthUnit, MessageT, MountSurface, NodeKind, PlacementKind, Platform, PropId, PropValueT,
        SelectorKind, UiOperationT,
    };

    #[derive(Default)]
    struct Node {
        kind: NodeKind,
        text: Option<String>,
        props: BTreeMap<PropId, String>,
        actions: BTreeMap<String, String>,
        children: Vec<u32>,
        parent: Option<u32>,
        state: Option<Vec<u8>>,
    }

    struct ExplorerHarness {
        ctx: Ctx,
        registry: ActionRegistry,
        nodes: BTreeMap<u32, Node>,
    }

    impl ExplorerHarness {
        fn new<const SERVER: bool>() -> Self {
            let ctx = foundation_core::env::host();
            if SERVER {
                let key = ctx
                    .get::<Env>()
                    .expect("Host environment")
                    .entropy()
                    .fill_new()
                    .expect("Generate state key");
                let signer =
                    HmacStateSigner::new(key, StateConfig::default()).expect("Create state signer");
                install_state_signer(&ctx, Arc::new(signer));
                explorer::document::install_server(&ctx);
            } else {
                explorer::install(&ctx);
            }
            let registry = explorer::registry::<SERVER>().expect("Build Explorer action registry");
            let mut nodes = BTreeMap::new();
            nodes.insert(
                1,
                Node {
                    kind: NodeKind::STACK,
                    ..Node::default()
                },
            );
            let mut harness = Self {
                ctx,
                registry,
                nodes,
            };
            let catalog_action = if SERVER {
                "server:component_catalog"
            } else {
                "host:component_catalog"
            };
            harness.run_request(
                catalog_action,
                1,
                String::new(),
                RawInput::Text(String::new()),
                None,
            );
            harness
        }

        fn find_id(&self, id: &str) -> Option<u32> {
            self.nodes.iter().find_map(|(&node_id, node)| {
                (node.props.get(&PropId::ID).map(String::as_str) == Some(id)).then_some(node_id)
            })
        }

        fn node(&self, id: &str) -> &Node {
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing Explorer node with id {id:?}"));
            &self.nodes[&node_id]
        }

        fn has(&self, id: &str) -> bool {
            self.find_id(id).is_some()
        }

        fn prop(&self, id: &str, prop: PropId) -> Option<&str> {
            self.node(id).props.get(&prop).map(String::as_str)
        }

        fn has_class(&self, id: &str, expected: &str) -> bool {
            self.prop(id, PropId::UTILITY_CLASSES)
                .is_some_and(|classes| classes.split_whitespace().any(|class| class == expected))
        }

        fn text(&self, id: &str) -> String {
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing Explorer node with id {id:?}"));
            let mut out = String::new();
            self.collect_text(node_id, &mut out);
            out
        }

        fn collect_text(&self, node_id: u32, out: &mut String) {
            let Some(node) = self.nodes.get(&node_id) else {
                return;
            };
            if let Some(text) = &node.text {
                out.push_str(text);
            }
            for &child in &node.children {
                self.collect_text(child, out);
            }
        }

        fn state_for_node(&self, mut node_id: u32) -> Option<Vec<u8>> {
            loop {
                let node = self.nodes.get(&node_id)?;
                if let Some(state) = &node.state {
                    return Some(state.clone());
                }
                node_id = node.parent?;
            }
        }

        fn tap(&mut self, id: &str) {
            self.try_tap(id)
                .unwrap_or_else(|err| panic!("Tap {id:?} failed: {err}"));
        }

        fn try_tap(&mut self, id: &str) -> Result<(), String> {
            let node_id = self
                .find_id(id)
                .ok_or_else(|| format!("Missing node {id:?}"))?;
            let action = self.nodes[&node_id]
                .actions
                .get("TAP")
                .cloned()
                .ok_or_else(|| format!("Node {id:?} lacks TAP action"))?;
            let input_value = self.nodes[&node_id]
                .props
                .get(&PropId::VALUE)
                .cloned()
                .map_or(RawInput::Missing, RawInput::Text);
            let state = self.state_for_node(node_id);
            self.try_run_request(&action, node_id, "tap".to_owned(), input_value, state)
        }

        fn change(&mut self, id: &str, value: &str) {
            self.try_change(id, value)
                .unwrap_or_else(|err| panic!("Change {id:?} to {value:?} failed: {err}"));
        }

        fn try_change(&mut self, id: &str, value: &str) -> Result<(), String> {
            self.try_slider_event(id, "change", value)
        }

        fn try_input(&mut self, id: &str, value: &str) -> Result<(), String> {
            self.try_slider_event(id, "input", value)
        }

        fn try_slider_event(
            &mut self,
            id: &str,
            event_name: &str,
            value: &str,
        ) -> Result<(), String> {
            let node_id = self
                .find_id(id)
                .ok_or_else(|| format!("Missing node {id:?}"))?;
            let action = self.nodes[&node_id]
                .actions
                .get("CHANGE")
                .cloned()
                .ok_or_else(|| format!("Node {id:?} lacks CHANGE action"))?;
            let state = self.state_for_node(node_id);
            self.try_run_request(
                &action,
                node_id,
                event_name.to_owned(),
                RawInput::Text(value.to_owned()),
                state,
            )
        }

        fn run_request(
            &mut self,
            action: &str,
            root_node: u32,
            event_name: String,
            input_value: RawInput,
            state: Option<Vec<u8>>,
        ) {
            self.try_run_request(action, root_node, event_name, input_value, state)
                .unwrap_or_else(|err| panic!("Action {action} failed: {err}"));
        }

        fn try_run_request(
            &mut self,
            action: &str,
            root_node: u32,
            event_name: String,
            input_value: RawInput,
            state: Option<Vec<u8>>,
        ) -> Result<(), String> {
            let parsed =
                ActionRef::parse(action).map_err(|err| format!("Parse {action}: {err}"))?;
            let entry = self
                .registry
                .get(parsed.origin, parsed.name, Surface::Native)
                .map_err(|err| format!("Lookup {action}: {err}"))?;
            let state_body = if entry.requires_state() {
                state
                    .as_deref()
                    .map(|signed| verify_state(&self.ctx, signed))
                    .transpose()
                    .map_err(|err| err.to_string())?
            } else {
                None
            };
            let call = Context::for_action_on_platform(
                self.ctx.clone(),
                MountSurface::Native,
                Platform::Desktop,
                Some(root_node),
            );
            let event = RawInteraction {
                node_id: root_node,
                event_name,
                input_value,
                state_body,
            };
            block_on_future_scoped(entry.call_raw(&call, event)).map_err(|err| err.to_string())?;
            let items = call.into_receiver().drain();
            let messages = prepare_messages(&self.ctx, items).map_err(|err| err.to_string())?;
            for message in messages {
                self.apply_message(message);
            }
            Ok(())
        }

        fn apply_message(&mut self, message: MessageT) {
            if let Some(op) = message.operation {
                self.apply_ui_op(op.ui);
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
                    self.nodes.insert(
                        v.node_id,
                        Node {
                            kind: v.kind,
                            ..Node::default()
                        },
                    );
                }
                UiOperationT::SetText(v) => {
                    if let Some(node) = self.nodes.get_mut(&v.node_id) {
                        node.text = v.text;
                    }
                }
                UiOperationT::SetProp(v) => {
                    if let Some(node) = self.nodes.get_mut(&v.node_id) {
                        if let Some(text) = prop_value_text(&v.value) {
                            node.props.insert(v.prop, text);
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
                UiOperationT::AttachState(v) => {
                    if let Some(node) = self.nodes.get_mut(&v.root_node) {
                        node.state = v.state;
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
            PropValueT::Length(v) => {
                let length = v.v.as_ref()?;
                match length.unit {
                    LengthUnit::Point => Some(format!("{}pt", length.value)),
                    LengthUnit::Percent => Some(format!("{}%", length.value)),
                    LengthUnit::Auto => Some("auto".to_owned()),
                    _ => None,
                }
            }
            PropValueT::FontToken(v) => Some(format!("font:{}", v.id)),
            PropValueT::ColorToken(v) => Some(format!("color:{}", v.id)),
            PropValueT::Alignment(v) => v.v.variant_name().map(ToOwned::to_owned),
            PropValueT::Axis(v) => v.v.variant_name().map(ToOwned::to_owned),
            PropValueT::Bool(v) => Some(v.v.to_string()),
            PropValueT::Text(v) => v.v.clone(),
            _ => None,
        }
    }

    fn assert_slider(
        app: &ExplorerHarness,
        id: &str,
        label: &str,
        min: &str,
        max: &str,
        step: &str,
        scale: &str,
        value: &str,
        enabled: bool,
        vertical: bool,
    ) {
        assert_eq!(app.node(id).kind, NodeKind::SLIDER, "{id}");
        assert_eq!(app.prop(id, PropId::A11Y_LABEL), Some(label), "{id}");
        assert_eq!(app.prop(id, PropId::RANGE_MIN), Some(min), "{id}");
        assert_eq!(app.prop(id, PropId::RANGE_MAX), Some(max), "{id}");
        assert_eq!(app.prop(id, PropId::RANGE_STEP), Some(step), "{id}");
        assert_eq!(app.prop(id, PropId::SLIDER_SCALE), Some(scale), "{id}");
        assert_eq!(app.prop(id, PropId::VALUE), Some(value), "{id}");
        assert_eq!(
            app.prop(id, PropId::ENABLED),
            Some(if enabled { "true" } else { "false" }),
            "{id}"
        );
        assert_eq!(app.node(id).actions.contains_key("CHANGE"), enabled, "{id}");
        assert_eq!(app.has_class(id, "slider-vertical"), vertical, "{id}");
    }

    fn verify_slider_explorer_flow<const SERVER: bool>() {
        let mut app = ExplorerHarness::new::<SERVER>();

        // Verify catalog preview initial state and synchronization into detail.
        assert_slider(
            &app,
            "gallery-slider-logarithmic",
            "Speed",
            "25",
            "400",
            "5",
            "logarithmic",
            "100",
            true,
            false,
        );
        assert_eq!(app.text("gallery-slider-speed-value"), "1.00×");
        app.change("gallery-slider-logarithmic", "125");
        assert_eq!(app.text("gallery-slider-speed-value"), "1.25×");

        // Open the Slider detail panel and verify header, sections, and preserved speed.
        app.tap("Slider");
        assert_eq!(app.text("panel-title"), "Slider");
        assert_eq!(app.text("slider-speed-value"), "1.25×");
        assert_eq!(app.text("slider-current"), "125");
        assert!(!app.has("slider-options-choices"));

        for (heading_id, heading, desc_id, desc, frame_id) in [
            (
                "slider-default-heading",
                "Default",
                "slider-default-description",
                "Adjust a single value within a defined range.",
                "slider-default-frame",
            ),
            (
                "slider-range-heading",
                "Range",
                "slider-range-description",
                "Choose minimum and maximum values together.",
                "slider-range-frame",
            ),
            (
                "slider-reverse-heading",
                "Reverse",
                "slider-reverse-description",
                "Reverse the fill direction for remaining capacity.",
                "slider-reverse-frame",
            ),
            (
                "slider-duration-sec-heading",
                "Duration",
                "slider-duration-sec-description",
                "Compose a slider with a labeled tick scale.",
                "slider-duration-sec-frame",
            ),
            (
                "slider-temp-sec-heading",
                "Color temperature",
                "slider-temp-sec-description",
                "Place a color scale beside a regular slider.",
                "slider-temp-sec-frame",
            ),
            (
                "slider-speed-sec-heading",
                "Playback speed",
                "slider-speed-sec-description",
                "Logarithmic mappings provide finer control near common values.",
                "slider-speed-sec-frame",
            ),
            (
                "slider-level-sec-heading",
                "Output level",
                "slider-level-sec-description",
                "A dB fader from silence to +6 dB, with finer travel around 0 dB.",
                "slider-level-sec-frame",
            ),
        ] {
            assert_eq!(app.text(heading_id), heading);
            assert_eq!(app.text(desc_id), desc);
            assert!(app.has(frame_id), "{frame_id}");
        }
        assert_eq!(app.text("slider-picker-heading"), "Color Picker");
        assert!(app.has("slider-picker-frame"));

        // Verify all 12 slider tracks and RangeSlider container.
        assert_eq!(app.node("slider-price").kind, NodeKind::RANGE_SLIDER);
        assert_eq!(
            app.prop("slider-price", PropId::A11Y_LABEL),
            Some("Price range")
        );
        assert_slider(
            &app,
            "slider-volume",
            "Output volume",
            "0",
            "510",
            "15",
            "linear",
            "330",
            true,
            false,
        );
        assert_slider(
            &app,
            "slider-price-lower",
            "Minimum price",
            "0",
            "45",
            "1",
            "linear",
            "12",
            true,
            false,
        );
        assert_slider(
            &app,
            "slider-price-upper",
            "Maximum price",
            "12",
            "100",
            "1",
            "linear",
            "45",
            true,
            false,
        );
        assert_slider(
            &app,
            "slider-capacity",
            "Storage remaining",
            "0",
            "10",
            "1",
            "reversed",
            "5",
            true,
            false,
        );
        assert_slider(
            &app,
            "slider-duration",
            "Duration (months)",
            "0",
            "12",
            "1",
            "linear",
            "5",
            true,
            false,
        );
        assert_slider(
            &app,
            "slider-temperature",
            "Color temperature",
            "2000",
            "6500",
            "100",
            "linear",
            "3600",
            true,
            false,
        );
        assert_slider(
            &app,
            "slider-hue",
            "Hue",
            "0",
            "100",
            "1",
            "linear",
            "38",
            true,
            true,
        );
        assert_slider(
            &app,
            "slider-saturation",
            "Saturation",
            "0",
            "100",
            "1",
            "linear",
            "50",
            true,
            true,
        );
        assert_slider(
            &app,
            "slider-lightness",
            "Lightness",
            "0",
            "100",
            "1",
            "linear",
            "50",
            true,
            true,
        );
        assert_slider(
            &app,
            "slider-alpha",
            "Alpha",
            "0",
            "100",
            "1",
            "linear",
            "50",
            true,
            true,
        );
        assert_slider(
            &app,
            "slider-logarithmic",
            "Speed",
            "25",
            "400",
            "5",
            "logarithmic",
            "125",
            true,
            false,
        );
        assert_slider(
            &app,
            "slider-level",
            "Level",
            "0",
            "1000",
            "1",
            "linear",
            "800",
            true,
            false,
        );

        // Verify initial readouts and even duration month labels.
        assert_eq!(app.text("slider-volume-value"), "75");
        assert_eq!(app.text("slider-price-value"), "$12..45");
        assert_eq!(app.text("slider-capacity-value"), "5 GB");
        assert_eq!(app.text("slider-duration-value"), "5");
        for month in [0, 2, 4, 6, 8, 10, 12] {
            assert_eq!(
                app.text(&format!("slider-month-{month}")),
                month.to_string()
            );
        }
        assert_eq!(app.text("slider-temperature-value"), "3600 K");
        assert_eq!(app.text("slider-hue-value"), "137");
        assert_eq!(app.text("slider-saturation-value"), "50");
        assert_eq!(app.text("slider-lightness-value"), "50");
        assert_eq!(app.text("slider-alpha-value"), "50");
        assert_eq!(app.text("slider-hex"), "#40BF6380");
        assert_eq!(app.text("slider-level-value"), "0.0 dB");

        // Verify single, range, reversed, duration, temperature, speed, level, and HSLA updates.
        app.try_input("slider-volume", "345")
            .expect("Continuous input updates Slider value");
        assert_eq!(app.text("slider-volume-value"), "90");
        assert!(app.try_change("slider-volume", "346").is_err());

        assert!(app.try_change("slider-price-lower", "50").is_err());
        assert!(app.try_change("slider-price-upper", "10").is_err());
        app.change("slider-price-lower", "25");
        app.change("slider-price-upper", "80");
        assert_eq!(app.text("slider-price-value"), "$25..80");

        app.change("slider-capacity", "8");
        assert_eq!(app.text("slider-capacity-value"), "2 GB");

        app.change("slider-duration", "12");
        assert_eq!(app.text("slider-duration-value"), "12");

        app.change("slider-temperature", "6500");
        assert_eq!(app.text("slider-temperature-value"), "6500 K");
        assert_eq!(app.text("slider-duration-value"), "12");

        app.change("slider-level", "0");
        assert_eq!(app.text("slider-level-value"), "-∞ dB");
        app.change("slider-level", "400");
        assert_eq!(app.text("slider-level-value"), "-15.0 dB");
        app.change("slider-level", "900");
        assert_eq!(app.text("slider-level-value"), "3.0 dB");
        app.change("slider-level", "1000");
        assert_eq!(app.text("slider-level-value"), "6.0 dB");

        app.change("slider-hue", "25");
        assert_eq!(app.text("slider-hue-value"), "90");
        app.change("slider-alpha", "100");
        app.change("slider-lightness", "100");
        assert_eq!(app.text("slider-hex"), "#FFFFFF");
        app.tap("slider-copy");
        assert_eq!(app.text("slider-copied"), "Color copied to clipboard.");

        // Verify Options -> Disabled locks every track and restores when toggled off.
        app.tap("slider-options");
        assert!(app.has("slider-options-choices"));
        app.tap("slider-disabled");
        assert!(!app.has("slider-options-choices"));
        for locked in [
            "slider-volume",
            "slider-price-lower",
            "slider-price-upper",
            "slider-capacity",
            "slider-duration",
            "slider-temperature",
            "slider-hue",
            "slider-saturation",
            "slider-lightness",
            "slider-alpha",
            "slider-logarithmic",
            "slider-level",
        ] {
            assert_eq!(app.prop(locked, PropId::ENABLED), Some("false"), "{locked}");
            assert!(!app.node(locked).actions.contains_key("CHANGE"), "{locked}");
            assert!(app.try_change(locked, "50").is_err(), "{locked}");
        }

        app.tap("slider-options");
        app.tap("slider-disabled");
        assert_eq!(app.prop("slider-volume", PropId::ENABLED), Some("true"));
        app.change("slider-logarithmic", "200");
        assert_eq!(app.text("slider-speed-value"), "2.00×");

        // Verify returning to catalog keeps the updated preview speed.
        app.tap("panel-back");
        assert_eq!(app.text("gallery-slider-speed-value"), "2.00×");
        assert_eq!(
            app.prop("gallery-slider-logarithmic", PropId::VALUE),
            Some("200")
        );
    }

    #[test]
    fn slider_explorer_local_and_server_flows_succeed() {
        verify_slider_explorer_flow::<false>();
        verify_slider_explorer_flow::<true>();
    }
}
