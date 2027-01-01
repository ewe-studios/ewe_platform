//! The command-line tests of feature 06.
//!
//! The argument tests need no sandbox. The two slave tests start the real
//! `agent_sandbox slave` program; they need Linux and the `slave` feature.

mod entry;
mod storage;

use clap::Parser as _;

use foundation_sandbox::cli::sandbox::{run, SandboxCli, SandboxCommand};
use foundation_sandbox::cli::{parse_connect, parse_listen};

#[test]
fn run_parses_a_program_after_two_hyphens() {
    let cli = SandboxCli::try_parse_from([
        "agent_sandbox",
        "run",
        "--rootfs",
        "/images/root.ext4",
        "--",
        "echo",
        "hello",
    ])
    .expect("the run command parses");
    let SandboxCommand::Run(args) = cli.command else {
        panic!("the command is not run");
    };
    assert_eq!(args.program, vec!["echo", "hello"]);
    assert_eq!(
        args.spec.rootfs.expect("the rootfs"),
        std::path::PathBuf::from("/images/root.ext4")
    );
}

/// The guide is `docs/guides/local/how-to-import-a-sandbox-image.md`.
#[cfg(all(unix, feature = "images"))]
#[test]
fn image_build_exports_under_relative_and_absolute_contexts() {
    use foundation_nativeapis::native::vfs::NativeFs;
    use foundation_sandbox::native::images::ImageStore;
    use foundation_sandbox::shared::host::{HostConfig, SandboxHost};
    use foundation_sandbox::shared::images::ImageManifest;
    use foundation_sandbox::shared::spec::GuestArch;

    let temporary = tempfile::tempdir().expect("the build fixture directory is made");
    let working = temporary.path();
    let ctx = foundation_context::Ctx::host();
    ctx.store(NativeFs::for_host(working).expect("the working file system opens"));
    #[cfg(feature = "deploy-cloudflare-cli")]
    install_task_registry(&ctx, working);
    let config = HostConfig {
        state_dir: working.join("state"),
        cache_dir: working.join("cache"),
        registry_dir: working.join("registry"),
        driver_order: Vec::new(),
        ..HostConfig::default()
    };
    ctx.store(SandboxHost::native(config));

    let base_path = working.join("base.ext4");
    let mut base = vec![0_u8; 2048];
    base[1080] = 0x53;
    base[1081] = 0xef;
    std::fs::write(&base_path, base).expect("the base image is written");
    let store =
        crate::pool::block_on(ImageStore::open(ctx.clone())).expect("open the paired image cache");
    crate::pool::block_on(store.commit(
        base_path,
        ImageManifest::new(String::new(), GuestArch::host(), String::new(), 0),
        Some("base"),
    ))
    .expect("the base image commits");

    for (name, absolute) in [("relative-context", false), ("absolute-context", true)] {
        let context = working.join(name);
        std::fs::create_dir_all(&context).expect("the build context is made");
        std::fs::write(
            context.join("Sandboxfile"),
            "FROM image:base\nENV BUILD_CONTEXT=selected\n",
        )
        .expect("the Sandboxfile is written");
        let selected_context = if absolute {
            context.clone()
        } else {
            std::path::PathBuf::from(name)
        };
        let cli = SandboxCli::try_parse_from([
            "agent_sandbox",
            "image",
            "build",
            "--tag",
            name,
            selected_context.to_str().expect("the context path is text"),
        ])
        .expect("the build command parses");

        assert_eq!(crate::pool::block_on(run(ctx.clone(), cli)), 0);
        let disk = context.join("builds/guest.ext4");
        assert_eq!(std::fs::metadata(disk).expect("the build disk").len(), 2048);
        assert!(context.join("builds/guest.json").is_file());
        assert!(
            !working.join("builds").exists(),
            "the export stays out of the process working directory"
        );
    }
}

/// See the [guest disk options](../../docs/guides/local/how-to-run-guests-with-a-selected-kernel.md#record-a-kernel-name-for-a-local-image).
#[cfg(all(unix, feature = "images"))]
#[test]
fn image_build_sizes_a_fresh_tar_base() {
    use foundation_nativeapis::native::vfs::NativeFs;
    use foundation_sandbox::shared::host::{HostConfig, SandboxHost};

    let directory = tempfile::tempdir().expect("create the image build fixture");
    let root = directory.path();
    let ctx = foundation_context::Ctx::host();
    ctx.store(NativeFs::for_host(root).expect("open the fixture filesystem"));
    #[cfg(feature = "deploy-cloudflare-cli")]
    install_task_registry(&ctx, root);
    ctx.store(SandboxHost::native(HostConfig {
        state_dir: root.join("state"),
        cache_dir: root.join("cache"),
        registry_dir: root.join("registry"),
        driver_order: Vec::new(),
        ..HostConfig::default()
    }));
    let archive_path = root.join("base.tar");
    let mut archive = tar::Builder::new(std::fs::File::create(&archive_path).unwrap());
    let content = b"image capacity fixture";
    let mut header = tar::Header::new_gnu();
    header.set_mode(0o644);
    header.set_uid(0);
    header.set_gid(0);
    header.set_mtime(0);
    header.set_size(content.len() as u64);
    archive
        .append_data(&mut header, "hello", &content[..])
        .unwrap();
    archive.into_inner().expect("finish the tar archive");

    for (name, size) in [("automatic", None), ("explicit", Some("32"))] {
        let build_dir = root.join(name);
        std::fs::create_dir(&build_dir).expect("create the build context");
        std::fs::write(
            build_dir.join("Sandboxfile"),
            format!(
                "FROM tar:{}\nENV CAPACITY=fixture\n",
                archive_path.display()
            ),
        )
        .expect("write the Sandboxfile");
        let mut args = vec!["ewe_sandbox", "image", "build", name];
        if let Some(mib) = size {
            args.extend(["--guest-disk-size-mib", mib]);
        }
        let cli = SandboxCli::try_parse_from(args).expect("parse the image build");
        assert_eq!(crate::pool::block_on(run(ctx.clone(), cli)), 0);
        let bytes = std::fs::metadata(build_dir.join("builds/guest.ext4"))
            .expect("read the exported disk size")
            .len();
        let mib = 1024 * 1024;
        if size.is_some() {
            assert_eq!(bytes, 32 * mib);
        } else {
            assert!(
                (8 * mib..32 * mib).contains(&bytes),
                "automatic size: {bytes} bytes"
            );
        }
    }
}

#[test]
fn create_and_run_parse_published_ports() {
    for command in ["create", "run"] {
        let mut arguments = vec![
            "agent_sandbox",
            command,
            "--network",
            "host",
            "--dns",
            "127.0.0.53",
            "--publish",
            "127.0.0.1:8160:8080",
            "--publish",
            "127.0.0.1:8161:8080",
        ];
        if command == "run" {
            arguments.extend(["--", "true"]);
        }
        let cli = SandboxCli::try_parse_from(arguments).expect("the command parses");
        let spec = match cli.command {
            SandboxCommand::Create(args) => args.spec,
            SandboxCommand::Run(args) => args.spec,
            _ => panic!("the command uses a sandbox spec"),
        };
        assert_eq!(spec.dns, Some(std::net::IpAddr::from([127, 0, 0, 53])));
        assert_eq!(spec.publish, ["127.0.0.1:8160:8080", "127.0.0.1:8161:8080"]);
    }
}

#[test]
fn run_dispatches_explicit_remote_addresses_to_the_connector() {
    let cli = SandboxCli::try_parse_from([
        "agent_sandbox",
        "run",
        "--connect",
        "invalid-address",
        "--",
        "true",
    ])
    .expect("the arguments parse");
    assert_eq!(dispatch_run(cli), 64);
}

#[test]
fn run_dispatches_without_a_remote_address_to_the_local_manager() {
    if std::env::var_os("EWE_SANDBOX_CONNECT").is_some() {
        return;
    }
    let cli = SandboxCli::try_parse_from(["agent_sandbox", "run", "--", "true"])
        .expect("the arguments parse");
    // This context has no sandbox host. The local manager must report that
    // error instead of a missing remote address.
    assert_eq!(dispatch_run(cli), 125);
}

fn dispatch_run(cli: SandboxCli) -> i32 {
    let ctx = foundation_context::Ctx::host();
    #[cfg(feature = "deploy-cloudflare-cli")]
    let _root = {
        use foundation_nativeapis::native::vfs::NativeFs;

        let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
        ctx.store(NativeFs::for_host(root.path()).unwrap());
        install_task_registry(&ctx, root.path());
        root
    };
    crate::pool::block_on(run(ctx, cli))
}

#[cfg(feature = "deploy-cloudflare-cli")]
pub(super) fn install_task_registry(ctx: &foundation_context::Ctx, root: &std::path::Path) {
    use foundation_nativeapis::native::vfs::NativeFs;
    use foundation_nativeapis::shared::vfs::dynfs::DynFs;
    use foundation_sandbox::cli::hosts::HostRegistryRoot;

    let files = ctx.get::<NativeFs>().expect("the fixture filesystem");
    let filesystem = DynFs::from_async((*files).clone());
    ctx.store(HostRegistryRoot::discover(&filesystem, |name| {
        (name == "EWE_SANDBOX_REGISTRY_DIR")
            .then(|| root.join("registry").to_string_lossy().into_owned())
    }));
}

#[test]
fn every_subcommand_parses() {
    for command in [
        vec!["agent_sandbox", "serve", "--listen", "unix:/tmp/sb.sock"],
        vec!["agent_sandbox", "create", "--connect", "tcp:127.0.0.1:9"],
        vec!["agent_sandbox", "list", "--connect", "unix:/tmp/sb.sock"],
        vec![
            "agent_sandbox",
            "stop",
            "--connect",
            "unix:/tmp/sb.sock",
            "aaaaaaaaaaaa",
        ],
        vec![
            "agent_sandbox",
            "kill",
            "--connect",
            "unix:/tmp/sb.sock",
            "aaaaaaaaaaaa",
        ],
        vec!["agent_sandbox", "doctor"],
    ] {
        SandboxCli::try_parse_from(command).expect("the sub-command parses");
    }
    SandboxCli::try_parse_from([
        "agent_sandbox",
        "exec",
        "--connect",
        "unix:/tmp/sb.sock",
        "aaaaaaaaaaaa",
        "--",
        "echo",
        "ok",
    ])
    .expect("the exec command parses");
}

/// The `--workdir` path of `create` (issue #1031).
#[test]
fn workdir_argument_is_used() {
    let cli = SandboxCli::try_parse_from([
        "agent_sandbox",
        "create",
        "--rootfs",
        "/images/root.ext4",
        "--workdir",
        "/tmp",
    ])
    .expect("the create command parses");
    let SandboxCommand::Create(args) = cli.command else {
        panic!("the command is not create");
    };
    assert_eq!(args.spec.workdir, "/tmp");

    let cli =
        SandboxCli::try_parse_from(["agent_sandbox", "create", "--rootfs", "/images/root.ext4"])
            .expect("the create command parses");
    let SandboxCommand::Create(args) = cli.command else {
        panic!("the command is not create");
    };
    assert_eq!(args.spec.workdir, "/workspace");
}

#[test]
fn listen_and_connect_forms() {
    assert!(matches!(
        parse_listen("unix:/tmp/sb.sock"),
        Ok(foundation_sandbox::shared::listen::ListenAddress::Unix { .. })
    ));
    assert!(matches!(
        parse_listen("tcp:127.0.0.1:9"),
        Ok(foundation_sandbox::shared::listen::ListenAddress::Tcp { .. })
    ));
    assert!(matches!(
        parse_listen("vsock:1024"),
        Ok(foundation_sandbox::shared::listen::ListenAddress::Vsock { port: 1024 })
    ));
    assert!(parse_listen("nonsense").is_err());

    assert!(parse_connect("unix:/tmp/sb.sock").is_ok());
    assert!(parse_connect("tcp:127.0.0.1:9").is_ok());
    assert!(parse_connect("https://control.example.com").is_ok());
    assert!(parse_connect("nonsense").is_err());
}

#[test]
fn tcp_serve_without_a_token_is_usage() {
    let root = std::env::temp_dir().join(format!("ewe-no-token-{}", std::process::id()));
    let output = isolated_tcp_serve(&root, &[]);
    std::fs::remove_dir_all(root).expect("remove the listener fixture");
    assert_eq!(output.status.code(), Some(64), "{output:?}");
}

#[test]
fn empty_token_file_is_usage() {
    let root = std::env::temp_dir().join(format!("ewe-empty-token-{}", std::process::id()));
    std::fs::create_dir(&root).expect("create the listener fixture");
    let path = root.join("token");
    std::fs::write(&path, b"").expect("the empty token file");
    let output = isolated_tcp_serve(&root, &["--token-file".as_ref(), path.as_os_str()]);
    std::fs::remove_dir_all(root).expect("remove the listener fixture");
    assert_eq!(output.status.code(), Some(64), "{output:?}");
}

#[test]
fn oversized_token_file_line_is_usage() {
    let root = std::env::temp_dir().join(format!("ewe-large-token-{}", std::process::id()));
    std::fs::create_dir(&root).expect("create the listener fixture");
    let path = root.join("token");
    let limit = foundation_sandbox::shared::limits::SandboxLimits::default().max_error_message;
    std::fs::write(&path, vec![b'a'; limit + 1]).expect("write the oversized token");
    let output = isolated_tcp_serve(&root, &["--token-file".as_ref(), path.as_os_str()]);
    std::fs::remove_dir_all(root).expect("remove the listener fixture");
    assert_eq!(output.status.code(), Some(64), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("exceeds the credential size limit"));
}

fn isolated_tcp_serve(root: &std::path::Path, extra: &[&std::ffi::OsStr]) -> std::process::Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_agent_sandbox"))
        .args(["serve", "--listen", "tcp:127.0.0.1:0"])
        .args(extra)
        .env_remove("EWE_SANDBOX_TOKEN")
        .env("EWE_SANDBOX_CONFIG_DIR", root)
        .output()
        .expect("start the operator fixture")
}

#[cfg(all(feature = "slave", target_os = "linux"))]
mod slave_program {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::sync::Arc;
    use std::time::Duration;

    use foundation_connectrpc::shared::transport::Transport;
    use foundation_connectrpc::{ClientOptions, H1Transport, Request, RpcCtx};
    use foundation_netio::HttpClientBuilder;

    use foundation_sandbox::shared::rpc::messages::{InfoRequest, SlaveInfo};
    use foundation_sandbox::shared::rpc::SlaveServiceClient;

    /// A short socket path below `/tmp`.
    fn socket_path(tag: &str) -> PathBuf {
        PathBuf::from(format!(
            "/tmp/ewe-f06-slave-{tag}-{}.sock",
            std::process::id()
        ))
    }

    /// Calls `Info` once.
    fn info(socket: &Path) -> Result<SlaveInfo, String> {
        let http = HttpClientBuilder::new()
            .unix_socket(socket)
            .read_timeout(Duration::from_secs(10))
            .build();
        let transport: Arc<dyn Transport> = Arc::new(H1Transport::new(http));
        let client = SlaveServiceClient::new(
            transport,
            "http://slave.local",
            ClientOptions::new().with_codec("json"),
        )
        .map_err(|error| error.to_string())?;
        let client = Arc::new(client);
        crate::pool::block_on(async move {
            client
                .info(
                    RpcCtx::background().with_deadline(Duration::from_secs(10)),
                    Request::new(InfoRequest {}),
                )
                .await
        })
        .map(|response| response.msg)
        .map_err(|error| error.to_string())
    }

    /// The slave mounts the kernel file systems before it reads the kernel
    /// command line (issue #1432).
    ///
    /// A micro virtual machine (VM) starts the slave as process identifier 1
    /// from an initramfs. `/proc/cmdline` is unreadable until `/proc` is
    /// mounted, so the mount must run first.
    #[test]
    fn kernel_mount_precedes_the_cmdline_read() {
        use std::sync::Mutex;

        let events = Mutex::new(Vec::new());
        let (error, value) = foundation_sandbox::cli::slave::resolve_listen(
            1,
            false,
            || {
                events.lock().expect("the event list").push("mount");
                Ok(())
            },
            || {
                events.lock().expect("the event list").push("read");
                Some("vsock:1024".to_string())
            },
        );
        assert!(error.is_none());
        assert_eq!(value.as_deref(), Some("vsock:1024"));
        assert_eq!(
            *events.lock().expect("the event list"),
            ["mount", "read"],
            "the kernel mount runs before the command line read"
        );
    }

    /// A process that is not process identifier 1 reads the command line
    /// without a kernel mount (issue #1432).
    #[test]
    fn no_kernel_mount_outside_process_identifier_1() {
        use std::sync::Mutex;

        let events = Mutex::new(Vec::new());
        let (error, value) = foundation_sandbox::cli::slave::resolve_listen(
            7,
            false,
            || {
                events.lock().expect("the event list").push("mount");
                Ok(())
            },
            || {
                events.lock().expect("the event list").push("read");
                Some("vsock:1024".to_string())
            },
        );
        assert!(error.is_none());
        assert_eq!(value.as_deref(), Some("vsock:1024"));
        assert_eq!(*events.lock().expect("the event list"), ["read"]);
    }

    #[test]
    fn slave_cli_listen_unix() {
        let socket = socket_path("listen");
        let mut child = Command::new(env!("CARGO_BIN_EXE_agent_sandbox"))
            .arg("slave")
            .arg("--listen")
            .arg(format!("unix:{}", socket.display()))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("agent_sandbox slave starts");
        let mut attempts = 0;
        loop {
            if let Ok(info) = info(&socket) {
                assert!(!info.is_pid1, "the test slave is not process identifier 1");
                break;
            }
            attempts += 1;
            assert!(attempts < 500, "the slave did not answer within 10 s");
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = child.kill();
        let _ = child.wait();
        let _ = std::fs::remove_file(&socket);
    }

    #[test]
    fn slave_cli_bad_arg() {
        let output = Command::new(env!("CARGO_BIN_EXE_agent_sandbox"))
            .arg("slave")
            .arg("--listen")
            .arg("nonsense")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .output()
            .expect("agent_sandbox slave starts");
        assert_eq!(output.status.code(), Some(64));
        assert!(String::from_utf8_lossy(&output.stderr)
            .contains("the listen address must be vsock:<port>"));
    }
}

/// The image commands parse into the expected variants (feature 13, 14).
///
/// The `image` sub-command and its variants exist only with the `images`
/// feature. The sandbox end-to-end job builds the test target without it, so
/// every image test is gated.
#[cfg(feature = "images")]
#[test]
fn cli_image_commands_parse() {
    use foundation_sandbox::cli::sandbox::ImageCommand;

    // `image import`: the source and its options.
    let cli = SandboxCli::try_parse_from([
        "agent_sandbox",
        "image",
        "import",
        "docker:alpine:3.22",
        "--tag",
        "base",
        "--guest-disk-size-mib",
        "256",
        "--cmd",
        "[\"/bin/sh\"]",
        "--env",
        "A=1",
        "--no-pull",
    ])
    .expect("the image import command parses");
    let SandboxCommand::Image(image) = cli.command else {
        panic!("the command is not image");
    };
    let ImageCommand::Import(import) = image.command else {
        panic!("the sub-command is not import");
    };
    assert_eq!(import.source, "docker:alpine:3.22");
    assert_eq!(import.tag.as_deref(), Some("base"));
    assert_eq!(import.size_mib, Some(256));
    assert_eq!(import.cmd.as_deref(), Some("[\"/bin/sh\"]"));
    assert_eq!(import.env, vec!["A=1".to_string()]);
    assert!(import.no_pull);

    // `image list`.
    let cli = SandboxCli::try_parse_from(["agent_sandbox", "image", "list"])
        .expect("the image list command parses");
    let SandboxCommand::Image(image) = cli.command else {
        panic!("the command is not image");
    };
    assert!(matches!(image.command, ImageCommand::List));

    // `image build`.
    let cli = SandboxCli::try_parse_from([
        "agent_sandbox",
        "image",
        "build",
        "-f",
        "/tmp/Sandboxfile",
        "--tag",
        "app",
        "--guest-disk-size-mib",
        "512",
        "--no-cache",
        "/tmp/context",
    ])
    .expect("the image build command parses");
    let SandboxCommand::Image(image) = cli.command else {
        panic!("the command is not image");
    };
    let ImageCommand::Build(args) = image.command else {
        panic!("the sub-command is not build");
    };
    assert_eq!(
        args.file,
        Some(std::path::PathBuf::from("/tmp/Sandboxfile"))
    );
    assert_eq!(args.tag.as_deref(), Some("app"));
    assert_eq!(args.size_mib, Some(512));
    assert!(args.no_cache);
    assert_eq!(args.context, std::path::PathBuf::from("/tmp/context"));

    // The defaults: the file beside the context, the current directory.
    let cli = SandboxCli::try_parse_from(["agent_sandbox", "image", "build"])
        .expect("the image build defaults parse");
    let SandboxCommand::Image(image) = cli.command else {
        panic!("the command is not image");
    };
    let ImageCommand::Build(args) = image.command else {
        panic!("the sub-command is not build");
    };
    assert_eq!(args.file, None);
    assert_eq!(args.context, std::path::PathBuf::from("."));

    // `run --image` keeps the image in the spec and the program after `--`.
    let cli = SandboxCli::try_parse_from([
        "agent_sandbox",
        "run",
        "--image",
        "app",
        "--",
        "echo",
        "hello",
    ])
    .expect("the run --image command parses");
    let SandboxCommand::Run(args) = cli.command else {
        panic!("the command is not run");
    };
    assert_eq!(args.spec.image.as_deref(), Some("app"));
    assert_eq!(args.program, vec!["echo", "hello"]);
}

/// The image commands exit with the code of their feature.
#[cfg(all(feature = "images", unix))]
#[test]
fn cli_image_command_exit_codes() {
    use foundation_sandbox::cli::sandbox::{run, SandboxCli};
    use foundation_sandbox::shared::host::{HostConfig, SandboxHost};

    let invalid = SandboxCli::try_parse_from(["agent_sandbox", "image", "import", "nonsense"])
        .expect("the import command parses");
    crate::pool::pool();
    let directory = std::env::temp_dir().join(format!(
        "ewe-images-list-{}-{}",
        std::process::id(),
        std::line!()
    ));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("the test directory is made");
    let ctx = foundation_context::Ctx::host();
    let config = HostConfig {
        cache_dir: directory.join("cache"),
        state_dir: directory.join("state"),
        registry_dir: directory.join("registry"),
        ..HostConfig::default()
    };
    ctx.store(
        foundation_sandbox::native::host::native_host_file_system()
            .expect("open the test filesystem"),
    );
    ctx.store(SandboxHost::native(config));
    #[cfg(feature = "deploy-cloudflare-cli")]
    install_task_registry(&ctx, &directory);

    // A source that no image source parses is a usage error.
    assert_eq!(crate::pool::block_on(run(ctx.clone(), invalid)), 64);
    // `image list` over an empty cache prints nothing and exits with 0.
    let cli = SandboxCli::try_parse_from(["agent_sandbox", "image", "list"])
        .expect("the list command parses");
    assert_eq!(crate::pool::block_on(run(ctx, cli)), 0);
    let _ = std::fs::remove_dir_all(&directory);
}

#[cfg(feature = "images")]
#[test]
fn cli_image_build_flow() {
    use foundation_sandbox::cli::sandbox::{run, SandboxCli};

    let directory = std::env::temp_dir().join(format!(
        "ewe-f14-cli-{}-{}",
        std::process::id(),
        std::line!()
    ));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("the test directory is made");

    let ctx = foundation_context::Ctx::host();
    ctx.store(foundation_nativeapis::native::vfs::NativeFs::for_host(&directory).unwrap());
    #[cfg(feature = "deploy-cloudflare-cli")]
    install_task_registry(&ctx, &directory);

    // A syntax error names its line and exits with 125.
    let file = directory.join("Sandboxfile");
    std::fs::write(&file, "FROM alpine:3.22\nADD onlyone\n").expect("the file is written");
    let cli = SandboxCli::try_parse_from([
        "agent_sandbox",
        "image",
        "build",
        "-f",
        file.to_str().expect("the file path is text"),
        directory.to_str().expect("the directory path is text"),
    ])
    .expect("the command parses");
    assert_eq!(crate::pool::block_on(run(ctx.clone(), cli)), 125);

    // A missing file exits with 125.
    let cli = SandboxCli::try_parse_from([
        "agent_sandbox",
        "image",
        "build",
        "-f",
        directory.join("absent").to_str().expect("the path is text"),
        directory.to_str().expect("the directory path is text"),
    ])
    .expect("the command parses");
    assert_eq!(crate::pool::block_on(run(ctx, cli)), 125);
    let _ = std::fs::remove_dir_all(&directory);
}

/// `image import oci:` parses its registry flags (feature 15, section 6.5).
#[cfg(feature = "images")]
#[test]
fn cli_image_import_oci_parse() {
    use foundation_sandbox::cli::sandbox::ImageCommand;

    let cli = SandboxCli::try_parse_from([
        "agent_sandbox",
        "image",
        "import",
        "oci:localhost:5000/test/a:1",
        "--username",
        "user",
        "--password-stdin",
        "--insecure-registry",
        "localhost:5000",
        "--insecure-registry",
        "127.0.0.1:5000",
        "--tag",
        "a",
    ])
    .expect("the oci import parses");
    let SandboxCommand::Image(args) = cli.command else {
        panic!("the command is not image");
    };
    let ImageCommand::Import(import) = args.command else {
        panic!("the sub-command is not import");
    };
    assert_eq!(import.source, "oci:localhost:5000/test/a:1");
    assert_eq!(import.username.as_deref(), Some("user"));
    assert!(import.password_stdin);
    assert_eq!(
        import.insecure_registry,
        vec!["localhost:5000".to_string(), "127.0.0.1:5000".to_string()]
    );
    assert_eq!(import.tag.as_deref(), Some("a"));
}

/// The Docker configuration gives the registry credentials (feature 15,
/// section 6.5).
#[cfg(all(unix, feature = "images"))]
#[test]
fn docker_config_auth() {
    use foundation_sandbox::cli::sandbox::docker_auth_from_config;
    use foundation_sandbox::native::images::registry::RegistryAuth;

    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/docker/config.json"
    );
    let text = std::fs::read_to_string(path).expect("the Docker fixture is read");

    let (auth, helper) = docker_auth_from_config(&text, "registry.example");
    assert!(helper, "the fixture names a credential helper");
    match auth {
        Some(RegistryAuth::Basic { username, password }) => {
            assert_eq!(username, "user");
            assert_eq!(password.expose(), "pass");
        }
        other => panic!("the registry credentials are Basic: {other:?}"),
    }

    // The Docker Hub key is an alias of the distribution host.
    let (auth, _) = docker_auth_from_config(&text, "registry-1.docker.io");
    match auth {
        Some(RegistryAuth::Basic { username, password }) => {
            assert_eq!(username, "hub");
            assert_eq!(password.expose(), "pass");
        }
        other => panic!("the Docker Hub credentials are Basic: {other:?}"),
    }

    // An unknown host has no credentials, and a helper is still named.
    let (auth, helper) = docker_auth_from_config(&text, "ghcr.io");
    assert!(auth.is_none());
    assert!(helper);

    // A file that is not JSON gives nothing.
    let (auth, helper) = docker_auth_from_config("not a JSON document", "registry.example");
    assert!(auth.is_none());
    assert!(!helper);
}

#[test]
fn create_selects_an_image_key_and_explicit_kernel() {
    let cli = SandboxCli::try_parse_from([
        "agent_sandbox",
        "create",
        "--connect",
        "unix:/tmp/control.sock",
        "--driver",
        "firecracker",
        "--image-key",
        "0123456789abcdef0123456789abcdef",
        "--kernel",
        "/artifacts/vmlinux",
    ])
    .expect("image and kernel arguments");
    let SandboxCommand::Create(args) = cli.command else {
        panic!("the command is not create");
    };
    assert_eq!(
        args.spec.image_key.as_deref(),
        Some("0123456789abcdef0123456789abcdef")
    );
    assert_eq!(
        args.spec.kernel.as_deref(),
        Some(std::path::Path::new("/artifacts/vmlinux"))
    );
}

#[test]
fn image_and_kernel_options_reject_conflicts() {
    assert!(SandboxCli::try_parse_from([
        "agent_sandbox",
        "create",
        "--rootfs",
        "/artifacts/root.ext4",
        "--image-key",
        "0123456789abcdef0123456789abcdef",
    ])
    .is_err());
    assert!(SandboxCli::try_parse_from([
        "agent_sandbox",
        "create",
        "--kernel",
        "/artifacts/vmlinux",
        "--kernel-name",
        "firecracker-kernel-x86_64",
    ])
    .is_err());
}

#[test]
fn only_stop_accepts_a_clean_exit_requirement() {
    let cli =
        SandboxCli::try_parse_from(["agent_sandbox", "stop", "--require-clean", "aaaaaaaaaaaa"])
            .expect("the stop options");
    let SandboxCommand::Stop(args) = cli.command else {
        panic!("the command is not stop");
    };
    assert!(args.require_clean);
    assert!(SandboxCli::try_parse_from([
        "agent_sandbox",
        "kill",
        "--require-clean",
        "aaaaaaaaaaaa",
    ])
    .is_err());
}

#[cfg(feature = "images")]
#[test]
fn image_create_accepts_a_staging_directory_without_a_build_file() {
    let cli = SandboxCli::try_parse_from([
        "agent_sandbox",
        "image",
        "create",
        "--from-dir",
        "/staging/root",
        "--guest-disk-size-mib",
        "512",
    ])
    .expect("the image creation options");
    let SandboxCommand::Image(args) = cli.command else {
        panic!("the command is not image");
    };
    let foundation_sandbox::cli::sandbox::ImageCommand::Create(args) = args.command else {
        panic!("the command is not image create");
    };
    assert_eq!(args.from_dir, std::path::Path::new("/staging/root"));
    assert_eq!(args.size_mib, 512);
}

#[cfg(feature = "images")]
#[test]
fn image_guest_disk_size_accepts_the_alias_and_preserves_omitted_values() {
    use foundation_sandbox::cli::sandbox::ImageCommand;

    for (args, omitted) in [
        (&["create", "--from-dir", "rootfs"][..], Some(0)),
        (&["import", "tar:rootfs.tar"][..], None),
        (&["build"][..], None),
    ] {
        for (options, expected) in [(&[][..], omitted), (&["--size-mib", "128"][..], Some(128))] {
            let cli = SandboxCli::try_parse_from(
                ["ewe_sandbox", "image"]
                    .into_iter()
                    .chain(args.iter().copied())
                    .chain(options.iter().copied()),
            )
            .expect("image command parses");
            let SandboxCommand::Image(image) = cli.command else {
                panic!("the command is not image");
            };
            let size = match image.command {
                ImageCommand::Create(args) => Some(args.size_mib),
                ImageCommand::Import(args) => args.size_mib,
                ImageCommand::Build(args) => args.size_mib,
                _ => panic!("the command does not size an image"),
            };
            assert_eq!(size, expected, "{args:?} {options:?}");
        }
    }
}
