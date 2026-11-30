# Find your project files

Use the [FieldNotes instructions](../../../../bin/ewe_ui/doc/getting-started/index.md) to generate a project.
Open `ewe-ui.toml` at its root. This file declares the project name, targets, host, and shared package.

| Project file or directory | What it owns |
| --- | --- |
| `application/` | Shared Rust code and settings for common application resources. |
| `web/` | Browser entry point, source modules, resource settings, and web output. |
| `android/` | Gradle project, application identifier, and Android host. |
| `ios/` | Xcode project, scheme, and Apple mobile host. |
| `native-core/` | Rust actions and bindings for an on-device mobile project. |
| `public/` | Launcher and splash inputs for a mobile project. |
| `tools/tasks/` | Optional application task package. Add it and its declaration when the application needs it. |

A web-only project uses the default host setting and has no mobile application identifier.
A mobile project selects a server connection or an on-device core.
Inspect the generated [web templates](../../templates/ui-web) and [native library template](../../templates/mobile-rust) for the file contents.

[Project generator manual](../index.md)
