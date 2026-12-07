//! Boots one Firecracker guest and checks its command, file and shutdown calls.

#[cfg(target_os = "linux")]
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    linux::run()
}

#[cfg(not(target_os = "linux"))]
fn main() -> std::process::ExitCode {
    eprintln!("The Firecracker example requires a Linux host with /dev/kvm.");
    std::process::ExitCode::FAILURE
}

#[cfg(target_os = "linux")]
mod linux {
    use std::io;
    use std::sync::Arc;

    use foundation_compact::rng::Rng as _;
    use foundation_context::Ctx;
    use foundation_core::valtron::{block_on_future, initialize_pool_with_ctx};
    use foundation_sandbox::native::artifacts::ArtifactStore;
    use foundation_sandbox::native::firecracker::driver::FirecrackerDriver;
    use foundation_sandbox::shared::command::Command;
    use foundation_sandbox::shared::control::{
        ManagerConfig, MemoryRecordStore, SandboxHandle, SandboxManager, SandboxProvider,
    };
    use foundation_sandbox::shared::driver::SandboxDriver;
    use foundation_sandbox::shared::host::{HostConfig, SandboxHost};
    use foundation_sandbox::shared::spec::{GuestArch, RootFs, SandboxSpec};
    use futures::{StreamExt as _, stream};

    type DemoResult = Result<(), Box<dyn std::error::Error + Send + Sync>>;

    pub fn run() -> DemoResult {
        let ctx = Ctx::host();
        ctx.store(foundation_core::env::system(&ctx)?);
        let executable = std::env::current_exe()?;
        let exe_dir = executable
            .parent()
            .ok_or_else(|| io::Error::other("The example directory is unknown."))?;
        let config = HostConfig::discover(|name| std::env::var(name).ok(), exe_dir);
        let host = SandboxHost::native(config);
        ctx.store(host.clone());

        let rng = ctx.rng();
        let seed = rng
            .lock()
            .map_err(|_| io::Error::other("The host random number generator lock is poisoned."))?
            .next_u64();
        let _pool = initialize_pool_with_ctx(seed, Some(8), ctx.clone());
        block_on_future(run_guest(ctx, host))
    }

    async fn run_guest(ctx: Ctx, host: SandboxHost) -> DemoResult {
        let driver = FirecrackerDriver::new();
        let report = driver.probe(ctx.clone()).await;
        if !report.usable {
            let problems = report
                .checks
                .iter()
                .filter(|check| !check.ok)
                .map(|check| check.message.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            return Err(io::Error::other(problems).into());
        }

        let artifacts =
            ArtifactStore::new(ctx.clone(), host.fs.clone(), host.config.cache_dir.clone());
        let arch = GuestArch::host();
        artifacts.firecracker_kernel(arch).await?;
        let rootfs = artifacts.firecracker_ci_rootfs(arch).await?;
        let manager = SandboxManager::new(
            ctx,
            vec![Arc::new(driver)],
            host.connector.clone(),
            Arc::new(MemoryRecordStore::default()),
            ManagerConfig::default(),
        );
        let sandbox = manager
            .create(SandboxSpec::new(RootFs::SquashfsImage(rootfs)))
            .await
            .map_err(|error| io::Error::other(format!("Guest boot failed. {error:?}")))?;
        println!("Guest {} is ready.", sandbox.id().as_str());

        let exercise = exercise_guest(&sandbox).await;
        let shutdown = sandbox.stop().await;
        if let Err(error) = &exercise {
            eprintln!("Guest operation failed. {error}");
        }
        let report = shutdown?;
        if report.killed || report.substrate_exit_code != Some(0) {
            return Err(io::Error::other(format!("Guest shutdown failed. {report:?}")).into());
        }
        let run_dir = host.config.state_dir.join(sandbox.id().as_str());
        if run_dir.try_exists()? {
            return Err(io::Error::other(format!(
                "Run directory remains at {}.",
                run_dir.display()
            ))
            .into());
        }
        println!("Guest shut down and its run directory is gone.");
        exercise
    }

    async fn exercise_guest(sandbox: &SandboxHandle) -> DemoResult {
        let output = sandbox
            .run(Command::new(["echo", "Hello from Firecracker."]))
            .await?;
        if output.status.exit_code() != Some(0) || output.stdout != b"Hello from Firecracker.\n" {
            return Err(
                io::Error::other(format!("Unexpected guest command output. {output:?}")).into(),
            );
        }
        print!(
            "Guest command output: {}",
            String::from_utf8_lossy(&output.stdout)
        );

        let path = "/tmp/firecracker-demo.txt";
        let message = b"Written through the sandbox file service.\n";
        let input = stream::iter([Ok(message.to_vec())]);
        let written = sandbox.write_file(path, 0o644, input).await?;
        if written != message.len() as u64 {
            return Err(io::Error::other(format!(
                "Unexpected guest file size. Wrote {written} bytes."
            ))
            .into());
        }

        let mut file = sandbox.read_file(path).await?;
        let mut remaining: &[u8] = message;
        while let Some(chunk) = file.next().await {
            remaining = remaining
                .strip_prefix(chunk?.as_slice())
                .ok_or_else(|| io::Error::other("The guest file contains unexpected bytes."))?;
        }
        if !remaining.is_empty() {
            return Err(io::Error::other("The guest file ends early.").into());
        }
        println!("Guest file {path} contains the expected bytes.");
        Ok(())
    }
}
