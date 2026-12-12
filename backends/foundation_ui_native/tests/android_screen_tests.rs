use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc, Mutex,
};

use foundation_context::Ctx;
use foundation_tasks::{
    Cancellation, OutputStream, ProcessCommand, TaskContext, TaskEnv, TaskError, TaskOutput,
    TaskProcess, TaskResult,
};
use foundation_ui_native::tasks::{
    device::{android::Screen, Options},
    NativeBuildEnv,
};
use futures_util::future::BoxFuture;

const REPORT: &str = "/data/local/tmp/example.xml";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

#[derive(Default)]
struct Android {
    reports: AtomicUsize,
    removed: AtomicUsize,
    commands: Mutex<Vec<Vec<String>>>,
    fail_report: AtomicBool,
}

impl TaskProcess for Android {
    fn run(
        &self,
        command: ProcessCommand,
        output: Arc<dyn TaskOutput>,
        _: Cancellation,
    ) -> BoxFuture<'_, TaskResult> {
        Box::pin(async move {
            let args: Vec<_> = command
                .args
                .iter()
                .map(|arg| arg.to_str().unwrap())
                .collect();
            self.commands
                .lock()
                .unwrap()
                .push(args.iter().map(|arg| (*arg).to_owned()).collect());
            if matches!(args.as_slice(), ["-s", "selected", "shell", "cat", REPORT])
                && self.fail_report.load(Ordering::Relaxed)
            {
                return Err(TaskError::operation("report read failed"));
            }
            let bytes = match args.as_slice() {
                ["-s", "selected", "shell", "uiautomator", "dump", REPORT] => {
                    REPORT.as_bytes().to_vec()
                }
                ["-s", "selected", "shell", "cat", REPORT] => {
                    let poll = self.reports.fetch_add(1, Ordering::Relaxed);
                    let text = if poll > 1 { "Updated" } else { "Initial" };
                    format!(r#"<hierarchy>
                    <node package="other" resource-id="upper" text="Ignore" bounds="[1,1][9,9]" />
                    <node package="example" class="android.widget.TextView" resource-id="upper" text="Same &amp; stable" bounds="[10,20][90,50]" />
                    <node package="example" class="android.widget.TextView" resource-id="example:id/lower" text="{text}" bounds="[10,80][90,110]" />
                    </hierarchy>"#).into_bytes()
                }
                ["-s", "selected", "shell", "cmd", "package", "resolve-activity", "--brief", "-a", "android.intent.action.MAIN", "-c", "android.intent.category.LAUNCHER", "-p", "example"] => {
                    b"priority=0\nexample/example.Main\n".to_vec()
                }
                ["-s", "selected", "shell", "am", "start", "-W", "-n", "example/example.Main", ..] => {
                    b"Starting: Intent { cmp=example/example.Main }\n".to_vec()
                }
                ["-s", "selected", "shell", "rm", "-f", REPORT] => {
                    self.removed.fetch_add(1, Ordering::Relaxed);
                    Vec::new()
                }
                ["-s", "selected", "shell", "dumpsys", "window", "displays"] => {
                    b"mCurrentFocus=Window{bada55 u0 example/example.Main}\n".to_vec()
                }
                ["-s", "selected", "exec-out", "screencap", "-p"] => PNG.to_vec(),
                ["-s", "selected", "install", "-r", "fixture.apk"]
                | ["-s", "selected", "uninstall", "example"]
                | ["-s", "selected", "shell", "input", "tap", "50", "35"] => Vec::new(),
                ["-PeweAndroidLibrary=/library", "--console=plain", "-PeweFixtureSuffix=.test", "assembleDebug"] => {
                    Vec::new()
                }
                _ => panic!("unexpected Android command: {args:?}"),
            };
            output
                .write(OutputStream::Stdout, &bytes)
                .await
                .map_err(TaskError::operation)
        })
    }
}

#[foundation_core::valtron::valtron_test]
async fn named_observation_waits_for_one_changed_element_in_the_selected_window() {
    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system).unwrap();
    ctx.store(NativeBuildEnv::new(".".into()));
    let android = Arc::new(Android::default());
    let output = TaskEnv::native(&ctx).output;
    ctx.store(TaskEnv {
        process: android.clone(),
        output,
        cancellation: Cancellation::new(),
    });
    let ctx = TaskContext::new(ctx);
    let options = Options::default().with_value("EWE_ANDROID_VIEW_POLL_MS", "1");
    let screen = Screen::configured(
        &ctx,
        ProcessCommand::new("adb").args(["-s", "selected"]),
        "example",
        &options,
    )
    .unwrap();
    let initial = screen
        .observe_named(REPORT, &["upper", "lower"], None)
        .await
        .unwrap();
    let updated = screen
        .observe_named(
            REPORT,
            &["upper", "lower"],
            Some(("lower", &initial.elements["lower"].text)),
        )
        .await
        .unwrap();
    assert_eq!(updated.window, "bada55");
    assert_eq!(updated.window, initial.window);
    assert_eq!(updated.elements["upper"], initial.elements["upper"]);
    assert_eq!(updated.elements["upper"].text, "Same & stable");
    assert_eq!(updated.elements["upper"].bounds, [10, 20, 90, 50]);
    assert_eq!(initial.elements["lower"].text, "Initial");
    assert_eq!(updated.elements["lower"].text, "Updated");
    assert_eq!(updated.elements["lower"].bounds, [10, 80, 90, 110]);
    assert_eq!(
        updated.visible_text,
        vec!["Same & stable".to_owned(), "Updated".to_owned()]
    );
    assert_eq!(screen.screenshot().await.unwrap(), PNG);
    assert_eq!(android.reports.load(Ordering::Relaxed), 3);
    assert_eq!(android.removed.load(Ordering::Relaxed), 2);
    let capture = tempfile::tempdir().unwrap();
    let path = capture.path().join("captures/screen.png");
    screen.screenshot_to(&path).await.unwrap();
    assert_eq!(std::fs::read(path).unwrap(), PNG);
}

#[foundation_core::valtron::valtron_test]
async fn launches_the_selected_package_through_its_launcher_and_string_extras() {
    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system).unwrap();
    ctx.store(NativeBuildEnv::new(".".into()));
    let android = Arc::new(Android::default());
    let output = TaskEnv::native(&ctx).output;
    ctx.store(TaskEnv {
        process: android.clone(),
        output,
        cancellation: Cancellation::new(),
    });
    let ctx = TaskContext::new(ctx);
    let screen = Screen::configured(
        &ctx,
        ProcessCommand::new("adb").args(["-s", "selected"]),
        "example",
        &Options::default(),
    )
    .unwrap();
    screen.launch_launcher(&[]).await.unwrap();
    screen
        .launch_component(
            "example/example.Main",
            &[("server", "http://127.0.0.1:9000")],
        )
        .await
        .unwrap();
    assert!(screen
        .launch_component("other/other.Main", &[])
        .await
        .is_err());
    let commands = android.commands.lock().unwrap();
    assert_eq!(commands.len(), 3);
    assert!(commands[1]
        .windows(2)
        .any(|args| args[0] == "-n" && args[1] == "example/example.Main"));
    assert!(commands[1].ends_with(&[
        "android.intent.action.MAIN".into(),
        "-c".into(),
        "android.intent.category.LAUNCHER".into(),
    ]));
    assert!(commands[2].ends_with(&[
        "--es".into(),
        "server".into(),
        "http://127.0.0.1:9000".into(),
    ]));
}

#[foundation_core::valtron::valtron_test]
async fn removes_the_device_report_when_observation_fails() {
    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system).unwrap();
    ctx.store(NativeBuildEnv::new(".".into()));
    let android = Arc::new(Android::default());
    android.fail_report.store(true, Ordering::Relaxed);
    let output = TaskEnv::native(&ctx).output;
    ctx.store(TaskEnv {
        process: android.clone(),
        output,
        cancellation: Cancellation::new(),
    });
    let ctx = TaskContext::new(ctx);
    let screen = Screen::configured(
        &ctx,
        ProcessCommand::new("adb").args(["-s", "selected"]),
        "example",
        &Options::default(),
    )
    .unwrap();
    assert!(screen.visible_text(REPORT).await.is_err());
    assert_eq!(android.removed.load(Ordering::Relaxed), 1);
}

#[foundation_core::valtron::valtron_test]
async fn taps_a_named_control_and_captures_the_matching_report() {
    use foundation_ui_native::tasks::device::android::ApplicationSession;
    use std::time::Duration;
    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system).unwrap();
    ctx.store(NativeBuildEnv::new(".".into()));
    let android = Arc::new(Android::default());
    ctx.store(TaskEnv {
        process: android.clone(),
        output: TaskEnv::native(&ctx).output,
        cancellation: Cancellation::new(),
    });
    let session = ApplicationSession::open(
        &TaskContext::new(ctx),
        ProcessCommand::new("adb").args(["-s", "selected"]),
        &Options::default().with_value("EWE_ANDROID_VIEW_POLL_MS", "1"),
        "fixture.apk",
        "example",
        None,
    )
    .await
    .unwrap();
    session.tap_named("upper").await.unwrap();
    let (text, image) = session
        .wait_for_capture(&["lower"], Duration::from_secs(5), |observation, _| {
            let text = &observation.elements["lower"].text;
            Ok((text == "Updated").then(|| text.clone()))
        })
        .await
        .unwrap();
    assert_eq!(text, "Updated");
    assert_eq!(image, PNG);
    assert!(session
        .wait_for_capture::<()>(&[], Duration::ZERO, |_, _| Ok(None))
        .await
        .is_err());
    session.close().await.unwrap();
}

#[foundation_core::valtron::valtron_test]
async fn gradle_fixture_uses_the_supplied_library_and_checks_its_package() {
    use foundation_ui_native::tasks::device::android::build_apk_with;
    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system).unwrap();
    ctx.store(TaskEnv {
        process: Arc::new(Android::default()),
        output: TaskEnv::native(&ctx).output,
        cancellation: Cancellation::new(),
    });
    let ctx = TaskContext::new(ctx);
    let root = tempfile::tempdir().unwrap();
    let output = std::path::Path::new("result.apk");
    let gradle = ProcessCommand::new("custom-gradle").arg("-PeweAndroidLibrary=/library");
    assert!(
        build_apk_with(&ctx, gradle.clone(), root.path(), ".test", output)
            .await
            .is_err()
    );
    std::fs::write(root.path().join(output), []).unwrap();
    assert_eq!(
        build_apk_with(&ctx, gradle, root.path(), ".test", output)
            .await
            .unwrap(),
        root.path().join(output)
    );
}
