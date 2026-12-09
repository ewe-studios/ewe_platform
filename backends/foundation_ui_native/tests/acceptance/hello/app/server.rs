//! Serve the Hello application and publish new greetings on its stream.

use std::{
    io::{self, BufRead, Read},
    net::TcpListener,
    path::{Path, PathBuf},
    sync::Arc,
};

use foundation_context::Ctx;
use foundation_http::{
    native::handlers::static_file::StaticFileHandler, shared::app::HttpApp, ShutdownSignal,
};
use foundation_ui_http::{live_stream::StreamHandler, Response, ViewRequest};
use foundation_ui_runtime::view::ViewIds;
use foundation_ui_wire::{writer::WriterConfig, WireLimits};
use foundation_wasm_ui::server::{BacklogConfig, LiveChannel};

#[allow(
    dead_code,
    unused_imports,
    reason = "The embedded application uses the local action and theme"
)]
mod application;
use application::{
    document, greeting_update, Error, OpenHello, LIVE_ROUTE, SERVER_CARD, STREAM_ID,
};

struct Settings {
    greeting: PathBuf,
    local_only: bool,
}

impl Settings {
    async fn greeting(&self) -> io::Result<String> {
        let path = self.greeting.clone();
        blocking::unblock(move || {
            let limit = WireLimits::default().action_request_bytes();
            let mut text = String::new();
            std::fs::File::open(path)?
                .take(limit.saturating_add(1) as u64)
                .read_to_string(&mut text)?;
            if text.len() > limit {
                return Err(io::Error::other(
                    "The greeting exceeds the view size limit.",
                ));
            }
            Ok(text.trim_end_matches(['\r', '\n']).to_owned())
        })
        .await
    }
}

#[foundation_ui_http::get("/")]
async fn browser(request: ViewRequest) -> Result<Response, Error> {
    let settings = request.require::<Settings>()?;
    let greeting = if settings.local_only {
        None
    } else {
        Some(settings.greeting().await?)
    };
    let server = greeting.as_deref().map(|text| (text, SERVER_CARD));
    Ok(Response::html(document(OpenHello { server }.view(), "/")))
}

#[foundation_ui_http::get("/initial")]
async fn initial(request: ViewRequest) -> Result<Response, Error> {
    let settings = request.require::<Settings>()?;
    let greeting = settings.greeting().await?;
    let view = OpenHello {
        server: Some((&greeting, SERVER_CARD)),
    }
    .view();
    Ok(Response::frame(view))
}

fn publish_input(ctx: Ctx, channel: LiveChannel) -> Result<(), Error> {
    let publisher = channel.sender();
    for line in io::stdin().lock().lines() {
        publisher.push_messages(greeting_update(&ctx, &line?)?)?;
    }
    Ok(())
}

#[foundation_core::valtron::valtron(seed = 0)]
fn main() -> Result<(), Error> {
    let mut args = std::env::args_os().skip(1).peekable();
    let (Some(address), Some(greeting)) = (args.next(), args.next()) else {
        return Err("Use hello-demo-server ADDRESS GREETING_FILE [ASSET_DIRECTORY]".into());
    };
    let assets = args.next_if(|argument| !argument.to_string_lossy().starts_with("--"));
    let mut local_only = false;
    let mut input = false;
    for option in args {
        match option.to_str() {
            Some("--local-only") => local_only = true,
            Some("--interactive") => input = true,
            _ => return Err("Unexpected Hello server argument.".into()),
        }
    }
    if local_only && input {
        return Err("The local page has no server greeting stream.".into());
    }
    let listener = TcpListener::bind(address.to_str().ok_or("Invalid listen address.")?)?;
    let address = listener.local_addr()?;
    if !address.ip().is_loopback() {
        return Err("The demonstration requires a loopback address.".into());
    }

    let ctx = Ctx::try_host()?;
    foundation_core::env::install(&ctx, foundation_core::env::system)?;
    ctx.store(ViewIds::range(1, u32::MAX));
    ctx.store(Settings {
        greeting: greeting.into(),
        local_only,
    });
    let mut app: HttpApp<Arc<dyn foundation_http::Serve>> = HttpApp::with_context(ctx.clone());
    app.router.mount(browser)?;
    if !local_only {
        app.router.mount(initial)?;
        let channel =
            LiveChannel::new(STREAM_ID, BacklogConfig::default(), WriterConfig::default());
        app.router.at(
            LIVE_ROUTE,
            foundation_http::get(StreamHandler::for_clients(&ctx).with_channel(channel.clone())),
        )?;
        if input {
            std::thread::spawn(move || {
                if let Err(error) = publish_input(ctx, channel) {
                    eprintln!("Publish Hello update: {error}");
                }
            });
        }
    }
    if let Some(directory) = assets {
        app.router.at(
            "/*",
            foundation_http::get(StaticFileHandler::new(Path::new(&directory))),
        )?;
    }
    println!("READY http://{address}");
    app.server(&address.to_string())
        .serve_with_listener(&listener, &Arc::new(ShutdownSignal::new()));
    Ok(())
}
