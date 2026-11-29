#![cfg(feature = "build")]
use foundation_resources::ResourceBundler;
use std::fs;

#[test]
fn one_manifest_stages_four_independent_targets() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let path = root.join("resources.toml");
    fs::write(root.join("web.txt"), "web only").unwrap();
    fs::write(root.join("producer.output"), "desktop producer").unwrap();
    fs::write(
        &path,
        r#"
targets = ["web", "android", "ios", "desktop"]
[web]
destination = "web"
[android]
destination = "android"
[ios]
destination = "ios"
[desktop]
destination = "desktop"
[[resource]]
name = "web.txt"
path = "web.txt"
targets = ["web"]
"#,
    )
    .unwrap();
    let mut resources = ResourceBundler::from_manifest(&path).unwrap();
    resources.generated("version", "1.0").unwrap();
    fs::remove_file(&path).unwrap();
    let selected = resources.selected_targets().unwrap();
    assert!(selected.web() && selected.android() && selected.ios() && selected.desktop());
    let web = resources.web().unwrap().build().unwrap();
    assert!(resources
        .android()
        .unwrap()
        .with_destination(&web.directory)
        .build()
        .is_err());
    let original = fs::metadata(web.directory.join("web.txt"))
        .unwrap()
        .modified()
        .unwrap();
    let (android, ios, desktop) = std::thread::scope(|scope| {
        let android = scope.spawn(|| resources.android().unwrap().build().unwrap());
        let ios = scope.spawn(|| resources.ios().unwrap().build().unwrap());
        let desktop = scope.spawn(|| {
            resources
                .desktop()
                .unwrap()
                .build_with_files(&[("custom.txt".into(), "producer.output".into())])
                .unwrap()
        });
        (
            android.join().unwrap(),
            ios.join().unwrap(),
            desktop.join().unwrap(),
        )
    });
    resources.web().unwrap().build().unwrap();
    assert_eq!(
        fs::metadata(web.directory.join("web.txt"))
            .unwrap()
            .modified()
            .unwrap(),
        original
    );
    #[cfg(all(feature = "runtime", not(target_arch = "wasm32")))]
    read_desktop_resource(&desktop.directory);
    for stage in &[web, android, ios, desktop] {
        assert_eq!(fs::read(stage.directory.join("version")).unwrap(), b"1.0");
    }
    assert_eq!(fs::read(root.join("web/web.txt")).unwrap(), b"web only");
    assert!(!root.join("android/web.txt").exists());
    assert!(!root.join("ios/web.txt").exists());
    assert!(!root.join("desktop/web.txt").exists());
    assert_eq!(
        fs::read(root.join("desktop/custom.txt")).unwrap(),
        b"desktop producer"
    );

    let relocated = resources
        .desktop()
        .unwrap()
        .with_destination(root.join("desktop-override"))
        .with_payload("payload")
        .build()
        .unwrap();
    assert_eq!(relocated.directory, root.join("desktop-override/payload"));
    assert_eq!(
        fs::read(relocated.directory.join("version")).unwrap(),
        b"1.0"
    );
    assert_eq!(fs::read(root.join("desktop/version")).unwrap(), b"1.0");
}

#[test]
fn environment_precedence_and_receipt() {
    const CHILD: &str = "EWE_TEST_BUNDLER_ENV";
    if let Ok(mode) = std::env::var(CHILD) {
        assert_build_script_result(&mode);
        return;
    }
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::write(
        root.join("resources.toml"),
        r#"
targets = ["web", "android"]
[web]
destination = "web"
[android]
destination = "manifest-android"
payload = "manifest"
[[resource]]
name = "version"
generated = "generator.txt"
targets = ["android"]
"#,
    )
    .unwrap();
    for mode in [
        "manifest",
        "environment",
        "script",
        "conflict",
        "ambiguous",
        "unknown",
    ] {
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", "environment_precedence_and_receipt"])
            .current_dir(root)
            .env(CHILD, mode)
            .env("CARGO_CFG_TARGET_OS", "linux")
            .env_remove("CARGO_MANIFEST_DIR")
            .env_remove("OUT_DIR")
            .env_remove("EWE_RESOURCE_RECEIPT")
            .env_remove("EWE_RESOURCE_PAYLOAD")
            .env_remove("EWE_RESOURCE_DEST")
            .env_remove("EWE_RESOURCE_TARGET");
        match mode {
            "manifest" => {
                command.env("EWE_RESOURCE_TARGET", "android");
            }
            "environment" | "script" => {
                command
                    .env("EWE_RESOURCE_TARGET", "android")
                    .env("EWE_RESOURCE_DEST", "environment-android")
                    .env("EWE_RESOURCE_PAYLOAD", "environment");
                if mode == "script" {
                    command.env("EWE_RESOURCE_RECEIPT", "receipt");
                }
            }
            "conflict" => {
                command
                    .env("EWE_RESOURCE_TARGET", "apple")
                    .env("EWE_RESOURCE_DEST", "script-android");
            }
            "ambiguous" => {
                command.env("EWE_RESOURCE_DEST", "ambiguous");
            }
            "unknown" => {
                command.env("EWE_RESOURCE_TARGET", "unknown");
            }
            _ => unreachable!(),
        }
        let result = command.output().unwrap();
        assert!(
            result.status.success(),
            "{mode}: {} {}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }
    assert!(!root.join("web").exists());
}

fn assert_build_script_result(mode: &str) {
    let mut resources = ResourceBundler::from_manifest("resources.toml").unwrap();
    if mode == "ambiguous" || mode == "unknown" {
        assert!(resources.merge_resource_env().is_err());
        return;
    }
    resources.merge_resource_env().unwrap();
    resources.merge_resource_env().unwrap();
    if mode == "conflict" {
        let err = resources.ios().unwrap().build().unwrap_err();
        assert!(
            err.to_string().contains("belongs to target android"),
            "{err}"
        );
        assert_eq!(
            fs::read("script-android/script/version").unwrap(),
            b"generated"
        );
        return;
    }
    let selection = resources.selected_targets().unwrap();
    assert!(selection.android());
    assert!(!selection.web() && !selection.ios() && !selection.desktop());
    resources.generated("generator.txt", "generated").unwrap();
    let mut target = resources.android().unwrap();
    let expected = match mode {
        "manifest" => "manifest-android/manifest",
        "environment" => "environment-android/environment",
        "script" => {
            target = target
                .with_destination("script-android")
                .with_payload("script");
            "script-android/script"
        }
        other => panic!("Unknown test mode {other}"),
    };
    let staged = target.build().unwrap();
    assert!(staged.directory.ends_with(expected));
    assert_eq!(
        fs::read(staged.directory.join("version")).unwrap(),
        b"generated"
    );
    assert!(!staged.directory.join("generator.txt").exists());
    if mode == "script" {
        let receipt = fs::read_to_string("receipt").unwrap();
        assert_eq!(
            std::path::Path::new(&receipt).canonicalize().unwrap(),
            staged.directory.canonicalize().unwrap()
        );
    }
}

#[cfg(all(feature = "runtime", not(target_arch = "wasm32")))]
fn read_desktop_resource(directory: &std::path::Path) {
    use foundation_resources::{DirectoryReader, ReadConfig, ResourceName, ResourceReader};
    use futures_util::StreamExt;
    let reader = DirectoryReader::new(directory.to_owned(), ReadConfig::default());
    futures_lite::future::block_on(async {
        let mut stream = reader
            .open(ResourceName::new("version").unwrap())
            .await
            .unwrap();
        assert_eq!(stream.next().await.unwrap().unwrap(), b"1.0");
        assert!(stream.next().await.is_none());
    });
}
