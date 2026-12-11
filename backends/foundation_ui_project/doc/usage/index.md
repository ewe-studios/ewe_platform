# Use the project generator from Rust

Add `foundation_ui_project` to a native Rust package with the default Cargo options.
Give this function a directory you can write to. The directory must have no `FieldNotes` entry.

```rust
use foundation_ui_project::application::{Application, Host, Target};
use std::path::Path;

fn generate_web(parent: &Path) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let plan = Application::new(
        "FieldNotes".into(),
        [Target::Web].into_iter().collect(),
        None,
        Host::Server,
    )?;
    let root = plan.generate(parent)?;
    let saved = Application::load(&root)?;
    assert_eq!(saved.name, "FieldNotes");
    assert!(saved.targets.contains(&Target::Web));
    assert!(root.join("web/Cargo.toml").is_file());
    Ok(())
}
```

The function writes `FieldNotes/ewe-ui.toml` and the web files.
Run it again with the same directory. It reports that the project already exists.
See the [public project methods](../../src/application.rs) or run the [complete project tool](../getting-started/index.md#write-a-project-command).

## Select a host and read local tasks

To build for Android or iOS, include its `Target` and give `Application::new` a mobile application identifier.
Choose `Host::Server` to send actions to a server. Choose `Host::OnDevice` to run actions in the native app.
Follow both options in the [native starter guide](../../../../backends/foundation_ui_native/docs/getting-started/index.md).

Call `LocalTasks::discover(root)` to read the commands for an existing project.
If the project does not declare commands, the function returns `Ok(None)`.
Use the [command's task guide](../../../../bin/ewe_ui/doc/usage/index.md#add-a-local-task) for the manifest and the matching Rust task.

[Project generator manual](../index.md)
