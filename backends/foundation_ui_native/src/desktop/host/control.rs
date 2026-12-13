//! Send test actions to one owned desktop window.

use std::{cell::Cell, future::Future, pin::Pin};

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
    /// Focus the unique named button in this window.
    ///
    /// # Errors
    /// The control is absent, ambiguous, disabled, or the window is closed.
    pub fn focus(&mut self, name: &str) -> Result<(), DesktopError> {
        self.with_surface(|surface, window, cx| {
            let handle = surface
                .button_focus
                .get(&ButtonFocusKey::from(named(surface, name)?))
                .ok_or_else(|| failure("The named control has no focus handle"))?;
            window.focus(handle, cx);
            Ok(())
        })
    }

    /// Check the current focus of the named button.
    ///
    /// # Errors
    /// The control is absent or the window is closed.
    pub fn is_focused(&mut self, name: &str) -> Result<bool, DesktopError> {
        self.with_surface(|surface, window, cx| {
            let key = ButtonFocusKey::from(named(surface, name)?);
            Ok(
                surface.button_focus.get(&key) == window.focused(cx).as_ref()
                    && surface.button_focus.contains_key(&key),
            )
        })
    }

    /// Invoke a named button through the same handler used by the desktop element.
    ///
    /// # Errors
    /// The control is absent, disabled, ambiguous, or the action is still busy.
    pub fn invoke(&mut self, name: &str) -> Result<(), DesktopError> {
        self.with_surface(|surface, window, cx| {
            if surface.pending || surface.core.is_none() {
                return Err(failure("The desktop action is unavailable"));
            }
            let (reference, event) = named(surface, name)?
                .tap_action()
                .ok_or_else(|| failure("The named control has no tap action"))?;
            surface.activate(reference.to_owned(), event, window, cx);
            Ok(())
        })
    }

    /// Send Enter to the current focus through the window event handler.
    ///
    /// # Errors
    /// The desktop window is closed or the focused control did not handle Enter.
    pub fn enter(&mut self) -> Result<(), DesktopError> {
        AnyWindowHandle::from(self.window)
            .update(&mut self.cx, |_, window, cx| {
                let result = window.dispatch_event(
                    PlatformInput::KeyDown(KeyDownEvent {
                        keystroke: Keystroke {
                            key: "enter".into(),
                            key_char: None,
                            modifiers: Modifiers::default(),
                        },
                        is_held: false,
                        prefer_character_input: false,
                    }),
                    cx,
                );
                if result.propagate {
                    return Err(failure("The focused control did not handle Enter"));
                }
                Ok(())
            })
            .map_err(|error| failure(error.to_string()))?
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
