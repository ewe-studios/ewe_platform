//! Verify Android Software Development Kit (SDK) path selection for `toolchain-android`.

use foundation_ci::toolchain::resolve_install_sdk_root_with;
use foundation_ci::CiEnvironment;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::PathBuf;

fn env_with(vars: &[(&str, &str)]) -> CiEnvironment {
    let mut map = BTreeMap::new();
    for (key, value) in vars {
        map.insert((*key).to_owned(), OsString::from(value));
    }
    CiEnvironment::new(
        PathBuf::from("."),
        PathBuf::from("foundation-ci"),
        move |key| map.get(key).cloned(),
    )
}

#[test]
fn android_home_takes_precedence_over_sdk_root_and_system_path() {
    let host = env_with(&[
        ("ANDROID_HOME", "/mise/android-sdk"),
        ("ANDROID_SDK_ROOT", "/other/android-sdk"),
        ("HOME", "/home/runner"),
    ]);
    let chosen = resolve_install_sdk_root_with(&host, |_| true).unwrap();
    assert_eq!(chosen, PathBuf::from("/mise/android-sdk"));
}

#[test]
fn android_sdk_root_takes_precedence_when_android_home_is_absent_or_empty() {
    let host = env_with(&[
        ("ANDROID_HOME", ""),
        ("ANDROID_SDK_ROOT", "/custom/sdk-root"),
        ("HOME", "/home/runner"),
    ]);
    let chosen = resolve_install_sdk_root_with(&host, |_| true).unwrap();
    assert_eq!(chosen, PathBuf::from("/custom/sdk-root"));
}

#[test]
fn unset_env_uses_system_sdk_only_when_writable() {
    let host = env_with(&[("HOME", "/home/runner")]);
    let writable = resolve_install_sdk_root_with(&host, |_| true).unwrap();
    assert_eq!(writable, PathBuf::from("/usr/local/lib/android/sdk"));

    let readonly = resolve_install_sdk_root_with(&host, |_| false).unwrap();
    assert_eq!(
        readonly,
        PathBuf::from("/home/runner")
            .join(".local")
            .join("share")
            .join("android-sdk")
    );
}

#[test]
fn unset_env_without_home_returns_error() {
    let host = env_with(&[]);
    let error = resolve_install_sdk_root_with(&host, |_| false).unwrap_err();
    assert!(error.to_string().contains("ANDROID_HOME"));
}
