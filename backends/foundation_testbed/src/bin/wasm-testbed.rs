//! Command Line Interface (CLI) entry point for `wasm-testbed`.

#![cfg(feature = "wasm")]

fn main() {
    foundation_testbed::wasm::cli::run_main();
}
