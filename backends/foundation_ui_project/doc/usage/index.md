# Use the project generator from Rust

Add `foundation_ui_project` to a native Rust package. This example uses the default feature selection.
Pass an existing, writable parent directory in which `FieldNotes` is absent.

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

The function creates `FieldNotes/ewe-ui.toml` and a browser project.
Call it again with the same parent to see an error for an existing destination.

## Select a host and read local tasks

For Android or iOS, include the selected `Target` and give `Application::new` a mobile application identifier.
Use `Host::Server` for a renderer that sends its actions to a server.
Use `Host::OnDevice` for a renderer that calls a compiled Rust core.
The [native starter](../../../../backends/foundation_ui_native/doc/getting-started/index.md) runs both host choices.

An existing project can use `LocalTasks::discover(root)` to read its optional task metadata.
A project without that declaration returns `Ok(None)`.
Use the [command's task guide](../../../../bin/ewe_ui/doc/usage/index.md#add-a-local-task) for the manifest and the matching Rust task.

[Project generator manual](../index.md)
