//! Exercise the named setting through an isolated Chromium session.

use std::{path::Path, sync::Arc};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use foundation_browser::{
    supervisor::BrowserProcess,
    web::{self, Runtime},
    LaunchConfig, RpcEngine, WireProtocol,
};
use foundation_context::Ctx;
use foundation_core::valtron::valtron_test;
use foundation_ui_http::{Html, MediaHtmlRoute, ViewError};
use foundation_ui_native::infrastructure::testing::{
    ServerStub, SimpleMethod, SimpleResponse, Status, APP_ASSET_PREFIX,
};
use foundation_ui_runtime::view::render_index;
use serde_json::{json, Value};

use super::{fixture, SettingFixture, SettingsView, LABEL, NAME};

fn document(view: Html) -> Html {
    foundation_ui_http::document(
        view,
        "Product settings",
        APP_ASSET_PREFIX,
        Runtime::Production.file(),
        include_str!("bootstrap.js"),
    )
}

fn register_views(server: &ServerStub) {
    let route = Arc::new(
        MediaHtmlRoute::new(|request: foundation_ui_http::ViewRequest| async move {
            render_index(&SettingsView::<true>, &request.render_context())
                .await
                .map_err(|error| ViewError::Render(error.to_string()))
        })
        .with_document(document),
    );
    for path in ["/", "/view"] {
        let route = Arc::clone(&route);
        server
            .register_view(
                SimpleMethod::GET,
                path,
                move |ctx, request| {
                    let route = Arc::clone(&route);
                    async move {
                        let (status, headers, body) =
                            route.respond(&ctx, request).await?.into_parts();
                        assert_eq!(status, Status::OK);
                        let mut bytes = Vec::new();
                        body.expect("Return the setting view")
                            .write_body(&mut bytes)?;
                        Ok::<_, ViewError>(SimpleResponse::new(status, headers, Arc::from(bytes)))
                    }
                },
                false,
            )
            .expect("Register the setting view");
    }
    server
        .register_asset(
            Runtime::Production.file(),
            "text/javascript",
            web::runtime_source(Runtime::Production).to_vec(),
        )
        .expect("Serve the production browser runtime");
    server
        .register_asset(
            "theme.css",
            "text/css",
            web::application_stylesheet(
                ":root { color-scheme: light dark; } main { padding: 1rem; }",
            )
            .into_bytes(),
        )
        .expect("Serve the light and dark style");
}

/// A Chrome `DevTools` Protocol (CDP) session for touch and accessibility checks.
struct Chrome {
    engine: RpcEngine,
    session: String,
    _process: BrowserProcess,
}

impl Chrome {
    fn open(ctx: &Ctx, url: &str, scheme: &str) -> Self {
        let config = LaunchConfig::default();
        let process = BrowserProcess::launch(&config, ctx).expect("Launch headless Chromium");
        let engine = RpcEngine::connect(process.ws_url(), config.engine)
            .expect("Connect to the isolated browser");
        let target = engine
            .call("Target.createTarget", json!({"url": "about:blank"}), None)
            .expect("Open a tab");
        let attached = engine
            .call(
                "Target.attachToTarget",
                json!({"targetId": target["targetId"], "flatten": true}),
                None,
            )
            .expect("Attach to the tab");
        let chrome = Self {
            engine,
            session: attached["sessionId"]
                .as_str()
                .expect("Read the session")
                .to_owned(),
            _process: process,
        };
        chrome.command(
            "Emulation.setEmulatedMedia",
            json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]}),
        );
        assert!(chrome.command("Page.navigate", json!({"url": url}))["errorText"].is_null());
        chrome.wait_for("document.querySelector('#application')?.dataset.ready === 'true'");
        chrome
    }

    fn command(&self, method: &str, input: Value) -> Value {
        self.engine
            .call(method, input, Some(&self.session))
            .unwrap_or_else(|error| panic!("Run {method} in Chromium: {error}"))
    }

    fn evaluate(&self, expression: &str) -> Value {
        let result = self.command(
            "Runtime.evaluate",
            json!({"expression": expression, "returnByValue": true, "awaitPromise": true}),
        );
        assert!(result["exceptionDetails"].is_null(), "{result}");
        result["result"]["value"].clone()
    }

    fn wait_for(&self, predicate: &str) {
        let result = self.evaluate(&format!(
            "(async () => {{
                const deadline = performance.now() + 5000;
                while (!({predicate}) && !globalThis.settingErrors?.length && performance.now() < deadline) {{
                    await new Promise(resolve => setTimeout(resolve, 20));
                }}
                return {{ready: Boolean({predicate}), errors: globalThis.settingErrors ?? []}};
            }})()"
        ));
        assert_eq!(
            result,
            json!({"ready": true, "errors": []}),
            "Wait for {predicate}"
        );
    }

    fn key(&self, key: &str, code: &str, key_code: u8) {
        for event in ["rawKeyDown", "keyUp"] {
            self.command(
                "Input.dispatchKeyEvent",
                json!({"type": event, "key": key, "code": code, "windowsVirtualKeyCode": key_code}),
            );
        }
    }

    fn center(&self) -> (f64, f64) {
        let bounds = self.evaluate(&format!(
            "document.getElementById({}).getBoundingClientRect().toJSON()",
            json!(NAME)
        ));
        let dimension = |key: &str| bounds[key].as_f64().expect("Read the switch bounds");
        assert!(dimension("width") > 0.0 && dimension("height") > 0.0);
        (
            dimension("x") + dimension("width") / 2.0,
            dimension("y") + dimension("height") / 2.0,
        )
    }

    fn click(&self) {
        let (x, y) = self.center();
        for event in ["mousePressed", "mouseReleased"] {
            self.command(
                "Input.dispatchMouseEvent",
                json!({"type": event, "x": x, "y": y, "button": "left", "clickCount": 1}),
            );
        }
    }

    fn touch(&self) {
        self.command(
            "Emulation.setTouchEmulationEnabled",
            json!({"enabled": true}),
        );
        let (x, y) = self.center();
        self.command(
            "Input.dispatchTouchEvent",
            json!({"type": "touchStart", "touchPoints": [{"x": x, "y": y}]}),
        );
        self.command(
            "Input.dispatchTouchEvent",
            json!({"type": "touchEnd", "touchPoints": []}),
        );
    }

    fn assert_switch(&self, checked: bool, enabled: bool) {
        let tree = self.command("Accessibility.getFullAXTree", json!({}));
        let switch = tree["nodes"]
            .as_array()
            .expect("Read the accessibility tree")
            .iter()
            .find(|node| node["role"]["value"] == "switch" && node["name"]["value"] == LABEL)
            .expect("Find the named switch by role");
        let property = |name: &str| {
            switch["properties"]
                .as_array()
                .expect("Read the accessible state")
                .iter()
                .find(|item| item["name"] == name)
                .map(|item| &item["value"]["value"])
        };
        assert_eq!(property("checked"), Some(&json!(checked.to_string())));
        assert_eq!(property("disabled") == Some(&json!(true)), !enabled);
        let input = self.evaluate(&format!("document.getElementById({}).checked", json!(NAME)));
        assert_eq!(input, checked);
    }

    fn assert_focus(&self, focused: bool) {
        assert_eq!(self.evaluate("document.activeElement.id") == NAME, focused);
    }

    fn update_after(&self, activate: impl FnOnce()) {
        let previous = self
            .evaluate("globalThis.__primalFrames?.seq ?? 0")
            .as_u64()
            .expect("Read the applied frame count");
        activate();
        self.wait_for(&format!(
            "(globalThis.__primalFrames?.seq ?? 0) > {previous}"
        ));
    }

    fn capture(&self, path: &Path) {
        let image = self.command("Page.captureScreenshot", json!({"format": "png"}));
        let pixels = STANDARD
            .decode(image["data"].as_str().expect("Read the screenshot"))
            .expect("Decode the screenshot");
        std::fs::write(path, pixels).expect("Save the switch screenshot");
    }
}

#[valtron_test]
#[ignore = "Requires an installed Chromium browser"]
async fn chrome_changes_a_setting() {
    let captures = std::env::var_os("EWE_SWITCH_CAPTURES");
    if let Some(path) = &captures {
        std::fs::create_dir_all(path).expect("Prepare the switch screenshot directory");
    }
    for (delivery, scheme) in [("document", "light"), ("frame", "dark")] {
        for enabled in [true, false] {
            let (ctx, actions) = fixture::<true>(enabled);
            let server_ctx = ctx.clone();
            let mut server = blocking::unblock(move || ServerStub::start(server_ctx, None))
                .await
                .expect("Start the loopback fixture");
            register_views(&server);
            server
                .register_actions(actions)
                .expect("Serve Rust actions");
            let url = format!("{}/?delivery={delivery}", server.endpoint());
            let browser_ctx = ctx.clone();
            let capture = captures.as_ref().map(|dir| {
                let state = if enabled { "on" } else { "locked" };
                Path::new(dir).join(format!("chrome-{delivery}-{scheme}-{state}.png"))
            });
            blocking::unblock(move || {
                exercise(&browser_ctx, &url, scheme, enabled, capture.as_deref());
            })
            .await;
            let frame_requests = server
                .requests()
                .into_iter()
                .filter(|request| request.request_url.path() == "/view")
                .count();
            assert_eq!(frame_requests, usize::from(delivery == "frame"));
            let state = ctx
                .get::<SettingFixture>()
                .expect("Read the setting fixture");
            {
                let state = state.lock().expect("Read the committed setting");
                let expected = if enabled { 2 } else { 0 };
                assert_eq!(state.requests, expected);
                assert_eq!(state.changes, expected);
                assert!(!state.checked);
            }
            server.shutdown().await.expect("Stop the loopback fixture");
        }
    }
}

fn exercise(ctx: &Ctx, url: &str, scheme: &str, enabled: bool, capture: Option<&Path>) {
    let chrome = Chrome::open(ctx, url, scheme);
    assert_eq!(
        chrome.evaluate(&format!(
            "matchMedia('(prefers-color-scheme: {scheme})').matches"
        )),
        true
    );
    chrome.assert_switch(false, enabled);
    chrome.key("Tab", "Tab", 9);
    chrome.assert_focus(enabled);
    if enabled {
        chrome.update_after(|| chrome.key(" ", "Space", 32));
        chrome.assert_switch(true, true);
        chrome.assert_focus(true);
        if let Some(path) = capture {
            chrome.capture(path);
        }
        chrome.update_after(|| chrome.touch());
    } else {
        chrome.key(" ", "Space", 32);
        chrome.click();
        chrome.touch();
        if let Some(path) = capture {
            chrome.capture(path);
        }
    }
    chrome.assert_switch(false, enabled);
    assert_eq!(chrome.evaluate("globalThis.settingErrors"), json!([]));
}
