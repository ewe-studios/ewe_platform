//! Advance a named progress region while its original controls remain mounted.

use std::{collections::BTreeMap, sync::Arc, time::Duration};

use super::{tabs_focus::find_control, DesktopNode, Surface};
use crate::desktop::keyboard::has_class;

type Pending = BTreeMap<String, (Arc<()>, Duration)>;

pub(super) fn pending(surface: &Surface) -> Pending {
    fn collect(node: &DesktopNode, surface: &Surface, result: &mut Pending) {
        if let Some(delay) = node.classes().split_ascii_whitespace().find_map(|class| {
            class
                .strip_prefix("progress-interval-ms-")?
                .parse::<std::num::NonZeroU64>()
                .ok()
        }) {
            if let Some(name) = node.name() {
                if let Some(instance) = surface.view.region_instance(name) {
                    result.insert(
                        name.to_owned(),
                        (instance, Duration::from_millis(delay.get())),
                    );
                }
            }
        }
        for child in node.children() {
            collect(child, surface, result);
        }
    }
    let mut result = Pending::new();
    collect(surface.view.root(), surface, &mut result);
    result
}

// Each accepted step replaces its region. Unrelated updates must not start a second timer.
pub(super) fn schedule(
    surface: &Surface,
    previous: &Pending,
    window: &gpui::Window,
    cx: &gpui::Context<Surface>,
) {
    for (name, (instance, delay)) in pending(surface) {
        if previous
            .get(&name)
            .is_some_and(|(old, _)| Arc::ptr_eq(old, &instance))
        {
            continue;
        }
        let timer = cx.background_executor().timer(delay);
        cx.spawn_in(window, async move |surface, cx| {
            timer.await;
            let _closed_surface = surface.update_in(cx, |surface, window, cx| {
                if !surface.is_mounted()
                    || !surface
                        .view
                        .region_instance(&name)
                        .is_some_and(|current| Arc::ptr_eq(&instance, &current))
                {
                    return;
                }
                if surface.pending {
                    if !surface
                        .pending_progress
                        .iter()
                        .any(|(queued, prev)| queued == &name && Arc::ptr_eq(prev, &instance))
                    {
                        surface.pending_progress.push((name, instance));
                    }
                    return;
                }
                let Some((action, event)) = step_action(surface, &name) else {
                    return;
                };
                surface.activate(action, event, window, cx);
            });
        })
        .detach();
    }
}

pub(super) fn flush_deferred(
    surface: &mut Surface,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<Surface>,
) {
    while !surface.pending && !surface.pending_progress.is_empty() {
        let (name, instance) = surface.pending_progress.remove(0);
        if !surface.is_mounted()
            || !surface
                .view
                .region_instance(&name)
                .is_some_and(|current| Arc::ptr_eq(&instance, &current))
        {
            continue;
        }
        if let Some((action, event)) = step_action(surface, &name) {
            surface.activate(action, event, window, cx);
        }
    }
}

fn step_action(surface: &Surface, name: &str) -> Option<(String, crate::EventInput)> {
    find_control(surface.view.root(), name)
        .and_then(|region| {
            region
                .children()
                .iter()
                .find(|node| has_class(node, "progress-step"))
        })
        .and_then(DesktopNode::tap_action)
        .map(|(action, event)| (action.to_owned(), event))
}
