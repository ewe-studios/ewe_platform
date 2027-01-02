pub mod gen_api;
pub mod normalize;
pub mod schema;
pub mod surface;
pub mod wasm;

/// Run the `OpenAPI` code generator command-line process.
pub fn run_main() {
    let matches = gen_api::command().get_matches();
    if let Err(err) = gen_api::run(&matches) {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}
