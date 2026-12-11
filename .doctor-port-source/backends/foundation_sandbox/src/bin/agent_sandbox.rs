//! Select and run a sandbox process role.

#[path = "../cli/entry.rs"]
mod entry;

fn main() {
    std::process::exit(entry::run());
}
