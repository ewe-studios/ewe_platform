use std::sync::Arc;

use foundation_sandbox::shared::control::testing::{spec, ScriptedSlave, SimDriver};
use foundation_sandbox::shared::control::SandboxProvider;
use foundation_sandbox::shared::error::SandboxError;
use foundation_sandbox::shared::ids::DriverId;

use super::support;

#[test]
fn failed_and_concurrent_cutovers_preserve_one_authoritative_name() {
    let _serial = support::serial();
    let (ctx, _) = support::ctx(526);
    let (manager, _) = support::simple_manager(
        ctx,
        Arc::new(SimDriver::new(DriverId::Firecracker)),
        Arc::new(ScriptedSlave::new()),
    );
    let name: foundation_sandbox::shared::ids::SlaveName =
        "replacement".parse().expect("the sandbox name");
    support::block_on(async move {
        let old = manager
            .create(spec().with_name(name.clone()))
            .await
            .expect("the old guest");
        let first = manager.create(spec()).await.expect("the first candidate");
        let second = manager.create(spec()).await.expect("the second candidate");
        let storage_error = SandboxError::Io {
            op: "publish".into(),
            message: "the store refused the write".into(),
        };
        let refused = manager
            .commit_workload_name(
                name.clone(),
                Some(old.id().clone()),
                first.id().clone(),
                Box::pin(std::future::ready(Err(storage_error.into()))),
            )
            .await;
        assert!(refused.is_err());
        assert_eq!(
            manager
                .get_by_name(name.clone())
                .await
                .expect("old name")
                .id(),
            old.id()
        );

        let (left, right) = futures::join!(
            manager.commit_workload_name(
                name.clone(),
                Some(old.id().clone()),
                first.id().clone(),
                Box::pin(std::future::ready(Ok(()))),
            ),
            manager.commit_workload_name(
                name.clone(),
                Some(old.id().clone()),
                second.id().clone(),
                Box::pin(std::future::ready(Ok(()))),
            )
        );
        assert_ne!(left.is_ok(), right.is_ok());
        let winner = if left.is_ok() { &first } else { &second };
        let loser = if left.is_ok() { &second } else { &first };
        assert_eq!(
            manager
                .get_by_name(name.clone())
                .await
                .expect("new name")
                .id(),
            winner.id()
        );
        assert_eq!(old.info().name().expect("old labels"), None);
        assert_eq!(loser.info().name().expect("loser labels"), None);
        assert_eq!(winner.info().name().expect("winner labels"), Some(name));
    });
}
