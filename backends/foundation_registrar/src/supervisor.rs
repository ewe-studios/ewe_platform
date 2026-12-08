//! Lifecycle for the processes declared by a deployment entry.

use std::io;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use derive_more::{Display, Error};
use foundation_context::Ctx;
use foundation_infracore::manifest::{RestartPolicy, ServiceEndpoint, ServiceProbe, ServiceSpec};
use serde::Serialize;

use crate::Backoff;

/// The reported state of a managed service.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ServiceState {
    /// The child runs its startup check.
    Starting,
    /// The startup and readiness checks passed.
    Ready,
    /// The process runs but its readiness check has yet to pass or has failed.
    NotReady,
    /// The startup budget expired.
    NotStarted,
    /// The supervisor waits for a permitted replacement.
    RestartDelay,
    /// The process exited or the owner stopped it.
    Stopped,
}

/// One service report. The report contains every configured endpoint.
#[derive(Debug, Serialize)]
pub struct ServiceReport<'a> {
    /// Service name in this entry.
    pub name: &'a str,
    /// Current lifecycle state.
    pub state: ServiceState,
    /// The declared listening addresses.
    pub endpoints: &'a [ServiceEndpoint],
    /// The number of times a replacement process started.
    pub restarts: u32,
    /// The last process or probe failure.
    pub detail: Option<&'a str>,
    /// Exit status of the previous process.
    pub last_exit: Option<&'a str>,
}

/// A process exit reported by the host.
pub struct ServiceExit {
    /// Whether the process returned success.
    pub success: bool,
    /// The exit status or the signal that ended the process.
    pub detail: String,
}

/// A child process owned by the supervisor.
#[async_trait]
pub trait ServiceChild: Send {
    /// Return the exit status and reap the process when it exits.
    ///
    /// # Errors
    /// Returns an operating-system process error.
    async fn try_exit(&mut self) -> io::Result<Option<ServiceExit>>;

    /// Stop the process, enforce its grace period and reap it.
    ///
    /// # Errors
    /// Returns an operating-system process error.
    async fn stop(&mut self, grace: Duration) -> io::Result<()>;

    /// Return the bounded tail of the child output.
    fn log_tail(&self) -> Vec<u8> {
        Vec::new()
    }
}

/// Host operations used by the supervisor.
#[async_trait]
pub trait ServiceHost: Send + Sync {
    /// Start a process with the declared identity and log limit.
    ///
    /// # Errors
    /// Returns an operating-system process error.
    async fn start(&self, spec: &ServiceSpec) -> io::Result<Box<dyn ServiceChild>>;

    /// Run one check with the declared timeout.
    ///
    /// # Errors
    /// Returns the reason the check failed.
    async fn probe(&self, spec: &ServiceSpec, probe: &ServiceProbe) -> Result<(), String>;
}

/// Host operations injected into the service context.
pub struct ServiceEnv {
    /// Starts children and runs their probes.
    pub host: Arc<dyn ServiceHost>,
}

/// The caller did not install service host operations in the context.
#[derive(Clone, Copy, Debug, Display, Error)]
#[display("the service supervisor needs a ServiceEnv")]
pub struct MissingServiceEnv;

/// Owns the services of one manifest entry.
pub struct ServiceSupervisor {
    ctx: Ctx,
    env: Arc<ServiceEnv>,
    services: Vec<Service>,
    start_order: Vec<usize>,
}

impl ServiceSupervisor {
    /// Build the supervisor. Each service starts on the first step.
    ///
    /// # Errors
    /// Returns an error when the context has no service host.
    pub fn new(ctx: Ctx, specs: Vec<ServiceSpec>) -> Result<Self, MissingServiceEnv> {
        let env = ctx.get::<ServiceEnv>().ok_or(MissingServiceEnv)?;
        let now = ctx.clock().now();
        Ok(Self {
            ctx,
            env,
            services: specs
                .into_iter()
                .map(|spec| Service::new(spec, now))
                .collect(),
            start_order: Vec::new(),
        })
    }

    /// Start due processes and run their due checks.
    ///
    /// # Errors
    /// Returns a failure to inspect or reap a child process.
    pub async fn step(&mut self) -> io::Result<()> {
        for (index, service) in self.services.iter_mut().enumerate() {
            let now = self.ctx.clock().now();
            if service
                .advance(now, &self.ctx, self.env.host.as_ref())
                .await?
            {
                self.start_order.retain(|active| *active != index);
                self.start_order.push(index);
            }
        }
        Ok(())
    }

    /// Return the current report for every declared service.
    pub fn reports(&self) -> impl Iterator<Item = ServiceReport<'_>> {
        self.services.iter().map(|service| ServiceReport {
            name: &service.spec.name,
            state: service.state,
            endpoints: &service.spec.endpoints,
            restarts: service.restarts,
            detail: service.detail.as_deref(),
            last_exit: service.last_exit.as_deref(),
        })
    }

    /// Return the bounded output of one active or stopped child.
    #[must_use]
    pub fn log_tail(&self, name: &str) -> Option<Vec<u8>> {
        self.services
            .iter()
            .find(|service| service.spec.name == name)
            .and_then(|service| {
                service
                    .child
                    .as_ref()
                    .map_or_else(|| service.last_log.clone(), |child| Some(child.log_tail()))
            })
    }

    /// Stop all running children in reverse start order.
    ///
    /// # Errors
    /// Returns the first process error after attempting to stop every child.
    pub async fn shutdown(&mut self) -> io::Result<()> {
        let mut first_error = None;
        for &index in self.start_order.iter().rev() {
            let service = &mut self.services[index];
            if let Err(error) = service.stop_child().await {
                first_error.get_or_insert(error);
            }
        }
        self.start_order
            .retain(|&index| self.services[index].child.is_some());
        for service in &mut self.services {
            service.next_start = None;
            if service.child.is_none() {
                service.state = ServiceState::Stopped;
            }
        }
        first_error.map_or(Ok(()), Err)
    }
}

struct Service {
    spec: ServiceSpec,
    child: Option<Box<dyn ServiceChild>>,
    state: ServiceState,
    detail: Option<String>,
    last_exit: Option<String>,
    last_log: Option<Vec<u8>>,
    restarts: u32,
    started: bool,
    next_start: Option<Instant>,
    backoff: Backoff,
    startup: ProbeRun,
    readiness: ProbeRun,
    liveness: ProbeRun,
}

impl Service {
    fn new(spec: ServiceSpec, now: Instant) -> Self {
        Self {
            backoff: Backoff::new(spec.backoff_min.0, spec.backoff_max.0),
            spec,
            child: None,
            state: ServiceState::Stopped,
            detail: None,
            last_exit: None,
            last_log: None,
            restarts: 0,
            started: false,
            next_start: Some(now),
            startup: ProbeRun::new(now),
            readiness: ProbeRun::new(now),
            liveness: ProbeRun::new(now),
        }
    }

    async fn advance(
        &mut self,
        now: Instant,
        ctx: &Ctx,
        host: &dyn ServiceHost,
    ) -> io::Result<bool> {
        if let Some(child) = &mut self.child {
            if let Some(exit) = child.try_exit().await? {
                self.last_log = Some(child.log_tail());
                self.child = None;
                self.detail = Some(exit.detail.clone());
                self.last_exit = Some(exit.detail);
                self.on_exit(now, !exit.success);
            } else {
                self.check(ctx, host).await?;
            }
            return Ok(false);
        }

        if self.next_start.is_none_or(|deadline| deadline > now) {
            return Ok(false);
        }
        self.next_start = None;
        match host.start(&self.spec).await {
            Ok(child) => {
                self.last_log = None;
                self.child = Some(child);
                if self.started {
                    self.restarts = self.restarts.saturating_add(1);
                }
                self.started = true;
                self.state = ServiceState::Starting;
                self.startup = ProbeRun::new(now);
                self.liveness = ProbeRun::new(now);
                self.readiness = ProbeRun::new(now);
                if self.spec.startup.is_none() {
                    self.mark_started();
                }
                Ok(true)
            }
            Err(error) => {
                self.detail = Some(error.to_string());
                self.on_exit(now, true);
                Ok(false)
            }
        }
    }

    async fn check(&mut self, ctx: &Ctx, host: &dyn ServiceHost) -> io::Result<()> {
        if self.state == ServiceState::Starting {
            if let Some(probe) = &self.spec.startup {
                match self.startup.run(ctx, host, &self.spec, probe).await {
                    ProbeState::Passed => self.mark_started(),
                    ProbeState::Failed(detail) => {
                        self.stop_child().await?;
                        self.state = ServiceState::NotStarted;
                        self.detail = Some(format!("startup: {detail}"));
                    }
                    ProbeState::Pending => {}
                }
            }
            return Ok(());
        }

        if let Some(probe) = &self.spec.liveness {
            if let ProbeState::Failed(detail) =
                self.liveness.run(ctx, host, &self.spec, probe).await
            {
                self.stop_child().await?;
                self.detail = Some(format!("liveness: {detail}"));
                self.on_exit(ctx.clock().now(), true);
                return Ok(());
            }
        }
        if let Some(probe) = &self.spec.readiness {
            match self.readiness.run(ctx, host, &self.spec, probe).await {
                ProbeState::Passed => {
                    self.state = ServiceState::Ready;
                    self.detail = None;
                }
                ProbeState::Failed(detail) => {
                    self.state = ServiceState::NotReady;
                    self.detail = Some(format!("readiness: {detail}"));
                }
                ProbeState::Pending => {}
            }
        }
        Ok(())
    }

    fn mark_started(&mut self) {
        self.state = if self.spec.readiness.is_some() {
            ServiceState::NotReady
        } else {
            ServiceState::Ready
        };
        self.detail = None;
    }

    fn on_exit(&mut self, now: Instant, failed: bool) {
        let restart = match self.spec.restart {
            RestartPolicy::Never => false,
            RestartPolicy::OnFailure => failed,
            RestartPolicy::Always => true,
        };
        self.next_start = restart.then(|| now + self.backoff.next_delay());
        self.state = if restart {
            ServiceState::RestartDelay
        } else {
            ServiceState::Stopped
        };
    }

    async fn stop_child(&mut self) -> io::Result<()> {
        if let Some(child) = &mut self.child {
            child.stop(self.spec.stop_grace.0).await?;
            self.last_log = Some(child.log_tail());
            self.child = None;
        }
        Ok(())
    }
}

enum ProbeState {
    Pending,
    Passed,
    Failed(String),
}

struct ProbeRun {
    next: Instant,
    failures: u32,
}

impl ProbeRun {
    fn new(now: Instant) -> Self {
        Self {
            next: now,
            failures: 0,
        }
    }

    async fn run(
        &mut self,
        ctx: &Ctx,
        host: &dyn ServiceHost,
        spec: &ServiceSpec,
        probe: &ServiceProbe,
    ) -> ProbeState {
        if self.next > ctx.clock().now() {
            return ProbeState::Pending;
        }
        let result = host.probe(spec, probe).await;
        self.next = ctx.clock().now() + probe.every.0;
        match result {
            Ok(()) => {
                self.failures = 0;
                ProbeState::Passed
            }
            Err(detail) => {
                self.failures = self.failures.saturating_add(1);
                if self.failures >= probe.failures {
                    ProbeState::Failed(detail)
                } else {
                    ProbeState::Pending
                }
            }
        }
    }
}
