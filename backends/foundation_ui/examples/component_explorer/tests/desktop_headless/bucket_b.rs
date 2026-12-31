//! Register the Bucket B control acceptance suites in the headless desktop host.

use std::{sync::mpsc, thread};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

type SessionTask = Box<dyn FnOnce(&mut HeadlessDesktop) + Send>;

pub(super) struct HeadlessSession {
    tx: Option<mpsc::Sender<SessionTask>>,
    handle: Option<thread::JoinHandle<()>>,
}

impl HeadlessSession {
    pub(super) async fn open(
        server: bool,
        width: f32,
        height: f32,
        platform_text: bool,
        init: impl FnOnce(&mut HeadlessDesktop) + Send + 'static,
    ) -> Self {
        let (view, core) = crate::catalog(server).await;
        let (tx, rx) = mpsc::channel::<SessionTask>();
        let (ready_tx, ready_rx) = mpsc::channel::<()>();
        let handle = thread::Builder::new()
            .name("bucket-b-headless".to_owned())
            .spawn(move || {
                let theme = crate::native_theme().expect("Load the Explorer theme");
                let assets = crate::launch_assets();
                let mut host = if platform_text {
                    HeadlessDesktop::open_with_launch_and_platform_text(
                        view,
                        Some(core),
                        size(px(width), px(height)),
                        theme,
                        &assets,
                        !server,
                    )
                } else {
                    HeadlessDesktop::open_with_launch(
                        view,
                        Some(core),
                        size(px(width), px(height)),
                        theme,
                        &assets,
                        !server,
                    )
                };
                host.set_reduce_motion(true);
                host.redraw();
                init(&mut host);
                let _ = ready_tx.send(());
                while let Ok(task) = rx.recv() {
                    task(&mut host);
                }
            })
            .expect("Start the headless desktop thread");
        ready_rx
            .recv()
            .expect("Wait for the headless desktop setup");
        Self {
            tx: Some(tx),
            handle: Some(handle),
        }
    }

    pub(super) fn run<R: Send + 'static>(
        &self,
        f: impl FnOnce(&mut HeadlessDesktop) -> R + Send + 'static,
    ) -> R {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .as_ref()
            .expect("Headless session is open")
            .send(Box::new(move |host| {
                let _ = reply_tx.send(f(host));
            }))
            .expect("Send task to headless desktop thread");
        reply_rx
            .recv()
            .expect("Receive result from headless desktop thread")
    }

    pub(super) fn close(mut self) {
        self.tx.take();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for HeadlessSession {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

pub(super) fn click_named(app: &mut HeadlessDesktop, id: &str, anchor: Option<&str>) {
    let bounds = app
        .named_bounds(id)
        .unwrap_or_else(|| panic!("Measure {id}"));
    if let Some(view) = app.named_bounds("panel-detail-scroll") {
        if !view.contains(&bounds.center()) {
            let top = anchor
                .and_then(|name| app.named_bounds(name))
                .map_or(px(0.), |heading| heading.top());
            app.scroll_to_offset(
                "panel-detail-scroll",
                top - view.top() + view.center().y - bounds.center().y,
            );
        }
    }
    let point = app
        .named_bounds(id)
        .unwrap_or_else(|| panic!("Locate {id}"))
        .center();
    app.pointer_press(point);
    app.pointer_release(point);
    app.redraw();
}

#[path = "../acceptance/controls/kbd/simulated.rs"]
mod kbd;
#[path = "../acceptance/controls/pagination/simulated.rs"]
mod pagination;
#[path = "../acceptance/controls/rating/simulated.rs"]
mod rating;
#[path = "../acceptance/controls/select/simulated.rs"]
mod select;
#[path = "../acceptance/controls/tag/simulated.rs"]
mod tag;
#[path = "../acceptance/controls/tooltip/simulated.rs"]
mod tooltip;
