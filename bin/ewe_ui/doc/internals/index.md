# How the Ewe UI command works

A task is a named command and its argument rules. A task set gives a group of commands one namespace.
A namespace keeps application task names separate from built-in commands.

1. The entry point registers the main commands, native tasks, and browser tasks. [Entry point](../../src/main.rs)
2. The generator builds a project description from command options or the terminal wizard. [Wizard](../../src/wizard.rs)
3. The project crate validates the description and creates the files. [Project source](../../../../backends/foundation_ui_project/src/application.rs)
4. Build and device operations load the manifest and select the platform command. [Operations](../../src/operations.rs)
5. Local task discovery loads the declared task package and copies its arguments to the child process. [Local tasks](../../src/local.rs)

The loader resolves the task manifest relative to the current application directory.
It checks that the resolved `Cargo.toml` stays inside the application.
The child uses the application root as its working directory.

## Extend a command or template

- Add a command and its typed arguments in the operation that owns it. Check the public help and an invalid argument before running the command.
- Change the owning template in the [project crate](../../../../backends/foundation_ui_project/doc/internals/index.md). Keep project validation in that crate.
- Preserve namespace and exit status behavior when you change local dispatch. Check help, arguments with spaces, and one task failure.

Use the [application contract tests](../../tests/application.rs) and the [local task test](../../tests/local.py).
The [web test](../../tests/web.py) covers the generated package output.
Use the [operations manuals](../../docs/README.md) for build, run, and release steps.

[Command manual](../index.md)
