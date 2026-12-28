//! Pure unit tests for Android and iOS device task flags and destination parsing.

use foundation_tasks::ProcessCommand;
use foundation_ui_native::tasks::device::{ios::destination_id, with_android_audio};

#[test]
fn android_emulator_audio_is_enabled_by_default_and_can_be_muted() {
    let enabled = with_android_audio(ProcessCommand::new("emulator"), true);
    assert!(!enabled.args.iter().any(|arg| arg == "-no-audio"));
    let muted = with_android_audio(ProcessCommand::new("emulator"), false);
    assert!(muted.args.iter().any(|arg| arg == "-no-audio"));
}

#[test]
fn simulator_destination_requires_a_nonempty_identifier() {
    assert!(matches!(
        destination_id("platform=iOS Simulator,id=SIM-123,name=iPhone"),
        Ok("SIM-123")
    ));
    assert!(destination_id("platform=iOS Simulator,name=iPhone").is_err());
    assert!(destination_id("platform=iOS Simulator,id=").is_err());
}
