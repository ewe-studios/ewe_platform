use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use foundation_i18n::{MessageKey, RenderLanguage, Resolver};
use foundation_netio::shared::http::{HttpRequestReader, IncomingRequestParts};
use foundation_ui_http::{
    http, replace_named_children, DocumentIsolation, Html, MediaHtmlRoute, ViewError, ViewRequest,
};
use foundation_ui_runtime::{
    action::{ActionResult, Context, Interaction},
    html,
    network::client_hello,
    view::{index_content, render_index, MountedView, RenderPlatform},
};
use foundation_ui_wire::{
    read_frame, writer::ClientCaps, MorphAction, PlacementKind, Platform, PropId, SelectorKind,
    WebOperationT, WireLimits,
};
use futures_lite::future::block_on;
use std::{
    borrow::Cow,
    fmt::Write as _,
    io::{Cursor, Read},
    net::{TcpListener, TcpStream},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

struct Home;

impl RenderPlatform for Home {
    type State = ();
    type Input = String;
    const NAME: &'static str = "home";

    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        index_content(ctx, html! { <Text>Common content</Text> }).await
    }

    async fn desktop(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        index_content(ctx, html! { <Text>Desktop content</Text> }).await
    }
}

struct ResultBytes {
    head: String,
    body: Vec<u8>,
}

fn tag(name: &'static str, attrs: &[(&'static str, &'static str)], children: Vec<Html>) -> Html {
    Html {
        tag: Some(name.into()),
        attributes: attrs
            .iter()
            .map(|&(key, value)| (key.into(), value.into()))
            .collect(),
        children,
        ..Html::new()
    }
}

fn document(view: Html) -> Html {
    tag(
        "html",
        &[("lang", "en-GB")],
        vec![
            tag(
                "head",
                &[],
                vec![
                    tag("title", &[], vec![Html::text("Home & office")]),
                    tag(
                        "link",
                        &[("rel", "stylesheet"), ("href", "/app/main.css?x=1&y=2")],
                        Vec::new(),
                    ),
                ],
            ),
            tag(
                "body",
                &[],
                vec![
                    tag("main", &[("id", "root-view")], vec![view]),
                    tag(
                        "script",
                        &[("type", "module"), ("src", "/app/bootstrap.js")],
                        Vec::new(),
                    ),
                ],
            ),
        ],
    )
}

fn result(accept: &[&str], platform: Option<Platform>) -> ResultBytes {
    let route = MediaHtmlRoute::new(|request: ViewRequest| async move {
        render_index(&Home, &request.render_context())
            .await
            .map_err(|error| ViewError::Render(error.to_string()))
    })
    .with_document(document);
    request_route(route, "/", accept, platform)
}

fn request_route(
    route: impl http::Serve,
    target: &str,
    accept: &[&str],
    platform: Option<Platform>,
) -> ResultBytes {
    request_route_with_context(http::Ctx::host(), route, target, accept, platform)
}

fn request_route_with_context(
    ctx: http::Ctx,
    route: impl http::Serve,
    target: &str,
    accept: &[&str],
    platform: Option<Platform>,
) -> ResultBytes {
    let caps = platform.map(|platform| {
        if platform == Platform::Web {
            ClientCaps::web_current()
        } else {
            ClientCaps::native_current(platform)
        }
    });
    request_route_with_caps(ctx, route, target, accept, caps)
}

fn request_route_with_caps(
    ctx: http::Ctx,
    route: impl http::Serve,
    target: &str,
    accept: &[&str],
    caps: Option<ClientCaps>,
) -> ResultBytes {
    let mut app: http::shared::app::HttpApp<Arc<dyn http::Serve>> =
        http::shared::app::HttpApp::with_context(ctx.clone());
    app.router.at("/", http::get(route)).unwrap();
    let mut raw_request = format!("GET {target} HTTP/1.1\r\nHost: localhost\r\n");
    for value in accept {
        write!(raw_request, "Accept: {value}\r\n").unwrap();
    }
    if let Some(caps) = caps {
        let hello = URL_SAFE_NO_PAD.encode(client_hello(&caps));
        write!(raw_request, "X-Ewe-Hello: {hello}\r\n").unwrap();
    }
    raw_request.push_str("\r\n");
    let reader = HttpRequestReader::simple_tcp_stream(http::SharedByteBufferStream::rwrite(
        Cursor::new(raw_request.into_bytes()),
    ));
    let headers = reader
        .map(Result::unwrap)
        .find_map(|part| match part {
            IncomingRequestParts::Headers(headers) => Some(headers),
            _ => None,
        })
        .unwrap();
    let request = http::SimpleIncomingRequest::builder()
        .with_parsed_url(target)
        .with_preserved_headers()
        .with_headers(headers)
        .build()
        .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let connection = http::SharedByteBufferStream::rwrite(
        http::RawStream::from_tcp(listener.accept().unwrap().0).unwrap(),
    );
    let handler = app
        .router()
        .read()
        .unwrap()
        .dispatch(&http::SimpleMethod::GET, "/")
        .unwrap();
    assert!(matches!(
        block_on(
            handler
                .serve(ctx, request, connection)
                .split()
                .ok()
                .unwrap()
        ),
        http::ServeOutcome::Keep
    ));
    let mut bytes = Vec::new();
    client.read_to_end(&mut bytes).unwrap();
    let boundary = separator(&bytes, b"\r\n\r\n");
    let head = String::from_utf8(bytes[..boundary].to_vec()).unwrap();
    let body = &bytes[boundary + 4..];
    let body = if head
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked")
    {
        chunks(body)
    } else {
        body.to_vec()
    };
    ResultBytes { head, body }
}

struct InitialMountRequest;

#[derive(Default)]
struct ObservedMounts(Mutex<Vec<MountedView>>);

async fn mounted_content(request: ViewRequest) -> Result<Html, ViewError> {
    request.render_context().inner().store(InitialMountRequest);
    Ok(
        html! { <Stack id="page" lang="fr" dir="ltr"><Button id="command">Mounted command</Button></Stack> },
    )
}

fn observe_mount(ctx: &http::Ctx, mount: MountedView) -> Result<(), ViewError> {
    if ctx.remove::<InitialMountRequest>().is_none() || !mount.contains("command") {
        return Err(ViewError::Render(
            "Missing request scope or mounted command".into(),
        ));
    }
    ctx.get::<ObservedMounts>()
        .ok_or(ViewError::MissingService("mount observations"))?
        .0
        .lock()
        .unwrap()
        .push(mount);
    Ok(())
}

#[test]
fn mounted_view_observer_runs_for_negotiated_native_frames() {
    let ctx = http::Ctx::host();
    ctx.store(ObservedMounts::default());
    let current = ClientCaps::native_current(Platform::Ios);
    let older = ClientCaps {
        vocabulary_version: 13,
        ..current.clone()
    };
    let mime = ["application/vnd.ewe.frame"];
    for (caps, expected_direction) in [(current, true), (older, false)] {
        let response = request_route_with_caps(
            ctx.clone(),
            MediaHtmlRoute::new(mounted_content).with_mounted_view(observe_mount),
            "/",
            &mime,
            Some(caps),
        );
        assert!(
            response.head.starts_with("HTTP/1.1 200"),
            "{}",
            response.head
        );
        let frame = read_frame(&response.body, &WireLimits::default()).unwrap();
        let messages = frame.kind_as_frame_message().unwrap().messages().unwrap();
        let placement = messages.get(0).operation().unwrap().ui_as_place().unwrap();
        let operations = placement.operations().unwrap();
        assert_eq!(placement.kind(), PlacementKind::FullView);
        assert_eq!(
            operations
                .iter()
                .any(|op| op.ui_as_set_prop().is_some_and(|p| p.prop() == PropId::DIR)),
            expected_direction
        );
        assert!(operations.iter().any(|op| op
            .ui_as_set_text()
            .is_some_and(|text| text.text() == Some("Mounted command"))));
    }

    for (accept, platform) in [
        (&mime[..], Platform::Web),
        (&["text/html"][..], Platform::Ios),
    ] {
        let response = request_route_with_context(
            ctx.clone(),
            MediaHtmlRoute::new(mounted_content).with_mounted_view(observe_mount),
            "/",
            accept,
            Some(platform),
        );
        assert!(
            response.head.starts_with("HTTP/1.1 200"),
            "{}",
            response.head
        );
    }
    let response = request_route_with_context(
        ctx.clone(),
        MediaHtmlRoute::new(mounted_content),
        "/",
        &mime,
        Some(Platform::Ios),
    );
    assert!(read_frame(&response.body, &WireLimits::default()).is_ok());
    assert_eq!(
        ctx.get::<ObservedMounts>().unwrap().0.lock().unwrap().len(),
        2
    );
    assert!(ctx.get::<InitialMountRequest>().is_none());
}

#[test]
fn invalid_native_view_does_not_notify_the_observer() {
    let ctx = http::Ctx::host();
    ctx.store(ObservedMounts::default());
    let route = MediaHtmlRoute::new(|request: ViewRequest| async move {
        request.render_context().inner().store(InitialMountRequest);
        let first = html! { <Text id="repeated">First</Text> };
        let second = html! { <Text id="repeated">Second</Text> };
        Ok(html! { <Stack>{first}{second}</Stack> })
    })
    .with_mounted_view(observe_mount);
    let response = request_route_with_context(
        ctx.clone(),
        route,
        "/",
        &["application/vnd.ewe.frame"],
        Some(Platform::Ios),
    );
    assert!(response.head.contains("500 Internal Server Error"));
    assert!(ctx
        .get::<ObservedMounts>()
        .unwrap()
        .0
        .lock()
        .unwrap()
        .is_empty());
}

struct FileIndex;

impl RenderPlatform for FileIndex {
    type State = ();
    type Input = String;
    const NAME: &'static str = "file-index";

    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let filename = ctx.inner().alias("uploaded-file");
        let sensitive_name = format!("{} <&>", filename.value());
        let exact_filename = String::from("File");
        index_content(
            ctx,
            html! {
                <div id="content">
                    <Button id="file-command" a11y_label="File" on:tap="host:File">File</Button>
                    <p id="file-row">{exact_filename.as_str()}</p>
                    <p id="escaped-file">{sensitive_name.as_str()}</p>
                    <textarea id="text-value">File</textarea>
                    <select id="files">
                        <option id="implicit-value">File</option>
                        <option id="explicit-value" value="File">File</option>
                    </select>
                    <style>File</style>
                </div>
            },
        )
        .await
    }
}

#[derive(Default)]
struct FileCatalog(AtomicUsize);

impl Resolver for FileCatalog {
    fn pattern(&self, language: &str, message: MessageKey) -> Option<Cow<'_, str>> {
        assert_eq!(message.source(), "File");
        assert_eq!(language, "fr");
        self.0.fetch_add(1, Ordering::Relaxed);
        Some("Fichier".into())
    }
}

// WHY: The first browser document bypasses the frame renderer.
// WHAT: It resolves the command and explicit option label. It preserves form values and private data.
#[test]
fn first_document_resolves_only_display_text() {
    let ctx = http::Ctx::host();
    let catalog = Arc::new(FileCatalog::default());
    ctx.store(RenderLanguage::new("fr", 1, catalog.clone()));
    let filename = ctx.alias("uploaded-file");
    let route = MediaHtmlRoute::new(|request: ViewRequest| async move {
        render_index(&FileIndex, &request.render_context())
            .await
            .map_err(|error| ViewError::Render(error.to_string()))
    })
    .with_document(document);
    let result = request_route_with_context(ctx, route, "/", &["text/html"], None);
    let body = String::from_utf8(result.body).unwrap();

    assert!(body.starts_with("<!DOCTYPE html><html lang=\"fr\">"));
    assert!(body.contains(
        "id=\"file-command\" aria-label=\"Fichier\" primal:onclick=\"host:File\">Fichier</button>"
    ));
    assert!(body.contains("id=\"file-row\"><span"));
    assert!(body.contains(">File</span></p>"));
    assert!(body.contains(&format!("{} &lt;&amp;&gt;", filename.value())));
    assert!(body.contains("id=\"text-value\">File</textarea>"));
    assert!(body.contains("id=\"implicit-value\">File</option>"));
    assert!(body.contains("id=\"explicit-value\" value=\"File\">Fichier</option>"));
    assert!(body.contains(">File</style>"));
    assert_eq!(catalog.0.load(Ordering::Relaxed), 3);
}

#[test]
fn named_child_update_keeps_context_and_action_names() {
    let ctx = http::Ctx::host();
    ctx.store(RenderLanguage::new(
        "fr",
        1,
        Arc::new(FileCatalog::default()),
    ));
    let filename = String::from("File <&>");
    let view = html! {
        <Stack id="files" lang="fr" dir="ltr">
            <Button id="file-command" a11y_label="File" on:tap="host:File">File</Button>
            <p id="file-row">{filename.as_str()}</p>
        </Stack>
    };
    let operation = replace_named_children(&ctx, "workspace", &view).unwrap();
    let WebOperationT::HtmlMorph(operation) = operation.web else {
        panic!("Expected a browser markup update");
    };
    assert_eq!(operation.action, MorphAction::ReplaceChildren);
    let target = operation.target.as_ref().unwrap();
    assert_eq!(target.kind, SelectorKind::Id);
    assert_eq!(target.text.as_deref(), Some("workspace"));
    let markup = operation.content.as_deref().unwrap();
    assert!(markup.contains("id=\"files\" lang=\"fr\" dir=\"ltr\""));
    assert!(markup.contains(
        "id=\"file-command\" aria-label=\"Fichier\" primal:onclick=\"host:File\">Fichier</button>"
    ));
    assert!(markup.contains("id=\"file-row\"><span"));
    assert!(markup.contains(">File &lt;&amp;&gt;</span></p>"));
    assert!(matches!(
        replace_named_children(&ctx, "#workspace", &view),
        Err(ViewError::Render(_))
    ));
}

fn separator(bytes: &[u8], pattern: &[u8]) -> usize {
    bytes
        .windows(pattern.len())
        .position(|window| window == pattern)
        .unwrap()
}

fn chunks(mut body: &[u8]) -> Vec<u8> {
    let mut result = Vec::new();
    loop {
        let end = separator(body, b"\r\n");
        let count = usize::from_str_radix(std::str::from_utf8(&body[..end]).unwrap(), 16).unwrap();
        if count == 0 {
            assert_eq!(&body[end + 2..], b"\r\n");
            return result;
        }
        let start = end + 2;
        result.extend_from_slice(&body[start..start + count]);
        assert_eq!(&body[start + count..start + count + 2], b"\r\n");
        body = &body[start + count + 2..];
    }
}

#[test]
fn the_index_selects_one_representation_from_accept() {
    let frame = "application/vnd.ewe.frame";
    let html = "text/html";
    for (accept, expected) in [
        (vec![], Some(html)),
        (vec![""], None),
        (vec!["text/html"], Some(html)),
        (
            vec!["text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8"],
            Some(html),
        ),
        (vec!["APPLICATION/VND.EWE.FRAME"], Some(frame)),
        (
            vec!["text/html;q=0.3, application/vnd.ewe.frame;q=0.8"],
            Some(frame),
        ),
        (vec!["application/*;q=0.2, text/html;q=0.7"], Some(html)),
        (vec!["*/*"], Some(html)),
        (vec!["application/*"], Some(frame)),
        (vec!["application/vnd.ewe.frame, text/html"], Some(html)),
        (vec!["text/html;q=0", "*/*;q=0.5"], Some(frame)),
        (vec!["text/html;q=0, application/*;q=0"], None),
        (vec!["application/json"], None),
        (vec!["text/html;q=invalid"], None),
        (vec!["text/html; charset=\"UTF-8\""], Some(html)),
        (vec!["text/html; charset=iso-8859-1"], None),
        (
            vec!["text/html;level=\"other, application/vnd.ewe.frame\""],
            None,
        ),
    ] {
        let response = result(&accept, None);
        let headers = response.head.to_ascii_lowercase();
        assert!(
            headers.contains("vary: accept, x-ewe-hello"),
            "{accept:?} {headers}"
        );
        let Some(expected) = expected else {
            assert!(headers.starts_with("http/1.1 406"), "{accept:?} {headers}");
            assert!(headers.contains("content-length: 0"));
            assert_eq!(response.body, [] as [u8; 0]);
            continue;
        };
        assert!(headers.starts_with("http/1.1 200"), "{accept:?} {headers}");
        assert!(
            headers.contains(&format!("content-type: {expected}")),
            "{accept:?} {headers}"
        );
        if expected == frame {
            let decoded = read_frame(&response.body, &WireLimits::default()).unwrap();
            let messages = decoded.kind_as_frame_message().unwrap().messages().unwrap();
            let place = messages.get(0).operation().unwrap().ui_as_place().unwrap();
            assert_eq!(place.kind(), PlacementKind::FullView);
        } else {
            let document = String::from_utf8(response.body).unwrap();
            assert!(document.starts_with("<!DOCTYPE html><html lang=\"en-GB\">"));
            assert!(document.contains("<title>Home &amp; office</title>"));
            assert!(document.contains("href=\"/app/main.css?x=1&amp;y=2\""));
            assert!(document.contains("src=\"/app/bootstrap.js\""));
            assert!(document.contains("<main id=\"root-view\">"));
            assert!(document.contains("Common content"));
        }
    }
}

#[test]
fn requested_capabilities_select_the_platform_presentation() {
    for (platform, expected) in [
        (Platform::Web, "Common content"),
        (Platform::Ios, "Common content"),
        (Platform::Android, "Common content"),
        (Platform::Desktop, "Desktop content"),
    ] {
        let response = result(&["application/vnd.ewe.frame"], Some(platform));
        let decoded = read_frame(&response.body, &WireLimits::default()).unwrap();
        let messages = decoded.kind_as_frame_message().unwrap().messages().unwrap();
        let place = messages.get(0).operation().unwrap().ui_as_place().unwrap();
        let text = place
            .operations()
            .unwrap()
            .iter()
            .find_map(|op| op.ui_as_set_text())
            .unwrap();
        assert_eq!(text.text(), Some(expected));
    }
    let response = result(&["text/html"], Some(Platform::Desktop));
    let document = String::from_utf8(response.body).unwrap();
    assert!(document.contains("Desktop content"));
}

struct AlbumId(u32);

struct AlbumState {
    title: &'static str,
}

async fn render_album(request: ViewRequest) -> Result<Html, ViewError> {
    let album = request
        .request
        .request_url
        .queries
        .as_ref()
        .and_then(|query| query.get("album"))
        .and_then(|value| value.parse::<u32>().ok())
        .map(AlbumId)
        .ok_or_else(|| ViewError::BadRequest("Missing album identifier".into()))?;
    let state = match album.0 {
        7 => AlbumState {
            title: "Field recordings",
        },
        31 => AlbumState {
            title: "Concert archive",
        },
        _ => return Err(ViewError::BadRequest("Unknown album".into())),
    };
    Ok(album_view(&album, &state))
}

fn album_view(album: &AlbumId, state: &AlbumState) -> Html {
    let caption = format!("Album {}: {}", album.0, state.title);
    html! { <Text>{caption}</Text> }
}

#[test]
fn request_document_keeps_its_route_config_out_of_frames() {
    let route = || {
        MediaHtmlRoute::new(render_album).with_request_document(|view, url| {
            foundation_ui_http::module_document(
                view,
                "Album",
                "/app/",
                "bundle.js",
                &[("data-foundation-initial-route", url.url.as_str())],
            )
        })
    };
    let target = "/?album=7&presentation=remote";
    let response = request_route(route(), target, &["text/html"], None);
    let markup = String::from_utf8(response.body).unwrap();
    assert!(
        markup.contains("data-foundation-initial-route=\"/?album=7&amp;presentation=remote\""),
        "{markup}"
    );
    assert!(markup.contains("Album 7: Field recordings"), "{markup}");

    let response = request_route(route(), target, &["application/vnd.ewe.frame"], None);
    assert!(
        response.head.contains("application/vnd.ewe.frame"),
        "{}",
        response.head
    );
    let attribute = b"data-foundation-initial-route";
    assert!(!response
        .body
        .windows(attribute.len())
        .any(|window| window == attribute));
}

#[test]
fn media_selection_preserves_typed_request_content_with_or_without_a_wrapper() {
    let calls = Arc::new(AtomicUsize::new(0));
    let render_calls = Arc::clone(&calls);
    let rejected = request_route(
        MediaHtmlRoute::new(move |request| {
            render_calls.fetch_add(1, Ordering::Relaxed);
            render_album(request)
        })
        .with_document(document),
        "/?album=7",
        &["application/json"],
        Some(Platform::Ios),
    );
    assert!(rejected.head.starts_with("HTTP/1.1 406"));
    assert_eq!(rejected.body, [] as [u8; 0]);
    assert_eq!(calls.load(Ordering::Relaxed), 0);

    for (target, expected) in [
        ("/?album=7", "Album 7: Field recordings"),
        ("/?album=31", "Album 31: Concert archive"),
    ] {
        let plain = request_route(
            MediaHtmlRoute::new(render_album),
            target,
            &["text/html"],
            None,
        );
        let body = String::from_utf8(plain.body).unwrap();
        assert!(body.starts_with('<'), "{body}");
        assert!(
            !body.contains("<!DOCTYPE") && !body.contains("<main"),
            "{body}"
        );
        assert!(body.contains(expected), "{body}");

        let wrapped = request_route(
            MediaHtmlRoute::new(render_album).with_document(document),
            target,
            &["text/html"],
            None,
        );
        let body = String::from_utf8(wrapped.body).unwrap();
        assert!(body.starts_with("<!DOCTYPE html><html"));
        assert!(body.contains("<main id=\"root-view\">"));
        assert!(body.contains(expected), "{body}");

        let frame = request_route(
            MediaHtmlRoute::new(render_album).with_document(document),
            target,
            &["application/vnd.ewe.frame"],
            Some(Platform::Ios),
        );
        let decoded = read_frame(&frame.body, &WireLimits::default()).unwrap();
        let messages = decoded.kind_as_frame_message().unwrap().messages().unwrap();
        let place = messages.get(0).operation().unwrap().ui_as_place().unwrap();
        let labels: Vec<_> = place
            .operations()
            .unwrap()
            .iter()
            .filter_map(|operation| operation.ui_as_set_text()?.text())
            .collect();
        assert_eq!(labels, [expected]);
    }
}

#[test]
fn isolation_applies_only_to_streamed_html_documents() {
    let isolated_route = || {
        MediaHtmlRoute::new(render_album)
            .with_document(document)
            .with_document_isolation(DocumentIsolation::RequireCorp)
    };
    let target = "/?album=7";

    let response = request_route(isolated_route(), target, &["text/html"], None);
    let head = response.head.to_ascii_lowercase();
    assert!(head.starts_with("http/1.1 200"));
    assert!(head.contains("cross-origin-opener-policy: same-origin"));
    assert!(head.contains("cross-origin-embedder-policy: require-corp"));
    assert!(head.contains("content-type: text/html"));
    assert!(head.contains("vary: accept, x-ewe-hello"));
    assert!(head.contains("transfer-encoding: chunked"));
    assert!(!head.contains("content-length:"));
    let body = String::from_utf8(response.body).unwrap();
    assert!(body.starts_with("<!DOCTYPE html><html"));
    assert!(body.contains("Album 7: Field recordings"));

    let frame = request_route(
        isolated_route(),
        target,
        &["application/vnd.ewe.frame"],
        Some(Platform::Ios),
    );
    let head = frame.head.to_ascii_lowercase();
    assert!(head.starts_with("http/1.1 200"));
    assert!(head.contains("content-type: application/vnd.ewe.frame"));
    assert!(head.contains("vary: accept, x-ewe-hello"));
    assert!(head.contains("transfer-encoding: chunked"));
    assert!(!head.contains("content-length:"));
    assert!(!head.contains("cross-origin-"));
    let decoded = read_frame(&frame.body, &WireLimits::default()).unwrap();
    let messages = decoded.kind_as_frame_message().unwrap().messages().unwrap();
    let place = messages.get(0).operation().unwrap().ui_as_place().unwrap();
    assert_eq!(place.kind(), PlacementKind::FullView);

    let rejected = request_route(isolated_route(), target, &["application/json"], None);
    let head = rejected.head.to_ascii_lowercase();
    assert!(head.starts_with("http/1.1 406"));
    assert!(head.contains("vary: accept, x-ewe-hello"));
    assert!(head.contains("content-length: 0"));
    assert!(!head.contains("transfer-encoding:"));
    assert!(!head.contains("content-type:"));
    assert!(!head.contains("cross-origin-"));
    assert_eq!(rejected.body, [] as [u8; 0]);

    let fragment = request_route(
        MediaHtmlRoute::new(render_album).with_document_isolation(DocumentIsolation::RequireCorp),
        target,
        &["text/html"],
        None,
    );
    assert!(!fragment.head.to_ascii_lowercase().contains("cross-origin-"));

    let default_document = request_route(
        MediaHtmlRoute::new(render_album).with_document(document),
        target,
        &["text/html"],
        None,
    );
    assert!(!default_document
        .head
        .to_ascii_lowercase()
        .contains("cross-origin-"));
}
