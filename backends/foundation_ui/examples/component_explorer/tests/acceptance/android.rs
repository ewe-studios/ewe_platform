//! Exercise the installed Local and Server applications on a dedicated Android emulator.

use std::{
    env,
    panic::{catch_unwind, resume_unwind, AssertUnwindSafe},
    path::PathBuf,
};

use component_explorer::language::CASES;
use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_tasks::{ProcessCommand, TaskContext, TaskEnv};
use foundation_ui_native::tasks::{
    device::android::{report_path, NamedObservation, Screen},
    output::query,
    NativeBuildEnv,
};

const LOCAL: &str = "io.ewe.examples.componentexplorer.local";
const SERVER: &str = "io.ewe.examples.componentexplorer";
const ACTIONS: &str =
    "component_catalog,open_language,change_language,refresh_language_files,open_language_file";
const COMMAND: &str = "file-command";
const DETAILS: &[&str] = &[
    COMMAND,
    "private-file-name",
    "photo-counter",
    "selected-photo",
    "next-file",
];

async fn dedicated_emulator(ctx: &TaskContext) -> ProcessCommand {
    let serial = env::var("EWE_ANDROID_SERIAL").expect("Select the dedicated Android emulator");
    assert!(serial
        .strip_prefix("emulator-")
        .is_some_and(|port| port.parse::<u16>().is_ok()));
    let name = env::var("EWE_ANDROID_AVD").expect("Set the dedicated Android virtual device name");
    assert_ne!(name, "");
    let tools = PathBuf::from(env::var_os("ANDROID_HOME").expect("Set ANDROID_HOME"))
        .join("platform-tools");
    let adb = ProcessCommand::new(tools.join(if cfg!(windows) { "adb.exe" } else { "adb" }))
        .arg("-s")
        .arg(serial);
    let identity = query(ctx, adb.clone().args(["emu", "avd", "name"]))
        .await
        .unwrap();
    assert_eq!(
        std::str::from_utf8(&identity).unwrap().lines().next(),
        Some(name.as_str())
    );
    adb
}

async fn details(screen: &Screen<'_>) -> NamedObservation {
    screen
        .observe_named(&report_path(screen.package), DETAILS, None)
        .await
        .unwrap()
}

async fn tap(screen: &Screen<'_>, name: &str) {
    screen
        .tap_named(&report_path(screen.package), name)
        .await
        .unwrap();
}

async fn key(screen: &Screen<'_>, code: &str) {
    screen.shell(&["input", "keyevent", code]).await.unwrap();
}

async fn open(screen: &Screen<'_>, endpoint: Option<&str>, name: &str) {
    screen
        .shell(&["am", "force-stop", screen.package])
        .await
        .unwrap();
    if let Some(endpoint) = endpoint {
        screen
            .launch_launcher(&[
                ("server", endpoint),
                ("index_path", &format!("/language/{name}")),
                ("server_actions", ACTIONS),
            ])
            .await
            .unwrap();
    } else {
        screen.launch_launcher(&[]).await.unwrap();
        tap(screen, name).await;
    }
}

async fn menu_once(screen: &Screen<'_>) {
    key(screen, "KEYCODE_ENTER").await;
    let menu = screen
        .observe_named(
            &report_path(screen.package),
            &["file-menu-count", COMMAND],
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        menu.elements["file-menu-count"].text,
        "Ouvertures du menu Fichier : 1"
    );
    assert!(menu.elements[COMMAND].focused);
}

async fn focused_command(screen: &Screen<'_>, initial: &NamedObservation) {
    assert_eq!(
        initial
            .visible_text
            .iter()
            .filter(|text| *text == "File")
            .count(),
        2
    );
    key(screen, "KEYCODE_TAB").await;
    key(screen, "KEYCODE_TAB").await;
    assert!(details(screen).await.elements[COMMAND].focused);
    tap(screen, "language-fr").await;
    screen
        .wait(&["Fichier", "Photo 2 sur 5"], &[])
        .await
        .unwrap();
    let french = details(screen).await;
    assert!(french.elements[COMMAND].focused);
    assert_eq!(french.elements["private-file-name"].text, "File");
    menu_once(screen).await;

    tap(screen, "language-ar").await;
    screen.wait(&["ملف", "الصورة 2 من 5"], &[]).await.unwrap();
    let arabic = details(screen).await;
    assert!(arabic.elements[COMMAND].focused);
    assert_eq!(arabic.elements["private-file-name"].text, "File");
    assert_eq!(arabic.elements["selected-photo"].text, "الصورة المحددة: 2");
    assert!(arabic.elements[COMMAND].bounds[0] > french.elements[COMMAND].bounds[2]);
    tap(screen, "language-fr").await;
    screen
        .wait(&["Fichier", "Ouvertures du menu Fichier : 1"], &[])
        .await
        .unwrap();
    let restored = details(screen).await;
    assert_eq!(
        restored.elements[COMMAND].bounds[0],
        french.elements[COMMAND].bounds[0]
    );
    assert!(restored.elements[COMMAND].focused);
}

async fn check_case(screen: &Screen<'_>, name: &str) {
    let initial = details(screen).await;
    if name == "focused-command" {
        focused_command(screen, &initial).await;
        return;
    }
    if matches!(name, "updated-list" | "concurrent-list") {
        assert_eq!(initial.elements["next-file"].text, "Notes");
        tap(screen, "refresh-file-list").await;
        screen.wait(&["Archive"], &["Notes"]).await.unwrap();
    }
    match name {
        "updated-list" => assert!(initial.visible_text.iter().any(|text| text == "Fichier")),
        "photo-order" => tap(screen, "language-ja").await,
        _ => tap(screen, "language-fr").await,
    }
    let marker = match name {
        "photo-order" => "5枚中2枚目",
        "missing-command" => "Langue",
        _ => "Fichier",
    };
    screen.wait(&[marker], &[]).await.unwrap();
    let updated = details(screen).await;
    assert_eq!(
        updated.elements["private-file-name"].text,
        if name == "private-name" {
            "File {draft}"
        } else {
            "File"
        }
    );
    match name {
        "missing-command" => {
            assert_eq!(
                updated
                    .visible_text
                    .iter()
                    .filter(|text| *text == "File")
                    .count(),
                2
            );
            tap(screen, COMMAND).await;
            screen
                .wait(&["Ouvertures du menu Fichier : 1"], &[])
                .await
                .unwrap();
        }
        // The separate overlap fixture also checks both independent delivery orders.
        "updated-list" | "concurrent-list" => {
            assert_eq!(updated.elements["next-file"].text, "Archive");
        }
        "photo-order" => {
            assert_eq!(updated.elements["photo-counter"].text, marker);
            assert_eq!(
                updated.elements["selected-photo"].text,
                "選択中の写真：2枚目"
            );
        }
        "private-name" => assert_eq!(updated.elements["photo-counter"].text, "Photo 2 sur 5"),
        "missing-counter" => assert_eq!(updated.elements["photo-counter"].text, "Photo 2 of 5"),
        other => panic!("Add Android coverage for {other}"),
    }
}

// The test thread owns the server and cleanup. Its Valtron pool serializes device tests.
fn run(package: &str, name: &str) {
    let ctx = foundation_core::env::host();
    ctx.store(TaskEnv::native(&ctx));
    let build = NativeBuildEnv::from_workspace();
    let options = build.devices.clone();
    ctx.store(build);
    let tasks = TaskContext::new(ctx.clone());
    let adb = block_on_future_scoped(dedicated_emulator(&tasks));
    let screen = Screen::configured(&tasks, adb, package, &options).unwrap();
    let service = (package == SERVER)
        .then(|| super::browser::serve_loopback(component_explorer::server::app(ctx).unwrap()));
    let endpoint = service
        .as_ref()
        .map(|(_, address)| format!("http://10.0.2.2:{}/", address.port()));
    let result = catch_unwind(AssertUnwindSafe(|| {
        block_on_future_scoped(async {
            open(&screen, endpoint.as_deref(), name).await;
            check_case(&screen, name).await;
        });
    }));
    let cleanup = block_on_future_scoped(screen.restore(&["am", "force-stop", package]));
    if let Err(failure) = result {
        if let Err(error) = cleanup {
            eprintln!("Could not stop {package} after the failed case: {error}");
        }
        resume_unwind(failure);
    }
    cleanup.expect("Stop the Explorer application");
}

macro_rules! android_cases {
    ($($case:ident => $name:literal),+ $(,)?) => {
        #[test]
        fn every_language_case_has_both_android_tests() {
            let expected = CASES.iter().map(|case| case.name).collect::<Vec<_>>();
            assert_eq!(expected, [$($name),+]);
        }

        $(
            mod $case {
                use super::{run, valtron_test, LOCAL, SERVER};

                #[valtron_test]
                #[ignore = "Requires the Local Explorer app on the dedicated Android emulator"]
                fn local() {
                    run(LOCAL, $name);
                }

                #[valtron_test]
                #[ignore = "Requires the Server Explorer app on the dedicated Android emulator"]
                fn server() {
                    run(SERVER, $name);
                }
            }
        )+
    };
}

android_cases! {
    focused_command => "focused-command",
    missing_command => "missing-command",
    updated_list => "updated-list",
    concurrent_list => "concurrent-list",
    photo_order => "photo-order",
    private_name => "private-name",
    missing_counter => "missing-counter",
}
