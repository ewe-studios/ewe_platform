# Create an Ewe user interface application

## Why

I want a clear path from an empty directory to a running application.
The wizard helps me choose a target, and the build and run commands give the team the same steps to follow.
When an application needs a new check, I can add a named task to the same command.

### Give an application its own command

The Todo application registers `seed-starter` in its Rust task package.

```rust
let mut set = TaskSet::new("ui_todo_tasks").with_namespace("todo");
set.add(
    "seed-starter",
    "Add one Todo through the server action endpoint",
    |ctx, args: Seed| async move { seed::run(&ctx, &args.url).await },
)?;
```

Todo puts its commands in a manifest, a file that describes the project.
This entry names the Rust task package and the input it needs.

```toml
[tasks]
manifest = "tools/tasks/Cargo.toml"
namespace = "todo"

[[tasks.commands]]
name = "seed-starter"
description = "Add one Todo through the action endpoint"

[[tasks.commands.arguments]]
name = "url"
kind = "positional"
required = true
description = "Todo server URL"
```

The command passes the address to the task as one value. The task sends the request that adds a record.
Start the Todo server. Then run `ewe_ui task run todo:seed-starter http://127.0.0.1:8180/` from `backends/foundation_ui_native/examples/ui_todo`.
Reload the Todo page. The list contains the new entry. [Task declaration](../../backends/foundation_ui_native/examples/ui_todo/ewe-ui.toml) · [Rust task registration](../../backends/foundation_ui_native/examples/ui_todo/tools/tasks/src/lib.rs)

[Open the crate manual](doc/index.md).

Use the [operations manuals](docs/README.md) to build, run, or publish a project.

Run `ewe_ui new` to open the wizard. Enter a name and choose the platforms for the application.
Move with the arrow keys. Press Space to select a platform. Press Escape to cancel.

Give all arguments on the command line when a script creates the project.

```sh
ewe_ui new --name FieldNotes --target web --target android --target ios --app-id com.example.fieldnotes --host server --output .
cd FieldNotes
ewe_ui build --target web
ewe_ui build --target web --offline
ewe_ui devices list --target android
ewe_ui devices list --target ios
```

The generator writes shared Rust code in `application` and makes a directory for each platform you select.
It records the name, shared directory, and mobile settings in `ewe-ui.toml`.
If you choose the on-device host, the generator adds a Rust library for the mobile platforms.

## Test the generated counter

See `application/TESTING.md` for commands that match the selected hosts.
Run the unit and integration suites without a device.

```sh
cargo test --manifest-path application/Cargo.toml --test units
cargo test --manifest-path application/Cargo.toml --test integration
```

For web projects, build the web application before the acceptance suite.
The suite runs the browser test by default. Select mobile tests explicitly.
The driver checks zero, presses Increment twice and captures all three results.

## Build and run

- For the web, install Cargo, the WebAssembly target and the wasm-bindgen tools. Find the output in `web/dist`.
- For Android, install the Android software development kit and Java. Use the Gradle command in the generated project.
- For iOS, install Xcode on macOS. Add the iOS version that the simulator needs.
- For an on-device project, install the Rust targets for your platforms. On Android, install the native development kit and cargo-ndk.

Use `ewe_ui build --target android` to make a debug Android package.
Use `ewe_ui build --target ios` to make an iOS simulator build.
When you start a device or run an application, use its identifier from the device list.

```sh
ewe_ui devices start --target android --device DEVICE_ID
ewe_ui run --target android --device DEVICE_ID
ewe_ui run --target ios --device SIMULATOR_ID
ewe_ui task run native:build-ios --help
```

To sign an Android release, set `EWE_ANDROID_KEYSTORE`, `EWE_ANDROID_STORE_PASSWORD`, `EWE_ANDROID_KEY_ALIAS`, and `EWE_ANDROID_KEY_PASSWORD`.
Then run `ewe_ui build --target android --release`.

## Add an application task

Put a Rust library and a small Rust program in `tools/tasks`.
The library returns a `foundation_tasks::TaskSet`, a group of commands. The program adds that group to a `TaskRunner`.
Use the same group name, commands, and inputs in the project manifest.

```toml
[tasks]
manifest = "tools/tasks/Cargo.toml"
namespace = "fieldnotes"

[[tasks.commands]]
name = "check-record"
description = "Check the specified record"

[[tasks.commands.arguments]]
name = "record"
description = "Record identifier"
required = true
```

An input uses a named option by default. Set `kind` to `flag` for a switch or `positional` for an unnamed value.
Use `repeat = true` to accept multiple values for an option or for the last positional input.
The task starts in the application directory. Cargo gets each input as a separate value.
The task's exit status is also the command's exit status.

```sh
ewe_ui task list
ewe_ui task run fieldnotes:check-record --record example
ewe_ui help --llm
```

The help output lists the available commands and their options. It also lists the tasks for the current application.

## Doc

- [Command overview](doc/index.md)
  - [Choose your first target](doc/index.md#choose-your-first-target)
- [Build and open FieldNotes](doc/getting-started/index.md)
  - [Check the starter with checkout dependencies](doc/getting-started/index.md#check-the-starter-with-checkout-dependencies)
  - [Build and open the application](doc/getting-started/index.md#build-and-open-the-application)
  - [Change the counter](doc/getting-started/index.md#change-the-counter)
  - [Follow the generated files](doc/getting-started/index.md#follow-the-generated-files)
  - [Choose a mobile host](doc/getting-started/index.md#choose-a-mobile-host)
  - [Apply a named update](doc/getting-started/index.md#apply-a-named-update)
  - [Check another lower-level interface](doc/getting-started/index.md#check-another-lower-level-interface)
- [Run commands and add a task](doc/usage/index.md)
  - [Read command options](doc/usage/index.md#read-command-options)
  - [Prepare a browser package](doc/usage/index.md#prepare-a-browser-package)
  - [Add a local task](doc/usage/index.md#add-a-local-task)
