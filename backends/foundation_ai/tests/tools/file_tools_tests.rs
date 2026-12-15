//! Standard file tools (read/write/edit) over an in-memory VFS — spec-60 F05–F07.
//! Offline and deterministic: `MemoryFs` is the swappable FS base.

use std::sync::Arc;

use foundation_ai::agentic::tool_impl::{ToolError, ToolImpl};
use foundation_ai::agentic::tools::files::{EditTool, ReadTool, WriteTool};
use foundation_ai::types::ToolArguments;
use foundation_nativeapis::shared::vfs::AsyncVfsFileSystem;
use foundation_nativeapis::MemoryFs;

fn args(pairs: &[(&str, &str)]) -> ToolArguments {
    pairs
        .iter()
        .map(|(k, v)| {
            (
                (*k).to_string(),
                serde_json::Value::String((*v).to_string()),
            )
        })
        .collect()
}

fn text_of(r: &foundation_ai::agentic::tool_impl::ToolCallResult) -> String {
    match &r.content {
        foundation_ai::types::UserModelContent::Text(t) => t.content.clone(),
        foundation_ai::types::UserModelContent::Image(_) => String::new(),
    }
}

/// Seed a `MemoryFs` with a file at `path`.
async fn fs_with(path: &str, content: &str) -> Arc<MemoryFs> {
    let fs = Arc::new(MemoryFs::new(foundation_context::Ctx::fixed(
        std::sync::Arc::new(foundation_context::MonotonicClock::new()),
    )));
    fs.write_file_async(path.to_string(), content.as_bytes().to_vec())
        .await
        .expect("seed write");
    fs
}

// ---------------------------------------------------------------------------
// ReadTool

#[test]
fn read_whole_file() {
    futures_lite::future::block_on(async {
        let fs = fs_with("/a.txt", "hello\nworld\n").await;
        let tool = ReadTool::new(fs);
        let out = tool
            .execute(foundation_context::Ctx::host(), args(&[("path", "/a.txt")]))
            .await
            .expect("read ok");
        assert_eq!(text_of(&out), "hello\nworld\n");
    });
}

#[test]
fn read_line_range() {
    futures_lite::future::block_on(async {
        let fs = fs_with("/a.txt", "l1\nl2\nl3\nl4\n").await;
        let tool = ReadTool::new(fs);
        let mut a = args(&[("path", "/a.txt")]);
        a.insert("offset".into(), serde_json::json!(2));
        a.insert("limit".into(), serde_json::json!(2));
        let out = tool
            .execute(foundation_context::Ctx::host(), a)
            .await
            .expect("read ok");
        assert_eq!(text_of(&out), "l2\nl3");
    });
}

#[test]
fn read_missing_file_errors() {
    futures_lite::future::block_on(async {
        let fs = Arc::new(MemoryFs::new(foundation_context::Ctx::fixed(
            std::sync::Arc::new(foundation_context::MonotonicClock::new()),
        )));
        let tool = ReadTool::new(fs);
        let err = tool
            .execute(foundation_context::Ctx::host(), args(&[("path", "/nope")]))
            .await
            .unwrap_err();
        assert!(matches!(err, ToolError::Execution { .. }));
    });
}

#[test]
fn read_missing_path_arg_errors() {
    futures_lite::future::block_on(async {
        let tool = ReadTool::new(Arc::new(MemoryFs::new(foundation_context::Ctx::fixed(
            std::sync::Arc::new(foundation_context::MonotonicClock::new()),
        ))));
        let err = tool
            .execute(foundation_context::Ctx::host(), ToolArguments::new())
            .await
            .unwrap_err();
        assert!(matches!(err, ToolError::InvalidArguments { .. }));
    });
}

// ---------------------------------------------------------------------------
// WriteTool

#[test]
fn write_creates_then_read_back() {
    futures_lite::future::block_on(async {
        let fs = Arc::new(MemoryFs::new(foundation_context::Ctx::fixed(
            std::sync::Arc::new(foundation_context::MonotonicClock::new()),
        )));
        let write = WriteTool::new(fs.clone());
        let out = write
            .execute(
                foundation_context::Ctx::host(),
                args(&[("path", "/new.txt"), ("content", "data")]),
            )
            .await
            .expect("write ok");
        assert!(text_of(&out).contains("4 bytes"));

        let read = ReadTool::new(fs);
        let back = read
            .execute(
                foundation_context::Ctx::host(),
                args(&[("path", "/new.txt")]),
            )
            .await
            .expect("read");
        assert_eq!(text_of(&back), "data");
    });
}

#[test]
fn write_overwrites() {
    futures_lite::future::block_on(async {
        let fs = fs_with("/f.txt", "old").await;
        WriteTool::new(fs.clone())
            .execute(
                foundation_context::Ctx::host(),
                args(&[("path", "/f.txt"), ("content", "new content")]),
            )
            .await
            .expect("overwrite");
        let back = ReadTool::new(fs)
            .execute(foundation_context::Ctx::host(), args(&[("path", "/f.txt")]))
            .await
            .unwrap();
        assert_eq!(text_of(&back), "new content");
    });
}

// ---------------------------------------------------------------------------
// EditTool

#[test]
fn edit_unique_replace() {
    futures_lite::future::block_on(async {
        let fs = fs_with("/e.txt", "foo bar baz").await;
        let edit = EditTool::new(fs.clone());
        edit.execute(
            foundation_context::Ctx::host(),
            args(&[
                ("path", "/e.txt"),
                ("old_string", "bar"),
                ("new_string", "QUX"),
            ]),
        )
        .await
        .expect("edit ok");
        let back = ReadTool::new(fs)
            .execute(foundation_context::Ctx::host(), args(&[("path", "/e.txt")]))
            .await
            .unwrap();
        assert_eq!(text_of(&back), "foo QUX baz");
    });
}

#[test]
fn edit_absent_string_errors() {
    futures_lite::future::block_on(async {
        let fs = fs_with("/e.txt", "hello").await;
        let err = EditTool::new(fs)
            .execute(
                foundation_context::Ctx::host(),
                args(&[
                    ("path", "/e.txt"),
                    ("old_string", "missing"),
                    ("new_string", "x"),
                ]),
            )
            .await
            .unwrap_err();
        assert!(matches!(err, ToolError::Execution { .. }));
    });
}

#[test]
fn edit_nonunique_without_replace_all_errors() {
    futures_lite::future::block_on(async {
        let fs = fs_with("/e.txt", "a a a").await;
        let err = EditTool::new(fs)
            .execute(
                foundation_context::Ctx::host(),
                args(&[("path", "/e.txt"), ("old_string", "a"), ("new_string", "b")]),
            )
            .await
            .unwrap_err();
        assert!(
            matches!(err, ToolError::Execution { ref reason, .. } if reason.contains("not unique")),
            "non-unique without replace_all must error: {err:?}"
        );
    });
}

#[test]
fn edit_replace_all() {
    futures_lite::future::block_on(async {
        let fs = fs_with("/e.txt", "a a a").await;
        let mut a = args(&[
            ("path", "/e.txt"),
            ("old_string", "a"),
            ("new_string", "b"),
            ("replace_all", "true"),
        ]);
        a.insert(
            "replace_all".into(),
            serde_json::Value::String("true".into()),
        );
        EditTool::new(fs.clone())
            .execute(foundation_context::Ctx::host(), a)
            .await
            .expect("replace_all ok");
        let back = ReadTool::new(fs)
            .execute(foundation_context::Ctx::host(), args(&[("path", "/e.txt")]))
            .await
            .unwrap();
        assert_eq!(text_of(&back), "b b b");
    });
}

/// The tool `definition()` exposes the right name + category (fills its `ToolDeclarations` slot).
#[test]
fn tool_definitions_expose_names_and_categories() {
    let fs = Arc::new(MemoryFs::new(foundation_context::Ctx::fixed(
        std::sync::Arc::new(foundation_context::MonotonicClock::new()),
    )));
    assert_eq!(ReadTool::new(fs.clone()).definition().name(), "read");
    assert_eq!(
        ReadTool::new(fs.clone()).definition().category().unwrap(),
        "read"
    );
    assert_eq!(WriteTool::new(fs.clone()).definition().name(), "write");
    assert_eq!(
        WriteTool::new(fs.clone()).definition().category().unwrap(),
        "write"
    );
    assert_eq!(EditTool::new(fs.clone()).definition().name(), "edit");
    assert_eq!(EditTool::new(fs).definition().category().unwrap(), "edit");
}

// ---------------------------------------------------------------------------
// BashTool (F08) — native shell exec

#[cfg(not(target_family = "wasm"))]
mod bash {
    use super::*;
    use foundation_ai::agentic::tools::files::BashTool;

    use foundation_context::Ctx;
    use foundation_core::valtron::valtron_test;
    use foundation_tasks::{NativeProcess, ProcessConfig, TaskEnv};

    fn native_context() -> Ctx {
        let ctx = foundation_core::env::try_host().expect("host context");
        let mut tasks = TaskEnv::native(&ctx.fork());
        tasks.process = Arc::new(NativeProcess::new(ProcessConfig::default()));
        ctx.store(tasks);
        ctx
    }

    #[valtron_test]
    async fn bash_captures_stdout_and_exit() {
        let out = BashTool::new()
            .execute(
                native_context(),
                args(&[("command", "echo hello-from-bash")]),
            )
            .await
            .expect("bash ok");
        let text = text_of(&out);
        assert!(text.contains("hello-from-bash"), "stdout captured: {text}");
        assert!(text.contains("exit_code: 0"), "exit code captured: {text}");
    }

    #[valtron_test]
    async fn bash_captures_nonzero_exit_and_stderr() {
        #[cfg(windows)]
        let command = "echo oops 1>&2 & exit /b 3";
        #[cfg(not(windows))]
        let command = "echo oops >&2; exit 3";
        let out = BashTool::new()
            .execute(native_context(), args(&[("command", command)]))
            .await
            .expect("bash runs");
        let text = text_of(&out);
        assert!(text.contains("exit_code: 3"), "nonzero exit: {text}");
        assert!(text.contains("oops"), "stderr captured: {text}");
    }

    #[cfg(windows)]
    #[valtron_test]
    async fn bash_preserves_the_windows_command_and_its_quoted_arguments() {
        let command = r#""%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -Command "[Console]::WriteLine('value with spaces & punctuation')" && exit /b 7"#;
        let out = BashTool::new()
            .execute(native_context(), args(&[("command", command)]))
            .await
            .expect("bash runs the Windows command");
        let text = text_of(&out);
        assert!(
            text.lines()
                .any(|line| line == "value with spaces & punctuation"),
            "{text}"
        );
        assert!(text.contains("exit_code: 7"), "{text}");
    }

    fn slow_command() -> &'static str {
        #[cfg(not(windows))]
        return "sh -c 'touch child-started; sleep 3; touch child-survived' & wait";
        #[cfg(windows)]
        return "powershell.exe -NoProfile -NonInteractive -Command \"New-Item child-started; Start-Sleep -Seconds 3; New-Item child-survived\"";
    }

    struct DeadlineAfterChildStart {
        timer: Arc<dyn foundation_context::env::Timer>,
        markers: [std::path::PathBuf; 2],
    }

    impl foundation_context::env::Timer for DeadlineAfterChildStart {
        fn sleep_until(
            &self,
            ctx: Ctx,
            deadline: foundation_context::Instant,
        ) -> foundation_context::env::TimerFuture {
            let timer = self.timer.clone();
            let markers = self.markers.clone();
            Box::pin(async move {
                timer.sleep_until(ctx.clone(), deadline).await;
                while markers.iter().any(|path| !path.is_file()) {
                    let poll = ctx
                        .clock()
                        .now()
                        .checked_add(std::time::Duration::from_millis(20))
                        .expect("marker poll deadline");
                    timer.sleep_until(ctx.clone(), poll).await;
                }
            })
        }
    }

    #[valtron_test(timeout = 15000)]
    async fn bash_deadline_stops_the_tree_and_keeps_an_independent_command_running() {
        let dir = tempfile::tempdir().expect("command output directory");
        let cwd = dir.path().to_str().expect("test path is UTF-8");
        #[cfg(not(windows))]
        let independent = "touch independent-started; while [ ! -f deadline-finished ]; do sleep 0.05; done; touch independent-finished";
        #[cfg(windows)]
        let independent = r#"powershell.exe -NoProfile -NonInteractive -Command "New-Item independent-started; while (-not (Test-Path 'deadline-finished')) { Start-Sleep -Milliseconds 20 }; New-Item independent-finished""#;
        let timeout = BashTool::with_timeout(std::time::Duration::from_secs(2));
        let other = BashTool::new();
        let ctx = native_context();
        let timeout_ctx = ctx.fork();
        let env = timeout_ctx.env().expect("timed command environment");
        let timer = Arc::new(DeadlineAfterChildStart {
            timer: env.timer().expect("native timer"),
            markers: [
                dir.path().join("child-started"),
                dir.path().join("independent-started"),
            ],
        });
        timeout_ctx.store(env.as_ref().clone().with_timer(timer));
        let (timed_out, completed) = futures_lite::future::zip(
            async {
                let result = timeout
                    .execute(
                        timeout_ctx,
                        args(&[("command", slow_command()), ("cwd", cwd)]),
                    )
                    .await;
                std::fs::write(dir.path().join("deadline-finished"), [])
                    .expect("signal the independent command");
                result
            },
            other.execute(ctx.clone(), args(&[("command", independent), ("cwd", cwd)])),
        )
        .await;
        assert!(
            matches!(
                timed_out,
                Err(ToolError::ExecutionDeadline {
                    cleanup_error: None,
                    ..
                })
            ),
            "{timed_out:?}"
        );
        assert!(text_of(&completed.expect("independent command")).contains("exit_code: 0"));
        foundation_core::valtron::sleep_async(std::time::Duration::from_millis(3300), &ctx).await;
        assert!(dir.path().join("child-started").exists());
        assert!(!dir.path().join("child-survived").exists());
        assert!(dir.path().join("independent-finished").exists());
    }

    #[valtron_test(timeout = 15000)]
    async fn dropping_a_native_shell_stops_the_tree() {
        let dir = tempfile::tempdir().expect("command output directory");
        let cwd = dir.path().to_str().expect("test path is UTF-8");
        let ctx = native_context();
        let shell = BashTool::new();
        let mut execution = Box::pin(shell.execute(
            ctx.clone(),
            args(&[("command", slow_command()), ("cwd", cwd)]),
        ));
        let observed = futures_lite::future::or(
            async {
                panic!(
                    "the command completed before the test dropped it: {:?}",
                    execution.as_mut().await
                )
            },
            async {
                let marker = dir.path().join("child-started");
                while !marker.exists() {
                    foundation_core::valtron::sleep_async(
                        std::time::Duration::from_millis(20),
                        &ctx,
                    )
                    .await;
                }
                true
            },
        )
        .await;
        assert!(observed);
        drop(execution);
        foundation_core::valtron::sleep_async(std::time::Duration::from_millis(3300), &ctx).await;
        assert!(!dir.path().join("child-survived").exists());
    }

    #[valtron_test]
    async fn bash_missing_command_and_environment_are_typed_errors() {
        let ctx = Ctx::host();
        let tool = BashTool::new();
        let error = tool
            .execute(ctx.clone(), ToolArguments::new())
            .await
            .unwrap_err();
        assert!(matches!(error, ToolError::InvalidArguments { .. }));
        let error = tool
            .execute(ctx, args(&[("command", "echo ignored")]))
            .await
            .unwrap_err();
        assert!(matches!(error, ToolError::MissingEnvironment { .. }));
    }

    #[valtron_test]
    async fn bash_drains_output_after_the_capture_limit() {
        let out = BashTool::new()
            .with_output_bytes(3)
            .execute(
                native_context(),
                args(&[("command", "echo abcdefghijklmnopqrstuvwxyz")]),
            )
            .await
            .expect("command completes after the capture limit");
        let text = text_of(&out);
        assert!(text.contains("stdout:\nabc"), "{text}");
        assert!(text.ends_with("[output truncated]"), "{text}");
    }

    struct FixedClock(foundation_context::Instant);

    impl foundation_context::Clock for FixedClock {
        fn now(&self) -> foundation_context::Instant {
            self.0
        }

        fn elapsed(&self) -> std::time::Duration {
            std::time::Duration::ZERO
        }

        fn wall_now(&self) -> std::time::SystemTime {
            std::time::UNIX_EPOCH
        }
    }

    struct FakeTimer(Option<std::time::Duration>);

    impl foundation_context::env::Timer for FakeTimer {
        fn sleep_until(
            &self,
            ctx: Ctx,
            deadline: foundation_context::Instant,
        ) -> foundation_context::env::TimerFuture {
            if let Some(duration) = self.0 {
                assert_eq!(deadline.duration_since(ctx.clock().now()), duration);
                Box::pin(std::future::ready(()))
            } else {
                Box::pin(std::future::pending())
            }
        }
    }

    #[derive(Default)]
    struct FakeProcess {
        active: std::sync::Mutex<Option<foundation_tasks::Cancellation>>,
        script: std::sync::Mutex<Option<std::ffi::OsString>>,
        stopped: std::sync::atomic::AtomicBool,
        complete: std::sync::atomic::AtomicBool,
    }

    impl foundation_tasks::TaskProcess for FakeProcess {
        fn run(
            &self,
            command: foundation_tasks::ProcessCommand,
            _: Arc<dyn foundation_tasks::TaskOutput>,
            cancellation: foundation_tasks::Cancellation,
        ) -> std::pin::Pin<
            Box<dyn std::future::Future<Output = foundation_tasks::TaskResult> + Send + '_>,
        > {
            Box::pin(async move {
                *self.active.lock().expect("record process") = Some(cancellation.clone());
                *self.script.lock().expect("record shell script") =
                    command.shell_script().map(std::ffi::OsStr::to_os_string);
                if self.complete.load(std::sync::atomic::Ordering::SeqCst) {
                    return Ok(());
                }
                cancellation.cancelled().await;
                self.stopped
                    .store(true, std::sync::atomic::Ordering::SeqCst);
                Err(foundation_tasks::TaskError::Cancelled)
            })
        }
    }

    fn fake_context(timer: FakeTimer) -> (Ctx, Arc<FakeProcess>) {
        let ctx = Ctx::fixed(Arc::new(FixedClock(foundation_context::Instant::now())));
        let environment = foundation_context::env::simulated(&ctx, 15, Arc::new(timer))
            .expect("simulated environment");
        ctx.store(environment);
        let process = Arc::new(FakeProcess::default());
        ctx.store(TaskEnv {
            process: process.clone(),
            output: TaskEnv::native(&ctx.fork()).output,
            cancellation: foundation_tasks::Cancellation::new(),
        });
        (ctx, process)
    }

    #[valtron_test]
    async fn a_simulated_deadline_waits_for_process_cleanup_and_does_not_retry() {
        let timeout = std::time::Duration::from_secs(6);
        let (ctx, process) = fake_context(FakeTimer(Some(timeout)));
        let error = BashTool::with_timeout(timeout)
            .execute(ctx, args(&[("command", "fake")]))
            .await
            .unwrap_err();
        assert!(process.stopped.load(std::sync::atomic::Ordering::SeqCst));
        assert!(matches!(
            error,
            ToolError::ExecutionDeadline {
                cleanup_error: None,
                ..
            }
        ));
        assert!(
            !foundation_ai::agentic::tool_impl::ToolRetryConfig::default().should_retry(&error, 0)
        );
    }

    #[valtron_test]
    async fn a_completed_command_wins_when_its_deadline_is_also_ready() {
        let timeout = std::time::Duration::from_secs(6);
        let (ctx, process) = fake_context(FakeTimer(Some(timeout)));
        process
            .complete
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let script = r#"echo "value with spaces & punctuation""#;
        let result = BashTool::with_timeout(timeout)
            .execute(ctx, args(&[("command", script)]))
            .await
            .expect("completion wins");
        assert!(text_of(&result).contains("exit_code: 0"));
        assert_eq!(
            process.script.lock().expect("recorded script").as_deref(),
            Some(std::ffi::OsStr::new(script))
        );
        assert!(!process
            .active
            .lock()
            .expect("process record")
            .as_ref()
            .expect("started process")
            .is_cancelled());
    }

    #[valtron_test]
    async fn a_pre_cancelled_context_does_not_start_the_process() {
        let (ctx, process) = fake_context(FakeTimer(None));
        ctx.get::<TaskEnv>()
            .expect("task environment")
            .cancellation
            .cancel();
        let error = BashTool::new()
            .execute(ctx, args(&[("command", "fake")]))
            .await
            .unwrap_err();
        assert!(matches!(error, ToolError::Cancelled(_)));
        assert!(process.active.lock().expect("process record").is_none());
    }

    #[valtron_test]
    async fn dropping_the_tool_future_cancels_only_its_process() {
        let (ctx, process) = fake_context(FakeTimer(None));
        let host = ctx.get::<TaskEnv>().expect("task environment");
        let shell = BashTool::new();
        let mut execution = Box::pin(shell.execute(ctx, args(&[("command", "fake")])));
        assert!(futures_lite::future::poll_once(execution.as_mut())
            .await
            .is_none());
        drop(execution);
        let active = process.active.lock().expect("process record");
        assert!(active.as_ref().expect("started process").is_cancelled());
        assert!(!host.cancellation.is_cancelled());
    }
}

// ---------------------------------------------------------------------------
// F09 — registering the tools fills the ToolDeclarations slots

#[test]
fn registering_file_tools_fills_shed_slots() {
    use foundation_ai::agentic::tool_impl::ToolCallManager;
    use foundation_ai::agentic::tools::files::{register_file_tools, register_shell_tool};
    use foundation_ai::types::SessionId;

    let mgr = ToolCallManager::new(SessionId::new());
    register_file_tools(
        &mgr,
        Arc::new(MemoryFs::new(foundation_context::Ctx::fixed(
            std::sync::Arc::new(foundation_context::MonotonicClock::new()),
        ))),
    );
    register_shell_tool(&mgr);

    let shed = mgr.all_declarations();
    // Under F19 every tool is collected into `tools` (no named slots).
    let has = |n: &str| shed.tools.iter().any(|t| t.name() == n);
    assert!(has("read"), "read tool present");
    assert!(has("write"), "write tool present");
    assert!(has("edit"), "edit tool present");
    assert!(has("bash"), "bash tool present");
    // shed meta-tool appears once real tools exist.
    assert!(shed.shed.is_some(), "shed meta-tool present");
}

#[test]
fn registered_read_tool_executes_via_manager() {
    use foundation_ai::agentic::tool_impl::{ToolCallManager, ToolCallRequest};
    use foundation_ai::agentic::tools::files::register_file_tools;
    use foundation_ai::types::SessionId;

    futures_lite::future::block_on(async {
        let fs = Arc::new(MemoryFs::new(foundation_context::Ctx::fixed(
            std::sync::Arc::new(foundation_context::MonotonicClock::new()),
        )));
        fs.write_file_async("/x.txt".to_string(), b"via-manager".to_vec())
            .await
            .unwrap();
        let mgr = ToolCallManager::new(SessionId::new());
        register_file_tools(&mgr, fs);

        let req = ToolCallRequest {
            id: "call-1".to_string(),
            name: "read".to_string(),
            arguments: args(&[("path", "/x.txt")]),
            depends_on: Vec::new(),
            execution_hint: foundation_ai::types::ExecutionHint::default(),
        };
        let out = mgr
            .execute_one(foundation_context::Ctx::host(), &req)
            .await
            .expect("manager executes read");
        assert_eq!(text_of(&out), "via-manager");
    });
}
