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
use foundation_ui_native::{NativeCore, NativePlatform};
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
        let mut envelope = FrameRequestT::default();
        envelope.action = Some(Box::new(message));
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

async fn named_action(server: &SessionServer, view: &RefStore, name: &str) -> Vec<u8> {
    let control = named(view, name);
    let id = u32::try_from(control["id"].as_u64().unwrap()).unwrap();
    server
        .action(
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
