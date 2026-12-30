//! Open the same application in a native desktop window.

#[foundation_core::valtron::valtron(seed = 0)]
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut args = std::env::args().skip(1);
    let server = match args.next().as_deref() {
        None => None,
        Some("--server") => Some(args.next().ok_or("Supply a server URL")?),
        Some(_) => return Err("Use component_explorer_desktop [--server URL]".into()),
    };
    if args.next().is_some() {
        return Err("Use component_explorer_desktop [--server URL]".into());
    }
    component_explorer::desktop_runner::run(server)
}
