//! Tests for action role resolution.
mod tests {
    use foundation_buildtools::resolve_roles;

    #[test]
    fn explicit_browser_role() {
        assert_eq!(
            resolve_roles([true, false, false], "linux", "unix"),
            [true, false, false, true]
        );
    }

    #[test]
    fn explicit_mobile_role() {
        assert_eq!(
            resolve_roles([false, true, false], "linux", "unix"),
            [false, true, false, true]
        );
    }

    #[test]
    fn explicit_server_role() {
        assert_eq!(
            resolve_roles([false, false, true], "linux", "unix"),
            [false, false, true, false]
        );
    }

    #[test]
    fn android_and_ios_enable_mobile() {
        assert_eq!(
            resolve_roles([false, false, false], "android", "unix"),
            [false, true, false, true]
        );
        assert_eq!(
            resolve_roles([false, false, false], "ios", "unix"),
            [false, true, false, true]
        );
    }

    #[test]
    fn wasm_family_enables_browser() {
        assert_eq!(
            resolve_roles([false, false, false], "unknown", "wasm"),
            [true, false, false, true]
        );
    }

    #[test]
    fn other_targets_enable_all_roles() {
        assert_eq!(
            resolve_roles([false, false, false], "linux", "unix"),
            [true, true, true, true]
        );
        assert_eq!(
            resolve_roles([false, false, false], "macos", "unix"),
            [true, true, true, true]
        );
    }
}
