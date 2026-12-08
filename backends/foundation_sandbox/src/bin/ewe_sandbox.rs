//! Start the sandbox operator.

#[path = "../cli/entry.rs"]
mod entry;

fn main() {
    std::process::exit(entry::run());
}
