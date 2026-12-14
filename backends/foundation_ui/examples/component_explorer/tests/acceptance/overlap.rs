//! Exercise the real language change while a server publishes a file list update.

use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
};

use component_explorer::{language, server};
use foundation_context::{timer, Ctx};
use foundation_core::valtron::{block_on_future_scoped, Pipe, PipeReceiver, PipeSender};
use foundation_ui_http::{
    ActionRegistryRouteHandler, FrameBody, Html, MediaHtmlRoute, Response, ViewError, ViewRequest,
};
use foundation_ui_native::infrastructure::testing::{
    ServerStub, SimpleHeader, SimpleHeaders, SimpleMethod, SimpleResponse, Status, TypedResponse,
};
use foundation_ui_runtime::dispatch::{Connection, Dispatcher};
use foundation_ui_wire::{
    finish_frame, read_frame, writer::ClientCaps, ActionInputT, ActionRequestT, FrameKindT,
    FrameRequestT, FrameT, MountSurface, StreamFrameWriter, WireLimits, SCHEMA_VERSION,
};
use foundation_wasm_jsruntime::BROWSER_MODULES;

use super::browser::{assert_focused, command, read, wait_until_ready, with_browser, TIMEOUT};

const UPDATES: &str = "/test-file-updates";
const STREAM: u64 = 9;

struct ReplyGate {
    armed: AtomicBool,
    entered: PipeSender<()>,
    release: PipeReceiver<()>,
}

fn response(body: Vec<u8>, media_type: &str) -> TypedResponse {
    let headers = SimpleHeaders::from([(SimpleHeader::CONTENT_TYPE, vec![media_type.to_owned()])]);
    SimpleResponse::new(Status::OK, headers, Arc::from(body))
}

fn fixture_document(view: Html) -> Html {
    let view = foundation_ui_runtime::html! {
        <section>
            {view}
            <mount-stream protocol="frame" api={UPDATES} data-channel-id={STREAM.to_string()}
                          transport="sse" target="#application"></mount-stream>
        </section>
    };
    server::document(view)
}

fn install_routes(stub: &ServerStub, actions: ActionRegistryRouteHandler, gate: Arc<ReplyGate>) {
    let case = language::CASES
        .iter()
        .copied()
        .find(|case| case.name == "concurrent-list")
        .unwrap();
    stub.register_view(
        SimpleMethod::GET,
        "/language/concurrent-list",
        move |ctx: Ctx, request| async move {
            let route = MediaHtmlRoute::new(move |request: ViewRequest| async move {
                server::case_content(&request, case)
            })
            .with_document(fixture_document);
            let (status, headers, body) = route.respond(&ctx, request).await?.into_parts();
            let body = body.ok_or_else(|| ViewError::Render("Missing case document".into()))?;
            let mut output = Vec::new();
            body.write_body(&mut output)?;
            Ok::<_, ViewError>(SimpleResponse::new(status, headers, Arc::from(output)))
        },
        false,
    )
    .unwrap();
    stub.register_view(
        SimpleMethod::POST,
        "/action",
        move |ctx: Ctx, request| {
            let actions = actions.clone();
            let gate = Arc::clone(&gate);
            async move {
                let result = actions.respond(&ctx, request).await?;
                let Response::Frame(FrameBody::Stream(frame)) = result else {
                    return Err(ViewError::Render("Missing action frame".into()));
                };
                if gate.armed.swap(false, Ordering::AcqRel) {
                    gate.entered
                        .try_send(())
                        .map_err(|_| ViewError::Render("Cannot signal the held reply".into()))?;
                    wait(&ctx, &gate.release).await?;
                }
                let mut bytes = Vec::new();
                StreamFrameWriter::length_prefixed(&mut bytes)
                    .write_frame(&frame)
                    .map_err(ViewError::Write)?;
                Ok(response(bytes, "application/primal-frame"))
            }
        },
        false,
    )
    .unwrap();
    for (name, script) in BROWSER_MODULES {
        stub.register_response(
            SimpleMethod::GET,
            &format!("/assets/{name}"),
            response(script.as_bytes().to_vec(), "text/javascript"),
            false,
        )
        .unwrap();
    }
    stub.register_response(
        SimpleMethod::GET,
        "/assets/theme.css",
        response(server::browser_theme().into_bytes(), "text/css"),
        false,
    )
    .unwrap();
}

async fn wait(ctx: &Ctx, gate: &PipeReceiver<()>) -> Result<(), ViewError> {
    timer::with_timeout(gate.receive(), TIMEOUT, ctx)
        .await
        .map_err(|_| {
            ViewError::Render("Timed out waiting for the file update or action reply".into())
        })?
        .ok_or_else(|| ViewError::Render("The overlap gate closed".into()))
}

async fn publish_refresh(ctx: &Ctx, stub: &ServerStub, dispatcher: &Dispatcher, value: String) {
    let connection = Connection::stateless(ClientCaps::web_current(), MountSurface::Web, STREAM);
    let mut input = ActionInputT::default();
    input.value = Some(value);
    let mut action = ActionRequestT::default();
    action.action = Some("server:refresh_language_files".into());
    action.input = Some(Box::new(input));
    let mut request = FrameRequestT::default();
    request.action = Some(Box::new(action));
    let mut frame = FrameT::default();
    frame.schema_version = SCHEMA_VERSION;
    frame.stream_id = connection.stream_id();
    frame.sequence_id = 1;
    frame.kind = FrameKindT::FrameRequest(Box::new(request));
    let request = finish_frame(&frame).unwrap();
    let reply = dispatcher.dispatch(ctx, &connection, &request).await;
    let frame = read_frame(&reply, &WireLimits::default()).unwrap();
    let message = frame.kind_as_frame_message().unwrap().unpack();
    let updates = message.messages.unwrap();
    assert_eq!(updates.len(), 1);
    assert!(
        updates[0].operation.is_some(),
        "The refresh must produce a view update"
    );
    assert_eq!(stub.publish(updates).unwrap(), 1);
}

#[derive(Clone, Copy)]
enum ReplyOrder {
    LanguageFirst,
    FilesFirst,
}

fn verify_overlap(order: ReplyOrder) {
    let ctx = foundation_core::env::host();
    let _production = server::app(ctx.clone()).unwrap();
    let mut stub = ServerStub::start(ctx.clone(), Some((STREAM, UPDATES))).unwrap();
    let actions = ActionRegistryRouteHandler::new(component_explorer::registry::<true>().unwrap());
    let dispatcher = actions.dispatcher();
    let (entered_tx, entered) = Pipe::with_depth(1);
    let (release, release_rx) = Pipe::with_depth(1);
    let gate = Arc::new(ReplyGate {
        armed: AtomicBool::new(false),
        entered: entered_tx,
        release: release_rx,
    });
    install_routes(&stub, actions, Arc::clone(&gate));
    with_browser(ctx.clone(), stub.endpoint(), |_, page, endpoint| {
        page.goto(&format!("{endpoint}/language/concurrent-list"))
            .unwrap();
        wait_until_ready(page);
        block_on_future_scoped(stub.wait_for_subscription(TIMEOUT)).unwrap();
        command(page, "File");
        read(page, "next-file", "Notes");
        page.locator("#show-catalog").press("Tab").unwrap();
        assert_focused(page, "file-command");
        let value = page
            .locator("#refresh-file-list")
            .attribute("value")
            .unwrap()
            .unwrap();

        let (producer_ready, pending) = Pipe::with_depth(1);
        let (complete_file_read, resume_producer) = Pipe::with_depth(1);
        thread::scope(|scope| {
            let producer = scope.spawn(|| {
                block_on_future_scoped(async {
                    producer_ready.try_send(()).unwrap();
                    wait(&ctx, &resume_producer).await.unwrap();
                    publish_refresh(&ctx, &stub, &dispatcher, value).await;
                });
            });
            block_on_future_scoped(wait(&ctx, &pending)).unwrap();
            if matches!(order, ReplyOrder::FilesFirst) {
                gate.armed.store(true, Ordering::Release);
            }
            // Keep keyboard focus on the user's command while French is selected.
            page.eval("document.getElementById('language-fr').click()")
                .unwrap();
            match order {
                ReplyOrder::LanguageFirst => {
                    command(page, "Fichier");
                    read(page, "next-file", "Notes");
                    assert_focused(page, "file-command");
                }
                ReplyOrder::FilesFirst => {
                    block_on_future_scoped(wait(&ctx, &entered)).unwrap();
                    command(page, "File");
                }
            }
            complete_file_read.try_send(()).unwrap();
            producer.join().unwrap();
            read(page, "next-file", "Archive");
            if matches!(order, ReplyOrder::FilesFirst) {
                command(page, "File");
                assert_focused(page, "file-command");
                release.try_send(()).unwrap();
            }
            command(page, "Fichier");
            read(page, "next-file", "Archive");
            read(page, "private-file-name", "File");
            assert_focused(page, "file-command");
        });
    });
    block_on_future_scoped(stub.shutdown()).unwrap();
}

#[test]
#[ignore = "Requires an installed Chromium browser"]
fn pending_file_refresh_arrives_after_the_new_language() {
    verify_overlap(ReplyOrder::LanguageFirst);
}

#[test]
#[ignore = "Requires an installed Chromium browser"]
fn pending_language_reply_arrives_after_the_file_refresh() {
    verify_overlap(ReplyOrder::FilesFirst);
}
