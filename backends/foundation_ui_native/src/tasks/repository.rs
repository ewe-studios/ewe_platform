//! Keep the repository task command compatible with the application-owned checks.
use super::{add_apple_build, release_set, NativeBuildEnv};
use clap::{builder::OsStringValueParser, Arg, ArgAction, Command};
use foundation_tasks::{ProcessCommand, TaskError, TaskResult, TaskSet};

enum Argument {
    Flag(&'static str),
    Option(&'static str),
    Positional(&'static str, &'static str),
}
fn application_command(
    set: &mut TaskSet,
    name: &'static str,
    local: &'static str,
    summary: &'static str,
    arguments: &'static [Argument],
) -> TaskResult {
    let mut command = Command::new(name).about(summary);
    for argument in arguments {
        command = command.arg(match argument {
            Argument::Flag(key) => Arg::new(*key).long(*key).action(ArgAction::SetTrue),
            Argument::Option(key) => Arg::new(*key)
                .long(*key)
                .value_name(key.to_ascii_uppercase())
                .value_parser(OsStringValueParser::new()),
            Argument::Positional(key, label) => Arg::new(*key)
                .value_name(*label)
                .value_parser(OsStringValueParser::new()),
        });
    }
    set.add_command(name, summary, command, move |ctx, values| async move {
        let root = ctx.require::<NativeBuildEnv>()?.root().await?;
        let mut cmd = ProcessCommand::new("cargo")
            .current_dir(&root)
            .args([
                "run",
                "--locked",
                "--quiet",
                "--profile",
                "uat",
                "--manifest-path",
            ])
            .arg(root.join("backends/foundation_ui_native/examples/ui_todo/tools/tasks/Cargo.toml"))
            .args(["--", "task", "run", local]);
        for argument in arguments {
            match argument {
                Argument::Flag(key) if values.get_flag(key) => cmd = cmd.arg(format!("--{key}")),
                Argument::Option(key) => {
                    if let Some(value) = values.get_one::<std::ffi::OsString>(key) {
                        cmd = cmd.arg(format!("--{key}")).arg(value);
                    }
                }
                Argument::Positional(key, _) => {
                    if let Some(value) = values.get_one::<std::ffi::OsString>(key) {
                        cmd = cmd.arg(value);
                    }
                }
                Argument::Flag(_) => {}
            }
        }
        ctx.exec(cmd).await
    })
}
/// Return the native tasks and their repository application aliases.
///
/// The aliases run the application task command from a repository checkout.
///
/// # Errors
/// Returns an error if a task registration conflicts.
pub fn repository_set() -> Result<TaskSet, TaskError> {
    use Argument::{Flag, Option, Positional};
    let mut set = release_set()?;
    add_apple_build(&mut set)?;
    application_command(
        &mut set,
        "build-android",
        "todo:build-android",
        "Build the Android native libraries",
        &[Flag("with-todo")],
    )?;
    application_command(
        &mut set,
        "bindings:sync-android",
        "todo:sync-android",
        "Update or check the Android bindings",
        &[Flag("check")],
    )?;
    application_command(
        &mut set,
        "todo:prepare-ios",
        "todo:prepare-ios",
        "Prepare the Apple Todo applications",
        &[Flag("sync-bridge"), Positional("output", "OUTPUT")],
    )?;
    application_command(
        &mut set,
        "todo:test-ios",
        "todo:test-ios",
        "Test the Apple Todo applications",
        &[Positional("device", "DEVICE")],
    )?;
    application_command(
        &mut set,
        "todo:test-android",
        "todo:test-android",
        "Test the Android Todo applications",
        &[Option("maven")],
    )?;
    Ok(set)
}
