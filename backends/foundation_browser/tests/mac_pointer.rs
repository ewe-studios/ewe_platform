//! Verify an opt-in visible Mac browser with page-local input.

#![cfg(all(target_os = "macos", feature = "browser-tests"))]

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use foundation_browser::{
    cdp::supervised::SupervisedChromium,
    supervisor::BrowserProcess,
    test::{Encoding, PageSource, TestServer},
    LaunchConfig, Page, RpcEngineConfig, TestBrowserProfile,
};
use foundation_context::Ctx;
use foundation_core::valtron::{block_on_future_scoped, initialize_pool_with_ctx};
use serde_json::json;

const FIXTURE: &str = r#"<!doctype html><html lang="en">
<title>Foundation browser pointer proof</title>
<style>
html { font: 18px system-ui; background: #eef3fa; color: #16365a; }
button { position: absolute; left: 90px; top: 65px; width: 130px; height: 54px; }
input { position: absolute; left: 90px; top: 145px; padding: 8px; }
#marker { position: fixed; left: 30px; top: 30px; width: 18px; height: 18px;
  border: 2px solid #21052d; border-radius: 50%; background: #f3509b;
  transform: translate(-50%, -50%); pointer-events: none; z-index: 10; }
p { position: absolute; top: 225px; left: 90px; }
</style>
<button id="test-button">Click test</button>
<input id="test-input" aria-label="Test text">
<div id="marker" aria-hidden="true"></div>
<p>Pink circle: test pointer</p>
<script>
const button = document.querySelector('#test-button');
const input = document.querySelector('#test-input');
const marker = document.querySelector('#marker');
globalThis.receipt = { moves: 0, hover: 0, clicks: 0, inputs: 0 };
document.addEventListener('mousemove', event => {
  receipt.moves++;
  marker.style.left = event.clientX + 'px';
  marker.style.top = event.clientY + 'px';
});
button.addEventListener('mouseover', () => receipt.hover++);
button.addEventListener('click', () => { receipt.clicks++; input.focus(); });
input.addEventListener('input', () => receipt.inputs++);
</script>"#;

struct Guard {
    child: Child,
    directory: PathBuf,
    timeout: Duration,
}

impl Guard {
    fn start(directory: &Path, profile: &Path, timeout: Duration) -> Self {
        let helper = env::var_os("EWE_MAC_POINTER_GUARD").expect("set EWE_MAC_POINTER_GUARD");
        let output = fs::File::create(directory.join("guard.log")).unwrap();
        let child = Command::new(helper)
            .arg("/Applications/Google Chrome.app")
            .arg(profile)
            .arg(directory)
            .arg(timeout.as_secs().to_string())
            .stdout(Stdio::from(output.try_clone().unwrap()))
            .stderr(Stdio::from(output))
            .spawn()
            .expect("start the read-only guard");
        Self {
            child,
            directory: directory.to_owned(),
            timeout,
        }
    }

    fn log(&self) -> String {
        fs::read_to_string(self.directory.join("guard.log")).expect("read the guard log")
    }

    fn check(&mut self) {
        let log = self.log();
        assert!(!log.contains("FAIL"), "{log}");
        assert!(
            self.child.try_wait().unwrap().is_none(),
            "guard stopped: {log}"
        );
    }

    fn wait_for<T>(&mut self, mut reading: impl FnMut(&Guard) -> Option<T>) -> T {
        let deadline = Instant::now() + self.timeout;
        loop {
            self.check();
            if let Some(value) = reading(self) {
                return value;
            }
            assert!(
                Instant::now() < deadline,
                "missing proof data: {}",
                self.log()
            );
            thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            if let Err(error) = fs::write(self.directory.join("stop"), []) {
                eprintln!("Could not request test browser shutdown: {error}");
            }
            if let Err(error) = self.child.wait() {
                eprintln!("Could not reap the browser guard: {error}");
            }
        }
    }
}

fn proof_seconds(name: &str, default: u64) -> u64 {
    env::var(name).map_or(default, |value| {
        value.parse().expect("parse the proof timeout")
    })
}

fn drive_page(guard: &mut Guard, page: &Page<'_>, evidence: &Path) {
    guard.check();
    page.screenshot(evidence.join("pointer-before.png"))
        .unwrap();
    let button = page.locator("#test-button");
    guard.check();
    button.hover().unwrap();
    guard.check();
    button.click().unwrap();
    guard.check();
    page.locator("#test-input")
        .fill("Foundation proof")
        .unwrap();
    guard.check();
    let receipt = page.eval(
        "({...receipt, text: document.querySelector('#test-input').value, x: document.querySelector('#marker').style.left, y: document.querySelector('#marker').style.top})",
    ).unwrap();
    fs::write(
        evidence.join("page-receipt.json"),
        serde_json::to_vec_pretty(&receipt).unwrap(),
    )
    .unwrap();
    assert_eq!(
        receipt,
        json!({
            "moves": 1, "hover": 1, "clicks": 1, "inputs": 1,
            "text": "Foundation proof", "x": "155px", "y": "92px"
        })
    );
    page.screenshot(evidence.join("pointer-after.png")).unwrap();
    guard.check();
}

#[test]
fn supervised_protocol_preflight_in_headless_chrome() {
    if env::var_os("EWE_MAC_POINTER_PREFLIGHT").is_none() {
        return;
    }
    let ctx = Ctx::host();
    let _pool = initialize_pool_with_ctx(901, Some(2), ctx.clone());
    let process = BrowserProcess::launch(&LaunchConfig::chromium().ctx(ctx.clone()), &ctx).unwrap();
    let (address, path) = process
        .ws_url()
        .strip_prefix("ws://")
        .unwrap()
        .split_once('/')
        .unwrap();
    let engine = block_on_future_scoped(SupervisedChromium::connect(
        address.parse().unwrap(),
        &format!("/{path}"),
        &ctx,
        RpcEngineConfig::default().with_call_timeout(Duration::from_secs(3)),
    ))
    .expect("Chrome advertises nonactivating window support");
    engine.close().unwrap();
}

#[test]
fn visible_chrome_preserves_system_pointer_and_focus() {
    let Some(evidence) = env::var_os("EWE_MAC_POINTER_PROOF") else {
        return;
    };
    let evidence = PathBuf::from(evidence);
    fs::create_dir(&evidence).expect("use a fresh proof evidence directory");
    let ctx = Ctx::host();
    let _pool = initialize_pool_with_ctx(901, Some(2), ctx.clone());
    let profile = TestBrowserProfile::create(&evidence, &ctx).unwrap();
    let server = TestServer::start(
        "127.0.0.1:0",
        PageSource::Html(FIXTURE.into()),
        &[],
        Vec::new(),
        Encoding::Frame,
        false,
    )
    .unwrap();

    let timeout = Duration::from_secs(proof_seconds("EWE_MAC_POINTER_TIMEOUT_SECS", 45));
    let rpc_timeout = Duration::from_secs(proof_seconds("EWE_MAC_POINTER_RPC_SECS", 2));
    let mut guard = Guard::start(&evidence, profile.path(), timeout);
    let endpoint = guard.wait_for(|guard| {
        if !guard.log().contains("OWNED") {
            return None;
        }
        fs::read_to_string(profile.path().join("DevToolsActivePort"))
            .ok()
            .filter(|text| text.lines().count() == 2)
    });
    let (port, websocket) = endpoint.trim().split_once('\n').unwrap();
    guard.check();
    let browser = block_on_future_scoped(SupervisedChromium::connect(
        format!("127.0.0.1:{port}").parse().unwrap(),
        websocket,
        &ctx,
        RpcEngineConfig::default().with_call_timeout(rpc_timeout),
    ))
    .unwrap();
    guard.check();
    {
        let page = browser.open_window().unwrap();
        guard.check();
        page.goto(&server.url()).unwrap();
        guard.wait_for(|guard| guard.log().contains("VISIBLE").then_some(()));
        drive_page(&mut guard, &page, &evidence);
    }
    fs::write(evidence.join("finish"), []).unwrap();
    browser.close().unwrap();
    let status = guard.child.wait().unwrap();
    let log = guard.log();
    assert!(status.success() && log.contains("PASS"), "{log}");
}
