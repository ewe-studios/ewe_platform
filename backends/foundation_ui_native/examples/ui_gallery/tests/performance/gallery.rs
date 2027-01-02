//! Opt-in macOS Chrome measurements for a running Gallery server.
//!
//! Set `GALLERY_PERF_PORTS` to comma-separated loopback ports.
//! Set `GALLERY_PERF_OUTPUT` to an existing directory in the assigned worktree.
//! The browser opens a fresh profile per port and delivery mode.
//! `GALLERY_PERF_RELOADS` defaults to one warm reload per fixture.
//! `GALLERY_PERF_SAMPLES` defaults to twenty actions per action type.
//! Each sample includes a round trip by thumbnail. The hit point changes on each round trip.
//! The rapid phase measures the last click and the full three-click sequence separately.
//! Set `GALLERY_PERF_STARTUP_ONLY` to skip repeated input.
//! Set `GALLERY_PERF_MODES` to `local`, `remote`, or both separated by a comma.
//!
//! Resident memory includes shared mappings in each process total.
//! Browser processor counters omit activity after a process exits.
//! Page heap reports cover the attached page target and exclude the full browser.
#![cfg(all(target_os = "macos", feature = "browser-tests"))]

use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use base64::Engine as _;
use foundation_browser::{
    BrowserDriver, LaunchConfig, Page, RpcEngine, RpcEngineConfig, TestBrowserProfile, WireProtocol,
};
use foundation_context::Ctx;
use serde::Deserialize;
use serde_json::{json, Value};

const IMAGES: [&str; 3] = ["Coast", "Forest", "Dunes"];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BrowserProcess {
    id: u64,
    #[serde(rename = "type")]
    kind: String,
    cpu_time: f64,
}

fn browser_processes(engine: &RpcEngine) -> Vec<BrowserProcess> {
    let mut reply = engine
        .call("SystemInfo.getProcessInfo", json!({}), None)
        .expect("read Chromium processor counters");
    serde_json::from_value(reply["processInfo"].take()).expect("decode Chromium process list")
}

fn connect(profile: &TestBrowserProfile) -> RpcEngine {
    let record =
        fs::read_to_string(profile.path().join("DevToolsActivePort")).expect("read test endpoint");
    let mut lines = record.lines();
    let port: u16 = lines.next().unwrap().parse().unwrap();
    let path = lines.next().unwrap();
    assert!(path.starts_with("/devtools/browser/"));
    let endpoint = format!("ws://127.0.0.1:{port}{path}");
    RpcEngine::connect(&endpoint, RpcEngineConfig::default()).expect("connect Foundation CDP")
}

fn performance_session(engine: &RpcEngine) -> String {
    let reply = engine.call("Target.getTargets", json!({}), None).unwrap();
    let target = reply["targetInfos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|target| {
            target["type"] == "page" && target["title"] == "Gallery performance test target"
        })
        .expect("locate the test tab");
    let reply = engine
        .call(
            "Target.attachToTarget",
            json!({"targetId": target["targetId"], "flatten": true}),
            None,
        )
        .unwrap();
    let session = reply["sessionId"].as_str().unwrap();
    engine
        .call("Page.enable", json!({}), Some(session))
        .unwrap();
    engine
        .call("Performance.enable", json!({}), Some(session))
        .unwrap();
    session.to_owned()
}

fn metrics(engine: &RpcEngine, session: &str) -> BTreeMap<String, f64> {
    let reply = engine
        .call("Performance.getMetrics", json!({}), Some(session))
        .unwrap();
    reply["metrics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|metric| {
            (
                metric["name"].as_str().unwrap().to_owned(),
                metric["value"].as_f64().unwrap(),
            )
        })
        .collect()
}

fn rss(root: u64) -> BTreeMap<u64, u64> {
    let snapshot = Command::new("ps")
        .args(["-axo", "pid=,ppid=,rss="])
        .output()
        .expect("read process resident memory");
    assert!(snapshot.status.success());
    let processes: Vec<(u64, u64, u64)> = String::from_utf8_lossy(&snapshot.stdout)
        .lines()
        .map(|line| {
            let mut columns = line.split_whitespace().map(|value| value.parse().unwrap());
            (
                columns.next().unwrap(),
                columns.next().unwrap(),
                columns.next().unwrap(),
            )
        })
        .collect();
    let mut owned = BTreeSet::from([root]);
    loop {
        let before = owned.len();
        for (pid, parent, _) in &processes {
            if owned.contains(parent) {
                owned.insert(*pid);
            }
        }
        if owned.len() == before {
            break;
        }
    }
    processes
        .into_iter()
        .filter(|(pid, _, _)| owned.contains(pid))
        .map(|(pid, _, kb)| (pid, kb * 1024))
        .collect()
}

fn report_cpu(label: &str, before: &[BrowserProcess], after: &[BrowserProcess], wall: Duration) {
    let once: BTreeMap<_, _> = before.iter().map(|p| (p.id, p.cpu_time)).collect();
    let mut seconds = BTreeMap::new();
    let mut started = 0;
    for process in after {
        let start = once.get(&process.id).copied().unwrap_or_else(|| {
            started += 1;
            0.
        });
        *seconds.entry(process.kind.as_str()).or_insert(0.) += (process.cpu_time - start).max(0.);
    }
    let exited = before
        .iter()
        .filter(|p| !after.iter().any(|a| a.id == p.id))
        .count();
    let total: f64 = seconds.values().sum();
    let cores = u32::try_from(thread::available_parallelism().unwrap().get()).unwrap();
    let percent_of_one = total / wall.as_secs_f64() * 100.;
    println!(
        "cpu phase={label} wall_ms={} cores={cores} one_core_percent={percent_of_one:.2} machine_percent={:.2} cpu_seconds={seconds:?} started={started} exited={exited}",
        wall.as_millis(), percent_of_one / f64::from(cores),
    );
}

fn import_images(page: &Page<'_>, source: &Path) {
    let names = IMAGES.map(|name| format!("{name}.jpg"));
    let storage = page.origin_storage();
    for (name, file) in IMAGES.iter().zip(&names) {
        let data = fs::read(source.join(file.to_ascii_lowercase())).unwrap();
        println!("fixture name={name} encoded_bytes={}", data.len());
        let encoded = base64::engine::general_purpose::STANDARD.encode(&data);
        storage
            .write_file_from_url(
                "Performance",
                file,
                &format!("data:image/jpeg;base64,{encoded}"),
            )
            .unwrap();
    }
    let files = names.each_ref().map(String::as_str);
    storage.provide_picker_files("Performance", &files).unwrap();
    page.locator("#file").click().unwrap();
    page.locator("#file-menu").expect().to_be_visible().unwrap();
    page.locator("#add-images").click().unwrap();
    page.locator("#thumbnails .thumbnail.local")
        .expect()
        .to_have_count(IMAGES.len())
        .unwrap();
}

fn wait_for_decoded_image(page: &Page<'_>, name: &str, timeout: Duration) {
    let selector = format!("#current-photo[aria-label={}]", json!(name));
    let image = page.wait_for_decoded_image(&selector, timeout).unwrap();
    page.locator("#photo-title")
        .expect()
        .to_have_text(name)
        .unwrap();
    println!(
        "decoded image name={name} width={} height={}",
        image.width, image.height
    );
}

fn measure(page: &Page<'_>, selector: &str, target: &str, timeout: Duration) -> f64 {
    let locator = page.locator(selector);
    locator.scroll_into_view().unwrap();
    let start = Instant::now();
    locator.click().unwrap();
    let dispatched = start.elapsed();
    wait_for_decoded_image(page, target, timeout);
    let total = start.elapsed().as_secs_f64() * 1000.;
    println!(
        "action={selector} dispatch_ms={:.2} decoded_visible_ms={total:.2}",
        dispatched.as_secs_f64() * 1000.
    );
    total
}

fn click_thumbnail_overlay(
    page: &Page<'_>,
    thumbnail: &str,
    child: &str,
    point: (f64, f64),
) {
    let button = page.locator(&format!("{thumbnail} > .thumbnail-select"));
    let target = page.locator(&format!("{thumbnail} > {child}"));
    button.scroll_into_view().unwrap();
    let button_bounds = button.bounding_box().unwrap();
    let target_bounds = target.bounding_box().unwrap();
    button
        .click_at_offset(
            target_bounds.x + target_bounds.width * point.0 - button_bounds.x,
            target_bounds.y + target_bounds.height * point.1 - button_bounds.y,
        )
        .unwrap();
}

/// Time each direction separately. Setup and title checks stay outside the timed interval.
fn thumbnail_round_trip(page: &Page<'_>, sample: usize, timeout: Duration) -> [f64; 2] {
    let points = [
        ("center", 0.5, 0.5),
        ("top-left", 0.1, 0.15),
        ("top-right", 0.9, 0.15),
        ("bottom-left", 0.1, 0.85),
        ("bottom-right", 0.9, 0.85),
        ("top", 0.5, 0.15),
        ("right", 0.9, 0.5),
        ("bottom", 0.5, 0.85),
        ("left", 0.1, 0.5),
        ("badge", 0.5, 0.5),
    ];
    let (point, x, y) = points[sample % points.len()];
    let child = if point == "badge" {
        ".source-tag"
    } else {
        "img"
    };
    [(IMAGES[0], IMAGES[1]), (IMAGES[1], IMAGES[0])].map(|(from, to)| {
        page.locator("#photo-title").expect().to_have_text(from).unwrap();
        let thumbnail = format!("#thumbnails .thumbnail.local:has(.thumbnail-select[aria-label='Show {to}'])");
        let image = format!("#current-photo[aria-label={}]", json!(to));
        let start = Instant::now();
        click_thumbnail_overlay(page, &thumbnail, child, (x, y));
        let dispatch = start.elapsed();
        if let Err(error) = page.wait_for_decoded_image(&image, timeout) {
        panic!(
            "Rapid sample {sample} from {from} to {to}, dispatch {dispatch:?}: {error}. \
             Title {:?}, selected {:?}, image {:?}, runtime error {:?}",
            page.locator("#photo-title").text(),
            page.locator("#thumbnails .is-current .thumbnail-select").attribute("aria-label"),
            page.locator("#current-photo").attribute("aria-label"),
            page.locator("#application").attribute("data-error"),
        );
    }
        let total = start.elapsed().as_secs_f64() * 1000.;
        page.locator("#photo-title").expect().to_have_text(to).unwrap();
        page.locator(&format!("{thumbnail}.is-current")).expect().to_be_visible().unwrap();
        println!(
            "action=thumbnail point={point} sample={sample} from={from} to={to} dispatch_ms={:.2} decoded_visible_ms={total:.2}",
            dispatch.as_secs_f64() * 1000.
        );
        total
    })
}

fn print_quantiles(label: &str, samples: &mut [f64]) {
    samples.sort_by(f64::total_cmp);
    let median = f64::midpoint(samples[(samples.len() - 1) / 2], samples[samples.len() / 2]);
    let rank = (samples.len() * 95).div_ceil(100);
    println!(
        "latency action={label} count={} median_ms={median:.2} p95_ms={:.2}",
        samples.len(),
        samples[rank - 1]
    );
}

fn startup(
    page: &Page<'_>,
    engine: &RpcEngine,
    session: &str,
    events: &foundation_browser::jsonrpc::EventSub,
    url: &str,
    populated: bool,
    reload: bool,
) {
    let loaded = reload.then(|| engine.subscribe("Page.loadEventFired"));
    let started = Instant::now();
    if let Some(loaded) = loaded {
        engine
            .call("Page.reload", json!({"ignoreCache":false}), Some(session))
            .unwrap();
        loaded
            .recv_timeout(Duration::from_secs(15))
            .expect("wait for the reloaded page");
    } else {
        page.goto(url).unwrap();
    }
    let load_ms = started.elapsed().as_secs_f64() * 1000.;
    page.locator("#application")
        .expect()
        .timeout(Duration::from_secs(15))
        .to_have_attribute("data-ready", "true")
        .unwrap();
    let ready_ms = started.elapsed().as_secs_f64() * 1000.;
    let decoded_ms = populated.then(|| {
        wait_for_decoded_image(page, IMAGES[0], Duration::from_secs(5));
        started.elapsed().as_secs_f64() * 1000.
    });
    // Take the last candidate after a quiet paint window with no pointer input.
    thread::sleep(Duration::from_millis(1200));
    engine
        .call("DOM.getDocument", json!({"depth":0}), Some(session))
        .unwrap();
    let marks: Vec<_> = events.try_iter().collect();
    let navigation = serde_json::to_value(page.navigation_performance().unwrap()).unwrap();
    for record in &marks {
        if let Some(id) = record
            .pointer("/event/lcpDetails/nodeId")
            .and_then(Value::as_u64)
        {
            let node = engine.call(
                "DOM.describeNode",
                json!({"backendNodeId":id}),
                Some(session),
            );
            println!("LCP node={node:?}");
        }
    }
    println!("startup populated={populated} reload={reload} page_load_ms={load_ms:.2} ready_ms={ready_ms:.2} first_decoded_ms={decoded_ms:?} timeline={marks:?} timings={navigation}");
}

fn run(port: u16, mode: &str, count: usize, output: &Path) {
    let url = format!("http://127.0.0.1:{port}/?mode={mode}");
    let ctx = Ctx::host();
    let profile = TestBrowserProfile::create(output, &ctx).unwrap();
    let browser = BrowserDriver::launch(
        LaunchConfig::chromium()
            .headless(true)
            .test_profile(profile.clone())
            .ctx(ctx),
    )
    .unwrap();
    let page = browser.new_page().unwrap();
    page.set_viewport(1440, 960).unwrap();
    let marker = "data:text/html,<title>Gallery performance test target</title>";
    page.goto(marker).unwrap();
    let engine = connect(&profile);
    let version = engine.call("Browser.getVersion", json!({}), None).unwrap();
    println!("case port={port} mode={mode} browser={version} viewport=1440x960");
    let session = performance_session(&engine);
    let lcp = engine.subscribe("PerformanceTimeline.timelineEventAdded");
    engine
        .call(
            "PerformanceTimeline.enable",
            json!({"eventTypes":["largest-contentful-paint"]}),
            Some(&session),
        )
        .unwrap();
    let reloads = env::var("GALLERY_PERF_RELOADS").map_or(1, |n| n.parse::<usize>().unwrap());
    for sample in 0..=reloads {
        println!(
            "reload fixture=empty sample={sample} profile_cold={}",
            sample == 0
        );
        startup(&page, &engine, &session, &lcp, &url, false, sample > 0);
    }
    page.locator("#sync.synced")
        .expect()
        .to_be_visible()
        .unwrap();
    let pre_import = browser_processes(&engine);
    let root = pre_import
        .iter()
        .find(|process| process.kind == "browser")
        .unwrap()
        .id;
    println!("empty_view_rss_bytes={:?}", rss(root));
    import_images(&page, Path::new(env!("EWE_GALLERY_DESIGN_DIR")));
    let timeout = Duration::from_secs(5);
    wait_for_decoded_image(&page, IMAGES[0], timeout);
    while lcp.try_recv().is_ok() {}
    for sample in 0..reloads {
        println!("reload fixture=populated sample={sample} profile_cold=false");
        startup(&page, &engine, &session, &lcp, &url, true, true);
    }
    if env::var_os("GALLERY_PERF_STARTUP_ONLY").is_some() {
        drop(engine);
        drop(page);
        browser.close().unwrap();
        restart_populated(&profile, &url);
        return;
    }

    measure_actions(&page, &engine, &session, root, count, timeout);
    drop(engine);
    drop(page);
    browser.close().unwrap();
    restart_populated(&profile, &url);
}

fn measure_actions(
    page: &Page<'_>,
    engine: &RpcEngine,
    session: &str,
    root: u64,
    count: usize,
    timeout: Duration,
) {
    let idle_before = browser_processes(engine);
    let idle_start = Instant::now();
    thread::sleep(Duration::from_millis(750));
    let before = browser_processes(engine);
    report_cpu("idle", &idle_before, &before, idle_start.elapsed());
    let mut thumbnails = Vec::with_capacity(count);
    let mut arrows = Vec::with_capacity(count);
    let mut alternating = Vec::with_capacity(count * 2);
    sample_resources(engine, session, root, "input", || {
        for sample in 0..count {
            thumbnails.push(measure(
                page,
                ".thumbnail:has([aria-label='Show Forest']) > .thumbnail-select",
                "Forest",
                timeout,
            ));
            arrows.push(measure(page, "#previous", "Coast", timeout));
            alternating.extend(thumbnail_round_trip(page, sample, timeout));
        }
    });
    print_quantiles("image-center", &mut thumbnails);
    print_quantiles("previous", &mut arrows);
    print_quantiles("thumbnail-alternating", &mut alternating);

    let mut final_click = Vec::with_capacity(count * 2);
    let mut sequence = Vec::with_capacity(count * 2);
    sample_resources(engine, session, root, "rapid", || {
        for sample in 0..count {
            for (from, to) in [("Coast", "Dunes"), ("Dunes", "Coast")] {
                let (last, total) = rapid_selection(page, from, to, timeout, sample);
                final_click.push(last);
                sequence.push(total);
            }
        }
    });
    print_quantiles("rapid-final-click", &mut final_click);
    print_quantiles("rapid-sequence", &mut sequence);
}

fn rapid_selection(
    page: &Page<'_>,
    from: &str,
    to: &str,
    timeout: Duration,
    sample: usize,
) -> (f64, f64) {
    page.locator("#photo-title")
        .expect()
        .to_have_text(from)
        .unwrap();
    let [first, old, last] = ["Forest", from, to].map(|name| {
        format!("#thumbnails .thumbnail.local:has(.thumbnail-select[aria-label='Show {name}'])")
    });
    let image = format!("#current-photo[aria-label='{to}']");
    let start = Instant::now();
    click_thumbnail_overlay(page, &first, "img", (0.5, 0.5));
    click_thumbnail_overlay(page, &old, ".source-tag", (0.5, 0.5));
    let final_start = Instant::now();
    click_thumbnail_overlay(page, &last, "img", (0.5, 0.5));
    let dispatch = start.elapsed();
    if let Err(error) = page.wait_for_decoded_image(&image, timeout) {
        panic!(
            "Rapid sample {sample} from {from} to {to}, dispatch {dispatch:?}: {error}. \
             Title {:?}, selected {:?}, image {:?}, runtime error {:?}",
            page.locator("#photo-title").text(),
            page.locator("#thumbnails .is-current .thumbnail-select")
                .attribute("aria-label"),
            page.locator("#current-photo").attribute("aria-label"),
            page.locator("#application").attribute("data-error"),
        );
    }
    let end = Instant::now();
    let total = end.duration_since(start).as_secs_f64() * 1000.;
    let final_click = end.duration_since(final_start).as_secs_f64() * 1000.;
    page.locator("#photo-title")
        .expect()
        .to_have_text(to)
        .unwrap();
    page.locator(&format!("{last}.is-current"))
        .expect()
        .to_be_visible()
        .unwrap();
    assert_eq!(
        page.locator("#application")
            .attribute("data-error")
            .unwrap(),
        None
    );
    println!(
        "action=rapid sample={sample} from={from} to={to} dispatch_ms={:.2} final_click_ms={final_click:.2} decoded_visible_ms={total:.2}",
        dispatch.as_secs_f64() * 1000.
    );
    (final_click, total)
}

fn sample_resources(engine: &RpcEngine, session: &str, root: u64, phase: &str, run: impl FnOnce()) {
    let before = browser_processes(engine);
    let initial_rss = rss(root);
    let initial_metrics = metrics(engine, session);
    let (stop, stopped) = mpsc::channel();
    let start = Instant::now();
    let (peak, sample_count) = thread::scope(|scope| {
        let stop = stop;
        let sampler = scope.spawn(move || {
            let mut count = 0;
            let mut peak = BTreeMap::new();
            while stopped
                .recv_timeout(Duration::from_millis(80))
                .is_err_and(|error| error == mpsc::RecvTimeoutError::Timeout)
            {
                let current = rss(root);
                count += 1;
                if current.values().sum::<u64>() > peak.values().sum::<u64>() {
                    peak = current;
                }
            }
            (peak, count)
        });
        run();
        stop.send(()).unwrap();
        sampler.join().unwrap()
    });
    let end = browser_processes(engine);
    let end_rss = rss(root);
    let end_metrics = metrics(engine, session);
    report_cpu(phase, &before, &end, start.elapsed());
    let peak_rss = [&initial_rss, &peak, &end_rss]
        .into_iter()
        .max_by_key(|sample| sample.values().sum::<u64>())
        .unwrap();
    for (point, map) in [
        ("idle", &initial_rss),
        ("observed_peak", peak_rss),
        ("end", &end_rss),
    ] {
        let total: u64 = map.values().sum();
        println!("rss workload={phase} phase={point} bytes={total} per_pid={map:?}");
    }
    println!(
        "rss workload={phase} sample_count={sample_count} browser_pids_end={:?}",
        end.iter()
            .map(|p| (p.id, p.kind.as_str()))
            .collect::<Vec<_>>()
    );
    println!("performance workload={phase} idle={initial_metrics:?} end={end_metrics:?}");
}

fn restart_populated(profile: &TestBrowserProfile, url: &str) {
    let browser = BrowserDriver::launch(
        LaunchConfig::chromium()
            .headless(true)
            .test_profile(profile.clone())
            .ctx(Ctx::host()),
    )
    .unwrap();
    let page = browser.new_page().unwrap();
    page.set_viewport(1440, 960).unwrap();
    page.goto("data:text/html,<title>Gallery performance test target</title>")
        .unwrap();
    let engine = connect(profile);
    let session = performance_session(&engine);
    engine
        .call("Network.clearBrowserCache", json!({}), Some(&session))
        .unwrap();
    let lcp = engine.subscribe("PerformanceTimeline.timelineEventAdded");
    engine
        .call(
            "PerformanceTimeline.enable",
            json!({"eventTypes":["largest-contentful-paint"]}),
            Some(&session),
        )
        .unwrap();
    println!("restart fixture=populated browser_process_cold=true cleared_http_cache=true");
    startup(&page, &engine, &session, &lcp, url, true, false);
    drop(engine);
    drop(page);
    browser.close().unwrap();
}

#[test]
#[ignore = "requires explicitly selected running Gallery loopback ports"]
fn gallery_click_performance() {
    let ports = env::var("GALLERY_PERF_PORTS").expect("set comma-separated loopback ports");
    let count = env::var("GALLERY_PERF_SAMPLES")
        .map_or(20, |n| n.parse::<usize>().expect("positive sample count"));
    assert!(count >= 1);
    let output = PathBuf::from(env::var_os("GALLERY_PERF_OUTPUT").expect("set evidence directory"));
    for port in ports.split(',') {
        let port = port.parse::<u16>().expect("valid loopback port");
        for mode in env::var("GALLERY_PERF_MODES")
            .unwrap_or_else(|_| "local,remote".to_string())
            .split(',')
        {
            assert!(["local", "remote"].contains(&mode));
            run(port, mode, count, &output);
        }
    }
}
