//! Send test actions to one owned desktop window.

use std::{cell::Cell, future::Future, pin::Pin};

use crate::EventInput;
use foundation_core::valtron::{Pipe, PipeReceiver, PipeSender};
use gpui::{
    AnyWindowHandle, AsyncApp, KeyDownEvent, Keystroke, Modifiers, PlatformInput, WindowHandle,
    WindowOptions,
};

use super::{ButtonFocusKey, DesktopError, DesktopNode, LaunchAssets, Surface, View};

pub(super) type Scenario =
    Box<dyn FnOnce(DesktopControl) -> Pin<Box<dyn Future<Output = Result<(), DesktopError>>>>>;

pub(super) async fn finish(
    run: Scenario,
    window: WindowHandle<View>,
    cx: &mut AsyncApp,
    opened: Result<(), DesktopError>,
    result: &Cell<Option<Result<(), DesktopError>>>,
) {
    let outcome = match opened {
        Ok(()) => {
            run(DesktopControl {
                window,
                cx: cx.clone(),
            })
            .await
        }
        error => error,
    };
    result.set(Some(outcome));
    cx.update(|cx| cx.quit());
}

/// Test input bound to the window opened by the current application.
pub struct DesktopControl {
    window: WindowHandle<View>,
    cx: AsyncApp,
}

/// Hold the reply to one action after the action finishes.
pub struct DesktopReplyHold {
    ready: PipeReceiver<()>,
    release: PipeSender<()>,
}

pub(super) struct ReplyGate {
    ready: PipeSender<()>,
    release: PipeReceiver<()>,
}

impl DesktopReplyHold {
    /// Wait for the selected action to produce its reply.
    ///
    /// # Errors
    ///
    /// The action failed or the window closed before the reply was ready.
    pub async fn wait_ready(&self) -> Result<(), DesktopError> {
        self.ready
            .receive()
            .await
            .ok_or_else(|| failure("The desktop action did not produce a held reply"))
    }

    /// Release the completed reply to the owned window.
    ///
    /// # Errors
    ///
    /// The action failed or the window closed before delivery.
    pub fn release(self) -> Result<(), DesktopError> {
        self.release
            .try_send(())
            .map_err(|_| failure("The desktop window no longer holds the reply"))
    }
}

impl ReplyGate {
    pub(super) async fn wait_for_release(self) {
        if self.ready.try_send(()).is_ok() {
            // Dropping the test handle releases the action when a test exits early.
            let _release = self.release.receive().await;
        }
    }
}

impl LaunchAssets {
    /// Set an in-process scenario. The host opens without requesting activation.
    ///
    /// The host exits when the scenario finishes.
    /// On macOS, it uses an accessory application with a nonactivating panel.
    #[must_use]
    pub fn with_test_scenario<F>(
        mut self,
        scenario: impl FnOnce(DesktopControl) -> F + 'static,
    ) -> Self
    where
        F: Future<Output = Result<(), DesktopError>> + 'static,
    {
        self.test_scenario = Some(Box::new(move |control| Box::pin(scenario(control))));
        self
    }

    pub(super) fn take_scenario(
        mut self,
        mut options: WindowOptions,
    ) -> (Self, WindowOptions, Option<Scenario>) {
        let scenario = self.test_scenario.take();
        if scenario.is_some() {
            options.focus = false;
            #[cfg(target_os = "macos")]
            {
                options.kind = gpui::WindowKind::PopUp;
            }
        }
        (self, options, scenario)
    }
}

impl DesktopControl {
    /// Focus the unique named control in this window.
    ///
    /// # Errors
    /// The control is absent, ambiguous, disabled, or the window is closed.
    pub fn focus(&mut self, name: &str) -> Result<(), DesktopError> {
        self.with_surface(|surface, window, cx| {
            let node = named(surface, name)?;
            let handle = focus_handle(surface, node)
                .ok_or_else(|| failure("The named control has no focus handle"))?;
            window.focus(handle, cx);
            Ok(())
        })
    }

    /// Check the current focus of the named control.
    ///
    /// # Errors
    /// The control is absent or the window is closed.
    pub fn is_focused(&mut self, name: &str) -> Result<bool, DesktopError> {
        self.with_surface(|surface, window, cx| {
            let node = named(surface, name)?;
            let focused = window.focused(cx);
            Ok(focus_handle(surface, node).is_some_and(|handle| Some(handle) == focused.as_ref()))
        })
    }

    /// Invoke a named button through the same handler used by the desktop element.
    ///
    /// # Errors
    /// The control is absent, disabled, ambiguous, or the action is still busy.
    pub fn invoke(&mut self, name: &str) -> Result<(), DesktopError> {
        if self.try_invoke(name)? {
            Ok(())
        } else {
            Err(failure("The desktop action is unavailable"))
        }
    }

    /// Invoke a named tap action when the owned surface can accept the request.
    ///
    /// A local reload stays available while a remote action waits for a reply.
    ///
    /// # Errors
    /// The surface has no action registry or the named control cannot receive a tap.
    pub fn try_invoke(&mut self, name: &str) -> Result<bool, DesktopError> {
        self.with_surface(|surface, window, cx| {
            if surface.pending && !is_reload(surface, name) {
                return Ok(false);
            }
            let (reference, event) = named_tap(surface, name)?;
            surface.activate(reference, event, window, cx);
            Ok(true)
        })
    }

    /// Start a named tap action and hold its successful reply.
    ///
    /// Returns none if the surface is waiting for another reply. The hold
    /// and action start share one update, so another action cannot take the hold.
    ///
    /// # Errors
    /// The window cannot accept the named action or already holds a reply.
    pub fn try_invoke_held(
        &mut self,
        name: &str,
    ) -> Result<Option<DesktopReplyHold>, DesktopError> {
        self.with_surface(|surface, window, cx| {
            if surface.pending {
                return Ok(None);
            }
            let (reference, event) = named_tap(surface, name)?;
            if is_reload(surface, name) {
                return Err(failure("A local reload has no remote action reply"));
            }
            let held = arm_reply_hold(surface)?;
            surface.activate(reference, event, window, cx);
            Ok(Some(held))
        })
    }

    /// Read the action input of a unique mounted button without invoking it.
    ///
    /// # Errors
    ///
    /// The window is closed or the named button has no action input.
    pub fn action_input(&mut self, name: &str) -> Result<EventInput, DesktopError> {
        self.with_surface(|surface, _, _| {
            named(surface, name)?
                .tap_action()
                .map(|(_, event)| event)
                .ok_or_else(|| failure("The named control has no tap action"))
        })
    }

    /// List the mounted named tap actions in a visible subtree.
    ///
    /// # Errors
    /// The parent is absent, ambiguous, or the owned window is closed.
    pub fn named_actions(&mut self, parent: &str) -> Result<Vec<String>, DesktopError> {
        self.with_surface(|surface, _, _| {
            let mut names = Vec::new();
            let mut pending = vec![named(surface, parent)?];
            while let Some(node) = pending.pop() {
                if node.is_hidden() {
                    continue;
                }
                if let Some(name) = node.name().filter(|_| node.tap_action().is_some()) {
                    names.push(name.to_owned());
                }
                pending.extend(node.children().iter().rev());
            }
            Ok(names)
        })
    }

    /// Hold the next successful action reply before it changes this window.
    ///
    /// A held reply keeps the ordinary action controls busy.
    ///
    /// # Errors
    ///
    /// The window is closed or it already has a pending action or reply hold.
    pub fn hold_next_reply(&mut self) -> Result<DesktopReplyHold, DesktopError> {
        self.with_surface(|surface, _, _| {
            if surface.pending {
                return Err(failure(
                    "The desktop window already has an action or reply hold",
                ));
            }
            arm_reply_hold(surface)
        })
    }

    /// Send a vertical pointer wheel step inside the named scroll viewport.
    ///
    /// # Errors
    /// The control has no painted scroll viewport or the owned window closed.
    pub fn wheel(&mut self, name: &str, delta_y: f32) -> Result<(), DesktopError> {
        let position = self.with_surface(|surface, _, _| {
            let handle = surface
                .scroll_handles
                .get(&super::viewport::ScrollKey::in_tree(
                    surface.view.root(),
                    named(surface, name)?,
                ))
                .ok_or_else(|| failure("The control has no scroll handle"))?;
            let bounds = handle.bounds();
            if bounds.size.height <= gpui::px(0.0) {
                return Err(failure("The scroll viewport has no painted height"));
            }
            Ok(bounds.center())
        })?;
        // Wheel handlers can update the same surface. Release its borrow before dispatch.
        AnyWindowHandle::from(self.window)
            .update(&mut self.cx, |_, window, cx| {
                window.dispatch_event(
                    PlatformInput::Scroll(gpui::ScrollEvent {
                        position,
                        delta: gpui::ScrollDelta::Pixels(gpui::point(
                            gpui::px(0.0),
                            gpui::px(delta_y),
                        )),
                        ..Default::default()
                    }),
                    cx,
                );
            })
            .map_err(|error| failure(error.to_string()))
    }

    /// Read the current and maximum vertical travel of the named scroll viewport.
    ///
    /// # Errors
    /// The control has no scroll handle or the owned window closed.
    pub fn scroll_travel(&mut self, name: &str) -> Result<(f32, f32), DesktopError> {
        self.with_surface(|surface, _, _| {
            let handle = surface
                .scroll_handles
                .get(&super::viewport::ScrollKey::in_tree(
                    surface.view.root(),
                    named(surface, name)?,
                ))
                .ok_or_else(|| failure("The control has no scroll handle"))?;
            Ok(((-handle.offset().y).into(), handle.max_offset().y.into()))
        })
    }

    /// Read the painted height of the named scroll viewport, in points.
    ///
    /// # Errors
    /// The viewport is absent, ambiguous, or the owned window is closed.
    pub fn scroll_height(&mut self, name: &str) -> Result<f32, DesktopError> {
        self.with_surface(|surface, _, _| {
            let handle = surface
                .scroll_handles
                .get(&super::viewport::ScrollKey::in_tree(
                    surface.view.root(),
                    named(surface, name)?,
                ))
                .ok_or_else(|| failure("The control has no scroll handle"))?;
            Ok(handle.bounds().size.height.into())
        })
    }

    /// Read the active appearance of the owned window.
    ///
    /// # Errors
    /// The owned window is closed.
    pub fn is_dark(&mut self) -> Result<bool, DesktopError> {
        self.with_surface(|surface, window, _| Ok(surface.is_dark(window)))
    }

    /// Send Enter to the current focus through the window event handler.
    ///
    /// # Errors
    /// The desktop window is closed or the focused control did not handle Enter.
    pub fn enter(&mut self) -> Result<(), DesktopError> {
        if !self.dispatch_key("enter", None)? {
            return Err(failure("The focused control did not handle Enter"));
        }
        Ok(())
    }

    /// Send each character to the focused control in this window.
    ///
    /// # Errors
    /// The desktop window closed before the input was delivered.
    pub fn type_text(&mut self, text: &str) -> Result<(), DesktopError> {
        for character in text.chars() {
            let key = character.to_string();
            let name = if character == ' ' { "space" } else { &key };
            self.dispatch_key(name, Some(key.clone()))?;
        }
        Ok(())
    }

    /// Send Backspace to the current focus in this window.
    ///
    /// # Errors
    /// The desktop window closed before the input was delivered.
    pub fn backspace(&mut self) -> Result<(), DesktopError> {
        self.dispatch_key("backspace", None).map(|_| ())
    }

    fn dispatch_key(&mut self, key: &str, key_char: Option<String>) -> Result<bool, DesktopError> {
        AnyWindowHandle::from(self.window)
            .update(&mut self.cx, |_, window, cx| {
                let result = window.dispatch_event(
                    PlatformInput::KeyDown(KeyDownEvent {
                        keystroke: Keystroke {
                            key: key.into(),
                            key_char,
                            modifiers: Modifiers::default(),
                        },
                        is_held: false,
                        prefer_character_input: false,
                    }),
                    cx,
                );
                !result.propagate
            })
            .map_err(|error| failure(error.to_string()))
    }

    /// Read whether an action awaits its reply.
    ///
    /// # Errors
    /// The window is closed or the previous action failed.
    pub fn pending(&mut self) -> Result<bool, DesktopError> {
        self.with_surface(|surface, _, _| {
            if let Some(error) = &surface.error {
                return Err(failure(error.clone()));
            }
            Ok(surface.pending)
        })
    }

    /// Read the current text on a unique named element.
    ///
    /// # Errors
    /// The control does not have text or the window is closed.
    pub fn text(&mut self, name: &str) -> Result<String, DesktopError> {
        self.with_surface(|surface, _, _| {
            named(surface, name)?
                .text()
                .map(str::to_owned)
                .ok_or_else(|| failure("The named element has no text"))
        })
    }

    /// Request a new catalog from the current live server.
    ///
    /// # Errors
    /// The window has no active live subscription.
    pub fn reload_catalog(&mut self) -> Result<(), DesktopError> {
        self.with_surface(|surface, _, _| {
            surface
                .live
                .as_ref()
                .ok_or_else(|| failure("No live subscription"))?
                .reload()
        })
    }

    /// Read the public destination from the mounted reload button.
    ///
    /// # Errors
    /// The window has no active live subscription or no valid destination.
    pub fn live_route(&mut self) -> Result<String, DesktopError> {
        self.with_surface(|surface, _, _| {
            let handle = surface
                .live
                .as_ref()
                .ok_or_else(|| failure("No live subscription"))?;
            super::LiveDesktopRoute::current(surface.view.root(), &handle.button)
                .map(|route| route.as_str().to_owned())
                .ok_or_else(|| failure("No public route on the reload button"))
        })
    }

    /// Read the current live generation. The first catalog is generation one.
    ///
    /// # Errors
    /// The window has no active live subscription.
    pub fn live_generation(&mut self) -> Result<u64, DesktopError> {
        self.with_surface(|surface, _, _| {
            surface
                .live
                .as_ref()
                .map(|handle| handle.generation)
                .ok_or_else(|| failure("No live subscription"))
        })
    }

    fn with_surface<T>(
        &mut self,
        use_surface: impl FnOnce(
            &mut Surface,
            &mut gpui::Window,
            &mut gpui::Context<Surface>,
        ) -> Result<T, DesktopError>,
    ) -> Result<T, DesktopError> {
        self.window
            .update(&mut self.cx, |view, window, cx| {
                let content = view
                    .content
                    .as_ref()
                    .ok_or_else(|| failure("The window has no content"))?;
                content.update(cx, |surface, cx| use_surface(surface, window, cx))
            })
            .map_err(|error| failure(error.to_string()))?
    }
}

fn focus_handle<'a>(surface: &'a Surface, node: &DesktopNode) -> Option<&'a gpui::FocusHandle> {
    if !node.is_enabled() {
        return None;
    }
    surface
        .button_focus
        .get(&ButtonFocusKey::from(node))
        .or_else(|| surface.focus.get(&node.id()))
}

fn is_reload(surface: &Surface, name: &str) -> bool {
    surface
        .live
        .as_ref()
        .is_some_and(|live| live.button == name)
}

fn named_tap(surface: &Surface, name: &str) -> Result<(String, EventInput), DesktopError> {
    if surface.core.is_none() {
        return Err(failure("The desktop surface has no action registry"));
    }
    let (reference, event) = named(surface, name)?
        .tap_action()
        .ok_or_else(|| failure("The named control has no tap action"))?;
    if (!surface.is_mounted() && !is_reload(surface, name))
        || !surface.modal_focus.allows(event.node_id)
    {
        return Err(failure(
            "The named tap action is outside the active surface",
        ));
    }
    Ok((reference.to_owned(), event))
}

pub(super) fn arm_reply_hold(surface: &mut Surface) -> Result<DesktopReplyHold, DesktopError> {
    if surface.reply_gate.is_some() {
        return Err(failure(
            "The desktop window already has an action or reply hold",
        ));
    }
    let (ready_send, ready) = Pipe::with_depth(1);
    let (release, release_receive) = Pipe::with_depth(1);
    surface.reply_gate = Some(ReplyGate {
        ready: ready_send,
        release: release_receive,
    });
    Ok(DesktopReplyHold { ready, release })
}

fn named<'a>(surface: &'a Surface, name: &str) -> Result<&'a DesktopNode, DesktopError> {
    fn find<'a>(
        node: &'a DesktopNode,
        name: &str,
        found: &mut Option<&'a DesktopNode>,
    ) -> Result<(), DesktopError> {
        if node.is_hidden() {
            return Ok(());
        }
        if node.name() == Some(name) && found.replace(node).is_some() {
            return Err(failure(format!("Ambiguous desktop element: {name}")));
        }
        for child in node.children() {
            find(child, name, found)?;
        }
        Ok(())
    }

    let mut found = None;
    find(surface.view.root(), name, &mut found)?;
    found.ok_or_else(|| failure(format!("Missing desktop element: {name}")))
}

fn failure(detail: impl Into<String>) -> DesktopError {
    DesktopError::Window {
        detail: detail.into(),
    }
}
