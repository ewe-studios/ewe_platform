//! Change the icon on the accepted copy action and suppress repeats until it returns.
use super::{DesktopNode, EventInput, Surface, find_node_id, style};
use foundation_theme::compiled::KnownProp;
use gpui::{App, Context, Window};
use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

#[derive(Default)]
pub(super) struct Feedback {
    active: BTreeMap<String, Mark>,
    notices: BTreeMap<String, Instant>,
    #[cfg(feature = "desktop-headless-tests")]
    pub(super) writes: usize,
    #[cfg(feature = "desktop-headless-tests")]
    pub(super) requests: usize,
}
struct Mark {
    icon: String,
    source: String,
    until: Instant,
}
struct Delay {
    name: String,
    icon: String,
    source: String,
    duration: Duration,
    notification: Option<(String, Duration)>,
}

pub(super) struct CopyAction {
    text: String,
    delay: Option<Delay>,
}

fn delay(node: &DesktopNode, surface: &Surface, dark: bool) -> Option<Delay> {
    let text = |key| style::text(node, &surface.utilities, key, dark);
    let ms = |key| style::int(node, &surface.utilities, key, dark).map(u64::from);
    Some(Delay {
        name: node.name()?.to_owned(),
        icon: text(KnownProp::ClipboardIconName)?.to_owned(),
        source: text(KnownProp::ClipboardConfirmationIcon)?.to_owned(),
        duration: Duration::from_millis(ms(KnownProp::ClipboardConfirmationMs)?),
        notification: text(KnownProp::ClipboardNotificationName)
            .zip(ms(KnownProp::ClipboardNotificationMs))
            .map(|(name, duration)| (name.to_owned(), Duration::from_millis(duration))),
    })
}
impl Feedback {
    pub(super) fn expire(&mut self, cx: &App) {
        if !self.active.is_empty() || !self.notices.is_empty() {
            self.notices
                .retain(|_, until| *until > cx.background_executor().now());
            let now = cx.background_executor().now();
            self.active.retain(|_, mark| mark.until > now);
        }
    }

    #[cfg(feature = "desktop-headless-tests")]
    pub(super) fn remaining(&self, cx: &App) -> BTreeMap<String, Duration> {
        let now = cx.background_executor().now();
        self.notices
            .iter()
            .map(|(name, until)| (name.clone(), until.saturating_duration_since(now)))
            .collect()
    }

    #[cfg(feature = "desktop-headless-tests")]
    pub(super) fn restore(&mut self, remaining: BTreeMap<String, Duration>, cx: &App) {
        let now = cx.background_executor().now();
        self.notices = remaining
            .into_iter()
            .filter_map(|(name, left)| Some((name, now.checked_add(left)?)))
            .collect();
    }

    pub(super) fn shown(&self, node: &DesktopNode) -> bool {
        !super::super::keyboard::has_class(node, "clipboard-notification")
            || node
                .name()
                .is_some_and(|key| self.notices.contains_key(key))
    }

    pub(super) fn source<'a>(&'a self, node: &'a DesktopNode) -> Option<&'a str> {
        node.name()
            .and_then(|name| self.active.values().find(|mark| mark.icon == name))
            .map_or_else(|| node.image_source(), |mark| Some(mark.source.as_str()))
    }

    #[cfg_attr(
        not(feature = "desktop-headless-tests"),
        expect(
            clippy::needless_bool,
            reason = "Headless tests increment request counter before returning true"
        )
    )]
    pub(super) fn allow(&mut self, action: Option<&CopyAction>, cx: &App) -> bool {
        let Some(action) = action else {
            return true;
        };
        if action
            .delay
            .as_ref()
            .and_then(|d| self.active.get(&d.name))
            .is_some_and(|mark| mark.until > cx.background_executor().now())
        {
            return false;
        }
        #[cfg(feature = "desktop-headless-tests")]
        {
            self.requests += 1;
        }
        true
    }
}

impl CopyAction {
    pub(super) fn from_event(
        surface: &Surface,
        event: &EventInput,
        window: &Window,
    ) -> Option<Self> {
        let text = surface.clipboard_value(event)?;
        let node = find_node_id(surface.view.root(), event.node_id)?;
        Some(Self {
            text,
            delay: delay(node, surface, surface.is_dark(window)),
        })
    }
    pub(super) fn accepted(
        self,
        surface: &mut Surface,
        window: &mut Window,
        cx: &mut Context<Surface>,
    ) {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(self.text));
        #[cfg(feature = "desktop-headless-tests")]
        {
            surface.clipboard.writes += 1;
        }
        let Some(d) = self.delay else {
            return;
        };
        let Some(until) = cx.background_executor().now().checked_add(d.duration) else {
            return;
        };
        surface.clipboard.active.insert(
            d.name,
            Mark {
                icon: d.icon,
                source: d.source,
                until,
            },
        );
        redraw_after(d.duration, window, cx);
        if let Some((name, duration)) = d.notification {
            if let Some(end) = cx.background_executor().now().checked_add(duration) {
                surface.clipboard.notices.insert(name, end);
                redraw_after(duration, window, cx);
            }
        }
    }
}
fn redraw_after(duration: Duration, window: &Window, cx: &Context<Surface>) {
    let timer = cx.background_executor().timer(duration);
    cx.spawn_in(window, async move |surface, cx| {
        timer.await;
        let _closed = surface.update_in(cx, |_, _, cx| cx.notify());
    })
    .detach();
}
