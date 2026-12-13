//! Listen on a loopback address and serve the Gallery browser application.

#[cfg(not(target_family = "wasm"))]
mod host {
    use std::{
        net::{IpAddr, SocketAddr, TcpListener},
        num::NonZeroU32,
        path::PathBuf,
        sync::Arc,
    };

    use clap::Parser;
    use foundation_ui_http::http::ShutdownSignal;
    use ui_gallery::server::{self, HostConfig};
    use url::Url;

    type Error = Box<dyn std::error::Error + Send + Sync>;

    /// Serve the Gallery in a browser.
    #[derive(Parser, Debug)]
    struct Args {
        /// Loopback listen address.
        #[arg(long, default_value = "127.0.0.1")]
        bind: IpAddr,
        /// Listen port. Use zero to select a free port.
        #[arg(long, default_value_t = 8080)]
        port: u16,
        /// Directory with the built browser application and database worker.
        #[arg(long)]
        wasm_dir: Option<PathBuf>,
        /// HTTP or HTTPS address of the Server gallery snapshot.
        #[arg(long)]
        snapshot_endpoint: Option<Url>,
        /// Maximum depth below the selected folder.
        #[arg(long)]
        folder_depth: Option<u32>,
        /// Maximum time for one request, in milliseconds.
        #[arg(long)]
        request_timeout_ms: Option<NonZeroU32>,
    }

    pub(super) fn run() -> Result<(), Error> {
        let args = Args::parse();
        tracing_subscriber::fmt()
            .with_writer(std::io::stderr)
            .try_init()?;
        serve(args)
    }

    #[foundation_core::valtron::valtron(seed = 0)]
    fn serve(args: Args) -> Result<(), Error> {
        if !args.bind.is_loopback() {
            return Err("Use a loopback bind address such as 127.0.0.1".into());
        }
        let ctx = foundation_core::env::try_host()?;
        let app = server::app(
            ctx,
            &HostConfig {
                wasm_dir: args.wasm_dir.unwrap_or_else(server::wasm_dir),
                snapshot_endpoint: args.snapshot_endpoint,
                folder_depth: args.folder_depth,
                request_timeout_ms: args.request_timeout_ms,
            },
        )?;
        let listener = TcpListener::bind(SocketAddr::new(args.bind, args.port))?;
        let address = listener.local_addr()?;
        println!("http://{address}");
        app.server(&address.to_string())
            .serve_with_listener(&listener, &Arc::new(ShutdownSignal::new()));
        Ok(())
    }
}

#[cfg(not(target_family = "wasm"))]
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    host::run()
}

#[cfg(target_family = "wasm")]
fn main() {}
