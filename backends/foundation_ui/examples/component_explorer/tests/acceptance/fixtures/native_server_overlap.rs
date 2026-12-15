//! Run the server overlap fixture for one ordinary native client.

use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

use component_explorer::{language, server};
use foundation_context::{timer, Ctx};
use foundation_core::valtron::{Pipe, PipeReceiver, PipeSender, TryRecvError};
use foundation_errstacks::ErrorTrace;
use foundation_ui_http::{
    http::SimpleIncomingRequest, ActionRegistryRouteHandler, FrameBody, Html, MediaHtmlRoute,
    Response, ViewError, ViewRequest,
};
use foundation_ui_native::infrastructure::testing::{
    ServerStub, SimpleHeader, SimpleHeaders, SimpleMethod, SimpleResponse, Status, TypedResponse,
};
use foundation_ui_runtime::{
    action::{ActionError, ActionResult, Context, Interaction, Origin},
    dispatch::{Connection, Dispatcher},
    view::{full_view_with_mount, RenderPlatform},
};
use foundation_ui_wire::{
    finish_frame, read_frame, reference::RefStore, writer::ClientCaps, ActionInputT,
    ActionRequestT, ErrorCode, FrameKindT, FrameRequestT, FrameT, MountSurface, Platform,
    StreamFrameWriter, WireLimits, SCHEMA_VERSION,
};
use serde_json::Value;

const STREAM: u64 = 9;
const UPDATES: &str = "/probe/file-feed";
const TIMEOUT: Duration = Duration::from_secs(30);

#[must_use]
pub fn overlap_executor_threads() -> usize {
    // Valtron assigns half of this count to task workers. Keep workers
    // available for probe traffic while two Windows reads block.
    foundation_core::valtron::multi::get_allocatable_thread_count().max(8)
}

struct ReplyGate {
    armed: AtomicBool,
    entered: PipeSender<()>,
    release: PipeReceiver<()>,
}

struct RefreshAction {
    node: u32,
    value: String,
}

struct DesktopCase {
    rendered: Arc<AtomicBool>,
    case: language::LanguageCase,
}

#[expect(
    clippy::unused_async_trait_impl,
    reason = "The initial action queues the frame immediately"
)]
impl RenderPlatform for DesktopCase {
    type State = ();
    type Input = String;
    const NAME: &'static str = "native_overlap_case";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let fail = |error: ViewError| {
            ErrorTrace::new(ActionError::new(ErrorCode::ActionFailed, error.to_string()))
        };
        let scope = ctx.inner().fork();
        scope.store(ClientCaps::native_current(Platform::Desktop));
        let request = SimpleIncomingRequest::builder()
            .with_parsed_url("/language/concurrent-list")
            .build()
            .map_err(|error| fail(render_error(error)))?;
        let request = ViewRequest::new(&scope, request).map_err(fail)?;
        let render = request.render_context();
        let view = with_stream(server::case_content(&request, self.case).map_err(fail)?);
        let mount = full_view_with_mount(&render, ctx.receiver(), &view, None::<&()>)?
            .ok_or_else(|| fail(render_error("Missing desktop case mount")))?;
        server::capture_native_mount(render.inner(), mount).map_err(fail)?;
        self.rendered.store(true, Ordering::Release);
        Ok(())
    }
}

fn with_stream(view: Html) -> Html {
    foundation_ui_runtime::html! {
        <Stack id="overlap-fixture">
            {view}
            <mount-stream protocol="frame" api={UPDATES} data-channel-id={STREAM.to_string()}
                          transport="sse" data-connection-shared="false"></mount-stream>
        </Stack>
    }
}

fn render_error(message: impl std::fmt::Display) -> ViewError {
    ViewError::Render(message.to_string())
}

fn ok() -> TypedResponse {
    let headers = SimpleHeaders::from([(SimpleHeader::CONTENT_TYPE, vec!["text/plain".into()])]);
    SimpleResponse::new(Status::OK, headers, Arc::from(&b"ok\n"[..]))
}

fn refresh_action(bytes: &[u8]) -> Result<RefreshAction, ViewError> {
    let mut store = RefStore::new();
    if !store.receive(bytes) {
        return Err(render_error("Expected an initial native frame"));
    }
    let snapshot: Value = serde_json::from_str(&store.snapshot_json()).map_err(render_error)?;
    let node = snapshot["nodes"]
        .as_array()
        .and_then(|nodes| {
            nodes
                .iter()
                .find(|node| node["props"]["ID"] == "refresh-file-list")
        })
        .ok_or_else(|| render_error("Missing file refresh control"))?;
    let id = node["id"]
        .as_u64()
        .ok_or_else(|| render_error("Missing node identity"))?;
    let value = node["props"]["VALUE"]
        .as_str()
        .ok_or_else(|| render_error("Missing file refresh action value"))?;
    Ok(RefreshAction {
        node: u32::try_from(id).map_err(render_error)?,
        value: value.into(),
    })
}

fn remember_refresh(refresh: &Mutex<Option<RefreshAction>>, bytes: &[u8]) -> Result<(), ViewError> {
    let action = refresh_action(bytes)?;
    let mut active = refresh.lock().map_err(render_error)?;
    if active.is_some() {
        return Err(render_error("Use a single native client for each probe"));
    }
    *active = Some(action);
    Ok(())
}

async fn publish_files(
    ctx: &Ctx,
    stub: &ServerStub,
    dispatcher: &Dispatcher,
    platform: Platform,
    input: RefreshAction,
) -> Result<(), ViewError> {
    stub.wait_for_subscription(TIMEOUT)
        .await
        .map_err(render_error)?;
    let caps = ClientCaps::native_current(platform);
    let connection = Connection::stateless(caps, MountSurface::Native, STREAM);
    let mut event = ActionInputT::default();
    event.event_name = Some(String::new());
    event.value = Some(input.value);
    let mut action = ActionRequestT::default();
    action.action = Some("server:refresh_language_files".into());
    action.node_id = input.node;
    action.input = Some(Box::new(event));
    let mut request = FrameRequestT::default();
    request.action = Some(Box::new(action));
    let mut frame = FrameT::default();
    frame.schema_version = SCHEMA_VERSION;
    frame.stream_id = connection.stream_id();
    frame.sequence_id = 1;
    frame.kind = FrameKindT::FrameRequest(Box::new(request));
    let request = finish_frame(&frame).map_err(render_error)?;
    let reply = dispatcher.dispatch(ctx, &connection, &request).await;
    let frame = read_frame(&reply, &WireLimits::default()).map_err(render_error)?;
    let messages = frame
        .kind_as_frame_message()
        .and_then(|frame| frame.unpack().messages)
        .ok_or_else(|| render_error("Missing file refresh frame"))?;
    if messages.is_empty() || messages.iter().any(|message| message.operation.is_none()) {
        return Err(render_error("Expected view updates from the file action"));
    }
    let sequence = stub.publish(messages).map_err(render_error)?;
    println!("File update published on sequence {sequence}");
    Ok(())
}

async fn wait_for(ctx: &Ctx, signal: &PipeReceiver<()>, name: &str) -> Result<(), ViewError> {
    timer::with_timeout(signal.receive(), TIMEOUT, ctx)
        .await
        .map_err(|_| render_error(format!("Timed out waiting for {name}")))?
        .ok_or_else(|| render_error(format!("Closed while waiting for {name}")))
}

fn register_case_route(
    stub: &ServerStub,
    case: language::LanguageCase,
    refresh: Arc<Mutex<Option<RefreshAction>>>,
) {
    stub.register_view(
        SimpleMethod::GET,
        "/language/concurrent-list",
        move |ctx: Ctx, request| {
            let refresh = Arc::clone(&refresh);
            async move {
                let route = MediaHtmlRoute::new(move |request: ViewRequest| async move {
                    server::case_content(&request, case).map(with_stream)
                })
                .with_mounted_view(server::capture_native_mount);
                let (status, headers, body) = route.respond(&ctx, request).await?.into_parts();
                let mut bytes = Vec::new();
                body.ok_or_else(|| render_error("Missing native case response"))?
                    .write_body(&mut bytes)?;
                remember_refresh(&refresh, &bytes)?;
                Ok::<_, ViewError>(SimpleResponse::new(status, headers, Arc::from(bytes)))
            }
        },
        false,
    )
    .unwrap();
}

fn register_action_route(
    stub: &ServerStub,
    action_route: ActionRegistryRouteHandler,
    gate: Arc<ReplyGate>,
    refresh: Arc<Mutex<Option<RefreshAction>>>,
    desktop_rendered: Arc<AtomicBool>,
) {
    stub.register_view(
        SimpleMethod::POST,
        "/action",
        move |ctx, request| {
            let action_route = action_route.clone();
            let gate = Arc::clone(&gate);
            let refresh = Arc::clone(&refresh);
            let desktop_rendered = Arc::clone(&desktop_rendered);
            async move {
                let result = action_route.respond(&ctx, request).await?;
                let Response::Frame(FrameBody::Stream(frame)) = result else {
                    return Err(render_error("Missing action response frame"));
                };
                if desktop_rendered.swap(false, Ordering::AcqRel) {
                    remember_refresh(&refresh, frame.as_bytes())?;
                }
                if gate.armed.swap(false, Ordering::AcqRel) {
                    gate.entered.try_send(()).map_err(render_error)?;
                    println!("Rendered language reply is held");
                    wait_for(&ctx, &gate.release, "language release").await?;
                    println!("Language reply released");
                }
                let mut bytes = Vec::new();
                StreamFrameWriter::length_prefixed(&mut bytes)
                    .write_frame(&frame)
                    .map_err(ViewError::Write)?;
                let headers = SimpleHeaders::from([(
                    SimpleHeader::CONTENT_TYPE,
                    vec!["application/primal-frame".into()],
                )]);
                Ok::<_, ViewError>(SimpleResponse::new(Status::OK, headers, Arc::from(bytes)))
            }
        },
        false,
    )
    .unwrap();
}

fn register_stop_route(stub: &ServerStub) -> PipeReceiver<()> {
    let (stopped, stop) = Pipe::with_depth(1);
    stub.register_view(
        SimpleMethod::POST,
        "/probe/stop",
        move |_, _| {
            let result = stopped.try_send(()).map_err(render_error);
            async move { result.map(|()| ok()) }
        },
        false,
    )
    .unwrap();
    stop
}

/// Start an isolated fixture. Wait for its stop signal or shut down the stub.
pub fn start(ctx: &Ctx, platform: Platform) -> (Arc<ServerStub>, PipeReceiver<()>) {
    let _production = server::app(ctx.clone()).unwrap();
    let stub = Arc::new(ServerStub::start(ctx.clone(), Some((STREAM, UPDATES))).unwrap());
    let refresh = Arc::new(Mutex::new(None));
    let case = language::CASES
        .iter()
        .copied()
        .find(|case| case.name == "concurrent-list")
        .unwrap();
    let desktop_rendered = Arc::new(AtomicBool::new(false));
    let mut actions = component_explorer::registry::<true>().unwrap();
    if platform == Platform::Desktop {
        actions
            .register(DesktopCase {
                rendered: Arc::clone(&desktop_rendered),
                case,
            })
            .unwrap();
    }
    let action_route = ActionRegistryRouteHandler::new(actions);
    let dispatcher = action_route.dispatcher();
    register_case_route(&stub, case, Arc::clone(&refresh));
    let (entered, entered_reply) = Pipe::with_depth(1);
    let (release_reply, release) = Pipe::with_depth(1);
    let gate = Arc::new(ReplyGate {
        armed: AtomicBool::new(false),
        entered,
        release,
    });
    register_action_route(
        &stub,
        action_route,
        Arc::clone(&gate),
        Arc::clone(&refresh),
        desktop_rendered,
    );
    stub.register_view(
        SimpleMethod::POST,
        "/probe/hold-language",
        move |_, _| {
            gate.armed.store(true, Ordering::Release);
            async { Ok::<_, ViewError>(ok()) }
        },
        false,
    )
    .unwrap();
    stub.register_view(
        SimpleMethod::GET,
        "/probe/language-held",
        move |_, _| {
            let response = match entered_reply.try_recv() {
                Ok(()) => Ok(ok()),
                // Keep the control request free while the action renders.
                Err(TryRecvError::Empty) => Ok(SimpleResponse::new(
                    Status::Accepted,
                    SimpleHeaders::new(),
                    Arc::from(&b""[..]),
                )),
                Err(error) => Err(render_error(error)),
            };
            async move { response }
        },
        false,
    )
    .unwrap();
    stub.register_view(
        SimpleMethod::POST,
        "/probe/release-language",
        move |_, _| {
            let result = release_reply.try_send(()).map_err(render_error);
            async move { result.map(|()| ok()) }
        },
        false,
    )
    .unwrap();
    let service = Arc::downgrade(&stub);
    stub.register_view(
        SimpleMethod::POST,
        "/probe/publish-files",
        move |ctx, _| {
            let service = service.clone();
            let dispatcher = dispatcher.clone();
            let input = refresh.lock().map_err(render_error).and_then(|mut action| {
                action
                    .take()
                    .ok_or_else(|| render_error("Open the native case before publishing files"))
            });
            async move {
                let service = service
                    .upgrade()
                    .ok_or_else(|| render_error("The fixture stopped"))?;
                publish_files(&ctx, &service, &dispatcher, platform, input?).await?;
                Ok::<_, ViewError>(ok())
            }
        },
        false,
    )
    .unwrap();
    let stop = register_stop_route(&stub);
    (stub, stop)
}
