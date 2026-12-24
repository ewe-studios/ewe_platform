//! Convert the displayed controls into reading order, spacing, values and painted accents.
use super::*;

const TREE: [&str; 7] = [
    "components",
    "ui",
    "button",
    "card",
    "dialog",
    "login",
    "main",
];

impl Desktop {
    fn item(&mut self, key: &str) -> Item {
        let name = if key.starts_with("panel-") {
            key.to_owned()
        } else {
            format!("collapsible-{key}")
        };
        let bounds = self.0.named_bounds(&name);
        let origin = self.0.named_bounds("collapsible-basic-frame");
        let position = bounds.zip(origin);
        Item {
            text: self.0.named_text(&name),
            symbol: self.0.image_source(&name),
            expanded: self.0.named_expanded(&name),
            checked: self.0.checked_flag(&name),
            width: bounds.map_or(0., |b| b.size.width.into()),
            height: bounds.map_or(0., |b| b.size.height.into()),
            inset: position.map_or(f32::NAN, |(b, o)| (b.left() - o.left()).into()),
            offset: position.map_or(f32::NAN, |(b, o)| (b.top() - o.top()).into()),
        }
    }
    fn disclosure(&mut self, key: &str) -> Disclosure {
        Disclosure {
            trigger: self.item(key),
            arrow: self.item(&format!("{key}-icon")),
        }
    }
    fn sections(&mut self) -> Vec<Section> {
        let content = self.0.displayed_descendants("panel-detail-scroll");
        content
            .iter()
            .filter_map(|(name, _)| {
                let id = name
                    .strip_prefix("collapsible-")?
                    .strip_suffix("-heading")?;
                let frame = self.item(&format!("{id}-frame"));
                let example = self.item(&format!("{id}-example"));
                Some(Section {
                    heading: self.item(&format!("{id}-heading")),
                    description: self.item(&format!("{id}-description")),
                    left_space: example.inset - frame.inset,
                    top_space: example.offset - frame.offset,
                    bottom_space: frame.offset + frame.height - example.offset - example.height,
                    frame,
                    example,
                })
            })
            .collect()
    }
    fn order(&mut self) -> Order {
        Order {
            title: self.item("order-title"),
            status: self.item("status"),
            shipped: self.item("shipped"),
            summary: self.item("status-row"),
            disclosure: self.disclosure("order"),
            details: ["shipping", "address", "items", "quantity"].map(|key| self.item(key)),
        }
    }
    fn usage(&mut self) -> Usage {
        let track = self.item("track");
        Usage {
            cycle: self.item("cycle"),
            billing: self.item("billing"),
            spent: self.item("spent"),
            amount: self.item("amount"),
            card: self.item("usage-card"),
            percent: self.item("fill").width / track.width * 100.,
            track,
            disclosure: Disclosure {
                trigger: self.item("toggle-usage"),
                arrow: self.item("usage-icon"),
            },
            charges: ["requests", "cpu", "events", "storage"]
                .map(|key| [self.item(key), self.item(&format!("{key}-cost"))]),
        }
    }
    fn key(&mut self, key: &str) -> Key {
        let tile = self.item(&format!("{key}-tile"));
        let name = self.item(key);
        let mask = self.item(&format!("{key}-mask"));
        Key {
            gap_before_name: name.inset - (tile.inset + tile.width),
            gap_before_mask: mask.inset - (name.inset + name.width),
            tile,
            name,
            mask,
            star: self.item(&format!("{key}-star")),
            more: self.item(&format!("{key}-more")),
            dots: self.item(&format!("{key}-more-icon")),
        }
    }
    pub(super) fn read_page(&mut self) -> Result<Page, String> {
        let tree: serde_json::Value = serde_json::from_str(
            &self
                .0
                .current_accessibility_tree()
                .ok_or("Read the accessible page")?,
        )
        .map_err(|err| err.to_string())?;
        let nodes = tree["nodes"]
            .as_object()
            .ok_or("Find the accessible items")?;
        let hints = nodes
            .values()
            .filter_map(|node| node["aria"]["label"].as_str().map(str::to_owned))
            .collect();
        let menus = nodes
            .values()
            .filter(|node| matches!(node["aria"]["role"].as_str(), Some("Menu" | "MenuItem")))
            .count();
        Ok(Page {
            dark: self.0.is_dark(),
            title: self.item("panel-title"),
            description: self.item("panel-description"),
            sections: self.sections(),
            reset: self.item("reset"),
            order: self.order(),
            hints,
            menus,
            question: self.item("question"),
            faq: self.disclosure("faq"),
            answer: self.item("answer"),
            usage: self.usage(),
            settings: self.disclosure("settings"),
            settings_title: self.item("settings-label"),
            settings_group: self.item("settings-group"),
            options: ["push", "email", "sms"].map(|key| self.item(key)),
            keys: self.disclosure("api-keys"),
            keys_group: self.item("keys-group"),
            keys_title: self.item("api-label"),
            add: self.item("add-key"),
            plus: self.item("add-key-icon"),
            credentials: ["production", "development", "staging"].map(|key| self.key(key)),
            rows: self.tree(),
            profile: self.disclosure("profile"),
            avatar: self.item("avatar"),
            handle: self.item("handle"),
            fields: ["activity", "online", "location"].map(|key| {
                [
                    self.item(&format!("{key}-icon")),
                    self.item(key),
                    self.item(&format!("{key}-value")),
                ]
            }),
        })
    }
    fn tree(&mut self) -> Vec<TreeRow> {
        let root = self.item("components");
        let root_symbol = self.item("components-symbol");
        let root_text = self.item("components-label");
        let mut previous = root.offset;
        TREE.iter()
            .map(|key| {
                let disclosure = self.disclosure(key);
                let row = &disclosure.trigger;
                let symbol = self.item(&format!("{key}-symbol"));
                let label = self.item(&format!("{key}-label"));
                let row_gap = row.offset - previous;
                if row.height > 0. {
                    previous = row.offset + row.height;
                }
                TreeRow {
                    indent: row.inset - root.inset,
                    symbol_indent: symbol.inset - root_symbol.inset,
                    label_indent: label.inset - root_text.inset,
                    symbol_inset: symbol.inset - row.inset,
                    label_gap: label.inset - (symbol.inset + symbol.width),
                    trailing_gap: root.inset + root.width - (row.inset + row.width),
                    row_gap,
                    disclosure,
                    symbol,
                    label,
                }
            })
            .collect()
    }
    fn paint(&mut self, key: &str) -> Option<Accent> {
        let scale = self.0.scale_factor();
        let bounds = self
            .0
            .named_bounds(&format!("collapsible-{key}"))?
            .scale(scale);
        let quad = self
            .0
            .painted_quads()
            .into_iter()
            .rev()
            .find(|q| q.bounds == bounds && !q.background.is_transparent())?;
        let color: gpui::Rgba = quad.background.as_solid()?.into();
        let r = quad.corner_radii;
        Some(Accent {
            channels: [color.r, color.g, color.b, color.a].map(|x| x * 255.),
            radii: [r.top_left, r.top_right, r.bottom_left, r.bottom_right].map(|r| r.0 / scale),
        })
    }
    pub(super) fn hover_examples(&mut self) -> Result<Vec<Hover>, String> {
        TREE.into_iter()
            .chain(["nested-heading"])
            .map(|key| {
                let name = format!("collapsible-{key}");
                self.reach(&name)?;
                let point = self
                    .0
                    .named_bounds(&name)
                    .ok_or("Locate the pointer target")?
                    .center();
                self.0.pointer_hover(point);
                self.settle()?;
                Ok(Hover {
                    rows: self.tree(),
                    fills: TREE.iter().map(|id| self.paint(id)).collect(),
                })
            })
            .collect()
    }
}
