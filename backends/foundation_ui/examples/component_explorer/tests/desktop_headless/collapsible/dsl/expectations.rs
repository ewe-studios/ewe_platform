use super::*;
fn near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= 1.,
        "Expected {expected} within one point, found {actual}"
    );
}
fn visible(item: &Item) {
    assert!(item.width > 0. && item.height > 0., "Display {item:?}");
}
fn text(item: &Item, expected: &str) {
    assert_eq!(item.text.as_deref(), Some(expected), "{item:?}");
    visible(item);
}
fn icon(item: &Item, expected: &str) {
    assert_eq!(item.symbol.as_deref(), Some(expected), "{item:?}");
    visible(item);
}
fn hidden(item: &Item) {
    assert!(
        item.text.is_none() && item.symbol.is_none() && item.width <= 0. && item.height <= 0.,
        "Hide {item:?}"
    );
}
fn across(items: &[&Item]) {
    for pair in items.windows(2) {
        assert!(pair[0].inset < pair[1].inset, "Read across {pair:?}");
    }
}
fn below(items: &[&Item]) {
    for pair in items.windows(2) {
        assert!(pair[0].offset < pair[1].offset, "Read down {pair:?}");
    }
}
fn disclosure(item: &Disclosure, open: bool) {
    assert_eq!(item.trigger.expanded, Some(open), "{item:?}");
    icon(
        &item.arrow,
        if open {
            "chevron-down"
        } else {
            "chevron-right"
        },
    );
}
fn bounds(item: &Item, x: f32, y: f32, width: f32, height: f32) {
    for (actual, expected) in [
        (item.inset, x),
        (item.offset, y),
        (item.width, width),
        (item.height, height),
    ] {
        near(actual, expected);
    }
}
impl<D: Gallery> Steps<D> {
    pub(in crate::collapsible) fn then_the_sections_match(&self) {
        let p = self.page();
        text(&p.title, "Collapsible");
        hidden(&p.reset);
        let descriptions = [
            (
                "Basic",
                "A trigger beside the title, with a summary that stays visible.",
            ),
            (
                "Row trigger",
                "The whole row is the trigger, as used by FAQ entries.",
            ),
            (
                "Bottom trigger",
                "The trigger sits on the bottom edge of the card it opens.",
            ),
            (
                "Settings",
                "Holds optional controls, keeping the default view short.",
            ),
            (
                "Row actions",
                "Actions live beside the trigger, in the header and in every row.",
            ),
            ("Nested", "Panels nest to any depth, here as a file tree."),
            (
                "Profile",
                "Shows who someone is, and their details only on request.",
            ),
        ];
        assert_eq!(p.sections.len(), descriptions.len());
        let mut previous = &p.title;
        for (section, (heading, caption)) in p.sections.iter().zip(descriptions) {
            text(&section.heading, heading);
            text(&section.description, caption);
            below(&[
                previous,
                &section.heading,
                &section.description,
                &section.example,
            ]);
            near(section.example.width, 360.);
            near(section.example.inset, p.sections[0].example.inset);
            previous = &section.example;
        }
    }
    pub(in crate::collapsible) fn then_i_see_the_description(&self, dark: bool) {
        let p = self.page();
        assert_eq!(p.dark, dark);
        text(
            &p.description,
            "An interactive element that expands/collapses.",
        );
        below(&[&p.description, &p.sections[0].heading]);
    }
    pub(in crate::collapsible) fn then_layout_matches_kit(&self) {
        let p = self.page();
        assert!(p.sections.len() >= 5);
        for (s, (top, height)) in p.sections.iter().zip([
            (0., 106.),
            (205., 91.),
            (395., 157.),
            (651., 177.),
            (927., 188.),
        ]) {
            bounds(&s.frame, 0., top, 854., height);
            near(s.left_space, 247.);
            near(s.top_space, 17.);
            near(s.bottom_space, 17.);
        }
        bounds(&p.order.summary, 247., 48., 360., 41.);
        bounds(&p.usage.card, 247., 444., 360., 91.);
        bounds(&p.usage.track, 277., 501., 300., 8.);
        bounds(&p.settings.trigger, 247., 668., 360., 32.);
        bounds(&p.settings_group, 247., 708., 360., 103.);
        bounds(&p.keys_group, 247., 944., 360., 154.);
        near(p.usage.disclosure.trigger.width, 20.);
        near(p.usage.disclosure.trigger.height, 20.);
    }
    pub(in crate::collapsible) fn then_order_details_are(&self, open: bool) {
        let o = &self.page().order;
        text(&o.title, "Order #4189");
        text(&o.status, "Status");
        text(&o.shipped, "Shipped");
        across(&[&o.title, &o.disclosure.arrow]);
        across(&[&o.status, &o.shipped]);
        below(&[&o.title, &o.status]);
        assert_eq!(o.disclosure.trigger.expanded, Some(open));
        icon(&o.disclosure.arrow, "chevrons-up-down");
        assert_eq!(
            self.page()
                .hints
                .iter()
                .filter(|s| *s == "Toggle details")
                .count(),
            2
        );
        let mut previous = &o.status;
        for (item, label) in o.details.iter().zip([
            "Shipping address",
            "100 Market St, San Francisco",
            "Items",
            "2x Studio Headphones",
        ]) {
            if open {
                text(item, label);
                below(&[previous, item]);
                previous = item;
            } else {
                hidden(item);
            }
        }
    }
    pub(in crate::collapsible) fn then_answer_is_visible(&self, open: bool) {
        let p = self.page();
        text(&p.question, "How do I reset my password?");
        disclosure(&p.faq, open);
        across(&[&p.question, &p.faq.arrow]);
        if open {
            text(&p.answer,"Click the Forgot Password link on the sign in page, and we will send you an email with instructions to create a new one.");
            below(&[&p.faq.trigger, &p.answer]);
        } else {
            hidden(&p.answer);
        }
    }
    pub(in crate::collapsible) fn then_billing_details_are(&self, open: bool) {
        let u = &self.page().usage;
        text(&u.cycle, "3 days remaining in cycle");
        text(&u.billing, "Billing");
        text(&u.spent, "$18.08 / $20");
        text(&u.amount, "$200");
        across(&[&u.cycle, &u.billing]);
        across(&[&u.spent, &u.amount]);
        below(&[&u.cycle, &u.spent, &u.track]);
        near(u.percent, 90.);
        assert_eq!(u.disclosure.trigger.expanded, Some(open));
        icon(
            &u.disclosure.arrow,
            if open { "chevron-up" } else { "chevron-down" },
        );
        let mut previous = &u.track;
        for ([item, cost], (label, value)) in u.charges.iter().zip([
            ("Requests", "$210.84"),
            ("Active CPU", "$21.95"),
            ("Events", "$21.20"),
            ("Storage", "$20.45"),
        ]) {
            if open {
                text(item, label);
                text(cost, value);
                below(&[previous, item]);
                across(&[item, cost]);
                previous = item;
            } else {
                hidden(item);
                hidden(cost);
            }
        }
        below(&[previous, &u.disclosure.trigger]);
    }
    pub(in crate::collapsible) fn then_notifications_are(&self, choices: Option<[bool; 3]>) {
        let p = self.page();
        text(&p.settings_title, "Notification settings");
        disclosure(&p.settings, choices.is_some());
        let mut previous = &p.settings.trigger;
        for (index, (item, label)) in p
            .options
            .iter()
            .zip([
                "Push notifications",
                "Email notifications",
                "SMS notifications",
            ])
            .enumerate()
        {
            if let Some(values) = choices {
                text(item, label);
                assert_eq!(item.checked, Some(values[index]));
                below(&[previous, item]);
                previous = item;
            } else {
                hidden(item);
            }
        }
    }
    pub(in crate::collapsible) fn then_hidden_controls_reject_input(&self, count: usize) {
        assert_eq!(self.attempts, vec![false; count]);
    }
    pub(in crate::collapsible) fn then_keys_are_visible(&self, open: bool) {
        let p = self.page();
        text(&p.keys_title, "API Keys");
        disclosure(&p.keys, open);
        icon(&p.plus, "plus");
        across(&[&p.keys.arrow, &p.keys_title, &p.add]);
        assert_eq!(p.hints.iter().filter(|s| *s == "Add key").count(), 1);
        assert_eq!(
            p.hints.iter().filter(|s| *s == "More").count(),
            if open { 3 } else { 0 }
        );
        assert_eq!(p.menus, 0);
        let mut previous = &p.keys.trigger;
        for (row, (label, mask)) in p.credentials.iter().zip([
            ("Production", "PRDK230454*242SDIFPPL"),
            ("Development", "DUILO30454*242SDIFUIP"),
            ("Staging", "IPPODAS230454*242SDI"),
        ]) {
            if open {
                text(&row.name, label);
                text(&row.mask, mask);
                near(row.tile.width, 20.);
                near(row.tile.height, 20.);
                near(row.name.width, 80.);
                near(row.gap_before_name, 8.);
                near(row.gap_before_mask, 8.);
                icon(&row.star, "asterisk");
                icon(&row.dots, "ellipsis");
                across(&[&row.star, &row.name, &row.mask, &row.more]);
                below(&[previous, &row.name]);
                previous = &row.name;
            } else {
                for item in [
                    &row.tile, &row.star, &row.name, &row.mask, &row.more, &row.dots,
                ] {
                    hidden(item);
                }
            }
        }
    }
    pub(in crate::collapsible) fn then_tree_shows(&self, parent: bool, child: bool) {
        tree(&self.page().rows, parent, child);
    }
    pub(in crate::collapsible) fn then_only_the_hovered_row_has_accent(&self, dark: bool) {
        assert_eq!(self.page().dark, dark);
        assert_eq!(self.hover.len(), 8);
        let shade = if dark { 38. } else { 245. };
        for (target, reading) in self.hover.iter().enumerate() {
            tree(&reading.rows, true, true);
            assert_eq!(reading.fills.len(), 7);
            for (index, fill) in reading.fills.iter().enumerate() {
                if index == target {
                    let accent = fill.as_ref().expect("Paint the hovered row");
                    for (channel, expected) in
                        accent.channels.iter().zip([shade, shade, shade, 255.])
                    {
                        assert!((*channel - expected).abs() <= 0.5, "{accent:?}");
                    }
                    for radius in accent.radii {
                        near(radius, 6.);
                    }
                } else {
                    assert!(fill.is_none(), "Clear {index} at {target}");
                }
            }
        }
    }
    pub(in crate::collapsible) fn then_profile_details_are(&self, open: bool) {
        let p = self.page();
        text(&p.avatar, "JL");
        text(&p.handle, "@huacnlee");
        disclosure(&p.profile, open);
        across(&[&p.avatar, &p.handle, &p.profile.arrow]);
        let mut previous = &p.profile.trigger;
        for ([symbol, label, value], (glyph, name, detail)) in p.fields.iter().zip([
            ("inbox", "Last activity", "2 hours ago"),
            ("calendar", "Online since", "Today, 9:00 AM"),
            ("globe", "Location", "Hong Kong"),
        ]) {
            if open {
                icon(symbol, glyph);
                text(label, name);
                text(value, detail);
                across(&[symbol, label, value]);
                below(&[previous, label]);
                previous = label;
            } else {
                hidden(symbol);
                hidden(label);
                hidden(value);
            }
        }
    }
}
fn tree(rows: &[TreeRow], parent: bool, child: bool) {
    assert_eq!(rows.len(), 7);
    for (row, (label, indent, shown, folder)) in rows.iter().zip([
        ("components", 0., true, Some(parent)),
        ("ui", 12., parent, Some(child)),
        ("button.rs", 24., parent && child, None),
        ("card.rs", 24., parent && child, None),
        ("dialog.rs", 24., parent && child, None),
        ("login_form.rs", 12., parent, None),
        ("main.rs", 0., true, None),
    ]) {
        if !shown {
            hidden(&row.disclosure.trigger);
            hidden(&row.label);
            hidden(&row.symbol);
            continue;
        }
        text(&row.label, label);
        if let Some(open) = folder {
            disclosure(&row.disclosure, open);
            icon(&row.symbol, if open { "folder-open" } else { "folder" });
        } else {
            icon(&row.symbol, "file");
        }
        for distance in [row.indent, row.symbol_indent, row.label_indent] {
            near(distance, indent);
        }
        near(row.disclosure.trigger.height, 28.);
        near(row.row_gap, 0.);
        near(row.trailing_gap, 0.);
        near(row.symbol_inset, 28.);
        near(row.label_gap, 8.);
    }
}
