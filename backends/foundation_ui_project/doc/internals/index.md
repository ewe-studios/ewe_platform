# How project generation works

1. `Application::new` fills in the platform defaults and validates the plan.
2. `Application::generate` builds a complete project in a staging directory.
3. The project generator copies the selected templates and supplies their names, targets, and host settings.
4. The generator writes `ewe-ui.toml` and publishes the completed directory.
5. Later operations use `Application::load` to read and validate that declaration.

The destination must be absent. A second generation reports an error and preserves the first project.
The [project model](../../src/application.rs) owns validation and publication.
The [mobile helper](../../src/mobile.rs) owns mobile identifier validation and executable permissions.
The crate [build script](../../build.rs) and [templates](../../templates) form the generator inputs.
Cargo package versions for the templates are in [the version table](../../rust-versions.toml).

## Extend a template

- Change the smallest template that owns the output. Common Android and iOS templates serve both native host choices.
- Preserve the files and names that the command and the native build read from `ewe-ui.toml`.
- Verify web-only, single mobile, and combined target generation. Check that an existing destination survives a failed repeat.
- Change the target model, validation, template, and command together if an approved feature adds a target.

Use the [application contract tests](../../../../bin/ewe_ui/tests/application.rs) to check the project declaration and generated files.
Use the [web and package tests](../../../../bin/ewe_ui/tests/web.py) to check consumer output.

[Project generator manual](../index.md)
