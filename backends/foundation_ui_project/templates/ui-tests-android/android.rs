use super::{Result, Scenario};
use foundation_tasks::ProcessCommand;
use foundation_ui_native::tasks::device::{Options, android::Screen};

pub fn run(scenario: Scenario) -> Result {
    foundation_core::valtron::block_on_future_scoped(exercise(scenario))
}

async fn exercise(scenario: Scenario) -> Result {
    let serial = std::env::var("EWE_ANDROID_SERIAL")
        .expect("Select an emulator with EWE_ANDROID_SERIAL");
    if serial
        .strip_prefix("emulator-")
        .and_then(|port| port.parse::<u16>().ok())
        .is_none()
    {
        return Err("Select an Android emulator, for example emulator-5554".into());
    }
    let ctx = super::native_context();
    let adb = ProcessCommand::new("adb").arg("-s").arg(serial);
    let mut options = Options::default();
    options.extend_from_host(&["EWE_ANDROID_VIEW_TIMEOUT", "EWE_ANDROID_VIEW_POLL_MS"]);
    let screen = Screen::configured(&ctx, adb, "{{ APP_ID }}", &options)?;
    let captures = super::captures("android")?;
{% if HOST == "server" %}    let server = std::env::var("EWE_COUNTER_SERVER")
        .expect("Set EWE_COUNTER_SERVER to the counter server");
    let extras = &[("server", server.as_str()), ("server_actions", "increment")];
{% else %}    let extras = &[];
{% endif %}    screen.shell(&["am", "force-stop", "{{ APP_ID }}"]).await?;
    screen
        .launch_component("{{ APP_ID }}/.MainActivity", extras)
        .await?;
    for (step, expected) in scenario.counts.iter().enumerate() {
        if step > 0 {
            screen.tap(scenario.button, &[scenario.title]).await?;
        }
        screen
            .wait(&[scenario.title, scenario.button, expected], &[])
            .await?;
        screen
            .screenshot_to(captures.join(format!("step-{step}.png")))
            .await?;
    }
    Ok(())
}
