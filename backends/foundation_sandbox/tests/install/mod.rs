use clap::{error::ErrorKind, Parser};
use foundation_sandbox::cli::install::{InstallArgs, InstallDriver};

#[derive(Parser)]
struct Command {
    #[command(flatten)]
    install: InstallArgs,
}

#[test]
fn install_help_lists_local_and_remote_checks() {
    let Err(error) = Command::try_parse_from(["install", "--help"]) else {
        panic!("help must exit before the installer can run");
    };
    assert_eq!(error.kind(), ErrorKind::DisplayHelp);
    assert!(error
        .to_string()
        .contains("AMD64 Ubuntu Firecracker build tools"));
    for flag in [
        "--driver",
        "--check",
        "--build-tools",
        "--connect",
        "--token-file",
    ] {
        assert!(error.to_string().contains(flag), "missing {flag}");
    }
}

#[test]
fn install_accepts_build_tools_and_rejects_the_old_flag() {
    let parsed = Command::try_parse_from(["install", "--driver", "firecracker", "--build-tools"])
        .expect("the build tools flag parses");
    assert!(parsed.install.build_tools);
    let error = Command::try_parse_from(["install", "--demo"])
        .err()
        .expect("the old flag is rejected");
    assert_eq!(error.kind(), ErrorKind::UnknownArgument);
}

#[test]
fn install_accepts_both_libkrun_spellings() {
    for driver in ["krun", "libkrun"] {
        let parsed = Command::try_parse_from(["install", "--driver", driver])
            .expect("the driver alias parses");
        assert_eq!(parsed.install.driver, Some(InstallDriver::Krun));
    }
}

#[test]
fn install_rejects_remote_and_local_package_selection() {
    let args = [
        "install",
        "--connect",
        "tcp:localhost:5000",
        "--build-tools",
    ];
    let Err(error) = Command::try_parse_from(args) else {
        panic!("the local and remote choices must conflict");
    };
    assert_eq!(error.kind(), ErrorKind::ArgumentConflict);
}

#[cfg(unix)]
mod artifact;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod private_runtime;

#[test]
fn registered_and_typed_install_share_the_failure_status() {
    use foundation_context::Ctx;
    use foundation_sandbox::cli::install::{install, task_set};
    use foundation_sandbox::cli::sandbox::ConnectArgs;
    use foundation_tasks::{TaskContext, TaskRunner};

    let ctx = Ctx::host();
    let mut runner = TaskRunner::new(ctx.clone(), Vec::new());
    runner
        .register(task_set().expect("define install"))
        .expect("register install");
    let command = runner.root_command();
    let matches = command
        .try_get_matches_from(["agent_sandbox", "install", "--connect", "bad-address"])
        .expect("the exposed task parses");
    let parsed = matches
        .subcommand_matches("install")
        .expect("install arguments")
        .clone();
    let registered = futures::executor::block_on(runner.run_direct_matches(&["install"], parsed))
        .expect_err("the registered task rejects the endpoint");
    let typed = futures::executor::block_on(install(
        TaskContext::new(ctx),
        InstallArgs {
            driver: None,
            check: false,
            build_tools: false,
            #[cfg(all(unix, feature = "images"))]
            release_catalog: None,
            remote: ConnectArgs {
                connect: Some("bad-address".to_string()),
                token_file: None,
            },
        },
    ))
    .expect_err("the typed task rejects the endpoint");
    assert_eq!(registered.exit_code(), 1);
    assert_eq!(registered.exit_code(), typed.exit_code());
    assert!(registered.to_string().ends_with(&typed.to_string()));
}

#[test]
fn typed_install_uses_host_cancellation() {
    use foundation_context::Ctx;
    use foundation_sandbox::cli::install::install;
    use foundation_tasks::{TaskContext, TaskEnv};

    let root = Ctx::host();
    let env = TaskEnv::native(&root);
    env.cancellation.cancel();
    root.store(env);
    let task = TaskContext::new(root);
    let args = Command::try_parse_from(["agent_sandbox", "--check"])
        .expect("check arguments")
        .install;
    let result = futures::executor::block_on(install(task, args));
    assert_eq!(
        result
            .expect_err("the shared token cancels installation")
            .exit_code(),
        130
    );
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn native_installer_rejects_build_tools_with_libkrun() {
    use foundation_context::Ctx;
    use foundation_sandbox::native::install::{run, InstallDriver, InstallRequest, LocalInstall};
    use foundation_tasks::TaskContext;

    let task = TaskContext::new(Ctx::host());
    let request = InstallRequest::Local(LocalInstall {
        driver: Some(InstallDriver::Krun),
        check: true,
        build_tools: true,
        #[cfg(feature = "images")]
        release_catalog: None,
    });
    let error = futures::executor::block_on(run(&task, request))
        .expect_err("the unsupported driver combination fails before acquiring tools");
    assert!(error
        .to_string()
        .contains("Firecracker build tools require AMD64 Linux"));
}

#[cfg(all(unix, feature = "images"))]
mod release;
