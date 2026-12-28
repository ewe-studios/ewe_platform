use std::{
    num::NonZeroUsize,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::Duration,
};

use component_explorer::server::{app, SessionConfig};
use foundation_context::{
    env::{CounterSource, Env, SeededEntropy},
    Clock, Ctx, Instant, SystemTime,
};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_runtime::{
    action::{ActionRegistry, Origin},
    dispatch::{Connection, Dispatcher, DispatcherBuilder},
    network::client_hello,
};
use foundation_ui_wire::{
    finish_frame, read_frame, reference::RefStore, writer::ClientCaps, ActionInputT,
    ActionRequestT, ErrorCode, FrameKindT, FrameRequestT, FrameT, MountSurface, Platform,
    WireLimits, SCHEMA_VERSION,
};

use super::named;

mod attachment;
mod badge;
mod breadcrumb;
mod bubble;
mod button;
mod calendar;
mod carousel;
mod combobox;
mod diff_table_tree;
mod editors;
mod live;
mod toolbar_and_menus;
mod wave_d1_collections;
mod wave_d2_language_visuals;

struct Panel {
    server: SessionServer,
    connection: Connection,
    view: RefStore,
    frame: Vec<u8>,
}

impl Panel {
    async fn open(name: &str) -> Self {
        Self::open_with_context(name, foundation_core::env::host()).await
    }

    async fn open_with_context(name: &str, ctx: Ctx) -> Self {
        let server = SessionServer::new(ctx, SessionConfig::default());
        let connection = Connection::stateless(
            ClientCaps::native_current(Platform::Desktop),
            MountSurface::Native,
            7,
        );
        let mut view = RefStore::new();
        assert!(view.receive(
            &server
                .dispatch(&connection, "server:component_catalog", None)
                .await
        ));
        let frame = named_action_at(&server, &connection, &view, name).await;
        assert!(view.receive(&frame));
        Self {
            server,
            connection,
            view,
            frame,
        }
    }

    async fn tap(&mut self, name: &str) {
        self.frame = signed_panel_tap(
            &self.server,
            &self.connection,
            &self.frame,
            &self.view,
            name,
        )
        .await;
        assert!(self.view.receive(&self.frame), "Apply {name}");
    }
}

struct SessionServer {
    ctx: Ctx,
    dispatcher: Dispatcher,
}

impl SessionServer {
    fn new(ctx: Ctx, config: SessionConfig) -> Self {
        ctx.store(config);
        app(ctx.clone()).expect("Install the explorer server routes and context");
        let registry = component_explorer::registry::<true>().unwrap();
        let dispatcher = DispatcherBuilder::new(Origin::Server, Arc::new(registry)).build();
        Self { ctx, dispatcher }
    }

    async fn action(&self, action: &str, input: Option<(u32, &str)>) -> Vec<u8> {
        let caps = ClientCaps::native_current(Platform::Desktop);
        let connection = Connection::stateless(caps, MountSurface::Native, 7);
        self.dispatch(&connection, action, input).await
    }

    async fn dispatch(
        &self,
        connection: &Connection,
        action: &str,
        input: Option<(u32, &str)>,
    ) -> Vec<u8> {
        let mut message = ActionRequestT::default();
        message.action = Some(action.into());
        if let Some((id, value)) = input {
            let mut event = ActionInputT::default();
            event.event_name = Some("tap".into());
            event.value = Some(value.into());
            message.node_id = id;
            message.input = Some(Box::new(event));
        }
        self.dispatch_request(connection, message).await
    }

    async fn dispatch_request(&self, connection: &Connection, action: ActionRequestT) -> Vec<u8> {
        let mut envelope = FrameRequestT::default();
        envelope.action = Some(Box::new(action));
        let mut request = FrameT::default();
        request.schema_version = SCHEMA_VERSION;
        request.stream_id = connection.stream_id();
        request.sequence_id = 1;
        request.kind = FrameKindT::FrameRequest(Box::new(envelope));
        self.dispatcher
            .dispatch(&self.ctx, connection, &finish_frame(&request).unwrap())
            .await
    }

    async fn catalog(&self) -> (u32, String) {
        let reply = self.action("server:component_catalog", None).await;
        let mut view = RefStore::new();
        assert!(view.receive(&reply));
        let button = named(&view, "focused-command");
        assert_eq!(button["actions"]["TAP"], "server:open_language");
        (
            u32::try_from(button["id"].as_u64().unwrap()).unwrap(),
            button["props"]["VALUE"].as_str().unwrap().into(),
        )
    }

    async fn expect_open(&self, control: &(u32, String)) {
        let reply = self
            .action("server:open_language", Some((control.0, &control.1)))
            .await;
        let mut view = RefStore::new();
        assert!(view.receive(&reply));
        assert_eq!(
            named(&view, "language-heading")["text"],
            "Change language while working"
        );
    }
}

fn signed_field_input(frame: &[u8], view: &RefStore, name: &str) -> EventInput {
    let control = named(view, name);
    let mut event = EventInput::receiving_view();
    event.node_id = u32::try_from(control["id"].as_u64().unwrap()).unwrap();
    let frame = read_frame(frame, &WireLimits::default()).unwrap();
    let messages = frame.kind_as_frame_message().unwrap().messages().unwrap();
    let state = messages
        .iter()
        .filter_map(|message| message.operation()?.ui_as_place()?.operations())
        .flat_map(|operations| operations.iter())
        .filter_map(|operation| operation.ui_as_attach_state())
        .find(|state| state.root_node() == event.node_id)
        .expect("Attach the signed document to the control");
    event.state = state.state().unwrap().bytes().to_vec();
    event
}

async fn open_settings(server: &SessionServer) -> (RefStore, EventInput) {
    let mut view = RefStore::new();
    assert!(view.receive(&server.action("server:component_catalog", None).await));
    let frame = named_action(server, &view, "product-updates").await;
    assert!(view.receive(&frame));
    let mut event = signed_field_input(&frame, &view, "product-updates-switch");
    event.event_name = "change".into();
    event.value = "true".into();
    event.checked = true;
    (view, event)
}

fn signed_action(reference: &str, event: EventInput) -> ActionRequestT {
    let mut action = ActionRequestT::default();
    action.action = Some(reference.into());
    action.node_id = event.node_id;
    action.state = Some(event.state);
    let mut input = ActionInputT::default();
    input.event_name = Some(event.event_name);
    input.value = Some(event.value);
    input.checked = event.checked;
    action.input = Some(Box::new(input));
    action
}

async fn change_setting(server: &SessionServer, event: EventInput) -> Vec<u8> {
    let caps = ClientCaps::native_current(Platform::Desktop);
    server
        .dispatch_request(
            &Connection::stateless(caps, MountSurface::Native, 7),
            signed_action("server:product_updates", event),
        )
        .await
}

#[valtron_test]
async fn a_signed_setting_update_stays_in_its_own_server_document() {
    let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
    let (mut first, first_event) = open_settings(&server).await;
    let (mut second, second_event) = open_settings(&server).await;
    assert_ne!(first_event.node_id, second_event.node_id);
    assert!(
        first_event.state != second_event.state,
        "Documents must have different signed state"
    );

    let mut crossed = first_event.clone();
    crossed.node_id = second_event.node_id;
    assert_eq!(
        error_code(&change_setting(&server, crossed).await),
        ErrorCode::InvalidInput
    );
    let mut altered = first_event.clone();
    altered.state[0] ^= 0xff;
    assert_eq!(
        error_code(&change_setting(&server, altered).await),
        ErrorCode::StateRejected
    );

    assert!(first.receive(&change_setting(&server, first_event.clone()).await));
    assert_eq!(
        named(&first, "product-updates-switch")["props"]["CHECKED"],
        "true"
    );
    assert_eq!(
        named(&first, "accepted-setting-changes")["text"],
        "Accepted changes: 1"
    );
    assert_eq!(
        named(&second, "product-updates-switch")["props"]["CHECKED"],
        "false"
    );
    assert!(second.receive(&change_setting(&server, second_event).await));
    assert_eq!(
        named(&second, "accepted-setting-changes")["text"],
        "Accepted changes: 1"
    );
    let reset = named_action(&server, &first, "reset-settings").await;
    assert!(first.receive(&reset));
    assert_eq!(
        named(&first, "product-updates-switch")["props"]["CHECKED"],
        "false"
    );
    assert_eq!(
        named(&first, "accepted-setting-changes")["text"],
        "Accepted changes: 0"
    );
    let catalog = named_action(&server, &first, "show-catalog").await;
    assert!(first.receive(&catalog));
    assert_eq!(
        error_code(&change_setting(&server, first_event).await),
        ErrorCode::InvalidInput
    );
}

#[valtron_test]
async fn a_browser_catalog_replaces_the_mounted_settings_view() {
    let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
    let (view, stale) = open_settings(&server).await;
    let web = Connection::stateless(ClientCaps::web_current(), MountSurface::Web, 7);
    let catalog = named_action_at(&server, &web, &view, "show-catalog").await;
    let frame = read_frame(&catalog, &WireLimits::default()).unwrap();
    let messages = frame.kind_as_frame_message().unwrap().messages().unwrap();
    assert!(messages.get(0).operation().is_some());
    let reply = server
        .dispatch_request(&web, signed_action("server:product_updates", stale))
        .await;
    assert_eq!(error_code(&reply), ErrorCode::InvalidInput);
}

#[valtron_test]
async fn direct_native_language_route_returns_to_stories() {
    use component_explorer::{language, server as explorer};
    use foundation_ui_http::{
        http::{SimpleHeader, SimpleHeaders, SimpleIncomingRequest, Status},
        MediaHtmlRoute, ViewRequest,
    };

    let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
    let mut startup = RefStore::new();
    assert!(startup.receive(&server.action("server:component_catalog", None).await));
    assert_eq!(
        named(&startup, "catalog-components")["props"]["CHECKED"],
        "true"
    );

    let case = language::CASES[0];
    let route = MediaHtmlRoute::new(move |request: ViewRequest| async move {
        explorer::case_content(&request, case)
    })
    .with_mounted_view(explorer::capture_native_mount);
    let ctx = server.ctx.fork();
    ctx.store(ClientCaps::native_current(Platform::Ios));
    let request = SimpleIncomingRequest::builder()
        .with_parsed_url("/language/focused-command")
        .with_headers(SimpleHeaders::from([(
            SimpleHeader::ACCEPT,
            vec!["application/vnd.ewe.frame".into()],
        )]))
        .build()
        .unwrap();
    let (status, _, body) = route.respond(&ctx, request).await.unwrap().into_parts();
    assert_eq!(status, Status::OK);
    let mut frame = Vec::new();
    body.unwrap().write_body(&mut frame).unwrap();
    let mut view = RefStore::new();
    assert!(view.receive(&frame));
    assert_eq!(named(&view, "file-command")["text"], "File");

    let ios = Connection::stateless(
        ClientCaps::native_current(Platform::Ios),
        MountSurface::Native,
        7,
    );
    let french = named_action_at(&server, &ios, &view, "language-fr").await;
    assert!(view.receive(&french));
    assert_eq!(named(&view, "file-command")["text"], "Fichier");

    let returned = named_action_at(&server, &ios, &view, "show-catalog").await;
    assert!(view.receive(&returned));
    assert_eq!(named(&view, "catalog-stories")["props"]["CHECKED"], "true");
    let next = named_action_at(&server, &ios, &view, "missing-command").await;
    assert!(view.receive(&next));
    assert_eq!(named(&view, "file-command")["text"], "File");
    assert_eq!(named(&view, "photo-counter")["text"], "Photo 2 sur 5");
}

#[cfg(feature = "desktop")]
#[valtron_test]
async fn desktop_forwards_signed_switch_state_after_a_named_update() {
    use foundation_ui_native::desktop::{DesktopNode, DesktopView};
    use foundation_ui_wire::OwnedFrame;

    fn switch(node: &DesktopNode) -> Option<&DesktopNode> {
        if node.name() == Some("product-updates-switch") {
            Some(node)
        } else {
            node.children().iter().find_map(switch)
        }
    }

    let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
    let mut view = RefStore::new();
    assert!(view.receive(&server.action("server:component_catalog", None).await));
    let initial = named_action(&server, &view, "product-updates").await;
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(initial, &limits).unwrap();
    let mut desktop = DesktopView::from_frame(&frame, &limits).unwrap();
    let (reference, first) = switch(desktop.root()).unwrap().switch_action().unwrap();
    assert_eq!(reference, "server:product_updates");
    assert_eq!(first.value, "true");
    assert!(foundation_ui_runtime::state::verify_state(&server.ctx, &first.state).is_ok());
    let reply = change_setting(&server, first.clone()).await;
    let frame = OwnedFrame::new(reply, &limits).unwrap();
    desktop.apply_frame(&frame, &limits).unwrap();
    let (reference, second) = switch(desktop.root()).unwrap().switch_action().unwrap();
    assert_eq!(reference, "server:product_updates");
    assert_eq!(second.node_id, first.node_id);
    assert_eq!(second.value, "false");
    assert!(
        second.state == first.state,
        "A named update must retain signed state"
    );
    let reply = change_setting(&server, second).await;
    let frame = OwnedFrame::new(reply, &limits).unwrap();
    desktop.apply_frame(&frame, &limits).unwrap();
    assert_eq!(
        switch(desktop.root())
            .unwrap()
            .switch_action()
            .unwrap()
            .1
            .value,
        "true"
    );
}

#[valtron_test]
async fn signed_order_submission_keeps_both_fields_and_accepts_one_quantity() {
    let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
    for platform in [Platform::Desktop, Platform::Ios, Platform::Android] {
        let caps = ClientCaps::native_current(platform);
        let connection = Connection::stateless(caps, MountSurface::Native, 7);
        let mut view = RefStore::new();
        let catalog = server
            .dispatch(&connection, "server:component_catalog", None)
            .await;
        assert!(view.receive(&catalog));
        let open = named_action_at(&server, &connection, &view, "quantity-correction").await;
        assert!(view.receive(&open));
        let original_name = named(&view, "customer-name");
        let original_quantity = named(&view, "order-quantity");
        let mut quantity = signed_field_input(&open, &view, "order-quantity");
        quantity.event_name = "submit".into();
        for (draft, count) in [("2200", 0), ("2x", 0), ("1,250", 1), ("1320", 1)] {
            quantity.value = draft.into();
            let reply = server
                .dispatch_request(
                    &connection,
                    signed_action("server:submit_order", quantity.clone()),
                )
                .await;
            assert!(view.receive(&reply));
            assert_eq!(
                named(&view, "accepted-order-count")["text"],
                format!("Accepted orders: {count}")
            );
            assert_eq!(named(&view, "customer-name"), original_name);
            assert_eq!(named(&view, "order-quantity"), original_quantity);
        }
        assert_eq!(
            named(&view, "order-receipt")["text"],
            "Order quantity: 1250"
        );
    }
}

fn error_code(reply: &[u8]) -> ErrorCode {
    read_frame(reply, &WireLimits::default())
        .unwrap()
        .kind_as_frame_message()
        .unwrap()
        .messages()
        .unwrap()
        .get(0)
        .control()
        .unwrap()
        .error()
        .unwrap()
        .code()
}

#[valtron_test]
async fn accepts_catalog_boot_and_rejects_missing_or_invalid_document_tokens() {
    let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
    let missing = server.action("server:open_language", None).await;
    assert_eq!(error_code(&missing), ErrorCode::InvalidInput);
    let invalid = server
        .action("server:open_language", Some((1, "invalid:focused-command")))
        .await;
    assert_eq!(error_code(&invalid), ErrorCode::InvalidInput);
    let view = server.catalog().await;
    server.expect_open(&view).await;
}

#[valtron_test]
async fn a_limited_server_expires_the_old_document_without_using_the_new_one() {
    let config = SessionConfig::default().capacity(NonZeroUsize::MIN);
    let server = SessionServer::new(foundation_core::env::host(), config);
    let first = server.catalog().await;
    let second = server.catalog().await;
    let expired = server
        .action("server:open_language", Some((first.0, &first.1)))
        .await;
    assert_eq!(error_code(&expired), ErrorCode::StateExpired);
    server.expect_open(&second).await;
}

struct SessionClock {
    start: Instant,
    seconds: AtomicU64,
}

impl Clock for SessionClock {
    fn now(&self) -> Instant {
        self.start + self.elapsed()
    }

    fn elapsed(&self) -> Duration {
        Duration::from_secs(self.seconds.load(Ordering::Relaxed))
    }

    fn wall_now(&self) -> SystemTime {
        SystemTime::UNIX_EPOCH + self.elapsed()
    }
}

#[valtron_test]
async fn idle_document_tokens_expire_on_the_injected_clock() {
    let ctx = foundation_core::env::host();
    let clock = Arc::new(SessionClock {
        start: ctx.clock().now(),
        seconds: AtomicU64::default(),
    });
    let ctx = ctx.with_clock(clock.clone());
    let server = SessionServer::new(
        ctx,
        SessionConfig::default().idle_timeout(Duration::from_secs(30)),
    );
    let first = server.catalog().await;
    clock.seconds.store(30, Ordering::Relaxed);
    let expired = server
        .action("server:open_language", Some((first.0, &first.1)))
        .await;
    assert_eq!(error_code(&expired), ErrorCode::StateExpired);
    let second = server.catalog().await;
    server.expect_open(&second).await;
}

#[valtron_test]
async fn a_token_collision_never_evicts_the_existing_document() {
    let server = SessionServer::new(
        foundation_core::env::host(),
        SessionConfig::default().capacity(NonZeroUsize::MIN),
    );
    let same_sources = || {
        Env::effects(
            Arc::new(SeededEntropy::new(7)),
            Arc::new(CounterSource::new(1)),
        )
    };
    server.ctx.store(same_sources());
    let first = server.catalog().await;
    server.ctx.store(same_sources());
    let collision = server.action("server:component_catalog", None).await;
    assert_eq!(error_code(&collision), ErrorCode::InvalidInput);
    server.expect_open(&first).await;
}

#[valtron_test]
async fn catalog_panel_availability_follows_the_receiving_client() {
    use foundation_ui_wire::vocab::VOCABULARY_VERSION;

    let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
    for (surface, platform, version, slider_available, drawing_available) in [
        (
            MountSurface::Web,
            Platform::Web,
            VOCABULARY_VERSION,
            true,
            true,
        ),
        (MountSurface::Web, Platform::Web, 16, false, false),
        (
            MountSurface::Native,
            Platform::Desktop,
            VOCABULARY_VERSION,
            true,
            true,
        ),
        (MountSurface::Native, Platform::Desktop, 16, false, false),
    ] {
        let caps = ClientCaps {
            vocabulary_version: version,
            ..ClientCaps::native_current(platform)
        };
        let connection = Connection::stateless(caps, surface, 7);
        let reply = server
            .dispatch(&connection, "server:component_catalog", None)
            .await;
        let mut view = RefStore::new();
        assert!(view.receive(&reply));
        let snapshot: serde_json::Value = serde_json::from_str(&view.snapshot_json()).unwrap();
        let nodes = snapshot["nodes"].as_array().unwrap();
        let menu = nodes
            .iter()
            .find(|node| node["props"]["ID"] == "Menu")
            .unwrap();
        assert_eq!(menu["actions"]["TAP"], "server:select_explorer_panel");
        for (panel, available) in [("Slider", slider_available), ("Icon", drawing_available)] {
            let control = nodes.iter().find(|node| node["props"]["ID"] == panel);
            let notice_id = format!("gallery-client-notice-{panel}");
            let notice = nodes.iter().find(|node| node["props"]["ID"] == notice_id);
            if available {
                let control = control.unwrap_or_else(|| panic!("{panel} on {surface:?} {version}"));
                assert_eq!(control["actions"]["TAP"], "server:select_explorer_panel");
                assert!(notice.is_none(), "{panel} on {surface:?} {version}");
            } else {
                let notice = notice.unwrap_or_else(|| panic!("{panel} on {surface:?} {version}"));
                assert_eq!(notice["text"], "Update this client to try this component.");
                assert!(control.is_none(), "{panel} on {surface:?} {version}");
            }
        }
        if slider_available {
            assert!(
                nodes.iter().any(|node| {
                    node["props"]["ID"] == "gallery-slider-logarithmic"
                        && node["props"]["RANGE_MAX"] == "400"
                        && node["props"]["RANGE_MIN"] == "25"
                        && node["props"]["RANGE_STEP"] == "5"
                        && node["props"]["SLIDER_SCALE"] == "logarithmic"
                }),
                "Slider range on {surface:?} {version}"
            );
        }
    }
}

#[valtron_test]
async fn android_core_hello_enables_direction_in_server_action_frames() {
    let ctx = foundation_core::env::host();
    let core =
        NativeCore::builder(NativePlatform::Android, ctx.clone(), ActionRegistry::new()).build();
    let server = SessionServer::new(ctx, SessionConfig::default());
    let older = ClientCaps {
        vocabulary_version: 13,
        ..ClientCaps::native_current(Platform::Android)
    };
    for (hello, has_metadata) in [(core.hello(), true), (client_hello(&older), false)] {
        let hello = read_frame(&hello, &WireLimits::default()).unwrap();
        let connection = Connection::from_verified_hello(hello, 7).unwrap().unwrap();
        assert_eq!(connection.caps().platform, Platform::Android);
        let mut view = RefStore::new();
        assert!(view.receive(
            &server
                .dispatch(&connection, "server:component_catalog", None)
                .await
        ));
        assert_eq!(
            named(&view, "Menu")["actions"]["TAP"],
            "server:select_explorer_panel"
        );
        let state: serde_json::Value = serde_json::from_str(&view.snapshot_json()).unwrap();
        let nodes = state["nodes"].as_array().unwrap();
        if has_metadata {
            assert_eq!(
                named(&view, "Combobox")["actions"]["TAP"],
                "server:select_explorer_panel"
            );
            assert!(nodes
                .iter()
                .all(|node| node["props"]["ID"] != "gallery-client-notice-Combobox"));
        } else {
            assert_eq!(
                named(&view, "gallery-checkbox-client-notice")["text"],
                "Update this client to try Checkbox."
            );
            assert_eq!(
                named(&view, "gallery-client-notice-Combobox")["text"],
                "Update this client to try this component."
            );
            assert!(nodes.iter().all(|node| node["props"]["ID"] != "Combobox"));
        }
        let detail = named_action_at(&server, &connection, &view, "Menu").await;
        assert!(view.receive(&detail));
        assert_eq!(named(&view, "panel-title")["text"], "Menu");
        let open = signed_panel_tap(&server, &connection, &detail, &view, "menu-open").await;
        assert!(view.receive(&open));
        let result = signed_panel_tap(&server, &connection, &open, &view, "menu-search").await;
        assert!(view.receive(&result));
        assert_eq!(named(&view, "menu-result")["text"], "Search opened");
        let back = named_action_at(&server, &connection, &view, "panel-back").await;
        assert!(view.receive(&back));
        for (control, action) in [
            ("focused-command", "server:open_language"),
            ("language-ar", "server:change_language"),
        ] {
            let button = named(&view, control);
            let id = u32::try_from(button["id"].as_u64().unwrap()).unwrap();
            let value = button["props"]["VALUE"].as_str().unwrap();
            assert!(view.receive(
                &server
                    .dispatch(&connection, action, Some((id, value)))
                    .await
            ));
        }
        let root = named(&view, "language-case");
        assert_eq!(root["props"]["LANG"].as_str(), has_metadata.then_some("ar"));
        assert_eq!(root["props"]["DIR"].as_str(), has_metadata.then_some("rtl"));
        assert_eq!(named(&view, "file-command")["text"], "ملف");
        assert_eq!(named(&view, "private-file-name")["text"], "File");
    }
}

async fn signed_panel_tap(
    server: &SessionServer,
    connection: &Connection,
    frame: &[u8],
    view: &RefStore,
    name: &str,
) -> Vec<u8> {
    let control = named(view, name);
    let reference = control["actions"]["TAP"].as_str().unwrap();
    let mut event = signed_field_input(frame, view, name);
    event.event_name = "tap".into();
    event.value = control["props"]["VALUE"].as_str().unwrap().into();
    server
        .dispatch_request(connection, signed_action(reference, event))
        .await
}

async fn named_action(server: &SessionServer, view: &RefStore, name: &str) -> Vec<u8> {
    let caps = ClientCaps::native_current(Platform::Desktop);
    let connection = Connection::stateless(caps, MountSurface::Native, 7);
    named_action_at(server, &connection, view, name).await
}

async fn named_action_at(
    server: &SessionServer,
    connection: &Connection,
    view: &RefStore,
    name: &str,
) -> Vec<u8> {
    let control = named(view, name);
    let id = u32::try_from(control["id"].as_u64().unwrap()).unwrap();
    server
        .dispatch(
            connection,
            control["actions"]["TAP"].as_str().unwrap(),
            Some((id, control["props"]["VALUE"].as_str().unwrap())),
        )
        .await
}

async fn open_concurrent_case(server: &SessionServer) -> RefStore {
    let mut view = RefStore::new();
    assert!(view.receive(&server.action("server:component_catalog", None).await));
    let opened = named_action(server, &view, "concurrent-list").await;
    assert!(view.receive(&opened));
    view
}

#[valtron_test]
async fn native_server_updates_keep_the_file_list_and_document_scope() {
    let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
    for files_first in [false, true] {
        let mut active = open_concurrent_case(&server).await;
        let independent = open_concurrent_case(&server).await;
        let original_command = named(&active, "file-command");
        let original_locale = named(&active, "language-fr");
        let independent_locale = named(&independent, "language-fr");
        let id = u32::try_from(original_locale["id"].as_u64().unwrap()).unwrap();
        let wrong_document = server
            .action(
                "server:change_language",
                Some((id, independent_locale["props"]["VALUE"].as_str().unwrap())),
            )
            .await;
        assert_eq!(error_code(&wrong_document), ErrorCode::InvalidInput);

        let language = named_action(&server, &active, "language-fr").await;
        let files = named_action(&server, &active, "refresh-file-list").await;
        if files_first {
            assert!(active.receive(&files));
            assert_eq!(named(&active, "file-command")["text"], "File");
            assert_eq!(named(&active, "next-file")["text"], "Archive");
            assert!(active.receive(&language));
        } else {
            assert!(active.receive(&language));
            assert_eq!(named(&active, "file-command")["text"], "Fichier");
            assert_eq!(named(&active, "next-file")["text"], "Notes");
            assert!(active.receive(&files));
        }
        let command = named(&active, "file-command");
        assert_eq!(command["id"], original_command["id"]);
        assert_eq!(command["text"], "Fichier");
        assert_eq!(named(&active, "next-file")["text"], "Archive");
        assert_eq!(named(&active, "private-file-name")["text"], "File");

        let catalog = named_action(&server, &active, "show-catalog").await;
        assert!(active.receive(&catalog));
        let stale = server
            .action(
                "server:change_language",
                Some((id, original_locale["props"]["VALUE"].as_str().unwrap())),
            )
            .await;
        assert_eq!(error_code(&stale), ErrorCode::InvalidInput);
        assert_eq!(named(&independent, "file-command")["text"], "File");
        assert_eq!(named(&independent, "next-file")["text"], "Notes");
    }
}

// WHY: Every Story card must open its own signed workflow on a server document.
// WHAT: Open all 28 actions and return to the same catalog section after each case.
#[valtron_test]
async fn server_stories_open_all_twenty_eight_signed_case_routes() {
    use super::story_catalog::{
        expect_card_inventory, expect_story_return, visible_cards, CASE_GROUPS,
    };

    let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
    let mut view = RefStore::new();
    assert!(view.receive(&server.action("server:component_catalog", None).await));
    let stories = named_action(&server, &view, "catalog-stories").await;
    assert!(view.receive(&stories));
    expect_card_inventory(&view);

    for (_, cases) in CASE_GROUPS {
        for case in cases {
            let opened = named_action(&server, &view, case).await;
            assert!(view.receive(&opened), "Open {case}");
            assert!(
                visible_cards(&view).is_empty(),
                "Leave the catalog for {case}"
            );
            expect_story_return(&view, case);
            let restored = named_action(&server, &view, "show-catalog").await;
            assert!(view.receive(&restored), "Return from {case}");
            assert_eq!(named(&view, "catalog-stories")["props"]["CHECKED"], "true");
            assert!(visible_cards(&view).contains(*case), "Return to {case}");
        }
    }
}

#[valtron_test]
async fn server_registers_the_same_component_cards_and_opens_a_forms_panel() {
    let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
    let mut view = RefStore::new();
    assert!(view.receive(&server.action("server:component_catalog", None).await));
    let keys = super::catalog::active_component_cards(&view);
    let actual = keys
        .iter()
        .map(String::as_str)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(actual.len(), keys.len());
    let expected = component_explorer::REFERENCE_PANELS
        .into_iter()
        .filter(|key| *key != "Welcome")
        .collect();
    assert_eq!(actual, expected);

    let reply = named_action(&server, &view, "InputGroup").await;
    assert!(view.receive(&reply));
    assert_eq!(named(&view, "panel-title")["text"], "InputGroup");
    let reply = named_action(&server, &view, "panel-back").await;
    assert!(view.receive(&reply));
    assert_eq!(named(&view, "gallery-card-InputGroup")["kind"], "STACK");
}

// WHY: A signed catalog must expose the same public samples as the Local catalog.
// WHAT: Open each of the 28 Collections, Dialogs, and Messages sample details.
#[valtron_test]
async fn server_collection_interrupt_and_message_panels_open_all_twenty_eight_details() {
    let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
    let mut view = RefStore::new();
    assert!(view.receive(&server.action("server:component_catalog", None).await));
    for (key, sample) in super::panels::OWNED_DETAILS {
        let opened = named_action(&server, &view, key).await;
        assert!(view.receive(&opened), "Open {key}");
        named(&view, sample);
        let restored = named_action(&server, &view, "panel-back").await;
        assert!(view.receive(&restored), "Return from {key}");
        named(&view, &format!("gallery-card-{key}"));
    }
}

// The Info example has no command. Loading changes only its visual content.
#[valtron_test]
async fn signed_info_icon_restores_after_loading() {
    let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
    let mut view = RefStore::new();
    assert!(view.receive(&server.action("server:component_catalog", None).await));
    let mut frame = named_action(&server, &view, "Button").await;
    assert!(view.receive(&frame));
    let connection = Connection::stateless(
        ClientCaps::native_current(Platform::Desktop),
        MountSurface::Native,
        7,
    );
    for (step, loading) in [false, true, false].into_iter().enumerate() {
        if step > 0 {
            let menu = named(&view, "button-options");
            let menu_action = menu["actions"]["TAP"]
                .as_str()
                .expect("Options menu accepts a tap");
            let mut menu_event = signed_field_input(&frame, &view, "button-options");
            menu_event.event_name = "tap".into();
            menu_event.value = menu["props"]["VALUE"].as_str().unwrap().into();
            frame = server
                .dispatch_request(&connection, signed_action(menu_action, menu_event))
                .await;
            assert!(view.receive(&frame));

            let option = named(&view, "button-option-loading");
            let action = option["actions"]["TAP"]
                .as_str()
                .expect("Loading accepts a tap");
            assert_eq!(action, "server:activate_explorer_button");
            let mut event = signed_field_input(&frame, &view, "button-option-loading");
            event.event_name = "tap".into();
            event.value = option["props"]["VALUE"].as_str().unwrap().into();
            frame = server
                .dispatch_request(&connection, signed_action(action, event))
                .await;
            assert!(view.receive(&frame));
        }
        let info = named(&view, "icon-button-secondary");
        assert_eq!(info["kind"], "BUTTON");
        assert_eq!(info["props"]["ENABLED"], "true");
        assert_eq!(info["props"]["A11Y_LABEL"], "Info");
        assert!(info["actions"]["TAP"].is_null(), "Info has no command");
        let snapshot: serde_json::Value = serde_json::from_str(&view.snapshot_json()).unwrap();
        let nodes = snapshot["nodes"].as_array().unwrap();
        let count = |name: &str| {
            nodes
                .iter()
                .filter(|node| node["props"]["ID"] == name)
                .count()
        };
        assert_eq!(count("icon-button-secondary-glyph"), usize::from(!loading));
        assert_eq!(count("icon-button-secondary-busy"), usize::from(loading));
    }
}

mod checkbox;
mod wave_a1_messages_overlays;
mod wave_a2_feedback;
mod wave_b1_forms;
mod wave_b2_forms;
mod wave_c1_navigation;
mod wave_c2_navigation;
