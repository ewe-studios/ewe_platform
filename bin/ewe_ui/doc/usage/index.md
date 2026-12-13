# Use the command directly

## Read command options

Open the generated project's main directory. Run these commands.

```sh
ewe_ui --help
ewe_ui browser-prepare --help
ewe_ui task list
```

The first command lists the main commands. The second shows which project file and build type you can select.
The third lists commands from the project. Run `ewe_ui help --llm` to see the complete list of command options.

## Prepare a browser package

For a generated web project, the build command prepares the browser files and writes `web/dist`.
For an application with its own Cargo server, prepare the browser files first. Run preparation from the repository root.
Follow the [Todo preparation and start commands](../../../../backends/foundation_ui_native/examples/ui_todo/README.md#run-the-example).
The preparation command prints the receipt path. The receipt is a file that records the inputs and prepared browser files.

If the receipt is missing or out of date, prepare the same package again with the same build options.
For a release package, pass `--release` to preparation and to the server build.
The resource build checks the selected inputs and files in the receipt. [Receipt reader](../../../../backends/foundation_resources/src/package/browser.rs)
Use [Cargo storage](../../../../docs/build-storage.md) to find the configured build target and wait for its lock.

## Add a local task

Add a command named `notes:show` to the generated `FieldNotes` project. It takes one label and prints it.
In the project, create a Rust package at `tools/tasks` with these files.
Cargo runs this package when you invoke the task. It loads dependencies from its cache or the package registry.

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

Put this task description at the end of `ewe-ui.toml`.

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

The list contains `notes:show`. The help explains that you must give a label.
The last command prints `Notebook` and succeeds. The runner passes each value to the Rust task as its own argument.
See the [Todo task registry](../../../../backends/foundation_ui_native/examples/ui_todo/tools/tasks/src/lib.rs) for a working group of build and device tasks.
See the [task library guide](../../../../backends/foundation_tasks/README.md) for additional task types.

[Command manual](../index.md)
