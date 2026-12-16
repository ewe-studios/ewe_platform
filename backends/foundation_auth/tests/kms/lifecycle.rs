//! Verify the shared test cleanup with no provider or credential access.

use std::future::{poll_fn, ready, Future as _};
use std::io::Write as _;
use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::Poll;

use foundation_core::valtron::valtron_test;
use foundation_deployment_aws::Deployable as _;
use futures_util::FutureExt as _;

use crate::common::{live_state_directory, with_live_test_state, with_test_resource};

#[valtron_test]
async fn the_shared_resource_is_cleaned_up_after_success_or_test_failure() {
    for fails in [false, true] {
        let cleanups = AtomicUsize::new(0);
        let proof = with_test_resource(
            "a no-op resource",
            ready(Ok::<_, &'static str>(42)),
            |value| async move {
                assert!(!fails, "the fixture fails after deployment");
                value
            },
            || {
                cleanups.fetch_add(1, Ordering::Relaxed);
                ready(Ok(()))
            },
        );

        let outcome = AssertUnwindSafe(proof).catch_unwind().await;
        assert_eq!(outcome.is_err(), fails);
        if let Ok(value) = outcome {
            assert_eq!(value, 42);
        }
        assert_eq!(cleanups.load(Ordering::Relaxed), 1);
    }
}

#[valtron_test]
async fn a_failed_deployment_does_not_repeat_its_partial_cleanup() {
    let cleanups = AtomicUsize::new(0);
    let proof = with_test_resource(
        "a no-op resource",
        async {
            cleanups.fetch_add(1, Ordering::Relaxed);
            Err::<(), _>("the deployer cleaned up its partial resource")
        },
        |()| async { panic!("a failed deployment must not run the proof") },
        || {
            cleanups.fetch_add(1, Ordering::Relaxed);
            ready(Ok(()))
        },
    );
    let outcome = AssertUnwindSafe(proof).catch_unwind().await;
    assert!(outcome.is_err());
    assert_eq!(cleanups.load(Ordering::Relaxed), 1);
}

#[valtron_test]
async fn a_cleanup_failure_is_reported_without_retrying_the_cleanup() {
    let cleanups = AtomicUsize::new(0);
    let proof = with_test_resource(
        "a no-op resource",
        ready(Ok::<_, &'static str>(())),
        |()| ready(()),
        || {
            cleanups.fetch_add(1, Ordering::Relaxed);
            ready(Err::<(), _>("the fixture cleanup fails"))
        },
    );
    let outcome = AssertUnwindSafe(proof).catch_unwind().await;
    assert!(outcome.is_err());
    assert_eq!(cleanups.load(Ordering::Relaxed), 1);
}

#[valtron_test]
async fn live_cleanup_failure_keeps_private_owned_state_and_the_original_error() {
    let fixture = tempfile::tempdir().expect("isolated test directory");
    let directory = live_state_directory("ewe-test-", fixture.path()).expect("live state");
    let path = directory.path().to_path_buf();
    let mut client = foundation_deployment_aws::test_client(&path);
    std::sync::Arc::get_mut(&mut client.state_store)
        .expect("fresh test store")
        .set_state_file_creator(foundation_nativeapis::native::vfs::create_new_owned_file);
    let provider = foundation_deployment_aws::kms::AwsKmsDeployment::live("us-east-1");
    let record = serde_json::json!({"key_id": "owned test key"});
    let store = provider.store(&client);
    store
        .store_typed("0", &record, &client.ctx)
        .await
        .expect("write fake ownership record");
    let cleanups = AtomicUsize::new(0);
    let proof = with_live_test_state(
        directory,
        async {
            store
                .get_typed::<serde_json::Value>("0")
                .await
                .map(|state| state.is_some())
        },
        with_test_resource(
            "a no-op resource",
            ready(Ok::<_, &'static str>(())),
            |()| ready(()),
            || {
                cleanups.fetch_add(1, Ordering::Relaxed);
                ready(Err::<(), _>("the fixture cleanup fails"))
            },
        ),
    );

    let outcome = AssertUnwindSafe(proof).catch_unwind().await;
    let failure = outcome.expect_err("the cleanup failure must remain visible");
    let message = failure
        .downcast_ref::<String>()
        .expect("test failure message");
    assert!(message.contains("the fixture cleanup fails"));
    assert_eq!(cleanups.load(Ordering::Relaxed), 1);

    let mut failed_writer = foundation_deployment_aws::test_client(&path);
    std::sync::Arc::get_mut(&mut failed_writer.state_store)
        .expect("fresh test store")
        .set_state_file_creator(|_| Err(std::io::Error::other("the fixture writer fails")));
    let failed_store = provider.store(&failed_writer);
    let error = failed_store
        .store_typed("0", &serde_json::json!({}), &failed_writer.ctx)
        .await
        .expect_err("the injected write fails");
    assert!(error.to_string().contains("the fixture writer fails"));
    assert_eq!(
        store.get_typed("0").await.expect("read retained state"),
        Some(record)
    );

    let resource_directory = path.join("kms-state/resources-v1");
    let entry = std::fs::read_dir(&resource_directory)
        .expect("list the original state directory")
        .next()
        .expect("one resource file")
        .expect("resource entry");
    let files = foundation_nativeapis::native::vfs::NativeFs::new(&resource_directory)
        .expect("open the resource directory");
    files
        .open_owned_read_async(format!("/{}", entry.file_name().to_string_lossy()))
        .await
        .expect("the retained file grants owner-only access");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;

        let permissions = std::fs::metadata(&path)
            .expect("private directory")
            .permissions();
        assert_eq!(permissions.mode() & 0o077, 0);
    }
}

#[valtron_test]
async fn live_proof_failure_removes_state_after_successful_cleanup() {
    let fixture = tempfile::tempdir().expect("isolated test directory");
    let directory = live_state_directory("ewe-test-", fixture.path()).expect("live state");
    let path = directory.path().to_path_buf();
    let record = path.join("owned-keys");
    std::fs::write(&record, b"owned test key").expect("write fake owned key");
    let proof = with_live_test_state(
        directory,
        async { record.try_exists() },
        with_test_resource(
            "a no-op resource",
            ready(Ok::<_, &'static str>(())),
            |()| async { panic!("the proof fails after deployment") },
            || async {
                std::fs::remove_file(&record).expect("clean up the fake record");
                Ok(())
            },
        ),
    );

    assert!(AssertUnwindSafe(proof).catch_unwind().await.is_err());
    assert!(!path.exists());
}

#[valtron_test]
async fn dropping_a_live_proof_keeps_its_owned_state() {
    let fixture = tempfile::tempdir().expect("isolated test directory");
    let directory = live_state_directory("ewe-test-", fixture.path()).expect("live state");
    let record = directory.path().join("owned-keys");
    let mut proof = Box::pin(with_live_test_state(
        directory,
        async { record.try_exists() },
        async {
            let mut file = foundation_nativeapis::native::vfs::create_new_owned_file(&record)
                .expect("create fake owned key state");
            file.write_all(b"owned test key").expect("write fake state");
            drop(file);
            std::future::pending::<()>().await;
        },
    ));

    assert!(poll_fn(|cx| Poll::Ready(proof.as_mut().poll(cx)))
        .await
        .is_pending());
    drop(proof);
    assert_eq!(
        std::fs::read(&record).expect("retain the record"),
        b"owned test key"
    );
}

#[cfg(unix)]
#[valtron_test]
async fn explicit_retry_reopens_private_state_and_preserves_failed_cleanup() {
    use crate::common::retry_live_cleanup;
    use std::os::unix::fs::PermissionsExt as _;

    let parent = tempfile::tempdir().unwrap();
    let root = live_state_directory("ewe-test-recovery-", parent.path())
        .unwrap()
        .keep();
    let state = root.join("kms-state/resources-v1");
    let mut client = foundation_deployment_aws::test_client(&root);
    std::sync::Arc::get_mut(&mut client.state_store)
        .unwrap()
        .set_state_file_creator(foundation_nativeapis::native::vfs::create_new_owned_file);
    let deployment = foundation_deployment_aws::kms::AwsKmsDeployment::live("us-east-1");
    let original = "original fake ownership";
    deployment
        .store(&client)
        .store_typed("0", &original, &client.ctx)
        .await
        .unwrap();
    let record = std::fs::read_dir(&state)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let original_bytes = std::fs::read(&record).unwrap();

    let failed = retry_live_cleanup(root.clone(), &["ewe-test-recovery-"], async |_| {
        Err("injected provider failure".into())
    })
    .await;
    assert_eq!(failed.unwrap_err(), "injected provider failure");
    assert_eq!(std::fs::read(&record).unwrap(), original_bytes);

    let refused = retry_live_cleanup(root.clone(), &["another-provider-"], async |_| {
        panic!("cleanup must not run for a foreign layout");
    })
    .await;
    assert!(refused.is_err());

    std::fs::set_permissions(&record, std::fs::Permissions::from_mode(0o644)).unwrap();
    let exposed = retry_live_cleanup(root.clone(), &["ewe-test-recovery-"], async |_| {
        panic!("cleanup must not run for a non-private record");
    })
    .await;
    assert!(exposed.is_err());
    std::fs::set_permissions(&record, std::fs::Permissions::from_mode(0o600)).unwrap();
    let extra = state.join("foreign-record");
    std::fs::write(&extra, b"another record").unwrap();
    let ambiguous = retry_live_cleanup(root.clone(), &["ewe-test-recovery-"], async |_| {
        panic!("cleanup must not run for ambiguous records");
    })
    .await;
    assert!(ambiguous.is_err());
    std::fs::remove_file(extra).unwrap();

    let wrong_name = state.join("foreign.json");
    std::fs::rename(&record, &wrong_name).unwrap();
    let mismatch = retry_live_cleanup(root.clone(), &["ewe-test-recovery-"], async |reopened| {
        use foundation_db::state::StateStore as _;
        let client = foundation_deployment_aws::test_client(&reopened);
        let store = deployment.store(&client);
        if store.get("0").await.unwrap().is_none() {
            return Err("the selected provider recovery record is absent".into());
        }
        panic!("cleanup must not run for a mismatched record");
    })
    .await;
    assert!(mismatch.unwrap_err().contains("record is absent"));
    assert_eq!(std::fs::read(&wrong_name).unwrap(), original_bytes);
    std::fs::rename(wrong_name, record).unwrap();
    retry_live_cleanup(root.clone(), &["ewe-test-recovery-"], async |reopened| {
        assert_eq!(reopened, root);
        let client = foundation_deployment_aws::test_client(&reopened);
        let store = deployment.store(&client);
        assert_eq!(
            store.get_typed::<String>("0").await.unwrap().as_deref(),
            Some(original)
        );
        store.remove("0").await.map_err(|error| error.to_string())
    })
    .await
    .unwrap();
    assert!(!root.exists());
}
