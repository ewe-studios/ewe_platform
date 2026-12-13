//! Run the Todo applications on an iPhone simulator.
use super::{device, output::device_query as query, NativeBuildEnv};
use clap::Args;
use foundation_tasks::{ProcessCommand, TaskContext, TaskError, TaskResult};
use foundation_ui_native::tasks::{
    device::{fetch_nonempty, sim},
    project::resources,
};
use foundation_ui_project::application::Target;
use serde_json::Value;
use std::{fs, path::Path};

#[derive(Args)]
pub(super) struct Todo {
    device: Option<String>,
}
async fn test_app(
    ctx: &TaskContext,
    root: &Path,
    products: &Path,
    app: &str,
    scheme: &str,
    id: &str,
    urls: Option<(&str, &str)>,
) -> TaskResult {
    let env = ctx.require::<NativeBuildEnv>()?;
    let inputs = resources::prepare(
        ctx,
        &root.join("backends/foundation_ui_native/examples/ui_todo"),
        &products.join(scheme).join("resource-inputs"),
        Target::Ios,
        false,
    )
    .await?;
    let mut cmd = env
        .apple_command(root, "xcodebuild")
        .arg("-project")
        .arg(root.join(format!("backends/foundation_ui_native/examples/ui_todo/ios/{app}/{scheme}.xcodeproj")))
        .args([
            "-scheme",
            scheme,
            "-destination",
            &format!("platform=iOS Simulator,id={id}"),
            "-derivedDataPath",
        ])
        .arg(products.join(scheme))
        .arg("-clonedSourcePackagesDirPath")
        .arg(products.join("packages"))
        .args([
            "-parallel-testing-enabled",
            "NO",
            "CODE_SIGN_IDENTITY=-",
            "test",
        ]);
    if let Some((url, data)) = urls {
        cmd = cmd
            .env("TEST_RUNNER_EWE_TODO_URL", url)
            .env("TEST_RUNNER_EWE_DATA_URL", data);
    }
    ctx.exec(inputs.apply(cmd)).await
}

pub(super) async fn todo(ctx: TaskContext, args: Todo) -> TaskResult {
    let env = ctx.require::<NativeBuildEnv>()?;
    let root = env.root().await?;
    let id = if let Some(id) = args.device {
        id
    } else {
        let bytes = query(
            &ctx,
            sim(&env, &root).args(["list", "devices", "available", "-j"]),
        )
        .await?;
        let view: Value = serde_json::from_slice(&bytes).map_err(TaskError::operation)?;
        view["devices"]
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(k, _)| k.contains(".iOS-"))
            .flat_map(|(_, v)| v.as_array().into_iter().flatten())
            .find(|v| v["name"].as_str().is_some_and(|n| n.starts_with("iPhone")))
            .and_then(|v| v["udid"].as_str())
            .ok_or_else(|| TaskError::operation("No available iPhone simulator"))?
            .to_owned()
    };
    let products = root.join("target/native-ui/ios-todo-tests");
    fs::create_dir_all(&products).map_err(TaskError::operation)?;
    super::todo::prepare(
        ctx.clone(),
        super::todo::Prepare {
            sync_bridge: false,
            output: None,
        },
    )
    .await?;
    ctx.exec(sim(&env, &root).args(["bootstatus", &id, "-b"]))
        .await?;
    test_app(
        &ctx,
        &root,
        &products,
        "todo_on_device",
        "TodoOnDevice",
        &id,
        None,
    )
    .await?;
    let exe = device::host(&ctx, &root).await?;
    let (ctx, root, products, id, exe) = (
        &ctx,
        root.as_path(),
        products.as_path(),
        id.as_str(),
        exe.as_path(),
    );
    device::server(ctx, root, exe, |base| async move {
        let first = products.join("first.bin");
        fetch_nonempty(ctx, &format!("{base}/initial"), &first).await?;
        device::data_server(ctx, root, |data| async move {
            test_app(
                ctx,
                root,
                products,
                "todo_server",
                "TodoServer",
                id,
                Some((&base, &data)),
            )
            .await?;
            let second = products.join("second.bin");
            fetch_nonempty(ctx, &format!("{base}/initial"), &second).await?;
            for (text, expected) in [
                ("Server integration task", true),
                ("Device-only task", false),
            ] {
                match ctx
                    .exec(
                        ProcessCommand::new("grep")
                            .env("LC_ALL", "C")
                            .args(["-aFq", text])
                            .arg(&second),
                    )
                    .await
                {
                    Ok(()) if expected => {}
                    Err(TaskError::Exit { code: 1, .. }) if !expected => {}
                    Err(e) if !matches!(e, TaskError::Exit { code: 1, .. }) => return Err(e),
                    _ => {
                        return Err(TaskError::operation(format!(
                            "Unexpected server frame for {text}"
                        )))
                    }
                }
            }
            Ok(())
        })
        .await
    })
    .await
}
