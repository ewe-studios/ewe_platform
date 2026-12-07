//! Unix host operations for declared services.

use std::collections::VecDeque;
use std::ffi::CString;
use std::io::{self, BufRead, BufReader, Read};
use std::mem::MaybeUninit;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::ptr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use foundation_context::Ctx;
use foundation_core::valtron::sleep_async;
use foundation_infracore::manifest::{ServiceProbe, ServiceSpec};

use crate::supervisor::{ServiceChild, ServiceExit, ServiceHost};
use crate::{ProbeCheck, ProbeExecutor};

/// Host limits for process inspection and account lookup.
#[derive(Clone, Copy, Debug)]
pub struct ServiceHostConfig {
    /// Wait between process inspections during shutdown.
    pub poll_interval: Duration,
    /// Maximum bytes used to read one operating-system account.
    pub account_bytes: usize,
}

impl Default for ServiceHostConfig {
    fn default() -> Self {
        Self {
            poll_interval: Duration::from_millis(20),
            account_bytes: 16 * 1024,
        }
    }
}

/// The Unix service process and probe adapter.
pub struct UnixServiceHost {
    ctx: Ctx,
    config: ServiceHostConfig,
    network: Arc<dyn ProbeExecutor>,
}

impl UnixServiceHost {
    /// Build the adapter with the same network checks as the registrar.
    #[must_use]
    pub fn new(ctx: Ctx, config: ServiceHostConfig, network: Arc<dyn ProbeExecutor>) -> Self {
        Self {
            ctx,
            config,
            network,
        }
    }

    fn spawn(&self, spec: &ServiceSpec, args: &[String], log_cap: usize) -> io::Result<UnixChild> {
        let (program, params) = args.split_first().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "the service has no command")
        })?;
        let mut command = Command::new(program);
        command
            .args(params)
            .envs(&spec.env)
            .stdin(Stdio::null())
            .stdout(if log_cap == 0 {
                Stdio::null()
            } else {
                Stdio::piped()
            })
            .stderr(if log_cap == 0 {
                Stdio::null()
            } else {
                Stdio::piped()
            })
            .process_group(0);
        if let Some(cwd) = &spec.cwd {
            command.current_dir(cwd);
        }
        if let Some(user) = &spec.user {
            let (uid, gid) = account(user, self.config.account_bytes)?;
            command.uid(uid).gid(gid);
        }
        let child = command.spawn()?;
        let group = i32::try_from(child.id()).map_err(io::Error::other)?;
        let mut managed = UnixChild {
            child,
            group: Some(group),
            ctx: self.ctx.clone(),
            poll_interval: self.config.poll_interval,
            log: Arc::new(Mutex::new(VecDeque::new())),
        };
        if let Some(stdout) = managed.child.stdout.take() {
            read_log(stdout, Arc::clone(&managed.log), log_cap)?;
        }
        if let Some(stderr) = managed.child.stderr.take() {
            read_log(stderr, Arc::clone(&managed.log), log_cap)?;
        }
        Ok(managed)
    }

    async fn exec_probe(
        &self,
        spec: &ServiceSpec,
        args: &[String],
        timeout: Duration,
    ) -> Result<(), String> {
        let mut child = self
            .spawn(spec, args, 0)
            .map_err(|error| error.to_string())?;
        let deadline = self.ctx.clock().now() + timeout;
        loop {
            match child.try_exit().await.map_err(|error| error.to_string())? {
                Some(exit) if exit.success => return Ok(()),
                Some(exit) => return Err(exit.detail),
                None => {}
            }
            let now = self.ctx.clock().now();
            if now >= deadline {
                child
                    .stop(Duration::ZERO)
                    .await
                    .map_err(|error| error.to_string())?;
                return Err("the check command timed out".to_string());
            }
            sleep_async(self.config.poll_interval.min(deadline - now), &self.ctx).await;
        }
    }
}

#[async_trait]
impl ServiceHost for UnixServiceHost {
    async fn start(&self, spec: &ServiceSpec) -> io::Result<Box<dyn ServiceChild>> {
        Ok(Box::new(self.spawn(
            spec,
            &spec.command,
            spec.log_cap_bytes,
        )?))
    }

    async fn probe(&self, spec: &ServiceSpec, probe: &ServiceProbe) -> Result<(), String> {
        if let Some(args) = &probe.exec {
            return self.exec_probe(spec, args, probe.timeout.0).await;
        }
        if let Some(address) = probe.tcp {
            let check = ProbeCheck::Tcp {
                port: address.port(),
            };
            return self
                .network
                .run(&check, &address.ip().to_string(), probe.timeout.0)
                .await;
        }
        let url = probe
            .http
            .as_deref()
            .ok_or("the service check has no action")?;
        let url = url::Url::parse(url).map_err(|error| error.to_string())?;
        let address = url.host_str().ok_or("the check URL has no host")?;
        let port = url
            .port_or_known_default()
            .ok_or("the check URL has no port")?;
        let mut path = url.path().to_owned();
        if let Some(query) = url.query() {
            path.push('?');
            path.push_str(query);
        }
        let check = ProbeCheck::Http { port, path };
        self.network.run(&check, address, probe.timeout.0).await
    }
}

struct UnixChild {
    child: Child,
    group: Option<i32>,
    ctx: Ctx,
    poll_interval: Duration,
    log: Arc<Mutex<VecDeque<u8>>>,
}

#[async_trait]
impl ServiceChild for UnixChild {
    async fn try_exit(&mut self) -> io::Result<Option<ServiceExit>> {
        let Some(status) = self.child.try_wait()? else {
            return Ok(None);
        };
        if let Some(group) = self.group {
            signal_group(group, libc::SIGKILL)?;
            self.group = None;
        }
        Ok(Some(ServiceExit {
            success: status.success(),
            detail: status.to_string(),
        }))
    }

    async fn stop(&mut self, grace: Duration) -> io::Result<()> {
        let Some(group) = self.group else {
            return Ok(());
        };
        signal_group(group, libc::SIGTERM)?;
        let deadline = self.ctx.clock().now() + grace;
        loop {
            if self.child.try_wait()?.is_some() && !signal_group(group, 0)? {
                self.group = None;
                return Ok(());
            }
            let now = self.ctx.clock().now();
            if now >= deadline {
                break;
            }
            sleep_async(self.poll_interval.min(deadline - now), &self.ctx).await;
        }
        signal_group(group, libc::SIGKILL)?;
        while self.child.try_wait()?.is_none() {
            sleep_async(self.poll_interval, &self.ctx).await;
        }
        self.group = None;
        Ok(())
    }

    fn log_tail(&self) -> Vec<u8> {
        self.log
            .lock()
            .map_or_else(|_| Vec::new(), |bytes| bytes.iter().copied().collect())
    }
}

impl Drop for UnixChild {
    fn drop(&mut self) {
        if let Some(group) = self.group.take() {
            if let Err(error) = signal_group(group, libc::SIGKILL) {
                tracing::error!(%error, group, "cannot stop the service process group");
                return;
            }
            if let Err(error) = self.child.wait() {
                tracing::error!(%error, group, "cannot reap the service process");
            }
        }
    }
}

fn signal_group(group: i32, signal: i32) -> io::Result<bool> {
    // SAFETY: The group is the positive identifier returned by Command.
    if unsafe { libc::kill(-group, signal) } == 0 {
        return Ok(true);
    }
    let error = io::Error::last_os_error();
    if error.raw_os_error() == Some(libc::ESRCH) {
        return Ok(false);
    }
    Err(error)
}

fn account(name: &str, limit: usize) -> io::Result<(libc::uid_t, libc::gid_t)> {
    let uid = name.parse::<libc::uid_t>().ok();
    let name = CString::new(name)?;
    let mut account = MaybeUninit::<libc::passwd>::uninit();
    let mut data = vec![0; limit];
    let mut result = ptr::null_mut();
    // SAFETY: All output pointers refer to writable storage for this call.
    let error = unsafe {
        match uid {
            Some(uid) => libc::getpwuid_r(
                uid,
                account.as_mut_ptr(),
                data.as_mut_ptr(),
                data.len(),
                &raw mut result,
            ),
            None => libc::getpwnam_r(
                name.as_ptr(),
                account.as_mut_ptr(),
                data.as_mut_ptr(),
                data.len(),
                &raw mut result,
            ),
        }
    };
    if error != 0 {
        return Err(io::Error::from_raw_os_error(error));
    }
    if result.is_null() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "service account was not found",
        ));
    }
    // SAFETY: A non-null result and zero return code mark the account initialized.
    let account = unsafe { account.assume_init() };
    Ok((account.pw_uid, account.pw_gid))
}

fn read_log(
    pipe: impl Read + Send + 'static,
    log: Arc<Mutex<VecDeque<u8>>>,
    limit: usize,
) -> io::Result<()> {
    std::thread::Builder::new()
        .name("service-log".into())
        .spawn(move || {
            let mut reader = BufReader::new(pipe);
            loop {
                match reader.fill_buf() {
                    Ok([]) => break,
                    Ok(data) => {
                        let mut log = log
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        let data_start = data.len().saturating_sub(limit);
                        let keep = &data[data_start..];
                        let remove = log.len().saturating_sub(limit - keep.len());
                        drop(log.drain(..remove));
                        log.extend(keep);
                        let len = data.len();
                        reader.consume(len);
                    }
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                    Err(error) => {
                        tracing::warn!(%error, "cannot read service output");
                        break;
                    }
                }
            }
        })?;
    Ok(())
}
