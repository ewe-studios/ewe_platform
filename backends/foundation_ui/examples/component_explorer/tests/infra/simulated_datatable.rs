//! Open the `DataTable` routes and send desktop inputs to their named controls.

use std::{
    io::{self, Write},
    sync::{Arc, Mutex},
};

use component_explorer::table_export::{configure, Destination, TableExport};
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

#[derive(Clone, Default)]
pub(crate) struct MemoryExport(Arc<Mutex<Vec<u8>>>);

impl MemoryExport {
    pub(crate) fn bytes(&self) -> Vec<u8> {
        self.0.lock().expect("Read the export destination").clone()
    }
}

impl Write for MemoryExport {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .expect("Write to the export destination")
            .extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Destination for MemoryExport {
    fn create(&self) -> io::Result<Box<dyn Write + Send>> {
        if !self
            .0
            .lock()
            .expect("Check the export destination")
            .is_empty()
        {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "Existing export",
            ));
        }
        Ok(Box::new(self.clone()))
    }
}

pub(crate) async fn export_host(server: bool, file: Option<MemoryExport>) -> HeadlessDesktop {
    let ctx = foundation_core::env::host();
    if let Some(file) = file {
        ctx.store(TableExport(Arc::new(file)));
    }
    let (view, core) = crate::catalog(server).await;
    HeadlessDesktop::open_with_launch(
        view,
        Some(core),
        size(px(1320.), px(1000.)),
        crate::native_theme().expect("Read the Explorer native styles"),
        &configure(crate::launch_assets(), ctx),
        !server,
    )
}

pub(crate) fn enter(app: &mut HeadlessDesktop, name: &str) {
    assert!(app.focus_named(name), "Focus {name}");
    assert_eq!(app.focused_name().as_deref(), Some(name));
    app.press_key("enter");
    app.redraw();
}

pub(crate) fn click(app: &mut HeadlessDesktop, name: &str) {
    let point = app
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Find {name}"))
        .center();
    app.pointer_press(point);
    app.pointer_release(point);
    app.redraw();
}

pub(crate) fn secondary_click(app: &mut HeadlessDesktop, name: &str) {
    let point = app
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Find {name}"))
        .center();
    app.pointer_secondary_click(point);
    app.redraw();
}

pub(crate) fn filter_gallery(app: &mut HeadlessDesktop) {
    enter(app, "catalog-components");
    crate::type_into(app, "component-search", "datatable");
}

pub(crate) fn wheel(app: &mut HeadlessDesktop, name: &str, delta: f32) {
    app.scroll_event(ScrollEvent {
        position: app
            .named_bounds(name)
            .expect("Find the scroll target")
            .center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(delta))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    });
    app.redraw();
}

pub(crate) fn wheel_page(app: &mut HeadlessDesktop, delta: f32) {
    let page = app
        .named_bounds("panel-detail-scroll")
        .expect("Find the detail viewport");
    app.scroll_event(ScrollEvent {
        position: point(page.left() + px(3.), page.center().y),
        delta: ScrollDelta::Pixels(point(px(0.), px(delta))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    });
    app.redraw();
}
