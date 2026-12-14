//! Run the explorer on a loopback address.

use std::{net::TcpListener, sync::Arc};

use foundation_ui_http::http::ShutdownSignal;

#[foundation_core::valtron::valtron(seed = 0)]
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut args = std::env::args().skip(1);
    let endpoint = args.next().unwrap_or_else(|| "127.0.0.1:8191".into());
    if args.next().is_some() {
        return Err("Use component_explorer [LOOPBACK_ADDRESS]".into());
    }
    let listener = TcpListener::bind(endpoint)?;
    let address = listener.local_addr()?;
    if !address.ip().is_loopback() {
        return Err("Use a loopback address for the component explorer".into());
    }
    let ctx = foundation_core::env::try_host()?;
    let app = component_explorer::server::app(ctx)?;
    println!("READY http://{address}");
    app.server(&address.to_string())
        .serve_with_listener(&listener, &Arc::new(ShutdownSignal::new()));
    Ok(())
}
