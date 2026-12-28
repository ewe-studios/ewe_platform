//! Paint each local or server response in a simulated desktop window.
#[path = "dsl.rs"]
mod dsl;
#[path = "protocol.rs"]
mod protocol;
#[path = "spec.rs"]
mod spec;

use crate::simulated_owned_outcomes::FrameCatalog;
use ewe_specs::AsyncFixture;
use foundation_ui_native::desktop::{px, size, DesktopNode, HeadlessDesktop};
use foundation_ui_wire::NodeKind;
use protocol::{AlertDriver, Item, Page, Part};
use spec::{cases, valtron, AlertSpec};
use std::future::{ready, Future};

struct Fixture<const SERVER: bool>(FrameCatalog);
type Local = Fixture<false>;
type Server = Fixture<true>;
cases!(desktop_local, Local);
cases!(desktop_signed_server, Server);

impl<const SERVER: bool> AsyncFixture for Fixture<SERVER> {
    type ProtocolDriver = Self;
    async fn setup() -> Self {
        Self(FrameCatalog::setup(SERVER).await)
    }
    async fn prepare(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.0.tap("catalog-components").await;
        self.0.tap("Alert").await;
        Ok(())
    }
    fn protocol_driver(&mut self) -> &mut Self {
        self
    }
    async fn shutdown(self) {}
}
impl<const SERVER: bool> Fixture<SERVER> {
    fn paint(&self) -> HeadlessDesktop {
        let mut host = HeadlessDesktop::open_with_launch(
            self.0.view().clone(),
            None,
            size(px(1141.), px(1800.)),
            crate::native_theme().expect("Load the Explorer theme"),
            &crate::launch_assets(),
            !SERVER,
        );
        host.set_reduce_motion(true);
        host
    }
    fn snapshot(&self) -> Page {
        let mut host = self.paint();
        let mut page = Page::new();
        collect(self.0.view().root(), &mut host, &mut page);
        geometry(&host, &page);
        page
    }
}

fn collect(node: &DesktopNode, host: &mut HeadlessDesktop, page: &mut Page) {
    if node.is_hidden() {
        return;
    }
    if let Some(id) = node
        .name()
        .filter(|s| s.starts_with("alert-") || matches!(*s, "panel-title" | "panel-description"))
    {
        let kind = match node.kind() {
            NodeKind::BUTTON => Some(Part::Button),
            NodeKind::RADIO => Some(Part::Choice(node.is_checked())),
            NodeKind::DRAWING_SURFACE | NodeKind::IMAGE => Some(Part::Icon),
            NodeKind::TEXT | NodeKind::SHEET_TITLE => Some(Part::Text),
            _ => None,
        };
        if let Some(kind) = kind {
            let bounds = host
                .named_bounds(id)
                .unwrap_or_else(|| panic!("Measure {id}"));
            let label = node
                .label()
                .or_else(|| node.text())
                .unwrap_or_default()
                .to_owned();
            let key = id.strip_prefix("alert-").unwrap_or(id);
            let item = Item {
                kind,
                label,
                x: f32::from(bounds.left()).into(),
                y: f32::from(bounds.top()).into(),
                width: f32::from(bounds.size.width).into(),
                height: f32::from(bounds.size.height).into(),
            };
            assert!(page.insert(key.into(), item).is_none(), "Duplicate {id}");
        }
    }
    for child in node.children() {
        collect(child, host, page);
    }
}

impl<const SERVER: bool> AlertDriver for Fixture<SERVER> {
    fn open(&mut self) -> impl Future<Output = Page> {
        ready(self.snapshot())
    }
    async fn press(&mut self, target: &str, _reporting: bool) -> Page {
        self.0.tap(&format!("alert-{target}")).await;
        self.snapshot()
    }
    fn check_fills(&mut self, rows: &[(&str, Vec<[u8; 3]>)]) -> impl Future<Output = ()> {
        use num_traits::ToPrimitive;
        let mut host = self.paint();
        let quads = host.painted_quads();
        for (key, colors) in rows {
            let bounds = host
                .named_bounds(&format!("alert-{key}-frame"))
                .expect("Find the status frame")
                .scale(host.scale_factor());
            let edge = gpui::ScaledPixels(host.scale_factor());
            // The painter uses four flat strips for square borders and rounded masks for cards.
            let banner = matches!(*key, "update" | "import" | "expiry" | "disconnected");
            let borders: Vec<_> = quads
                .iter()
                .filter(|q| {
                    if q.bounds != bounds || q.border_color.a <= 0. {
                        return false;
                    }
                    let b = &q.border_widths;
                    if banner {
                        let mask = q.content_mask.bounds;
                        (mask.size.width == edge || mask.size.height == edge)
                            && q.background.as_solid() == Some(q.border_color)
                    } else {
                        [b.left, b.right, b.top, b.bottom] == [edge; 4]
                            && q.corner_radii.top_left.0 > 0.
                    }
                })
                .collect();
            assert_eq!(borders.len(), 4, "Paint all four one-pixel edges on {key}");
            let outline = borders[0];
            assert!(borders
                .iter()
                .all(|q| q.border_color == outline.border_color));
            let color: gpui::Rgba = outline.border_color.into();
            let (r, g, b) = (color.r, color.g, color.b);
            let correct = match *key {
                "maintenance" | "update" => b > g && g > r,
                "transfer" | "import" => g > r && g > b,
                "recovery" | "expiry" => r > g && g > b,
                "payment" | "disconnected" => r > g && r > b,
                _ => panic!("Unknown status {key}"),
            };
            assert!(correct, "Wrong border on {key}: {color:?}");
            let fill = quads
                .iter()
                .find(|q| {
                    q.bounds == bounds
                        && !q.background.is_transparent()
                        && q.content_mask.bounds.contains(&bounds.center())
                })
                .expect("Paint the alert")
                .background
                .as_solid()
                .expect("Paint a solid alert");
            let rgba: gpui::Rgba = fill.into();
            let rgb = [rgba.r, rgba.g, rgba.b]
                .map(|c| (c * 255.).round().to_u8().expect("Read color channel"));
            assert!(colors.contains(&rgb), "{key} fill {rgb:?}");
        }
        ready(())
    }
}

fn geometry(host: &HeadlessDesktop, page: &Page) {
    let (horizontal, vertical, gap) = match page["size"].label.as_str() {
        "Size: XSmall" => (12., 6., 6.),
        "Size: Small" => (12., 8., 6.),
        "Size: Medium" => (16., 10., 12.),
        "Size: Large" => (20., 14., 12.),
        name => panic!("Unexpected size {name}"),
    };
    for (group, keys, spacing) in [
        ("default", &["workspace"][..], 0.),
        (
            "variants",
            &["maintenance", "transfer", "recovery", "payment"][..],
            12.,
        ),
        (
            "banner",
            &["reporting", "update", "import", "expiry", "disconnected"][..],
            8.,
        ),
        ("custom", &["overlap"][..], 0.),
    ] {
        let mut previous = None;
        for key in keys {
            let id = format!("alert-{key}-frame");
            let Some(frame) = host.named_bounds(&id) else {
                assert!(
                    *key == "reporting" && !page.contains_key("reporting-message"),
                    "Find {id}"
                );
                continue;
            };
            let top = f64::from(f32::from(frame.top()));
            let left = f64::from(f32::from(frame.left()));
            let bottom = f64::from(f32::from(frame.bottom()));
            let icon = &page[&format!("{key}-icon")];
            let text = page
                .get(&format!("{key}-title"))
                .unwrap_or_else(|| &page[&format!("{key}-message")]);
            let near = |label: &str, actual: f64, expected: f64| {
                assert!(
                    (actual - expected).abs() <= 0.51,
                    "{id} {label}: {actual}, expected {expected}"
                );
            };
            if let Some(end) = previous {
                near("clear gap", top - end, spacing);
            }
            previous = Some(bottom);
            // One pixel of each inset belongs to the border.
            near("horizontal padding", icon.x - left - 1., horizontal);
            near("icon gap", text.x - icon.x - icon.width, gap);
            near("vertical padding", text.y - top - 1., vertical);
            if group == "banner" {
                near(
                    "bottom padding",
                    bottom - text.y - text.height - 1.,
                    vertical,
                );
                near(
                    "icon center",
                    icon.y + icon.height / 2.,
                    f64::midpoint(bottom, top),
                );
            } else {
                near("icon offset", icon.y - text.y, 5.);
            }
        }
    }
}

// At phone width, titles use one line. Descriptions can use several lines.
async fn narrow<const SERVER: bool>() {
    let mut fixture = Fixture::<SERVER>::setup().await;
    fixture.prepare().await.expect("Open Alert");
    let mut host = fixture.paint();
    host.resize(size(px(390.), px(923.)));
    let bounds = |id: &str| {
        host.named_bounds(&format!("alert-{id}"))
            .unwrap_or_else(|| panic!("Measure {id}"))
    };
    let workspace = bounds("workspace-frame");
    let members = bounds("members");
    let access = bounds("members-access");
    assert!(
        access.top() >= members.bottom(),
        "Wrap the membership sentence without overlap: {members:?} {access:?}"
    );
    for item in [members, access] {
        assert!(
            item.left() >= workspace.left()
                && item.right() <= workspace.right()
                && item.bottom() <= workspace.bottom(),
            "Keep {item:?} inside {workspace:?}"
        );
    }
    for key in ["workspace", "maintenance", "transfer", "payment", "overlap"] {
        let title = bounds(&format!("{key}-title"));
        let frame = bounds(&format!("{key}-frame"));
        let message = bounds(&format!("{key}-message"));
        assert_eq!(title.size.height, px(23.), "Use one title line on {key}");
        assert!(
            title.left() >= frame.left() && title.right() <= frame.right(),
            "{key} title stays inside the frame"
        );
        assert!(
            message.top() >= title.bottom() && message.size.height > title.size.height,
            "Wrap the {key} description below the title"
        );
    }
    // Expose all text to the accessibility service in the same narrow column.
    host.resize(size(px(390.), px(4000.)));
    let tree: serde_json::Value = serde_json::from_str(
        &host
            .current_accessibility_tree()
            .expect("Read accessible text"),
    )
    .expect("Decode the accessibility tree");
    let nodes = tree["nodes"].as_object().expect("Find accessible nodes");
    for text in [
        "Workspace settings saved",
        "Scheduled maintenance",
        "Transfer submitted",
        "Unable to process your payment.",
        "Two events overlap by 30 minutes",
    ] {
        assert!(
            nodes
                .values()
                .any(|node| node["aria"]["role"] == "Label" && node["aria"]["value"] == text),
            "Read full title {text}"
        );
    }
    fixture.shutdown().await;
}

#[foundation_core::valtron::valtron_test]
fn narrow_local() {
    foundation_core::valtron::block_on_future_scoped(narrow::<false>());
}

#[foundation_core::valtron::valtron_test]
fn narrow_signed_server() {
    foundation_core::valtron::block_on_future_scoped(narrow::<true>());
}
