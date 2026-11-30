# Use the command directly

## Read command options

From the generated project root, run these commands.

```sh
ewe_ui --help
ewe_ui browser-prepare --help
ewe_ui task list
```

The first command lists the top-level commands. The second shows the manifest path and build mode options.
The third lists task names for the current project. For the full command inventory, run `ewe_ui help --llm`.

## Prepare a browser package

`ewe_ui build --target web` prepares the generated project's browser inputs before it stages `web/dist`.
For a Cargo application such as Todo, run preparation from the workspace root before building the server.
Follow the [Todo preparation and start commands](../../../../examples/ui_todo/README.md#run-the-example).
Preparation prints the path to the receipt. A receipt records the input settings and the locations of the prepared files.

If the build prints a missing, invalid, or changed receipt error, run preparation again for the same package and mode.
Use `--release` for a release browser package and the matching server build.
See [receipt validation](../../../../backends/foundation_resources/doc/internals/index.md#browser-preparation-and-validation) for the build inputs.
Use [Cargo storage](../../../../docs/build-storage.md) to find the configured build target and wait for its lock.

## Add a local task

The example prints one label from a task named `notes:show`.
From the generated `FieldNotes` directory, create a Rust package in `tools/tasks` with the following files.
The command uses Cargo to run that package. Give Cargo access to the package registry or use cached dependencies.

`tools/tasks/Cargo.toml`

```toml
[package]
name = "fieldnotes_tasks"
version = "0.1.0"
edition = "2021"

[workspace]

[dependencies]
clap = { version = "4", features = ["derive"] }
foundation_tasks = "0.1.1"
```

`tools/tasks/src/lib.rs`

```rust
use foundation_tasks::{TaskContext, TaskError, TaskResult, TaskSet};

#[derive(clap::Args)]
struct Show {
    label: String,
}

async fn show(_: TaskContext, args: Show) -> TaskResult {
    println!("{}", args.label);
    Ok(())
}

pub fn tasks() -> Result<TaskSet, TaskError> {
    let mut set = TaskSet::new("FieldNotes tasks").with_namespace("notes");
    set.add("show", "Print the label", show)?;
    Ok(set)
}
```

`tools/tasks/src/main.rs`

```rust
use foundation_tasks::{task, TaskResult, TaskRunner};

#[task]
async fn main(mut runner: TaskRunner) -> TaskResult {
    runner.register(fieldnotes_tasks::tasks()?)?;
    runner.run().await
}
```

Add these tables to the end of `ewe-ui.toml`.

```toml
[tasks]
manifest = "tools/tasks/Cargo.toml"
namespace = "notes"

[[tasks.commands]]
name = "show"
description = "Print the label"

[[tasks.commands.arguments]]
name = "label"
kind = "positional"
description = "Label to print"
required = true
```

Run these commands in the same directory.

```sh
ewe_ui task list
ewe_ui task run notes:show --help
ewe_ui task run notes:show Notebook
```

The list shows `notes:show`. Help shows the required positional label. The last command prints `Notebook` and exits with status zero.
The command forwards each input to the task package as a separate argument.
See the [Todo task registry](../../../../examples/ui_todo/tools/tasks/src/lib.rs) for a working group of build and device tasks.
See the [task library guide](../../../../backends/foundation_tasks/README.md) for additional task types.

[Command manual](../index.md)
