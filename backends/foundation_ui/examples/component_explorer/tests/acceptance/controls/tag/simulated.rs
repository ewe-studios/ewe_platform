//! Run the Tag acceptance suite through the simulated desktop host.

#[path = "dsl.rs"]
mod dsl;
#[path = "protocol.rs"]
mod protocol;
#[path = "spec.rs"]
mod spec;

mod valtron {
    pub use foundation_core::valtron::valtron_test as test;
}

use std::{
    collections::BTreeSet,
    future::{Future, ready},
};

use ewe_specs::AsyncFixture;
use foundation_ui_native::desktop::{HeadlessDesktop, px};
use num_traits::ToPrimitive;
use protocol::{Gallery, Item, TagReader};
use spec::{TagSpec, cases};

use super::{HeadlessSession, click_named};

const SIZE: &str = "tag-size";

struct Fixture<const SERVER: bool>(Option<HeadlessSession>);
type Local = Fixture<false>;
type Server = Fixture<true>;

cases!(desktop_local, Local);
cases!(desktop_in_process_server, Server);

impl<const SERVER: bool> AsyncFixture for Fixture<SERVER> {
    type ProtocolDriver = Self;

    fn setup() -> impl Future<Output = Self> {
        ready(Self(None))
    }

    async fn prepare(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.0 = Some(
            HeadlessSession::open(SERVER, 1141., 1399., true, |host| {
                assert!(host.enter_named("catalog-components"), "Open Components");
                assert!(host.enter_named("Tag"), "Open Tag");
                host.redraw();
            })
            .await,
        );
        Ok(())
    }

    fn protocol_driver(&mut self) -> &mut Self {
        self
    }

    fn shutdown(mut self) -> impl Future<Output = ()> {
        if let Some(session) = self.0.take() {
            session.close();
        }
        ready(())
    }
}

fn rgb(color: gpui::Hsla) -> [u8; 3] {
    let rgba: gpui::Rgba = color.into();
    [rgba.r, rgba.g, rgba.b].map(|channel| {
        (channel * 255.)
            .round()
            .to_u8()
            .expect("Read a valid color channel")
    })
}

fn edge_color(app: &mut HeadlessDesktop, id: &str, quads: &[gpui::Quad]) -> Option<[u8; 3]> {
    let bounds = app.named_bounds(id)?.scale(app.scale_factor());
    if let Some(border) = quads.iter().find(|quad| {
        quad.bounds == bounds
            && quad.border_color.a > 0.
            && (quad.border_widths.top.0 > 0. || quad.border_widths.left.0 > 0.)
    }) {
        return Some(rgb(border.border_color));
    }
    quads
        .iter()
        .filter(|quad| quad.bounds == bounds && !quad.background.is_transparent())
        .find_map(|quad| quad.background.as_solid())
        .map(rgb)
}

fn read_item(app: &mut HeadlessDesktop, id: &str, quads: &[gpui::Quad]) -> Item {
    let bounds = app
        .named_bounds(id)
        .unwrap_or_else(|| panic!("Measure {id}"));
    let label = app
        .named_text(id)
        .or_else(|| app.hidden_text(id))
        .unwrap_or_default();
    let edge = id
        .starts_with("tag-")
        .then(|| edge_color(app, id, quads))
        .flatten();
    Item {
        label,
        edge,
        x: bounds.left().into(),
        y: bounds.top().into(),
        width: bounds.size.width.into(),
        height: bounds.size.height.into(),
    }
}

fn ordered(
    app: &mut HeadlessDesktop,
    ids: &[String],
    prefix: &str,
    quads: &[gpui::Quad],
) -> Vec<Item> {
    let mut items = ids
        .iter()
        .filter(|id| id.starts_with(prefix))
        .map(|id| read_item(app, id, quads))
        .collect::<Vec<_>>();
    items.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    items
}

fn read_gallery(app: &mut HeadlessDesktop) -> Gallery {
    let quads = app.painted_quads();
    let descendants = app.displayed_descendants("panel-content");
    let control_labels: BTreeSet<String> = app
        .displayed_controls("panel-content")
        .into_iter()
        .map(|(_, label)| label)
        .collect();
    let mut tag_ids = Vec::new();
    let mut icons = Vec::new();
    let mut actions = Vec::new();
    for (id, _) in &descendants {
        if !id.starts_with("tag-") || id.ends_with("-frame") || id == "tag-size-menu" {
            continue;
        }
        if app.image_source(id).is_some() {
            icons.push(id.clone());
            continue;
        }
        if id == SIZE || id.starts_with("tag-size-") {
            actions.push(id.clone());
            continue;
        }
        if app.named_text(id).is_some() {
            tag_ids.push(id.clone());
            continue;
        }
        if let Some(label) = app.hidden_text(id) {
            if control_labels.contains(&label) {
                actions.push(id.clone());
            }
        }
    }
    let headings = ordered(app, &tag_ids, "tag-heading-", &quads);
    let groups = [
        "tag-filled-",
        "tag-outline-",
        "tag-rounded-",
        "tag-square-",
        "tag-color-",
    ]
    .map(|prefix| ordered(app, &tag_ids, prefix, &quads));
    let title = app
        .named_bounds("panel-title")
        .filter(|bounds| bounds.size.width > px(0.) && bounds.size.height > px(0.))
        .map(|_| read_item(app, "panel-title", &quads));
    Gallery {
        title,
        description: read_item(app, "panel-description", &quads),
        size: read_item(app, SIZE, &quads),
        headings,
        groups,
        icons,
        actions,
    }
}

impl<const SERVER: bool> TagReader for Fixture<SERVER> {
    fn open_tags(&mut self) -> impl Future<Output = Gallery> {
        let session = self.0.as_ref().expect("Open the Tag fixture");
        ready(session.run(read_gallery))
    }

    fn size_menu(&mut self) -> impl Future<Output = Vec<String>> {
        let session = self.0.as_ref().expect("Open the Tag fixture");
        ready(session.run(|app| {
            click_named(app, SIZE, Some("tag-heading-filled"));
            let quads = app.painted_quads();
            let ids: Vec<String> = ["xsmall", "small", "medium", "large"]
                .into_iter()
                .map(|size| format!("tag-size-{size}"))
                .collect();
            ordered(app, &ids, "tag-size-", &quads)
                .into_iter()
                .map(|item| item.label)
                .collect()
        }))
    }

    fn choose(&mut self, size: &str, _previous: &str) -> impl Future<Output = Gallery> {
        let session = self.0.as_ref().expect("Open the Tag fixture");
        let target = format!("tag-size-{}", size.to_ascii_lowercase());
        ready(session.run(move |app| {
            click_named(app, &target, Some("tag-heading-filled"));
            read_gallery(app)
        }))
    }
}
