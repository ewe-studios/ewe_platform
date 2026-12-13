//! Check desktop test-process control without using an application window.

use std::process::Command;

use foundation_ui_native::infrastructure::testing::desktop::{
    DesktopApplication, DesktopError, WindowRequest,
};

#[test]
fn desktop_process_reports_observation_failure_and_reaps_the_child() {
    futures_lite::future::block_on(async {
        let mut command = Command::new("/bin/sleep");
        command.arg("30");
        let mut application = DesktopApplication::launch(command)
            .await
            .expect("Prepare the packaged observer and launch a process");
        let pid = application.id();
        assert!(pid > 0);
        let invalid = application
            .observe(WindowRequest {
                window: Some(0),
                ..WindowRequest::default()
            })
            .await
            .expect_err("Reject an invalid native window identifier");
        assert!(matches!(invalid, DesktopError::InvalidRequest(_)));

        let missing = application
            .observe(WindowRequest {
                timeout_millis: 100,
                ..WindowRequest::default()
            })
            .await
            .expect_err("Report a process without a visible window");
        #[cfg(target_os = "linux")]
        assert!(matches!(missing, DesktopError::Linux(_)));
        #[cfg(not(target_os = "linux"))]
        assert!(matches!(
            missing,
            DesktopError::Command {
                tool: "Native window observer",
                ..
            }
        ));

        let status = application.shutdown().await.expect("Stop the child");
        assert!(!status.success());
        let exists = Command::new("/bin/kill")
            .args(["-0", &pid.to_string()])
            .output()
            .expect("Check the process identifier");
        assert!(!exists.status.success(), "The test process is gone");
    });
}
