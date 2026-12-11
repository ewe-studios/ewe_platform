//! Register views as typed actions and select the receiving platform.

use std::{future::ready, sync::Arc};

use foundation_context::Ctx;
use foundation_core::valtron::valtron_test;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, Scope},
    dispatch::{Connection, Dispatcher, DispatcherBuilder, RenderTarget},
    html,
    state::{install_state_signer, sign_state, HmacStateSigner, StateConfig},
    view::{full_view, RenderFuture, RenderPlatform},
};
use foundation_ui_wire::{
    read_frame, writer::ClientCaps, ActionInputT, ActionRequestT, ErrorCode, FrameRequestT,
    MountSurface, Platform, WireLimits,
};
use serde::Deserialize;

use super::dispatch_support::envelope;

#[derive(Deserialize)]
struct ViewInput {
    label: String,
}

type ViewEvent = Interaction<u32, ViewInput>;

fn show(ctx: &Context, event: &ViewEvent, instance: &str, presentation: &str) -> ActionResult {
    if event.input_value.label.is_empty() {
        return Err(ErrorTrace::new(ActionError::new(
            ErrorCode::ActionFailed,
            "The view requires a label",
        )));
    }
    let value = format!(
        "{instance}/{presentation}/{}/{}/{}/{}/{}",
        event.node_id,
        event.event_name,
        event.state,
        event.input_value.label,
        ctx.state_root().unwrap(),
    );
    let view = html! { <Text>{value}</Text> };
    full_view(ctx, ctx.receiver(), &view, None::<&()>)
}

struct MobileView(&'static str);

#[foundation_ui_runtime::view_defaults(name = "mobile_override")]
impl RenderPlatform for MobileView {
    type State = u32;
    type Input = ViewInput;

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    fn scope() -> Scope {
        Scope::All
    }

    fn web(&self, ctx: &Context, event: ViewEvent) -> impl RenderFuture {
        ready(show(ctx, &event, self.0, "shared"))
    }

    fn mobile(&self, ctx: &Context, event: ViewEvent) -> impl RenderFuture {
        ready(show(ctx, &event, self.0, "mobile"))
    }
}

struct DesktopView(&'static str);

#[foundation_ui_runtime::view_defaults]
impl RenderPlatform for DesktopView {
    type State = u32;
    type Input = ViewInput;
    const NAME: &'static str = "desktop_override";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    fn scope() -> Scope {
        Scope::All
    }

    fn web(&self, ctx: &Context, event: ViewEvent) -> impl RenderFuture {
        ready(show(ctx, &event, self.0, "shared"))
    }

    fn desktop(&self, ctx: &Context, event: ViewEvent) -> impl RenderFuture {
        ready(show(ctx, &event, self.0, "desktop"))
    }
}

fn dispatcher() -> Dispatcher {
    let mut registry = ActionRegistry::new();
    registry.register(MobileView("first")).unwrap();
    registry.register(DesktopView("second")).unwrap();
    DispatcherBuilder::new(Origin::Server, Arc::new(registry)).build()
}

fn context() -> Ctx {
    let ctx = Ctx::host();
    install_state_signer(
        &ctx,
        Arc::new(HmacStateSigner::new([13; 32], StateConfig::default()).unwrap()),
    );
    ctx.store(RenderTarget(9));
    ctx
}

fn request(reference: &str, state: Option<Vec<u8>>, json: Vec<u8>, sequence: u64) -> Vec<u8> {
    let mut input = ActionInputT::default();
    input.event_name = Some("activate".into());
    input.json = Some(json);
    let mut action = ActionRequestT::default();
    action.action = Some(reference.into());
    action.node_id = 8;
    action.input = Some(Box::new(input));
    action.state = state;
    let mut request = FrameRequestT::default();
    request.action = Some(Box::new(action));
    envelope(request, sequence)
}

#[valtron_test]
async fn connection_platform_selects_each_override_independently() {
    let ctx = context();
    let state = sign_state(&ctx, b"42").unwrap();
    let dispatcher = dispatcher();
    let json = br#"{"label":"item"}"#;

    for (caps, mobile_text, desktop_text) in [
        (ClientCaps::web_current(), "shared", "shared"),
        (
            ClientCaps::native_current(Platform::Ios),
            "mobile",
            "shared",
        ),
        (
            ClientCaps::native_current(Platform::Android),
            "mobile",
            "shared",
        ),
        (
            ClientCaps::native_current(Platform::Desktop),
            "shared",
            "desktop",
        ),
        (
            ClientCaps {
                platform: Platform::Desktop,
                ..ClientCaps::web_current()
            },
            "shared",
            "desktop",
        ),
    ] {
        let platform = caps.platform;
        let mount = caps.mount;
        let connection = Connection::stateless(caps, mount, 7);
        for (sequence, reference, expected) in [
            (
                1,
                "server:mobile_override",
                format!("first/{mobile_text}/8/activate/42/item/9"),
            ),
            (
                2,
                "server:desktop_override",
                format!("second/{desktop_text}/8/activate/42/item/9"),
            ),
        ] {
            let input = request(reference, Some(state.clone()), json.to_vec(), sequence);
            let bytes = dispatcher.dispatch(&ctx, &connection, &input).await;
            let frame = read_frame(&bytes, &WireLimits::default()).unwrap();
            let messages = frame.kind_as_frame_message().unwrap().messages().unwrap();
            let place = messages.get(0).operation().unwrap().ui_as_place().unwrap();
            let operations = place.operations().unwrap();
            let text = operations.iter().find_map(|op| op.ui_as_set_text());
            assert_eq!(
                text.unwrap().text(),
                Some(expected.as_str()),
                "{platform:?} on {mount:?}",
            );
        }
    }
}

#[valtron_test]
async fn registered_view_uses_normal_action_errors() {
    let ctx = context();
    let state = sign_state(&ctx, b"42").unwrap();
    let wrong_state = sign_state(&ctx, br#""wrong type""#).unwrap();
    let dispatcher = dispatcher();
    let web = Connection::stateless(ClientCaps::web_current(), MountSurface::Web, 7);
    let unknown = Connection::stateless(
        ClientCaps::native_current(Platform::Unknown),
        MountSurface::Native,
        7,
    );
    let good = br#"{"label":"item"}"#;
    for (connection, reference, signed_state, input, expected) in [
        (
            &web,
            "host:mobile_override",
            Some(state.clone()),
            good.as_slice(),
            ErrorCode::UnavailableOrigin,
        ),
        (
            &web,
            "server:mobile_override",
            None,
            good.as_slice(),
            ErrorCode::BadRequest,
        ),
        (
            &web,
            "server:mobile_override",
            Some(wrong_state),
            good.as_slice(),
            ErrorCode::StateRejected,
        ),
        (
            &web,
            "server:mobile_override",
            Some(state.clone()),
            b"false".as_slice(),
            ErrorCode::InvalidInput,
        ),
        (
            &web,
            "server:mobile_override",
            Some(state.clone()),
            br#"{"label":""}"#.as_slice(),
            ErrorCode::ActionFailed,
        ),
        (
            &unknown,
            "server:mobile_override",
            Some(state),
            good.as_slice(),
            ErrorCode::InvalidInput,
        ),
    ] {
        let input = request(reference, signed_state, input.to_vec(), 1);
        let bytes = dispatcher.dispatch(&ctx, connection, &input).await;
        let frame = read_frame(&bytes, &WireLimits::default()).unwrap();
        let messages = frame.kind_as_frame_message().unwrap().messages().unwrap();
        assert_eq!(messages.len(), 1);
        let control = messages.get(0).control().unwrap().unpack();
        assert_eq!(control.error.unwrap().code, expected);
    }
}

#[test]
fn existing_context_constructors_keep_their_surface() {
    let ctx = Ctx::host();
    let web = Context::for_render(ctx.clone());
    assert_eq!(web.surface(), MountSurface::Web);
    assert_eq!(web.platform(), Platform::Web);

    let native = Context::for_action(ctx, MountSurface::Native, Some(5));
    assert_eq!(native.state_root(), Some(5));
    assert_eq!(native.surface(), MountSurface::Native);
    assert_eq!(native.platform(), Platform::Unknown);
}

struct HTTPIndexView;

#[foundation_ui_runtime::view_defaults]
impl RenderPlatform for HTTPIndexView {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        self.present(ctx, event, "Shared index").await
    }

    async fn desktop(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        self.present(ctx, event, "Desktop index").await
    }
}

impl HTTPIndexView {
    async fn present(&self, ctx: &Context, event: Interaction<()>, title: &str) -> ActionResult {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let Interaction {
            node_id,
            event_name,
            input_value,
            state: (),
        } = event;
        assert_eq!(node_id, 0);
        assert_eq!(event_name, "");
        assert_eq!(input_value, "");
        assert!(ctx.state_root().is_none());
        ctx.get::<AtomicUsize>()
            .unwrap()
            .fetch_add(1, Ordering::Relaxed);
        foundation_ui_runtime::view::index_content(ctx, html! { <Text>{title}</Text> }).await
    }
}

#[valtron_test]
async fn index_action_runs_once_per_remote_or_embedded_opening() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use foundation_ui_runtime::{
        action::TriggerEvent, network::client_manager, view::render_index,
    };
    use foundation_ui_wire::writer::WriterConfig;

    let ctx = Ctx::host();
    ctx.store(AtomicUsize::new(0));
    let desktop = ClientCaps::native_current(Platform::Desktop);
    let web = Context::for_render(ctx.clone());
    let web_view = render_index(&HTTPIndexView, &web).await.unwrap();
    assert!(web_view.to_markup().contains("Shared index"));
    let native = Context::for_render_on_platform(ctx.clone(), desktop.mount, desktop.platform);
    let native_view = render_index(&HTTPIndexView, &native).await.unwrap();
    assert!(native_view.to_markup().contains("Desktop index"));
    assert_eq!(ctx.get::<AtomicUsize>().unwrap().load(Ordering::Relaxed), 2);

    let mut registry = ActionRegistry::new();
    registry.register(HTTPIndexView).unwrap();
    let manager = client_manager(
        ctx.clone(),
        Arc::new(registry),
        &desktop,
        &WriterConfig::default(),
    );
    let bytes = manager
        .trigger(
            "host:http_index_view",
            TriggerEvent {
                node_id: 0,
                input: ActionInputT::default(),
                state: Vec::new(),
            },
        )
        .await
        .unwrap()
        .unwrap();
    let frame = read_frame(&bytes, &WireLimits::default()).unwrap();
    let messages = frame.kind_as_frame_message().unwrap().messages().unwrap();
    let place = messages.get(0).operation().unwrap().ui_as_place().unwrap();
    assert_eq!(
        place.root_node(),
        3,
        "semantic rendering did not allocate native nodes"
    );
    let text = place
        .operations()
        .unwrap()
        .iter()
        .find_map(|op| op.ui_as_set_text())
        .unwrap();
    assert_eq!(text.text(), Some("Desktop index"));
    assert_eq!(ctx.get::<AtomicUsize>().unwrap().load(Ordering::Relaxed), 3);
}

#[foundation_ui_runtime::action(server, desktop)]
async fn desktop_only(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    foundation_ui_runtime::view::index_content(ctx, html! { <Text>Desktop</Text> }).await
}

#[foundation_ui_runtime::action(server, mobile)]
async fn mobile_only(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    foundation_ui_runtime::view::index_content(ctx, html! { <Text>Mobile</Text> }).await
}

#[foundation_ui_runtime::action(server, web)]
async fn browser_only(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    foundation_ui_runtime::view::index_content(ctx, html! { <Text>Browser</Text> }).await
}

#[foundation_ui_runtime::action(server)]
async fn shared(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    foundation_ui_runtime::view::index_content(ctx, html! { <Text>Shared</Text> }).await
}

#[valtron_test]
async fn capabilities_and_dispatch_agree_on_the_receiving_platform() {
    use foundation_ui_runtime::{
        dispatch::HelloOutcome,
        network::{client_hello, server_capabilities},
    };

    let (ctx, _) = super::support::test_ctx(super::support::WALL);
    let mut actions = ActionRegistry::new();
    actions.register(desktop_only).unwrap();
    actions.register(mobile_only).unwrap();
    actions.register(browser_only).unwrap();
    actions.register(shared).unwrap();
    let dispatcher = DispatcherBuilder::new(Origin::Server, Arc::new(actions)).build();
    for (client, permitted) in [
        (ClientCaps::web_current(), "browser_only"),
        (
            ClientCaps::native_current(Platform::Desktop),
            "desktop_only",
        ),
        (ClientCaps::native_current(Platform::Ios), "mobile_only"),
        (ClientCaps::native_current(Platform::Android), "mobile_only"),
    ] {
        let HelloOutcome::Accepted {
            connection,
            caps_frame,
        } = dispatcher.hello(&ctx, &client_hello(&client)).unwrap()
        else {
            panic!("expected negotiated view capabilities")
        };
        let capabilities =
            server_capabilities(&caps_frame, &WireLimits::default(), client.mount).unwrap();
        let offered: Vec<_> = capabilities
            .actions
            .unwrap()
            .into_iter()
            .map(|action| action.name.unwrap())
            .collect();
        assert_eq!(offered, [permitted, "shared"]);
        for (sequence, name) in ["browser_only", "desktop_only", "mobile_only", "shared"]
            .into_iter()
            .enumerate()
        {
            let mut action = ActionRequestT::default();
            action.action = Some(format!("server:{name}"));
            let mut request = FrameRequestT::default();
            request.action = Some(Box::new(action));
            let bytes = dispatcher
                .dispatch(&ctx, &connection, &envelope(request, sequence as u64 + 1))
                .await;
            let frame = read_frame(&bytes, &WireLimits::default()).unwrap();
            let message = frame
                .kind_as_frame_message()
                .unwrap()
                .messages()
                .unwrap()
                .get(0);
            if name == permitted || name == "shared" {
                assert!(message.operation().unwrap().ui_as_place().is_some());
            } else {
                assert_eq!(
                    message.control().unwrap().error().unwrap().code(),
                    ErrorCode::UnsupportedAction
                );
            }
        }
    }
}
