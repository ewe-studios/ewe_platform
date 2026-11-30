# How the Ewe UI command works

A task is a command with a name and a list of inputs. A task set puts commands in one group.
The namespace is the group name that appears before the colon in a task command.

1. The main function adds the public commands and the tasks for native and browser builds. [Entry point](../../src/main.rs)
2. The command reads the project settings from arguments or prompts in the wizard. [Wizard](../../src/wizard.rs)
3. The project library checks the settings and writes the files. [Project source](../../../../backends/foundation_ui_project/src/application.rs)
4. Build and device commands read the project file and choose the program for the requested platform. [Operations](../../src/operations.rs)
5. The local task loader reads the task package path. It forwards the inputs when Cargo runs the task. [Local tasks](../../src/local.rs)

The loader looks for the task's `Cargo.toml` inside the current application. It rejects paths outside that directory.
Cargo runs the task from the application directory.

## Extend a command or template

- Add the new command and its argument types where the other commands for that operation live. Check help and an invalid argument.
- Change the owning template in the [project crate](../../../../backends/foundation_ui_project/doc/internals/index.md). Keep project validation in that crate.
- Keep the task name and result when you change how tasks run. Check help, an argument with spaces, and a task error.

Generate FieldNotes and inspect `ewe-ui.toml` and the browser output. [FieldNotes walkthrough](../getting-started/index.md)
Use a label with spaces to check that a local task receives one argument. [Local task walkthrough](../usage/index.md#add-a-local-task)
Use the [operations manuals](../../docs/README.md) for build, run, and release steps.

[Command manual](../index.md)
