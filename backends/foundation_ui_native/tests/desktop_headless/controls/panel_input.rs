#![cfg(feature = "desktop-headless-tests")]

use std::{
    borrow::Cow,
    num::NonZeroU32,
    sync::{Arc, Mutex},
};

use foundation_core::valtron::valtron_test;
use foundation_i18n::{MessageKey, RenderLanguage, Resolver};
use foundation_ui::components::{
    Button, ChoiceActions, ChoiceGroup, ChoiceOption, ChoicePicker, InputGroup, TextInput,
};
use foundation_ui_native::{
    desktop::{px, size, DesktopView, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, template_types::HtmlText, RenderPlatform, ViewIds},
};

const ACTION: &str = "host:desktop_panel_input";

#[derive(Clone, Copy)]
enum Panel {
    Phone,
    Group,
    Command,
    Combobox,
}

struct Fixture {
    panel: Panel,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    value: String,
    query: String,
    open: bool,
    dispatches: u32,
}

struct PanelCatalog;

impl Resolver for PanelCatalog {
    fn pattern(&self, language: &str, message: MessageKey) -> Option<Cow<'_, str>> {
        if language != "fr" {
            return None;
        }
        let pattern = match message.source() {
            "Telephone" => "Téléphone",
            "No stocks found" => "Aucun titre trouvé",
            "Vegetables" => "Légumes",
            _ => return None,
        };
        Some(Cow::Borrowed(pattern))
    }
}

fn message(source: &'static str) -> HtmlText {
    HtmlText::template_attribute("a11y_label", "desktop-panel-input", source)
}

struct PanelView;

#[foundation_ui_runtime::view_defaults(name = "desktop_panel_input")]
impl RenderPlatform for PanelView {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let fixture = ctx.get::<Fixture>().unwrap();
        let view = {
            let mut state = fixture.state.lock().unwrap();
            match fixture.panel {
                Panel::Phone => {
                    if event.event_name == "change" {
                        state.value = event.input_value;
                    }
                    let input = TextInput::new("phone", message("Telephone"))
                        .with_change(ACTION)
                        .with_phone_mask()
                        .render(state.value.clone());
                    let raw = state.value.clone();
                    let formatted = foundation_ui::shared::phone_mask::PhoneMask::format(&raw);
                    html! { <Stack>{input}
                        <Text id="phone-raw">{raw}</Text>
                        <Text id="phone-formatted">{formatted}</Text>
                    </Stack> }
                }
                Panel::Group => {
                    match (event.event_name.as_str(), event.input_value.as_str()) {
                        ("change", _) => state.value = event.input_value,
                        ("tap", "search") => state.dispatches += 1,
                        _ => {}
                    }
                    let group = InputGroup::new(
                        "editable-group",
                        TextInput::new("query", "Requête").with_change(ACTION),
                    )
                    .with_select_all("select-all", "Tout sélectionner")
                    .render(state.value.clone(), true);
                    let locked = InputGroup::new(
                        "locked-group",
                        TextInput::new("locked-query", "Verrouillé"),
                    )
                    .with_addon(
                        Button::new("locked-search", "Rechercher", ACTION).with_value("search"),
                    )
                    .render("Locked draft", false);
                    let value = state.value.clone();
                    let dispatches = state.dispatches.to_string();
                    html! { <Stack>{group}{locked}
                        <Text id="group-draft">{value}</Text>
                        <Text id="search-dispatches">{dispatches}</Text>
                    </Stack> }
                }
                Panel::Command | Panel::Combobox => {
                    match (event.event_name.as_str(), event.input_value.as_str()) {
                        ("tap", "open") => state.open = true,
                        ("tap", "close") => state.open = false,
                        ("change", _) => state.query = event.input_value,
                        ("tap", _) => state.dispatches += 1,
                        _ => {}
                    }
                    let actions = ChoiceActions::new(ACTION, ACTION, ACTION);
                    let picker = if matches!(fixture.panel, Panel::Command) {
                        ChoicePicker::command(
                            "stock",
                            "Rechercher des titres",
                            actions,
                            vec![ChoiceOption::new("apple", "Apple", true)],
                        )
                        .with_results_panel(
                            NonZeroU32::new(320).unwrap(),
                            message("No stocks found"),
                        )
                    } else {
                        ChoicePicker::combobox("food", "Choisir un légume", actions, vec![])
                            .with_group(ChoiceGroup::new(
                                "vegetables",
                                message("Vegetables"),
                                vec![
                                    ChoiceOption::new("carrot", "Carotte", true),
                                    ChoiceOption::new("broccoli", "Brocoli", false),
                                ],
                            ))
                    };
                    let control = picker.render(None, state.open, &state.query, true);
                    let dispatches = state.dispatches.to_string();
                    html! { <Stack>{control}<Text id="choice-dispatches">{dispatches}</Text></Stack> }
                }
            }
        };
        index_content(ctx, view).await
    }
}

async fn mount(panel: Panel) -> (Arc<NativeCore>, DesktopView) {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(RenderLanguage::new("fr", 1, Arc::new(PanelCatalog)));
    let mut state = State::default();
    if matches!(panel, Panel::Group) {
        state.value = "Initial text".into();
    }
    ctx.store(Fixture {
        panel,
        state: Mutex::new(state),
    });
    let mut registry = ActionRegistry::new();
    registry.register(PanelView).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, registry).build();
    let view = DesktopView::from_action(&core, ACTION.into())
        .await
        .unwrap();
    (core, view)
}

fn click(host: &mut HeadlessDesktop, name: &str) {
    let point = host
        .named_bounds(name)
        .expect("Measure named panel control")
        .center();
    host.pointer_press(point);
    host.pointer_release(point);
    host.redraw();
}

fn type_keys(host: &mut HeadlessDesktop, text: &str) {
    for character in text.chars() {
        host.press_key(&character.to_string());
        host.redraw();
    }
}

#[valtron_test]
async fn phone_mask_keeps_raw_digits_and_publishes_the_formatted_accessible_value() {
    let (core, view) = mount(Panel::Phone).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(480.0), px(240.0)));
    assert!(host.focus_named("phone"));
    type_keys(&mut host, "4155550198");
    type_keys(&mut host, "x9");
    assert_eq!(host.named_text("phone-raw").as_deref(), Some("4155550198"));
    assert_eq!(
        host.named_text("phone-formatted").as_deref(),
        Some("(415)-555-0198")
    );
    let tree: serde_json::Value =
        serde_json::from_str(&host.current_accessibility_tree().unwrap()).unwrap();
    let telephone = tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .map(|node| &node["aria"])
        .find(|aria| aria["label"] == "Téléphone")
        .expect("Keep the localized telephone label");
    assert_eq!(telephone["value"], "(415)-555-0198");
    host.press_key("backspace");
    host.redraw();
    assert_eq!(host.named_text("phone-raw").as_deref(), Some("415555019"));
    assert_eq!(
        host.named_text("phone-formatted").as_deref(),
        Some("(415)-555-019")
    );
}

#[valtron_test]
async fn input_group_select_all_replaces_the_draft_and_locked_search_stays_inert() {
    let (core, view) = mount(Panel::Group).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(560.0), px(240.0)));
    assert_eq!(
        host.named_text("group-draft").as_deref(),
        Some("Initial text")
    );
    click(&mut host, "select-all");
    assert_eq!(host.focused_name().as_deref(), Some("query"));
    type_keys(&mut host, "x");
    assert_eq!(host.named_text("group-draft").as_deref(), Some("x"));
    click(&mut host, "locked-search");
    assert_eq!(host.named_text("search-dispatches").as_deref(), Some("0"));
}

#[valtron_test]
async fn command_no_match_keeps_the_measured_result_height_and_localized_message() {
    let (core, view) = mount(Panel::Command).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(540.0), px(520.0)));
    assert!(host.focus_named("stock-trigger"));
    host.press_key("down");
    host.redraw();
    assert_eq!(host.focused_name().as_deref(), Some("stock-query"));
    let before = host
        .named_bounds("stock-results")
        .expect("Measure the command results");
    assert_eq!(before.size.height, px(320.0));
    assert!(host.named_bounds("stock-apple").is_some());
    type_keys(&mut host, "zzz");
    assert_eq!(
        host.named_text("stock-empty").as_deref(),
        Some("Aucun titre trouvé")
    );
    assert_eq!(
        host.named_bounds("stock-results").unwrap().size.height,
        before.size.height
    );
    assert_eq!(host.focused_name().as_deref(), Some("stock-query"));
    assert!(host.named_bounds("stock-apple").is_none());
    host.press_key("escape");
    host.redraw();
    assert_eq!(host.focused_name().as_deref(), Some("stock-trigger"));
}

#[valtron_test]
async fn grouped_combobox_preserves_the_label_and_refuses_the_disabled_match() {
    let (core, view) = mount(Panel::Combobox).await;
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(540.0), px(420.0)));
    assert!(host.focus_named("food-trigger"));
    host.press_key("down");
    host.redraw();
    type_keys(&mut host, "bro");
    assert!(host.named_bounds("food-broccoli").is_some());
    assert!(host.named_bounds("food-carrot").is_none());
    let tree: serde_json::Value =
        serde_json::from_str(&host.current_accessibility_tree().unwrap()).unwrap();
    assert!(tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .any(|node| { node["aria"]["role"] == "Group" && node["aria"]["label"] == "Légumes" }));
    click(&mut host, "food-broccoli");
    assert_eq!(host.named_text("choice-dispatches").as_deref(), Some("0"));
}
