//! Control the Server snapshot and image replies for a Gallery scenario.

use std::{
    collections::HashMap,
    error::Error,
    sync::{Arc, Mutex},
};

use foundation_ui_native::test_infrastructure::{
    Ctx, ServerStub, SimpleHeader, SimpleHeaders, SimpleMethod, SimpleResponse, Status,
};
use ui_gallery::ServerReference;

type FixtureError = Box<dyn Error + Send + Sync>;
type Reply = SimpleResponse<Arc<[u8]>>;

struct Snapshot {
    validator: String,
    body: Arc<[u8]>,
}

pub(crate) struct GallerySource {
    server: ServerStub,
    snapshot: Arc<Mutex<Option<Snapshot>>>,
    images: Arc<Mutex<HashMap<String, Arc<[u8]>>>>,
    path: String,
}

impl GallerySource {
    pub(crate) fn start(ctx: Ctx, path: &str) -> Result<Self, FixtureError> {
        let server = ServerStub::start(ctx, None)?;
        let snapshot = Arc::new(Mutex::new(None::<Snapshot>));
        let images = Arc::new(Mutex::new(HashMap::<String, Arc<[u8]>>::new()));
        let state = Arc::clone(&snapshot);
        server.register_view(
            SimpleMethod::GET,
            path,
            move |_, request| {
                let state = state.lock().expect("lock the fixture snapshot");
                let response = match state.as_ref() {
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
                std::future::ready(Ok::<_, std::convert::Infallible>(response))
            },
            false,
        )?;
        let state = Arc::clone(&images);
        server.register_view(
            SimpleMethod::GET,
            "/images/*",
            move |_, request| {
                let bytes = state
                    .lock()
                    .expect("lock the fixture images")
                    .get(request.request_url.path())
                    .cloned();
                let response = bytes.map_or_else(
                    || empty(Status::NotFound),
                    |body| {
                        SimpleResponse::new(
                            Status::OK,
                            SimpleHeaders::from([(
                                SimpleHeader::CONTENT_TYPE,
                                vec!["image/jpeg".into()],
                            )]),
                            body,
                        )
                    },
                );
                std::future::ready(Ok::<_, std::convert::Infallible>(response))
            },
            false,
        )?;
        Ok(Self {
            server,
            snapshot,
            images,
            path: path.to_owned(),
        })
    }

    pub(crate) fn server(&self) -> &ServerStub {
        &self.server
    }

    pub(crate) fn url(&self) -> String {
        format!("{}{}", self.server.endpoint(), self.path)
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
        *self.snapshot.lock().expect("lock the fixture snapshot") = Some(Snapshot {
            validator: validator.into(),
            body: body.into(),
        });
        Ok(())
    }

    pub(crate) fn provide_image(&self, path: &str, artwork: &[u8]) {
        self.images
            .lock()
            .expect("lock the fixture images")
            .insert(path.to_owned(), Arc::from(artwork));
    }
}

fn empty(status: Status) -> Reply {
    SimpleResponse::new(status, SimpleHeaders::default(), Arc::from([]))
}
