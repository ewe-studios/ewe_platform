//! Check the shared button policy with a real browser and a held Rust action.

use std::{sync::mpsc, time::Duration};

use foundation_browser::{
    web, BrowserDriver, LaunchConfig, Page, RpcEngine, RpcEngineConfig, TestBrowserProfile,
    WireProtocol,
};
use foundation_core::valtron::valtron_test;
use foundation_ui_http::{MediaHtmlRoute, ViewError, ViewRequest};
use foundation_ui_native::infrastructure::testing::{ServerStub, APP_ASSET_PREFIX};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin},
    html,
    view::{
        index_content, place, render_index, template_types::Html, LowerError, RenderPlatform,
        Target,
    },
};
use foundation_ui_wire::PlacementKind;
use serde_json::json;

use crate::infra::fixtures::media_route;

// Start the standard browser host. The Rust driver supplies all input and checks.
const ENTRY: &str = r"
const mount = document.getElementById('application');
await globalThis.FoundationUiBootstrap.createApp({
  mount, view: 'choices', initialRoute: '/',
  onError(error) { mount.dataset.error = error.code; },
}).boot();
mount.dataset.ready = 'true';
";

#[derive(Clone)]
struct Choices {
    received: mpsc::Sender<String>,
    release: async_channel::Receiver<()>,
}

fn choice(id: &str, value: &str) -> Html {
    html! {
        <Button id={id} value={value} class="web-ewe-latest-value" on:tap={Choices}>{value}</Button>
    }
}

fn controls(result: &str) -> Html {
    let name = if result == "replace" {
        "other-view"
    } else {
        "choices"
    };
    let group = if result == "regroup" {
        "different-list"
    } else {
        "list"
    };
    let visible = if result == "remove" {
        html! { <Text id="missing">Removed</Text> }
    } else if result == "window" {
        choice("slot", "new-window-value")
    } else {
        let enabled = result != "disable";
        html! {
            <Button id="slot" value="offscreen" class="web-ewe-latest-value"
                    enabled={enabled} on:tap={Choices}>Original</Button>
        }
    };
    // The same name now identifies a different value. Only a value lookup is safe.
    let buttons = match result {
        "initial" => vec![choice("middle", "middle"), choice("last", "last")],
        "remove" => vec![choice("last", "middle")],
        _ => vec![choice("middle", "last"), choice("last", "middle")],
    };
    html! {
        <Stack id={name}>
            <Text id="result">{result}</Text>
            {choice("start","start")}
            {choice("remove","remove")}
            {choice("replace","replace")}
            {choice("fail","fail")}
            {buttons}
            <Stack id={group} class="web-ewe-virtual-values" axis="horizontal">
                {choice("split","split")}
                {choice("window","window")}
                {choice("disable","disable")}
                {choice("regroup","regroup")}
                {visible}
            </Stack>
            <Button id="save" value="save" on:tap={Choices}>Save</Button>
            <Button id="done" value="done" on:tap={Choices}>Done</Button>
        </Stack>
    }
}

#[foundation_ui_runtime::view_defaults(name = "choose")]
impl RenderPlatform for Choices {
    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        if event.event_name.is_empty() {
            return index_content(ctx, controls("initial")).await;
        }
        let value = event.input_value;
        self.received
            .send(value.clone())
            .expect("record the request");
        if matches!(
            value.as_str(),
            "start"
                | "remove"
                | "replace"
                | "fail"
                | "save"
                | "split"
                | "window"
                | "disable"
                | "regroup"
        ) {
            self.release.recv().await.expect("release the held request");
        }
        if value == "fail" {
            return Err(LowerError::BadTarget.into());
        }
        if value == "done" {
            return Ok(());
        }
        place(
            ctx,
            ctx.receiver(),
            PlacementKind::Swap,
            Target::Named("#choices".into()),
            None,
            Some(controls(&value)),
            None::<&()>,
        )
    }
}

fn register(server: &ServerStub, choices: Choices) {
    let runtime = web::Runtime::Production;
    let mut registry = ActionRegistry::new();
    registry
        .register(choices.clone())
        .expect("register the choices");
    server
        .register_actions(registry)
        .expect("serve the choices");
    server
        .register_asset(
            runtime.file(),
            "text/javascript",
            web::runtime_source(runtime).to_vec(),
        )
        .expect("serve the production runtime");
    server
        .register_asset(
            "theme.css",
            "text/css",
            web::application_stylesheet("").into_bytes(),
        )
        .expect("serve the theme");
    let route = MediaHtmlRoute::new(move |request: ViewRequest| {
        let choices = choices.clone();
        async move {
            render_index(&choices, &request.render_context())
                .await
                .map_err(|error| ViewError::Render(error.to_string()))
        }
    })
    .with_document(|view| {
        foundation_ui_http::document(
            view,
            "Choices",
            APP_ASSET_PREFIX,
            web::Runtime::Production.file(),
            ENTRY,
        )
    });
    media_route::register_page(server, route);
}

fn verify(
    page: &Page<'_>,
    url: &str,
    received: &mpsc::Receiver<String>,
    release: &async_channel::Sender<()>,
    first: &str,
) {
    page.goto(url).unwrap();
    let app = page.locator("#application");
    let next = |expected: &str| {
        received
            .recv_timeout(Duration::from_secs(5))
            .unwrap_or_else(|error| {
                panic!(
                    "After {first}, expected {expected}: {error}. Browser error {:?}, result {:?}",
                    app.attribute("data-error"),
                    page.locator("#result").text()
                )
            })
    };
    app.expect()
        .to_have_attribute("data-ready", "true")
        .unwrap();
    page.locator(&format!("#{first}")).click().unwrap();
    assert_eq!(next(first), first);
    if first == "save" {
        page.locator("#save").click().unwrap();
        app.expect()
            .to_have_attribute("data-error", "Busy")
            .unwrap();
    } else if matches!(first, "window" | "disable" | "regroup") {
        page.locator("#slot").click().unwrap();
    } else {
        page.locator("#middle").click().unwrap();
        page.locator("#last").click().unwrap();
    }
    release.send_blocking(()).unwrap();
    let expected = if first == "window" {
        assert_eq!(next("offscreen"), "offscreen");
        "offscreen"
    } else if matches!(first, "start" | "fail") {
        assert_eq!(next("last"), "last");
        "last"
    } else {
        first
    };
    page.locator("#result")
        .expect()
        .to_have_text(expected)
        .unwrap();
    if first == "fail" {
        app.expect()
            .to_have_attribute("data-error", "ActionFailed")
            .unwrap();
    } else if first != "save" {
        assert_eq!(app.attribute("data-error").unwrap(), None);
    }
    page.locator("#done").click().unwrap();
    assert_eq!(
        next("done"),
        "done",
        "no stale or duplicate action after {first}"
    );
}

// The request completes between two physical parts of the same click.
fn split_click(
    page: &Page<'_>,
    url: &str,
    profile: &TestBrowserProfile,
    received: &mpsc::Receiver<String>,
    release: &async_channel::Sender<()>,
) {
    page.goto(url).unwrap();
    page.locator("#application")
        .expect()
        .to_have_attribute("data-ready", "true")
        .unwrap();
    let record = std::fs::read_to_string(profile.path().join("DevToolsActivePort")).unwrap();
    let mut lines = record.lines();
    let port: u16 = lines.next().unwrap().parse().unwrap();
    let endpoint = format!("ws://127.0.0.1:{port}{}", lines.next().unwrap());
    let engine = RpcEngine::connect(&endpoint, RpcEngineConfig::default()).unwrap();
    let targets = engine.call("Target.getTargets", json!({}), None).unwrap();
    let target = targets["targetInfos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["type"] == "page" && t["url"] == url)
        .unwrap();
    let reply = engine
        .call(
            "Target.attachToTarget",
            json!({"targetId":target["targetId"],"flatten":true}),
            None,
        )
        .unwrap();
    let session = reply["sessionId"].as_str().unwrap();

    let send = |kind: &str, (x, y): (f64, f64)| {
        engine
            .call(
                "Input.dispatchMouseEvent",
                json!({"type":kind,"x":x,"y":y,"button":"left","clickCount":1}),
                Some(session),
            )
            .unwrap();
    };
    for (first, release_over) in [
        ("split", "#slot"),    // A replacement button still represents the same choice.
        ("split", "#result"),  // Release outside the controls.
        ("split", "#disable"), // Release on a different choice.
        ("window", "#slot"),   // The old slot now represents another value.
        ("disable", "#slot"),
        ("remove", "#missing"),
        ("replace", "#slot"),
        ("regroup", "#slot"),
    ] {
        page.goto(url).unwrap();
        page.locator("#application")
            .expect()
            .to_have_attribute("data-ready", "true")
            .unwrap();
        page.locator(&format!("#{first}")).click().unwrap();
        assert_eq!(
            received.recv_timeout(Duration::from_secs(5)).unwrap(),
            first
        );
        let start = page.locator("#slot").bounding_box().unwrap().center();
        send("mousePressed", start);
        release.send_blocking(()).unwrap();
        page.locator("#result")
            .expect()
            .to_have_text(first)
            .unwrap();
        let end = page.locator(release_over).bounding_box().unwrap().center();
        if release_over == "#slot" && first == "split" {
            assert_eq!(start, end);
        } else if release_over != "#slot" {
            send("mouseMoved", end);
        }
        send("mouseReleased", end);
        if first == "split" && release_over == "#slot" {
            assert_eq!(
                received
                    .recv_timeout(Duration::from_secs(5))
                    .expect("deliver across a view update"),
                "offscreen"
            );
            page.locator("#result")
                .expect()
                .to_have_text("offscreen")
                .unwrap();
        }
        page.locator("#done").click().unwrap();
        assert_eq!(
            received.recv_timeout(Duration::from_secs(5)).unwrap(),
            "done",
            "unexpected extra action after {first} over {release_over}"
        );
    }
}

#[valtron_test]
#[ignore = "Requires an installed Chromium browser"]
async fn latest_input_follows_the_value_only_in_its_original_view() {
    let ctx = media_route::context();
    let server_ctx = ctx.clone();
    let mut server = blocking::unblock(move || ServerStub::start(server_ctx, None))
        .await
        .unwrap();
    let (sent, received) = mpsc::channel();
    let (release, gate) = async_channel::bounded(1);
    register(
        &server,
        Choices {
            received: sent,
            release: gate,
        },
    );
    let url = format!("{}/", server.endpoint());
    blocking::unblock(move || {
        let folder = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        let profile = TestBrowserProfile::create(folder.path(), &ctx).unwrap();
        let browser = BrowserDriver::launch(
            LaunchConfig::chromium()
                .ctx(ctx)
                .headless(!web::is_headful())
                .test_profile(profile.clone()),
        )
        .unwrap();
        let page = browser.new_page().unwrap();
        for first in [
            "save", "start", "remove", "replace", "fail", "window", "disable", "regroup",
        ] {
            verify(&page, &url, &received, &release, first);
        }
        split_click(&page, &url, &profile, &received, &release);
        drop(page);
        browser.close().unwrap();
    })
    .await;
    server.shutdown().await.expect("close the choices server");
}
