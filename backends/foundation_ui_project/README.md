# Ewe application project generator

## Why

When I start a product, I want the team to have a project it can read and extend.
One validated declaration selects the shared code, the web or mobile templates, and the native host settings.
The generator writes a complete project tree, and later build commands can read the same declaration.

### Give the generator a project plan

The `ewe_ui new` command reads the name, platforms, and mobile settings. It passes these values to the project generator.

```rust
Application::new(
    name,
    args.target.into_iter().collect(),
    args.app_id,
    args.host.unwrap_or_default(),
)
```

After validation, the command calls `generate` to write the files and `ewe-ui.toml`.
Later, build commands read that file to find which platforms the project supports.
[Command caller](../../bin/ewe_ui/src/main.rs) · [Project model](src/application.rs)

An application declaration describes the project and its platforms.
Use this package to check a new declaration, write the first project files, or load a declaration from disk.

[Open the crate manual](doc/index.md).

## Doc

- [Project generator overview](doc/index.md)
  - [Choose a project target](doc/index.md#choose-a-project-target)
- [Generate FieldNotes from Rust](doc/getting-started/index.md)
  - [Write a project command](doc/getting-started/index.md#write-a-project-command)
  - [Find the generated files](doc/getting-started/index.md#find-the-generated-files)
- [Validate options and read a project](doc/usage/index.md)
  - [Select a host and read local tasks](doc/usage/index.md#select-a-host-and-read-local-tasks)
