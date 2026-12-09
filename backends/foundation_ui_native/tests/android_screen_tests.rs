use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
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

const REPORT: &str = "/data/local/tmp/fixture.xml";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

#[derive(Default)]
struct Android(AtomicUsize, AtomicUsize);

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
            let bytes = match args.as_slice() {
                ["-s", "selected", "shell", "uiautomator", "dump", REPORT] => {
                    REPORT.as_bytes().to_vec()
                }
                ["-s", "selected", "shell", "cat", REPORT] => {
                    let poll = self.0.fetch_add(1, Ordering::Relaxed);
                    let text = if poll > 1 { "Updated" } else { "Initial" };
                    format!(r#"<hierarchy>
                    <node package="other" resource-id="upper" text="Ignore" bounds="[1,1][9,9]" />
                    <node package="example" resource-id="upper" text="Same &amp; stable" bounds="[10,20][90,50]" />
                    <node package="example" resource-id="example:id/lower" text="{text}" bounds="[10,80][90,110]" />
                    </hierarchy>"#).into_bytes()
                }
                ["-s", "selected", "shell", "rm", "-f", REPORT] => {
                    self.1.fetch_add(1, Ordering::Relaxed);
                    Vec::new()
                }
                ["-s", "selected", "shell", "dumpsys", "window", "displays"] => {
                    b"mCurrentFocus=Window{bada55 u0 example/example.Main}\n".to_vec()
                }
                ["-s", "selected", "exec-out", "screencap", "-p"] => PNG.to_vec(),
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
    assert_eq!(screen.screenshot().await.unwrap(), PNG);
    assert_eq!(android.0.load(Ordering::Relaxed), 3);
    assert_eq!(android.1.load(Ordering::Relaxed), 2);
}
