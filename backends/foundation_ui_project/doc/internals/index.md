# How project generation works

1. `Application::new` fills in default settings for each target. It checks the proposed project.
2. `Application::generate` begins writing files in a temporary directory.
3. The generator fills the selected templates with the project's name, platforms, and host settings.
4. It writes `ewe-ui.toml` and moves the complete project into place.
5. Commands call `Application::load` to read and check that file.

Choose an unused destination. If you generate the same project again, the command reports the existing files and leaves them in place.
The project model checks settings and moves completed files. [Project model](../../src/application.rs)
The mobile code checks identifiers and sets executable permissions. [Mobile helper](../../src/mobile.rs)
The crate build includes the template files. [Build script](../../build.rs) · [Templates](../../templates)
The version table lists the Rust packages that new applications use. [Versions](../../rust-versions.toml)

## Extend a template

- Edit the template that writes the file you need. Android and iOS each share some files across both host choices.
- Keep the names and paths that the command and build read from `ewe-ui.toml`.
- Generate a web project, a mobile project, and a combined project. Check that a second run preserves the existing destination.
- When you add a target, update the settings, the checks, the template, and the command options together.

Run the project tool and read the written declaration. [Generator walkthrough](../getting-started/index.md)
Build and open the generated web project to see that the new files work together. [Browser walkthrough](../../../../bin/ewe_ui/doc/getting-started/index.md#build-and-open-the-application)

[Project generator manual](../index.md)
