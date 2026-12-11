//! Service supervision scenarios from feature 09.

#[path = "../support/mod.rs"]
mod support;

use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use foundation_infracore::manifest::{ServiceEndpoint, ServiceProbe, ServiceSpec};
use foundation_registrar::supervisor::{
    ServiceChild, ServiceEnv, ServiceExit, ServiceHost, ServiceState, ServiceSupervisor,
};
use serde_json::json;

use support::Sim;

#[derive(Default)]
struct Record {
    actions: Vec<(String, Duration)>,
    failing_check: Option<String>,
    exit: Option<bool>,
}

#[derive(Clone, Default)]
struct FakeHost(Arc<Mutex<Record>>);

struct FakeChild {
    name: String,
    host: FakeHost,
}

#[async_trait]
impl ServiceHost for FakeHost {
    async fn start(&self, spec: &ServiceSpec) -> io::Result<Box<dyn ServiceChild>> {
        self.0
            .lock()
            .unwrap()
            .actions
            .push((format!("start {}", spec.name), Duration::ZERO));
        Ok(Box::new(FakeChild {
            name: spec.name.clone(),
            host: self.clone(),
        }))
    }

    async fn probe(&self, _spec: &ServiceSpec, check: &ServiceProbe) -> Result<(), String> {
        let failing = self.0.lock().unwrap().failing_check.clone();
        if check.exec.as_ref().and_then(|command| command.first()) == failing.as_ref() {
            return Err("check failed".to_owned());
        }
        Ok(())
    }
}

#[async_trait]
impl ServiceChild for FakeChild {
    async fn try_exit(&mut self) -> io::Result<Option<ServiceExit>> {
        Ok(self
            .host
            .0
            .lock()
            .unwrap()
            .exit
            .take()
            .map(|success| ServiceExit {
                success,
                detail: "fixture process exited".to_owned(),
            }))
    }

    async fn stop(&mut self, grace: Duration) -> io::Result<()> {
        self.host
            .0
            .lock()
            .unwrap()
            .actions
            .push((format!("stop {}", self.name), grace));
        Ok(())
    }
}

fn service(name: &str) -> ServiceSpec {
    serde_json::from_value(json!({
        "name": name, "command": ["sleep", "60"], "stop_grace": "500ms"
    }))
    .expect("service fixture")
}

fn check(kind: &str) -> ServiceProbe {
    serde_json::from_value(json!({
        "exec": [kind], "every": "100ms", "timeout": "50ms", "failures": 1
    }))
    .expect("probe fixture")
}

fn supervisor(
    ctx: foundation_context::Ctx,
    host: Arc<dyn ServiceHost>,
    specs: Vec<ServiceSpec>,
) -> ServiceSupervisor {
    drop(ctx.insert(Arc::new(ServiceEnv { host })));
    ServiceSupervisor::new(ctx, specs).expect("service host is injected")
}

fn state(supervisor: &ServiceSupervisor) -> ServiceState {
    supervisor.reports().next().expect("service report").state
}

#[test]
fn reports_a_missing_host_context() {
    assert!(matches!(
        ServiceSupervisor::new(Sim::new().ctx, vec![service("agent")]),
        Err(foundation_registrar::supervisor::MissingServiceEnv)
    ));
}

#[test]
fn starts_and_reports_ready() {
    futures_lite::future::block_on(async {
        let mut spec = service("agent");
        spec.startup = Some(check("startup"));
        spec.readiness = Some(check("readiness"));
        let host = FakeHost::default();
        let mut supervisor = supervisor(Sim::new().ctx, Arc::new(host), vec![spec]);
        supervisor.step().await.unwrap();
        assert_eq!(state(&supervisor), ServiceState::Starting);
        supervisor.step().await.unwrap();
        assert_eq!(state(&supervisor), ServiceState::NotReady);
        supervisor.step().await.unwrap();
        assert_eq!(state(&supervisor), ServiceState::Ready);
    });
}

#[test]
fn startup_failure_stops_at_its_budget() {
    futures_lite::future::block_on(async {
        let sim = Sim::new();
        let mut spec = service("agent");
        let mut startup = check("startup");
        startup.failures = 2;
        spec.startup = Some(startup);
        let host = FakeHost::default();
        host.0.lock().unwrap().failing_check = Some("startup".into());
        let mut supervisor = supervisor(sim.ctx.clone(), Arc::new(host.clone()), vec![spec]);
        supervisor.step().await.unwrap();
        supervisor.step().await.unwrap();
        assert_eq!(state(&supervisor), ServiceState::Starting);
        sim.advance(Duration::from_millis(99));
        supervisor.step().await.unwrap();
        assert_eq!(state(&supervisor), ServiceState::Starting);
        sim.advance(Duration::from_millis(1));
        supervisor.step().await.unwrap();
        let report = supervisor.reports().next().unwrap();
        assert_eq!(report.state, ServiceState::NotStarted);
        assert_eq!(report.detail, Some("startup: check failed"));
        assert_eq!(host.0.lock().unwrap().actions[1].0, "stop agent");
    });
}

#[test]
fn liveness_failure_doubles_the_restart_delay() {
    futures_lite::future::block_on(async {
        let sim = Sim::new();
        let mut spec = service("agent");
        spec.liveness = Some(check("liveness"));
        let host = FakeHost::default();
        host.0.lock().unwrap().failing_check = Some("liveness".into());
        let mut supervisor = supervisor(sim.ctx.clone(), Arc::new(host), vec![spec]);
        for (attempt, delay) in [200, 400].into_iter().enumerate() {
            supervisor.step().await.unwrap();
            supervisor.step().await.unwrap();
            assert_eq!(state(&supervisor), ServiceState::RestartDelay);
            sim.advance(Duration::from_millis(delay - 1));
            supervisor.step().await.unwrap();
            assert_eq!(state(&supervisor), ServiceState::RestartDelay);
            sim.advance(Duration::from_millis(1));
            supervisor.step().await.unwrap();
            assert_eq!(state(&supervisor), ServiceState::Ready);
            assert_eq!(
                supervisor.reports().next().unwrap().restarts as usize,
                attempt + 1
            );
        }
    });
}

#[test]
fn readiness_failure_keeps_the_child_running() {
    futures_lite::future::block_on(async {
        let host = FakeHost::default();
        host.0.lock().unwrap().failing_check = Some("readiness".into());
        let mut spec = service("agent");
        spec.readiness = Some(check("readiness"));
        let mut supervisor = supervisor(Sim::new().ctx, Arc::new(host.clone()), vec![spec]);
        supervisor.step().await.unwrap();
        supervisor.step().await.unwrap();
        assert_eq!(state(&supervisor), ServiceState::NotReady);
        assert_eq!(host.0.lock().unwrap().actions.len(), 1);
    });
}

#[test]
fn stops_in_reverse_order_and_preserves_the_grace_period() {
    futures_lite::future::block_on(async {
        let host = FakeHost::default();
        let specs = ["one", "two", "three"].into_iter().map(service).collect();
        let mut supervisor = supervisor(Sim::new().ctx, Arc::new(host.clone()), specs);
        supervisor.step().await.unwrap();
        supervisor.shutdown().await.unwrap();
        let data = host.0.lock().unwrap();
        let stopped: Vec<_> = data.actions[3..]
            .iter()
            .map(|(name, grace)| (name.as_str(), *grace))
            .collect();
        assert_eq!(
            stopped,
            ["stop three", "stop two", "stop one"].map(|name| (name, Duration::from_millis(500)))
        );
        assert!(supervisor
            .reports()
            .all(|report| report.state == ServiceState::Stopped));
    });
}

#[test]
fn reports_tcp_and_unix_endpoints() {
    let mut spec = service("agent");
    spec.endpoints = vec![
        ServiceEndpoint::Unix {
            path: "/run/ewe/agent.sock".into(),
        },
        ServiceEndpoint::Tcp {
            address: "127.0.0.1:8080".parse().unwrap(),
        },
    ];
    let expected = spec.endpoints.clone();
    let supervisor = supervisor(Sim::new().ctx, Arc::new(FakeHost::default()), vec![spec]);
    assert_eq!(supervisor.reports().next().unwrap().endpoints, expected);
}

use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig {
        rng_seed: proptest::test_runner::RngSeed::Fixed(
            include_str!("../fixtures/supervisor-seed.txt").trim().parse().expect("test seed")
        ),
        ..ProptestConfig::default()
    })]

    #[test]
    fn supervised_process_matches_the_event_model(events in prop::collection::vec(0_u8..6, 1..60)) {
        let result = futures_lite::future::block_on(async {
            let sim = Sim::new();
            let host = FakeHost::default();
            let mut spec = service("agent");
            spec.readiness = Some(check("readiness"));
            spec.liveness = Some(check("liveness"));
            let mut supervisor = supervisor(sim.ctx.clone(), Arc::new(host.clone()), vec![spec]);
            let mut expected = ServiceState::Stopped;
            let mut due = 0;
            let mut delay = 200_u64;
            for (step, event) in events.into_iter().enumerate() {
                let time = (step as u64 + 1) * 500;
                sim.advance(Duration::from_millis(500));
                if event == 5 {
                    supervisor.shutdown().await.unwrap();
                    supervisor.step().await.unwrap();
                    prop_assert_eq!(state(&supervisor), ServiceState::Stopped);
                    break;
                }
                let running = matches!(expected, ServiceState::Ready | ServiceState::NotReady);
                {
                    let mut record = host.0.lock().unwrap();
                    record.failing_check = match event {
                        1 => Some("readiness".into()),
                        2 => Some("liveness".into()),
                        _ => None,
                    };
                    record.exit = (running && event == 3).then_some(false);
                }
                expected = match (running, event) {
                    (true, 2 | 3) => {
                        due = time + delay;
                        delay = (delay * 2).min(30_000);
                        ServiceState::RestartDelay
                    }
                    (true, 1) => ServiceState::NotReady,
                    (true, _) => ServiceState::Ready,
                    (false, _) if time >= due => ServiceState::NotReady,
                    (false, _) => expected,
                };
                supervisor.step().await.unwrap();
                prop_assert_eq!(state(&supervisor), expected);
            }
            Ok(())
        });
        result?;
    }

    #[test]
    fn restart_delay_stays_within_declared_bounds(
        min in 1_u64..1000,
        extra in 0_u64..5000,
        failures in 1_usize..60,
    ) {
        let low = Duration::from_millis(min);
        let high = Duration::from_millis(min + extra);
        let mut backoff = foundation_registrar::Backoff::new(low, high);
        let mut previous = low;
        for _ in 0..failures {
            let delay = backoff.next_delay();
            prop_assert!(delay >= previous && delay <= high);
            previous = delay;
        }
    }
}

#[cfg(target_os = "linux")]
#[foundation_core::valtron::valtron_test(threads = 4)]
async fn unix_host_captures_a_bounded_log_and_reaps_a_stubborn_service() {
    use foundation_context::Ctx;
    use foundation_core::valtron::sleep_async;
    use foundation_registrar::supervisor_host::{ServiceHostConfig, UnixServiceHost};
    use foundation_registrar::{NetworkProber, SystemCommandRunner};

    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system).unwrap();
    let host = UnixServiceHost::new(
        ctx.clone(),
        ServiceHostConfig::default(),
        Arc::new(NetworkProber::new(
            ctx.clone(),
            Arc::new(SystemCommandRunner),
            false,
        )),
    );
    let directory = tempfile::tempdir().unwrap();
    let mut spec = service("stubborn");
    spec.cwd = Some(directory.path().to_path_buf());
    spec.log_cap_bytes = 4;
    spec.command = vec![
        "sh".to_string(),
        "-c".to_string(),
        "trap '' TERM; printf '%s' $$ > child.pid; printf 'abcde'; while :; do sleep 1; done"
            .to_string(),
    ];
    let mut supervisor = supervisor(ctx.clone(), Arc::new(host), vec![spec]);
    supervisor.step().await.unwrap();
    let deadline = ctx.clock().now() + Duration::from_secs(2);
    while supervisor.log_tail("stubborn").as_deref() != Some(b"bcde") {
        assert!(
            ctx.clock().now() < deadline,
            "the child failed to write its log"
        );
        sleep_async(Duration::from_millis(10), &ctx).await;
    }
    let pid: i32 = std::fs::read_to_string(directory.path().join("child.pid"))
        .unwrap()
        .parse()
        .unwrap();
    supervisor.shutdown().await.unwrap();
    // SAFETY: Signal zero checks the process identifier and sends no signal.
    assert_eq!(unsafe { libc::kill(pid, 0) }, -1);
    assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
}
