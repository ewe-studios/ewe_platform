//! Verify `ColorPicker` and `ColorSelect` alpha hexadecimal formatting and parsing.

use foundation_ui::{
    components::{
        fields::{
            hsv_to_rgba, parse_channel_value, parse_wheel_color, render_color_wheel,
            render_sheet_swatches, rgb_to_hsl, rgb_to_hsv, ColorCardLabels, ColorChannels,
            ColorPicker, ColorPickerPanelConfig, ColorPickerSheet, ColorPickerSize, ColorPickerTab,
            ColorSelect, ColorSelectOptions, RgbColor, SheetReadoutMode, RECENT_SHEET_COLORS,
        },
        Button,
    },
    shared::slider::SliderRange,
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

fn text_content(node: &Html) -> Option<&str> {
    node.children
        .iter()
        .find_map(|child| child.text.as_deref())
        .or(node.text.as_deref())
}

#[test]
fn color_select_alpha_slider_formats_hex_with_alpha_and_resets_at_full_opacity() {
    let indigo = RgbColor::parse("#6366F1").expect("Valid indigo hex");
    let mut select = ColorSelect::new(Some(indigo));

    assert!(select.adjust(ColorChannels {
        hue: 239,
        saturation: 84,
        lightness: 67,
        alpha: 50,
    }));
    assert_eq!(select.opacity(), 50);
    assert_eq!(select.draft(), "#6366F180");

    let trigger = select.render_trigger(
        "picker-trigger",
        "host:pick",
        &ColorSelectOptions::default(),
    );
    assert_eq!(
        text_content(find_by_id(&trigger, "picker-trigger-value").expect("Trigger value")),
        Some("#6366F180")
    );

    let config = ColorPickerPanelConfig::new(
        "picker",
        "host:pick",
        Button::new("picker-palette", "Palette", "host:tab"),
        Button::new("picker-hsla", "HSLA", "host:tab"),
    );
    let panel = select.render_panel(&config, ColorPickerTab::Hsla, false);
    assert_eq!(
        attr(
            find_by_id(&panel, "picker-hex").expect("Hex input"),
            "value"
        ),
        Some("#6366F180")
    );

    let card = select.render_card(
        "picker",
        Button::new("picker-accent", "Accent", "host:pick"),
        &ColorCardLabels {
            title: "Accent".into(),
            help: "Help".into(),
            selected: "Selected".into(),
            placeholder: "Pick".into(),
        },
        ColorPickerSize::Medium,
    );
    assert_eq!(
        text_content(find_by_id(&card, "picker-accent-value").expect("Card value")),
        Some("#6366F180")
    );

    assert!(select.adjust(ColorChannels {
        hue: 239,
        saturation: 84,
        lightness: 67,
        alpha: 100,
    }));
    assert_eq!(select.opacity(), 100);
    assert_eq!(select.draft(), "#6366F1");

    let full_trigger = select.render_trigger(
        "picker-trigger",
        "host:pick",
        &ColorSelectOptions::default(),
    );
    assert_eq!(
        text_content(find_by_id(&full_trigger, "picker-trigger-value").expect("Full trigger")),
        Some("#6366F1")
    );
}

#[test]
fn color_select_typing_eight_and_four_digit_hex_parses_alpha() {
    let indigo = RgbColor::parse("#6366F1").expect("Valid indigo hex");
    let mut select = ColorSelect::new(Some(indigo));

    select.edit("#33669980");
    assert_eq!(select.displayed(), Some(RgbColor::new(0x0033_6699)));
    assert_eq!(select.channels().alpha, 50);
    assert!(select.confirm());
    assert_eq!(select.committed(), Some(RgbColor::new(0x0033_6699)));
    assert_eq!(select.opacity(), 50);
    assert_eq!(select.draft(), "#33669980");

    select.edit("#F008");
    assert_eq!(select.displayed(), Some(RgbColor::new(0x00FF_0000)));
    assert_eq!(select.channels().alpha, 53);
    assert!(select.confirm());
    assert_eq!(select.committed(), Some(RgbColor::new(0x00FF_0000)));
    assert_eq!(select.opacity(), 53);

    let picker = ColorPicker::new("accent", "Accent", indigo, "host:pick").with_opacity(50);
    assert_eq!(picker.opacity(), 50);
    let _ = SliderRange::new(0, 100, core::num::NonZeroU32::MIN);
}

#[test]
fn color_picker_sheet_renders_and_updates_directly_from_foundation_ui() {
    let coral = RgbColor::new(0xFF_5D_30);
    let mut sheet = ColorPickerSheet::new(coral).with_alpha(78);

    assert_eq!(sheet.color(), coral);
    assert_eq!(sheet.alpha(), 78);
    assert_eq!(sheet.mode(), SheetReadoutMode::Hsla);
    assert_eq!(sheet.hex(), "#FF5D30C7");
    assert_eq!(sheet.recent_colors().len(), RECENT_SHEET_COLORS.len());

    let view = sheet.render("my-sheet", "host:color");
    assert!(find_by_id(&view, "my-sheet-card").is_some());
    assert_eq!(
        text_content(find_by_id(&view, "my-sheet-hex").expect("Hex digits")),
        Some("FF5D30C7")
    );
    assert_eq!(
        text_content(find_by_id(&view, "my-sheet-percent").expect("Opacity percent")),
        Some("78%")
    );
    assert_eq!(
        attr(
            find_by_id(&view, "my-sheet-alpha").expect("Opacity slider"),
            "value"
        ),
        Some("78")
    );
    let wheel = find_by_id(&view, "my-sheet-wheel").expect("Color wheel");
    assert_eq!(attr(wheel, "class"), Some("color-sheet-wheel"));
    assert_eq!(attr(wheel, "ewe:on:change"), Some("host:color"));
    assert!(attr(wheel, "drawing").is_some());
    assert!(find_by_id(&view, "my-sheet-val-h").is_some());
    assert!(find_by_id(&view, "my-sheet-mode-prev").is_some());
    assert!(find_by_id(&view, "my-sheet-mode-next").is_some());
    assert!(find_by_id(&view, "my-sheet-swatch-0").is_some());
    assert!(find_by_id(&view, "my-sheet-swatch-11").is_some());

    // Step through HSLA -> RGBA -> HEX -> HSLA.
    sheet.next_mode();
    assert_eq!(sheet.mode(), SheetReadoutMode::Rgba);
    let rgba_view = sheet.render("my-sheet", "host:color");
    assert_eq!(
        text_content(find_by_id(&rgba_view, "my-sheet-val-r").expect("Red value")),
        Some("255")
    );
    assert_eq!(
        text_content(find_by_id(&rgba_view, "my-sheet-val-g").expect("Green value")),
        Some("93")
    );
    assert_eq!(
        text_content(find_by_id(&rgba_view, "my-sheet-val-b").expect("Blue value")),
        Some("48")
    );

    sheet.next_mode();
    assert_eq!(sheet.mode(), SheetReadoutMode::Hex);
    let hex_view = sheet.render("my-sheet", "host:color");
    assert_eq!(
        text_content(find_by_id(&hex_view, "my-sheet-val-hex").expect("Hex readout")),
        Some("#FF5D30C7")
    );

    sheet.prev_mode();
    assert_eq!(sheet.mode(), SheetReadoutMode::Rgba);
    sheet.prev_mode();
    assert_eq!(sheet.mode(), SheetReadoutMode::Hsla);

    // Update opacity via slider input parsing.
    assert!(sheet.set_alpha_from_input("50.4"));
    assert_eq!(sheet.alpha(), 50);
    assert_eq!(sheet.hex(), "#FF5D3080");
    assert!(!sheet.set_alpha_from_input("not-a-number"));

    // Update color via wheel payload and recent swatch index.
    assert!(sheet.select_wheel("120,100"));
    assert_eq!(sheet.color(), RgbColor::new(0x00_FF_00));
    assert!(!sheet.select_wheel("invalid"));

    assert!(sheet.select_swatch(1));
    assert_eq!(sheet.color(), RgbColor::new(RECENT_SHEET_COLORS[1].1));
    assert!(!sheet.select_swatch(99));
}

#[test]
fn color_sheet_math_and_render_helpers_are_reexported_from_foundation_ui() {
    let royal_blue = RgbColor::new(0x34_6A_E0);
    let (h, s, l) = rgb_to_hsl(royal_blue);
    assert_eq!((h, s, l), (221, 74, 54));

    let (hsv_h, hsv_s) = rgb_to_hsv(RgbColor::new(0xFF_00_00));
    assert!((hsv_h - 0.0).abs() < 0.01);
    assert!((hsv_s - 100.0).abs() < 0.01);

    assert_eq!(hsv_to_rgba(0.0, 1.0, 1.0), 0xFF00_00FF);
    assert_eq!(hsv_to_rgba(120.0, 1.0, 1.0), 0x00FF_00FF);
    assert_eq!(hsv_to_rgba(240.0, 1.0, 1.0), 0x0000_FFFF);
    assert_eq!(
        parse_wheel_color("240,100"),
        Some(RgbColor::new(0x00_00_FF))
    );
    assert_eq!(parse_channel_value("42.6"), Some(43));

    let wheel = render_color_wheel("standalone-wheel", royal_blue, 221.0, 77.0, "host:wheel");
    assert_eq!(attr(&wheel, "id"), Some("standalone-wheel"));
    assert_eq!(attr(&wheel, "ewe:on:change"), Some("host:wheel"));

    let recent: Vec<_> = RECENT_SHEET_COLORS
        .iter()
        .map(|&(name, rgb)| (std::borrow::Cow::Borrowed(name), RgbColor::new(rgb)))
        .collect();
    let swatches = render_sheet_swatches("standalone", royal_blue, &recent, |idx, name| {
        Button::new(
            format!("standalone-swatch-{idx}"),
            name.to_owned(),
            "host:swatch",
        )
    });
    assert!(find_by_id(&swatches, "standalone-recent").is_some());
    assert!(find_by_id(&swatches, "standalone-swatch-1").is_some());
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
        MessageT, MountSurface, PlacementKind, Platform, PropId, PropValueT, SelectorKind,
        UiOperationT,
    };

    #[derive(Default)]
    struct Node {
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
            nodes.insert(1, Node::default());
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

        fn prop(&self, id: &str, prop: PropId) -> Option<&str> {
            self.node(id).props.get(&prop).map(String::as_str)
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
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing node {id:?}"));
            let action = self.nodes[&node_id]
                .actions
                .get("TAP")
                .cloned()
                .unwrap_or_else(|| panic!("Node {id:?} lacks TAP action"));
            let input_value = self.nodes[&node_id]
                .props
                .get(&PropId::VALUE)
                .cloned()
                .map_or(RawInput::Missing, RawInput::Text);
            let state = self.state_for_node(node_id);
            self.run_request(&action, node_id, "tap".to_owned(), input_value, state);
        }

        fn edit(&mut self, id: &str, value: &str) {
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing node {id:?}"));
            let action = self.nodes[&node_id]
                .actions
                .get("CHANGE")
                .cloned()
                .unwrap_or_else(|| panic!("Node {id:?} lacks CHANGE action"));
            let state = self.state_for_node(node_id);
            self.run_request(
                &action,
                node_id,
                "change".to_owned(),
                RawInput::Text(value.to_owned()),
                state,
            );
        }

        fn run_request(
            &mut self,
            action: &str,
            root_node: u32,
            event_name: String,
            input_value: RawInput,
            state: Option<Vec<u8>>,
        ) {
            let parsed = ActionRef::parse(action).expect("Valid action reference");
            let entry = self
                .registry
                .get(parsed.origin, parsed.name, Surface::Native)
                .expect("Registered action");
            let state_body = if entry.requires_state() {
                state
                    .as_deref()
                    .map(|signed| verify_state(&self.ctx, signed).expect("Verify signed state"))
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
            block_on_future_scoped(entry.call_raw(&call, event)).expect("Action executes");
            let items = call.into_receiver().drain();
            let messages = prepare_messages(&self.ctx, items).expect("Prepare action messages");
            for message in messages {
                self.apply_message(message);
            }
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
                    self.nodes.insert(v.node_id, Node::default());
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
                UiOperationT::AppendChild(v) => self.insert_child(v.parent_id, v.child_id, None),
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
            PropValueT::Bool(v) => Some(v.v.to_string()),
            PropValueT::Text(v) => v.v.clone(),
            _ => None,
        }
    }

    fn verify_color_picker_alpha_hex<const SERVER: bool>() {
        let mut h = ExplorerHarness::new::<SERVER>();
        h.tap("ColorPicker");
        assert_eq!(h.text("panel-title"), "ColorPicker");

        // ColorPickerSheet starts at #FF5D30 with 78% alpha (#FF5D30C7).
        assert_eq!(h.text("color-sheet-inline-hex"), "FF5D30C7");
        h.tap("color-picker-sheet-inline-mode-prev");
        assert_eq!(h.text("color-sheet-inline-val-hex"), "#FF5D30C7");

        h.edit("color-sheet-inline-alpha", "50");
        assert_eq!(h.text("color-sheet-inline-hex"), "FF5D3080");
        assert_eq!(h.text("color-sheet-inline-val-hex"), "#FF5D3080");

        h.edit("color-sheet-inline-alpha", "100");
        assert_eq!(h.text("color-sheet-inline-hex"), "FF5D30");
        assert_eq!(h.text("color-sheet-inline-val-hex"), "#FF5D30");

        // ColorPicker HSLA sliders and hex editor keep alpha in sync.
        h.tap("color-picker-first");
        h.tap("color-picker-hsla");
        h.edit("color-picker-alpha", "50");
        assert_eq!(h.prop("color-picker-hex", PropId::VALUE), Some("#6366F180"));
        assert_eq!(h.text("color-picker-first-value"), "#6366F180");
        assert_eq!(h.text("color-picker-alpha-value"), "50");

        h.edit("color-picker-alpha", "100");
        assert_eq!(h.prop("color-picker-hex", PropId::VALUE), Some("#6366F1"));
        assert_eq!(h.text("color-picker-first-value"), "#6366F1");

        h.edit("color-picker-hex", "#22446680");
        assert_eq!(h.text("color-picker-alpha-value"), "50");
        assert_eq!(h.prop("color-picker-alpha", PropId::VALUE), Some("50"));
    }

    #[test]
    fn explorer_color_picker_local_formats_and_parses_alpha_hex() {
        verify_color_picker_alpha_hex::<false>();
    }

    #[test]
    fn explorer_color_picker_server_formats_and_parses_alpha_hex() {
        verify_color_picker_alpha_hex::<true>();
    }
}
