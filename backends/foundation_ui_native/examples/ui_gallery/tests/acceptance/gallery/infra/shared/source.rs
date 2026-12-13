//! Control the Server snapshot and image replies for a Gallery scenario.

use std::{
    collections::HashMap,
    error::Error,
    sync::{
        mpsc::{self, Receiver, SyncSender},
        Arc, Mutex,
    },
};

use foundation_core::valtron::{Pipe, PipeReceiver, PipeSender};
use foundation_ui_native::infrastructure::testing::{
    Ctx, ServerStub, SimpleHeader, SimpleHeaders, SimpleMethod, SimpleResponse, Status,
};
use ui_gallery::ServerReference;

type FixtureError = Box<dyn Error + Send + Sync>;
type Reply = SimpleResponse<Arc<[u8]>>;

pub(crate) struct HeldImage {
    pub(crate) requested: Receiver<()>,
    pub(crate) release: PipeSender<()>,
}

struct ImageReply {
    bytes: Arc<[u8]>,
    hold: Option<(SyncSender<()>, PipeReceiver<()>)>,
}

struct Snapshot {
    validator: String,
    body: Arc<[u8]>,
}

#[derive(Default)]
struct SnapshotState {
    value: Option<Snapshot>,
    offline: bool,
    hold: Option<PipeReceiver<()>>,
}

pub(crate) struct GallerySource {
    server: ServerStub,
    clock: Arc<dyn foundation_context::Clock>,
    snapshot: Arc<Mutex<SnapshotState>>,
    images: Arc<Mutex<HashMap<String, ImageReply>>>,
}

impl GallerySource {
    pub(crate) fn start(ctx: Ctx) -> Result<Self, FixtureError> {
        let clock = ctx.clock();
        let server = ServerStub::start(ctx, None)?;
        let snapshot = Arc::new(Mutex::new(SnapshotState::default()));
        let images = Arc::new(Mutex::new(HashMap::<String, ImageReply>::new()));
        let state = Arc::clone(&snapshot);
        server.register_view(
            SimpleMethod::GET,
            "/api/gallery/*",
            move |_, request| {
                let mut state = state.lock().expect("lock the fixture snapshot");
                let response = match state.value.as_ref().filter(|_| !state.offline) {
                    None => empty(Status::ServiceUnavailable),
                    Some(snapshot) => {
                        let unchanged = request.headers.iter().any(|(name, values)| {
                            name.to_string().eq_ignore_ascii_case("if-none-match")
                                && values.iter().any(|value| value == &snapshot.validator)
                        });
                        if unchanged {
                            empty(Status::NotModified)
                        } else {
                            SimpleResponse::new(
                                Status::OK,
                                SimpleHeaders::from([
                                    (SimpleHeader::CONTENT_TYPE, vec!["application/json".into()]),
                                    (SimpleHeader::ETAG, vec![snapshot.validator.clone()]),
                                ]),
                                Arc::clone(&snapshot.body),
                            )
                        }
                    }
                };
                apply_hold(state.hold.take(), response)
            },
            false,
        )?;
        let state = Arc::clone(&images);
        server.register_view(
            SimpleMethod::GET,
            "/images/*",
            move |_, request| {
                let mut images = state.lock().expect("lock the fixture images");
                let Some(image) = images.get_mut(request.request_url.path()) else {
                    return apply_hold(None, empty(Status::NotFound));
                };
                let hold = image.hold.take().map(|(requested, hold)| {
                    requested
                        .try_send(())
                        .expect("signal the fixture image request");
                    hold
                });
                let response = SimpleResponse::new(
                    Status::OK,
                    SimpleHeaders::from([(SimpleHeader::CONTENT_TYPE, vec!["image/jpeg".into()])]),
                    Arc::clone(&image.bytes),
                );
                apply_hold(hold, response)
            },
            false,
        )?;
        Ok(Self {
            server,
            clock,
            snapshot,
            images,
        })
    }

    pub(crate) fn server(&self) -> &ServerStub {
        &self.server
    }

    pub(crate) fn clock(&self) -> &dyn foundation_context::Clock {
        self.clock.as_ref()
    }

    pub(crate) fn publish(
        &self,
        validator: &str,
        references: &[ServerReference],
    ) -> Result<(), FixtureError> {
        #[derive(serde::Serialize)]
        struct Body<'a> {
            images: &'a [ServerReference],
        }
        let body = serde_json::to_vec(&Body { images: references })?;
        self.snapshot
            .lock()
            .expect("lock the fixture snapshot")
            .value = Some(Snapshot {
            validator: validator.into(),
            body: body.into(),
        });
        Ok(())
    }

    pub(crate) fn provide_image(&self, path: &str, artwork: &[u8]) {
        self.images.lock().expect("lock the fixture images").insert(
            path.to_owned(),
            ImageReply {
                bytes: Arc::from(artwork),
                hold: None,
            },
        );
    }

    pub(crate) fn remove_image(&self, path: &str) {
        self.images
            .lock()
            .expect("lock the fixture images")
            .remove(path);
    }

    pub(crate) fn set_offline(&self, offline: bool) {
        self.snapshot
            .lock()
            .expect("lock the fixture snapshot")
            .offline = offline;
    }

    pub(crate) fn pause_snapshot(&self) -> PipeSender<()> {
        let (release, hold) = Pipe::with_depth(1);
        self.snapshot
            .lock()
            .expect("lock the fixture snapshot")
            .hold = Some(hold);
        release
    }

    pub(crate) fn pause_image(&self, path: &str) -> HeldImage {
        let (notify, requested) = mpsc::sync_channel(1);
        let (release, hold) = Pipe::with_depth(1);
        self.images
            .lock()
            .expect("lock the fixture images")
            .get_mut(path)
            .expect("register the fixture image before pausing it")
            .hold = Some((notify, hold));
        HeldImage { requested, release }
    }
}

async fn apply_hold(
    hold: Option<PipeReceiver<()>>,
    response: Reply,
) -> Result<Reply, &'static str> {
    if let Some(hold) = hold {
        hold.receive()
            .await
            .ok_or("The fixture response was cancelled")?;
    }
    Ok(response)
}

fn empty(status: Status) -> Reply {
    SimpleResponse::new(status, SimpleHeaders::default(), Arc::from([]))
}
