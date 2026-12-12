use foundation_sandbox::native::libkrun::ffi::{KrunLibrary, LoadError};

#[test]
fn private_loader_reports_the_missing_firmware_path() {
    let private = tempfile::tempdir().expect("create a private runtime directory");
    let library = private.path().join("configured-library");
    let firmware = if cfg!(target_os = "macos") {
        "libkrunfw.5.dylib"
    } else {
        "libkrunfw.so.5"
    };
    let firmware = private.path().join(firmware);
    let error = KrunLibrary::load_private(&firmware, Some(&library), false)
        .err()
        .expect("missing private firmware must fail");

    let LoadError::Dependency { path, .. } = error else {
        panic!("expected a private dependency error: {error}");
    };
    assert_eq!(path, firmware);
}
