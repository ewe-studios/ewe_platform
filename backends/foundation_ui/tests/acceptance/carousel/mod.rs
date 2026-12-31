//! Verify `Carousel`, `CarouselAxis`, `CarouselState`, `CarouselDirection`, and Carousel gallery stories.

use core::num::NonZeroUsize;

use foundation_ui::{
    components::{Button, Carousel, CarouselAxis, Picture, Tab},
    shared::carousel::{
        CarouselDirection, CarouselState, CAROUSEL_HORIZONTAL_CLASS, CAROUSEL_NAVIGATION_CLASS,
        CAROUSEL_NEXT_CLASS, CAROUSEL_PREVIOUS_CLASS, CAROUSEL_VERTICAL_CLASS,
    },
};
use foundation_ui_traits::{Html, HtmlTag, Part};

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
    attr(node, "class").is_some_and(|classes| classes.split_whitespace().any(|c| c == expected))
}

#[test]
fn carousel_state_transitions_bounds_and_looping() {
    let mut state = CarouselState::default();
    assert_eq!(state.current(0), None);
    assert_eq!(state.current(3), Some(0));

    // Bounded transitions stop at each end.
    assert!(!state.previous());
    assert_eq!(
        state.destination(3, CarouselDirection::Previous, false),
        None
    );
    assert_eq!(
        state.destination(3, CarouselDirection::Next, false),
        Some(1)
    );

    assert!(state.next(3));
    assert_eq!(state.current(3), Some(1));
    assert!(state.next(3));
    assert_eq!(state.current(3), Some(2));
    assert!(!state.next(3));
    assert_eq!(state.destination(3, CarouselDirection::Next, false), None);
    assert!(state.previous());
    assert_eq!(state.current(3), Some(1));

    // Looping transitions wrap at both ends.
    assert!(state.select(0, 3));
    assert_eq!(
        state.destination(3, CarouselDirection::Previous, true),
        Some(2)
    );
    assert!(state.select(2, 3));
    assert_eq!(state.destination(3, CarouselDirection::Next, true), Some(0));

    // Single-item carousels do not move even when looping is enabled.
    let single = CarouselState::default();
    assert_eq!(
        single.destination(1, CarouselDirection::Previous, true),
        None
    );
    assert_eq!(single.destination(1, CarouselDirection::Next, true), None);
    assert!(!state.select(1, 1));
    assert!(!state.select(2, 3));
}

#[test]
fn carousel_render_horizontal_vertical_loop_and_indicators() {
    let previous = Button::new("prev-btn", "Previous", "host:prev");
    let next = Button::new("next-btn", "Next", "host:next");
    let horizontal = Carousel::new("hero", "Hero slides", previous.clone(), next.clone())
        .with_pagination(vec![
            (Tab::new("tab-1", "One", "host:page"), "1".into()),
            (Tab::new("tab-2", "Two", "host:page"), "2".into()),
        ]);

    let items = [
        Picture::new("slide-1", "Slide one").render("one.png"),
        Picture::new("slide-2", "Slide two").render("two.png"),
    ];
    let mut status = Html::view_element("Text", vec![("id".into(), "status".into())], false);
    status.text = Some("1 of 2".into());

    let view = horizontal.render(CarouselState::default(), &items, status.clone());
    assert_eq!(view.tag, Some(HtmlTag::from_name("Stack")));
    assert_eq!(attr(&view, "id"), Some("hero"));
    assert!(has_class(&view, CAROUSEL_HORIZONTAL_CLASS));
    assert!(find_by_id(&view, "slide-1").is_some());
    assert!(find_by_id(&view, "slide-2").is_none());

    let prev_node = find_by_id(&view, "prev-btn").expect("Find previous button");
    let next_node = find_by_id(&view, "next-btn").expect("Find next button");
    assert!(has_class(prev_node, CAROUSEL_PREVIOUS_CLASS));
    assert!(has_class(next_node, CAROUSEL_NEXT_CLASS));
    assert_eq!(attr(prev_node, "enabled"), Some("false"));
    assert_eq!(attr(next_node, "enabled"), Some("true"));
    assert_eq!(attr(prev_node, "ewe:on:tap"), None);
    assert_eq!(attr(next_node, "ewe:on:tap"), Some("host:next"));

    let nav = &view.children[2];
    assert!(has_class(nav, CAROUSEL_NAVIGATION_CLASS));

    let tab_1 = find_by_id(&view, "tab-1").expect("Find tab 1");
    let tab_2 = find_by_id(&view, "tab-2").expect("Find tab 2");
    assert_eq!(attr(tab_1, "checked"), Some("true"));
    assert_eq!(attr(tab_2, "checked"), Some("false"));

    // Vertical multi-item carousel renders vertical track order.
    let vertical = Carousel::new("vertical-hero", "Vertical slides", previous, next)
        .with_items(CarouselAxis::Vertical, NonZeroUsize::new(2).unwrap())
        .with_looping(true);
    let three_items = [
        Html::view_element("Text", vec![("id".into(), "v-1".into())], false),
        Html::view_element("Text", vec![("id".into(), "v-2".into())], false),
        Html::view_element("Text", vec![("id".into(), "v-3".into())], false),
    ];
    let mut state = CarouselState::default();
    assert!(state.select(1, three_items.len()));
    let v_view = vertical.render(state, &three_items, status);
    assert!(has_class(&v_view, CAROUSEL_VERTICAL_CLASS));
    assert_eq!(attr(&v_view.children[0], "axis"), Some("vertical"));
    assert!(find_by_id(&v_view, "v-1").is_none());
    assert!(find_by_id(&v_view, "v-2").is_some());
    assert!(find_by_id(&v_view, "v-3").is_some());
}

#[test]
fn carousel_render_viewport_emits_axis_position_dots_and_disabled_classes() {
    let items: Vec<Html> = (1..=3)
        .map(|n| {
            Html::view_element(
                "Stack",
                vec![("id".into(), format!("card-{n}").into())],
                false,
            )
        })
        .collect();
    let dots = (1..=3)
        .map(|n| {
            let btn = Button::new(format!("dot-{n}"), n.to_string(), "host:dot")
                .with_value(n.to_string());
            (btn, format!("Go to slide {n}").into())
        })
        .collect();

    let prev = Button::new("vp-prev", "Prev", "host:prev").with_action_state();
    let next = Button::new("vp-next", "Next", "host:next").with_action_state();
    let carousel = Carousel::new("vp", "Viewport carousel", prev, next)
        .with_items(CarouselAxis::Vertical, NonZeroUsize::new(2).unwrap())
        .with_gap(16)
        .with_looping(true)
        .with_frame("custom-frame", 12)
        .with_viewport_classes("vp-extra")
        .with_controls_classes("ctrl-extra")
        .with_arrow_wrapper_classes("wrap-extra")
        .with_disabled_control_class("dimmed")
        .with_pagination_dots(dots, "dot-active");

    let mut state = CarouselState::default();
    assert!(state.select(1, 2));
    let frame = carousel.render_viewport(state, items, None);
    assert_eq!(attr(&frame, "id"), Some("vp-frame"));
    assert!(has_class(&frame, "custom-frame"));
    assert!(has_class(&frame, CAROUSEL_VERTICAL_CLASS));
    assert_eq!(attr(&frame, "spacing"), Some("12"));

    let group = find_by_id(&frame, "vp-group").expect("Find controls group");
    assert!(has_class(group, "carousel-controls-y"));
    assert!(has_class(group, "ctrl-extra"));
    assert_eq!(attr(group, "axis"), Some("vertical"));

    let viewport = find_by_id(&frame, "vp").expect("Find viewport");
    assert!(has_class(viewport, "carousel-viewport"));
    assert!(has_class(viewport, "carousel-track-vertical"));
    assert!(has_class(viewport, "carousel-position-1"));
    assert!(has_class(viewport, "carousel-visible-2"));
    assert!(has_class(viewport, "carousel-gap-16"));
    assert!(has_class(viewport, "carousel-loop"));
    assert!(has_class(viewport, "vp-extra"));

    let dot_1 = find_by_id(&frame, "dot-1").expect("Find dot 1");
    let dot_2 = find_by_id(&frame, "dot-2").expect("Find dot 2");
    assert_eq!(attr(dot_1, "checked"), Some("false"));
    assert!(!has_class(dot_1, "dot-active"));
    assert_eq!(attr(dot_2, "checked"), Some("true"));
    assert!(has_class(dot_2, "dot-active"));
    assert_eq!(attr(dot_2, "a11y_label"), Some("Go to slide 2"));

    let prev_btn = find_by_id(&frame, "vp-prev").expect("Find previous button");
    assert_eq!(prev_btn.parts, [Part::state_marker(0)]);
    assert!(has_class(prev_btn, CAROUSEL_PREVIOUS_CLASS));
}

#[cfg(feature = "stories")]
mod explorer_stories {
    use std::{collections::BTreeMap, sync::Arc};

    use foundation_ui::shared::carousel::CAROUSEL_VERTICAL_CLASS;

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
        LengthUnit, MessageT, MountSurface, PlacementKind, Platform, PropId, PropValueT,
        SelectorKind, UiOperationT,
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
            harness.tap("gallery-side-Carousel");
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
            self.dispatch(id, "tap")
                .unwrap_or_else(|err| panic!("Tap {id:?} failed: {err}"));
        }

        fn dispatch(&mut self, id: &str, event_name: &str) -> Result<(), String> {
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
            self.try_run_request(&action, node_id, event_name.to_owned(), input_value, state)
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

    fn assert_carousel_sections_transitions_and_controls<const SERVER: bool>() {
        let mut harness = ExplorerHarness::new::<SERVER>();
        assert_eq!(harness.text("panel-title"), "Carousel");
        assert_eq!(harness.text("story-size"), "Size: Medium");

        for (id, track_class, expected_pos) in [
            (
                "carousel-horizontal",
                "carousel-track-horizontal",
                "carousel-position-0",
            ),
            (
                "carousel-custom-controls",
                "carousel-track-horizontal",
                "carousel-position-0",
            ),
            (
                "carousel-multiple",
                "carousel-track-horizontal",
                "carousel-position-0",
            ),
            (
                "carousel-vertical",
                "carousel-track-vertical",
                "carousel-position-0",
            ),
            (
                "carousel-looped",
                "carousel-track-horizontal",
                "carousel-position-0",
            ),
            (
                "carousel-controlled",
                "carousel-track-horizontal",
                "carousel-position-1",
            ),
        ] {
            assert!(harness.has(id), "Missing carousel viewport {id}");
            assert!(harness.has_class(id, "carousel-viewport"), "{id}");
            assert!(harness.has_class(id, track_class), "{id} -> {track_class}");
            assert!(
                harness.has_class(id, expected_pos),
                "{id} -> {expected_pos}"
            );
        }

        // Horizontal carousel: bounds, next, previous, indicators, and carousel-last/first events.
        assert_eq!(
            harness.prop("carousel-horizontal-previous", PropId::ENABLED),
            Some("false")
        );
        assert!(harness
            .dispatch("carousel-horizontal-previous", "tap")
            .is_err());
        harness.tap("carousel-horizontal-next");
        assert!(harness.has_class("carousel-horizontal", "carousel-position-1"));
        assert_eq!(
            harness.prop("carousel-horizontal-page-2", PropId::CHECKED),
            Some("true")
        );
        harness.tap("carousel-horizontal-page-3");
        assert!(harness.has_class("carousel-horizontal", "carousel-position-2"));
        assert_eq!(
            harness.prop("carousel-horizontal-next", PropId::ENABLED),
            Some("false")
        );
        harness
            .dispatch("carousel-horizontal-previous", "carousel-first")
            .expect("Jump to first slide");
        assert!(harness.has_class("carousel-horizontal", "carousel-position-0"));
        harness
            .dispatch("carousel-horizontal-next", "carousel-last")
            .expect("Jump to last slide");
        assert!(harness.has_class("carousel-horizontal", "carousel-position-2"));

        // Vertical carousel: next, previous, bounds, and jump events.
        assert_eq!(
            harness.prop("carousel-vertical-previous", PropId::ENABLED),
            Some("false")
        );
        assert!(harness.has_class("carousel-vertical-frame", CAROUSEL_VERTICAL_CLASS));
        harness.tap("carousel-vertical-next");
        assert!(harness.has_class("carousel-vertical", "carousel-position-1"));
        assert_eq!(
            harness.prop("carousel-vertical-next", PropId::ENABLED),
            Some("false")
        );
        harness.tap("carousel-vertical-previous");
        assert!(harness.has_class("carousel-vertical", "carousel-position-0"));

        // Looping carousel wraps in both directions.
        assert!(harness.has_class("carousel-looped", "carousel-loop"));
        harness.tap("carousel-looped-previous");
        assert!(harness.has_class("carousel-looped", "carousel-position-3"));
        harness.tap("carousel-looped-next");
        assert!(harness.has_class("carousel-looped", "carousel-position-0"));

        // Controlled carousel updates its status text and keeps position across size switches.
        assert_eq!(
            harness.text("carousel-controlled-report"),
            "Selected slide: 2"
        );
        harness.tap("controlled-last");
        assert!(harness.has_class("carousel-controlled", "carousel-position-2"));
        assert_eq!(
            harness.text("carousel-controlled-report"),
            "Selected slide: 3"
        );
        harness.tap("controlled-first");
        assert!(harness.has_class("carousel-controlled", "carousel-position-0"));
        assert_eq!(
            harness.text("carousel-controlled-report"),
            "Selected slide: 1"
        );

        harness.tap("story-size");
        assert!(harness.has("carousel-size-menu"));
        harness.tap("carousel-size-large");
        assert!(!harness.has("carousel-size-menu"));
        assert_eq!(harness.text("story-size"), "Size: Large");
        assert!(harness.has_class("carousel-horizontal", "carousel-position-2"));
    }

    #[test]
    fn local_carousel_gallery_covers_horizontal_vertical_loop_and_indicators() {
        assert_carousel_sections_transitions_and_controls::<false>();
    }

    #[test]
    fn server_carousel_gallery_covers_horizontal_vertical_loop_and_indicators() {
        assert_carousel_sections_transitions_and_controls::<true>();
    }
}
