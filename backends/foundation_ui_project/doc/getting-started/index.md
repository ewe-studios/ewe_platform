# Generate a project from Rust

Use the project generator in your own developer tool. The tool below generates a web project and prints its manifest.
This is the same generation step that `ewe_ui new` calls after it reads the command options.

## Write a project command

Create a directory named `project-maker` outside the Ewe checkout. In that directory create `Cargo.toml`.
Substitute the absolute path to your checkout.

```toml
[package]
name = "project-maker"
version = "0.1.0"
edition = "2024"

[dependencies]
foundation_ui_project = { path = "/path/to/ewe_platform/backends/foundation_ui_project" }

[workspace]
```

Create `src/main.rs`.

```rust
use foundation_ui_project::application::{Application, Host, Target};
use std::{error::Error, path::PathBuf};

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let parent = std::env::args_os().nth(1).map_or_else(|| PathBuf::from("."), PathBuf::from);
    let plan = Application::new("FieldNotes".into(), [Target::Web].into(), None, Host::Server)?;
    let root = plan.generate(&parent)?;
    let saved = Application::load(&root)?;
    println!("{} uses shared code in {}", saved.name, saved.shared.display());
    println!("Manifest at {}", root.join("ewe-ui.toml").display());
    Ok(())
}
```

The target selects the web template. The third argument supplies a mobile application identifier when a plan includes Android or iOS.
The web-only project uses `Host::Server` as its default manifest value. A mobile host choice applies when you select a mobile target.
The generator writes the project to the chosen parent. It returns an error if that parent already contains `FieldNotes`.

From `project-maker`, run the command.

```sh
cargo run -- ./generated
```

It prints `FieldNotes uses shared code in application` and the path to the manifest.
Open `generated/FieldNotes/ewe-ui.toml` and check that it contains `targets = ["web"]` and `shared = "application"`.
The command-line interface loads these values when it builds a target.
Use the [FieldNotes build steps](../../../../bin/ewe_ui/doc/getting-started/index.md#change-the-counter) from `generated/FieldNotes` to customize and open the result.

## Find the generated files

| Project file or directory | What it owns |
| --- | --- |
| `application/` | Shared Rust code and settings for common application resources. |
| `web/` | Browser entry point, source modules, resource settings, and web output. |
| `android/` | Gradle project, application identifier, and Android host. |
| `ios/` | Xcode project, scheme, and Apple mobile host. |
| `native-core/` | Rust actions and bindings for an on-device mobile project. |
| `public/` | Launcher and splash inputs for a mobile project. |
| `tools/tasks/` | Optional application task package. Add it and its declaration when the application needs it. |

See the [command caller](../../../../bin/ewe_ui/src/main.rs), the [public project model](../../src/application.rs), and the [web template](../../templates/ui-web).

[Project generator manual](../index.md)
