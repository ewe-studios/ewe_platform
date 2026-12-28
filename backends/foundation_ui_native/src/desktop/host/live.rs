//! Keep a single connection task for each live window. Each connection owns a fresh root.

use std::{collections::BTreeMap, num::NonZeroUsize, rc::Rc, sync::Arc, time::Duration};

use foundation_core::valtron::Stream;
use foundation_netio::{
    event_source::Event,
    shared::client::{BoxedSseFutureStream, SseProgress},
};
use futures_lite::future::or;
use futures_util::StreamExt as _;
use gpui::{AppContext as _, BackgroundExecutor, Context, Window, WindowOptions};

use super::{
    Content, DesktopError, DesktopNode, DesktopStreams, DesktopView, EventInput, GeneratedTheme,
    LaunchAssets, NativeCore, Surface, View, connect_remote, run_window, stream_error,
};

/// The service routes and timing policy for a live desktop window.
pub struct LiveDesktopConfig {
    reload: LiveDesktopReload,
    requests: async_channel::Receiver<()>,
    action: String,
    subscription: String,
    button: String,
    retry: Duration,
    timeout: Duration,
}

impl LiveDesktopConfig {
    /// Use a one second retry and a 30 second deadline for connection and heartbeat messages.
    #[must_use]
    pub fn new(action: &str, subscription: &str, button: &str) -> Self {
        // Repeated requests before the next frame need only one complete refresh.
        let (send, requests) = async_channel::bounded(1);
        Self {
            reload: LiveDesktopReload(send),
            requests,
            action: action.into(),
            subscription: subscription.into(),
            button: button.into(),
            retry: Duration::from_secs(1),
            timeout: Duration::from_secs(30),
        }
    }

    /// Get a handle for programmatic refresh before passing this configuration to the window.
    #[must_use]
    pub fn reload_handle(&self) -> LiveDesktopReload {
        self.reload.clone()
    }

    /// Set the delay between attempts and the maximum wait for a connection or heartbeat.
    #[must_use]
    pub const fn with_timing(mut self, retry: Duration, timeout: Duration) -> Self {
        self.retry = retry;
        self.timeout = timeout;
        self
    }
}

/// Open a signed desktop root and replace it when the service restarts.
/// The service sends its instance name on connection and each heartbeat.
/// A `reload-catalog` message or a tap on the configured button opens the initial catalog.
///
/// # Errors
/// Returns a connection, protocol or window error during startup.
pub fn run_live_remote_action(
    streams: DesktopStreams,
    action: String,
    config: LiveDesktopConfig,
    options: WindowOptions,
    theme: GeneratedTheme,
    launch: LaunchAssets,
) -> Result<(), DesktopError> {
    if config.retry.is_zero() || config.timeout.is_zero() {
        return Err(stream_error("Live timing values must be positive"));
    }
    run_window(options, theme, launch, move |executor| async move {
        let source = Source {
            streams: Rc::new(streams),
            action,
            config,
            executor,
        };
        let (connection, view, core) = source.connect("catalog").await?;
        Ok(Content {
            view,
            core: Some(core),
            remote: BTreeMap::new(),
            streams: Some(source.streams.clone()),
            live: Some(Watch { source, connection }),
            local_images: false,
        })
    })
}

struct Source {
    streams: Rc<DesktopStreams>,
    action: String,
    config: LiveDesktopConfig,
    executor: BackgroundExecutor,
}

struct Connection {
    stream: BoxedSseFutureStream,
    instance: String,
}

pub(super) struct Watch {
    source: Source,
    connection: Connection,
}

#[derive(Clone)]
pub(super) struct Handle {
    pub(super) button: String,
    pub(super) generation: u64,
    reload: LiveDesktopReload,
}

impl Handle {
    pub(super) fn reload(&self) -> Result<(), DesktopError> {
        self.reload.reload_catalog()
    }
}

/// A refresh request bound to one window. Clones share the same request slot.
#[derive(Clone)]
pub struct LiveDesktopReload(async_channel::Sender<()>);

impl LiveDesktopReload {
    /// Ask the window to discard its current route and start a new catalog session.
    ///
    /// # Errors
    /// The associated window or its pending configuration no longer exists.
    pub fn reload_catalog(&self) -> Result<(), DesktopError> {
        match self.0.try_send(()) {
            Ok(()) | Err(async_channel::TrySendError::Full(())) => Ok(()),
            Err(async_channel::TrySendError::Closed(())) => {
                Err(stream_error("Live subscription closed"))
            }
        }
    }
}

async fn message(stream: &mut BoxedSseFutureStream) -> Result<String, DesktopError> {
    while let Some(item) = stream.next().await {
        match item {
            Stream::Next(parsed) => match parsed.event {
                Event::Message { data, .. } if !data.is_empty() => return Ok(data),
                Event::Reconnect => break,
                _ => {}
            },
            Stream::Pending(SseProgress::Failed(detail)) => return Err(stream_error(detail)),
            Stream::Pending(SseProgress::Reconnecting) => break,
            _ => {}
        }
    }
    Err(stream_error("Live connection interrupted"))
}

#[derive(PartialEq, Eq)]
enum Refresh {
    Catalog,
    Restore,
}

impl Source {
    async fn deadline<T>(
        &self,
        work: impl std::future::Future<Output = Result<T, DesktopError>>,
    ) -> Result<T, DesktopError> {
        or(work, async {
            self.executor.timer(self.config.timeout).await;
            Err(stream_error("Live service deadline expired"))
        })
        .await
    }

    async fn connect(
        &self,
        route: &str,
    ) -> Result<(Connection, DesktopView, Arc<NativeCore>), DesktopError> {
        self.deadline(async {
            let mut stream = self
                .streams
                .subscribe_root(&self.config.subscription)
                .await?;
            let instance = message(&mut stream).await?;
            let transport = self.streams.fresh_transport(&self.config.action)?;
            let core = connect_remote(Arc::new(transport), self.action.clone()).await?;
            let mut event = EventInput::receiving_view();
            event.value = format!("live:{route}");
            let view =
                DesktopView::from_event(&core, format!("server:{}", self.action), event).await?;
            Ok((Connection { stream, instance }, view, core))
        })
        .await
    }

    async fn listen(&self, connection: &mut Connection) -> Refresh {
        loop {
            match self.deadline(message(&mut connection.stream)).await {
                Ok(value) if value == "reload-catalog" => return Refresh::Catalog,
                Ok(value) if value == connection.instance => {}
                Ok(_) => return Refresh::Restore,
                Err(error) => {
                    tracing::debug!(%error, "Restore the live window");
                    return Refresh::Restore;
                }
            }
        }
    }
}

/// Public navigation metadata. The service decides which destinations exist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveDesktopRoute(String);

impl LiveDesktopRoute {
    /// Accept nonempty public path segments. Exclude query strings, fragments and relative paths.
    #[must_use]
    pub fn parse(path: &str) -> Option<Self> {
        path.split('/')
            .all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            })
            .then(|| Self(path.to_owned()))
    }

    /// Read this destination without action state.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub(super) fn current(node: &DesktopNode, button: &str) -> Option<Self> {
        if node.name() == Some(button) {
            return Self::parse(node.value()?);
        }
        node.children()
            .iter()
            .find_map(|child| Self::current(child, button))
    }
}

impl Watch {
    pub(super) fn attach(
        self,
        view: &mut View,
        capacity: NonZeroUsize,
        window: &Window,
        cx: &mut Context<View>,
    ) {
        let requests = self.source.config.requests.clone();
        let Self {
            source,
            mut connection,
        } = self;
        let mut handle = Handle {
            button: source.config.button.clone(),
            generation: 1,
            reload: source.config.reload_handle(),
        };
        let Some(root) = &view.content else { return };
        root.update(cx, |surface, _| surface.live = Some(handle.clone()));
        view.watcher = Some(cx.spawn_in(window, async move |view, cx| {
            loop {
                let mut refresh = or(
                    async { requests.recv().await.ok().map(|()| Refresh::Catalog) },
                    async { Some(source.listen(&mut connection).await) },
                )
                .await;
                drop(connection);
                let Ok(Some(current)) = view.update_in(cx, |view, _, cx| {
                    let root = view.content.as_ref()?;
                    Some(root.update(cx, |surface, _| {
                        // Stop accepting old actions and old streams before opening a new session.
                        surface.mounted = Some(Rc::new(std::cell::Cell::new(false)));
                        surface.stream_tasks.clear();
                        surface.pending = false;
                        LiveDesktopRoute::current(surface.view.root(), &handle.button)
                            .unwrap_or_else(|| LiveDesktopRoute("catalog".into()))
                    }))
                }) else {
                    return;
                };
                loop {
                    let Some(reason) = &refresh else { return };
                    let selected = if *reason == Refresh::Catalog {
                        "catalog"
                    } else {
                        current.as_str()
                    };
                    match source.connect(selected).await {
                        Ok((next, page, core)) => {
                            handle.generation = handle.generation.saturating_add(1);
                            if view
                                .update_in(cx, |view, window, cx| {
                                    let Some(old) = &view.content else { return };
                                    let mut surface = Surface::new(
                                        page,
                                        Some(core),
                                        view.utilities.clone(),
                                        capacity,
                                    );
                                    let previous = old.read(cx);
                                    surface.image_paths.clone_from(&previous.image_paths);
                                    surface.carousel_tracks.settings =
                                        previous.carousel_tracks.settings;
                                    surface.external_links.clone_from(&previous.external_links);
                                    surface.exports.clone_from(&previous.exports);
                                    surface.open_link.clone_from(&previous.open_link);
                                    surface.system_notifications =
                                        Arc::clone(&previous.system_notifications);
                                    surface.native_picker_backend =
                                        Arc::clone(&previous.native_picker_backend);
                                    surface.appearance = previous.appearance;
                                    surface.streams = Some(source.streams.clone());
                                    surface.live = Some(handle.clone());
                                    let root = cx.new(|_| surface);
                                    root.update(cx, |surface, cx| {
                                        surface.reconcile_streams(window, cx);
                                    });
                                    view.content = Some(root);
                                    cx.notify();
                                })
                                .is_err()
                            {
                                return;
                            }
                            connection = next;
                            break;
                        }
                        Err(error) => {
                            tracing::warn!(%error, "Retry the live connection");
                            refresh = or(
                                async { requests.recv().await.ok().map(|()| Refresh::Catalog) },
                                async {
                                    source.executor.timer(source.config.retry).await;
                                    refresh
                                },
                            )
                            .await;
                        }
                    }
                }
            }
        }));
    }
}
