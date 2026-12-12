//! Serve the Hello application and publish new greetings on its stream.

use std::{
    io::{self, BufRead},
    net::TcpListener,
    path::Path,
    sync::Arc,
};

use foundation_context::Ctx;
use foundation_http::{
    native::handlers::static_file::StaticFileHandler, shared::app::HttpApp, ShutdownSignal,
};
use foundation_ui_http::{live_stream::StreamHandler, MediaHtmlRoute};
use foundation_ui_runtime::view::ViewIds;
use foundation_ui_wire::writer::WriterConfig;
use foundation_wasm_ui::server::{BacklogConfig, LiveChannel};

#[cfg(test)]
#[allow(
    dead_code,
    unused_imports,
    reason = "The embedded application uses the local action and theme"
)]
use crate::app::{application, web::document as web};
#[cfg(not(test))]
#[allow(
    dead_code,
    unused_imports,
    reason = "The embedded application uses the local action and theme"
)]
mod application;
#[cfg(not(test))]
#[path = "web/document.rs"]
mod web;
use application::{greeting_update, Error, IndexView, LIVE_ROUTE, STREAM_ID};

fn publish_input(ctx: Ctx, channel: LiveChannel) -> Result<(), Error> {
    let publisher = channel.sender();
    for line in io::stdin().lock().lines() {
        publisher.push_messages(greeting_update(&ctx, &line?)?)?;
    }
    Ok(())
}

fn hello_document(view: foundation_ui_http::Html) -> foundation_ui_http::Html {
    web::document(view, "/", "bundle.js")
}

#[foundation_core::valtron::valtron(seed = 0)]
fn main() -> Result<(), Error> {
    let mut args = std::env::args_os().skip(1).peekable();
    let Some(address) = args.next() else {
        return Err("Use hello-demo-server ADDRESS [ASSET_DIRECTORY] [--interactive]".into());
    };
    let assets = args.next_if(|argument| !argument.to_string_lossy().starts_with("--"));
    let mut input = false;
    for option in args {
        match option.to_str() {
            Some("--interactive") => input = true,
            _ => return Err("Unexpected Hello server argument.".into()),
        }
    }
    let listener = TcpListener::bind(address.to_str().ok_or("Invalid listen address.")?)?;
    let address = listener.local_addr()?;
    if !address.ip().is_loopback() {
        return Err("The demonstration requires a loopback address.".into());
    }

    let ctx = Ctx::try_host()?;
    foundation_core::env::install(&ctx, foundation_core::env::system)?;
    ctx.store(ViewIds::range(1, u32::MAX));
    let index = Arc::new(IndexView::new(
        "hello from the server",
        application::IndexSource::ServerBacked,
    ));
    let route = MediaHtmlRoute::new(move |request| {
        let index = Arc::clone(&index);
        async move { web::render(&index, request).await }
    })
    .with_document(hello_document);
    let mut app: HttpApp<Arc<dyn foundation_http::Serve>> = HttpApp::with_context(ctx.clone());
    app.router.at("/", foundation_http::get(route))?;
    let channel = LiveChannel::new(STREAM_ID, BacklogConfig::default(), WriterConfig::default());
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
