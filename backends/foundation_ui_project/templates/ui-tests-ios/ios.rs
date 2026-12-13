use super::{Result, Scenario};
use foundation_ui_native::tasks::device::ios::Simulator;

pub fn run(scenario: Scenario) -> Result {
    let id = std::env::var("EWE_IOS_UDID").expect("Set EWE_IOS_UDID to a simulator identifier");
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        return Err("Invalid simulator identifier".into());
    }
    let simulator = Simulator::new(
        super::native_context(),
        format!("platform=iOS Simulator,id={id}"),
    );
    let project = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../ios/{{ PROJECT_NAME }}.xcodeproj");
    let output = super::captures("ios")?;
    let bundle = output.join(format!("run-{}.xcresult", std::process::id()));
    let command = simulator
        .test_command(
            &project,
            "{{ PROJECT_NAME }}",
            "CounterUITests/CounterUITests/testCounter",
            &output.join("derived"),
            &bundle,
        )?
        .arg(format!("EWE_COUNTER_TITLE={}", scenario.title))
        .arg(format!("EWE_COUNTER_BUTTON={}", scenario.button))
        .arg(format!("EWE_COUNTER_VALUES={}", scenario.counts.join(",")));
{% if HOST == "server" %}    let server = std::env::var("EWE_COUNTER_SERVER")
        .expect("Set EWE_COUNTER_SERVER to the counter server");
    let command = command.arg(format!("EWE_COUNTER_SERVER={server}"));
{% endif %}    eprintln!("Simulator captures in {}", bundle.display());
    let command = match std::env::var("CARGO_BUILD_JOBS") {
        Ok(jobs) => command.arg("-jobs").arg(jobs),
        Err(_) => command,
    };
    foundation_core::valtron::block_on_future_scoped(async {
        simulator.run(command).await?;
        for step in 0..scenario.counts.len() {
            let directory = bundle.with_extension(format!("step-{step}"));
            simulator
                .export_attachment(&directory, &bundle, &format!("step-{step}*"))
                .await?;
        }
        Ok::<(), foundation_tasks::TaskError>(())
    })?;
    Ok(())
}
