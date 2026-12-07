//! Compatibility name for the sandbox executable.

#[path = "../cli/entry.rs"]
mod entry;

fn main() {
    std::process::exit(entry::run());
}
