//! Select the actions that this output can execute.

use std::env;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let explicit = ["BROWSER", "MOBILE", "SERVER"]
        .map(|role| env::var_os(format!("CARGO_FEATURE_ACTION_{role}")).is_some());
    foundation_buildtools::emit_action_roles_with(explicit);
}
