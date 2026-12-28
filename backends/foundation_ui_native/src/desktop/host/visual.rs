//! Render a desktop surface off screen with Metal and save Portable Network Graphics (PNG) images.

use std::{num::NonZeroUsize, path::Path, rc::Rc, sync::Arc, time::Duration};

use gpui::{
    AnyElement, AppContext as _, Bounds, Context, Entity, InteractiveElement, IntoElement,
    Keystroke, Modifiers, MouseButton, ParentElement, Pixels, Point, Render, ScrollDelta,
    ScrollEvent, Size, Styled, VisualTestAppContext, Window, WindowAppearance, WindowHandle, div,
    point, px, size,
};
use image::RgbaImage;
use objc2::MainThreadMarker;

use super::{
    DesktopError, DesktopNode, DesktopUpdate, DesktopView, Exports, ExternalLinks, FocusNext,
    FocusPrevious, GeneratedTheme, ImagePathLookup, LaunchAssets, NativeCore, NativeMenuCommand,
    Surface, bind_focus_keys, carousel_track, find_node_id, headless::visible, route_history,
};
use crate::inspect::{VisualCropRect, visual::save_rgba_png};
use foundation_theme::compiled::CompiledNativeTheme;

/// Appearance mode for off-screen visual rendering.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum VisualAppearance {
    /// Follow the host operating system appearance.
    #[default]
    System,
    /// Force the light appearance.
    Light,
    /// Force the dark appearance.
    Dark,
}

impl VisualAppearance {
    const fn forced_dark(self) -> Option<bool> {
        match self {
            Self::System => None,
            Self::Light => Some(false),
            Self::Dark => Some(true),
        }
    }

    const fn window_appearance(self) -> Option<WindowAppearance> {
        match self {
            Self::System => None,
            Self::Light => Some(WindowAppearance::Light),
            Self::Dark => Some(WindowAppearance::Dark),
        }
    }
}

/// Configuration for mounting a desktop view in [`VisualDesktop`].
pub struct VisualDesktopOptions {
    viewport: Size<Pixels>,
    utilities: CompiledNativeTheme,
    appearance: VisualAppearance,
    image_paths: Option<ImagePathLookup>,
    external_links: ExternalLinks,
    exports: Exports,
    carousel: carousel_track::Settings,
    reduce_motion: bool,
    route_history_capacity: NonZeroUsize,
    asset_source: Option<Arc<dyn gpui::AssetSource>>,
}

impl VisualDesktopOptions {
    /// Create visual host options with a viewport size in logical points.
    #[must_use]
    pub fn new(viewport: Size<Pixels>) -> Self {
        Self {
            viewport,
            utilities: CompiledNativeTheme::empty(),
            appearance: VisualAppearance::System,
            image_paths: None,
            external_links: ExternalLinks::new(),
            exports: Exports::new(),
            carousel: carousel_track::Settings::default(),
            reduce_motion: false,
            route_history_capacity: route_history::DEFAULT_CAPACITY,
            asset_source: None,
        }
    }

    /// Create visual host options from explicit logical point dimensions.
    #[must_use]
    pub fn from_dimensions(width: f32, height: f32) -> Self {
        Self::new(size(px(width), px(height)))
    }

    /// Apply a compiled theme manifest to the rendered surface.
    #[must_use]
    pub fn with_theme(mut self, theme: &GeneratedTheme) -> Self {
        self.utilities = theme.compiled_native_theme();
        self
    }

    /// Select the initial light, dark, or system appearance.
    #[must_use]
    pub const fn with_appearance(mut self, appearance: VisualAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// Copy image lookup, carousel, link, export, and motion policies from launch assets.
    #[must_use]
    pub fn with_launch(mut self, launch: &LaunchAssets, local: bool) -> Self {
        self.image_paths = launch.image_paths_for(local);
        self.external_links.clone_from(&launch.external_links);
        self.exports.clone_from(&launch.exports);
        self.carousel = launch.carousel;
        self.reduce_motion = launch.reduce_motion;
        self.route_history_capacity = launch.route_history_capacity;
        self
    }

    /// Register a lookup function that resolves image resource keys to local file paths.
    #[must_use]
    pub fn with_image_paths(
        mut self,
        lookup: impl Fn(&str) -> Option<Arc<Path>> + 'static,
    ) -> Self {
        self.image_paths = Some(Rc::new(lookup));
        self
    }

    /// Supply a custom GPUI asset source for icons and bundled assets.
    #[must_use]
    pub fn with_asset_source(mut self, source: Arc<dyn gpui::AssetSource>) -> Self {
        self.asset_source = Some(source);
        self
    }

    /// Set the reduced-motion preference on the visual application context.
    #[must_use]
    pub const fn with_reduced_motion(mut self, reduced: bool) -> Self {
        self.reduce_motion = reduced;
        self
    }

    /// Set how many inactive named views retain focus and scroll positions.
    #[must_use]
    pub const fn with_route_history_capacity(mut self, capacity: NonZeroUsize) -> Self {
        self.route_history_capacity = capacity;
        self
    }
}

struct VisualRoot {
    surface: Entity<Surface>,
    focus: gpui::FocusHandle,
}

impl Render for VisualRoot {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("foundation-desktop-window")
            .track_focus(&self.focus)
            .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
            .on_action(|_: &FocusPrevious, window, cx| window.focus_prev(cx))
            .on_action(
                cx.listener(|view, command: &NativeMenuCommand, window, cx| {
                    view.surface.update(cx, |surface, cx| {
                        surface.native_menu_command(command, window, cx);
                    });
                }),
            )
            .relative()
            .size_full()
            .bg(gpui::white())
            .text_color(gpui::black())
            .child(self.surface.clone())
    }
}

/// Off-screen GPUI Metal renderer for desktop view screenshots on macOS.
///
/// Construct and drive this host on the macOS main thread. Test binaries that use
/// this type must set `harness = false` so `main` executes on the main thread.
pub struct VisualDesktop {
    platform: Rc<dyn gpui::Platform>,
    context: VisualTestAppContext,
    window: WindowHandle<VisualRoot>,
    surface: Entity<Surface>,
}

impl VisualDesktop {
    /// Mount a desktop view in an off-screen Metal window with default options.
    ///
    /// # Errors
    /// Returns an error when not on the macOS main thread or when the window fails to open.
    pub fn open(view: DesktopView, viewport: Size<Pixels>) -> Result<Self, DesktopError> {
        Self::open_with_options(view, None, VisualDesktopOptions::new(viewport))
    }

    /// Mount a desktop view with an optional action core in an off-screen Metal window.
    ///
    /// # Errors
    /// Returns an error when not on the macOS main thread or when the window fails to open.
    pub fn open_with_core(
        view: DesktopView,
        core: Option<Arc<NativeCore>>,
        viewport: Size<Pixels>,
    ) -> Result<Self, DesktopError> {
        Self::open_with_options(view, core, VisualDesktopOptions::new(viewport))
    }

    /// Mount a desktop view with a compiled theme in an off-screen Metal window.
    ///
    /// # Errors
    /// Returns an error when not on the macOS main thread or when the window fails to open.
    pub fn open_with_theme(
        view: DesktopView,
        core: Option<Arc<NativeCore>>,
        viewport: Size<Pixels>,
        theme: GeneratedTheme,
    ) -> Result<Self, DesktopError> {
        let options = VisualDesktopOptions::new(viewport).with_theme(&theme);
        drop(theme);
        Self::open_with_options(view, core, options)
    }

    /// Mount a desktop view with the theme and launch policies used by the live host.
    ///
    /// # Errors
    /// Returns an error when not on the macOS main thread or when the window fails to open.
    pub fn open_with_launch(
        view: DesktopView,
        core: Option<Arc<NativeCore>>,
        viewport: Size<Pixels>,
        theme: GeneratedTheme,
        launch: &LaunchAssets,
        local: bool,
    ) -> Result<Self, DesktopError> {
        let options = VisualDesktopOptions::new(viewport)
            .with_theme(&theme)
            .with_launch(launch, local);
        drop(theme);
        Self::open_with_options(view, core, options)
    }

    /// Mount a desktop view in an off-screen Metal window with full visual options.
    ///
    /// # Errors
    /// Returns an error when not on the macOS main thread or when the window fails to open.
    pub fn open_with_options(
        view: DesktopView,
        core: Option<Arc<NativeCore>>,
        options: VisualDesktopOptions,
    ) -> Result<Self, DesktopError> {
        if MainThreadMarker::new().is_none() {
            return Err(window_error(
                "VisualDesktop must run on the macOS main thread (use harness = false in tests)",
            ));
        }

        let platform = gpui_platform::current_platform(true);
        platform.set_window_appearance(options.appearance.window_appearance());

        let mut context = match options.asset_source {
            Some(source) => VisualTestAppContext::with_asset_source(Rc::clone(&platform), source),
            None => VisualTestAppContext::new(Rc::clone(&platform)),
        };
        context.update(bind_focus_keys);
        if options.reduce_motion {
            context.update(|cx| cx.set_reduce_motion(true));
        }

        let utilities = options.utilities;
        let mut mounted_surface = None;
        let window = context
            .open_offscreen_window(options.viewport, |window, cx| {
                let surface = cx.new(|_| {
                    let mut surface =
                        Surface::new(view, core, utilities, options.route_history_capacity);
                    surface.image_paths = options.image_paths;
                    surface.external_links = options.external_links;
                    surface.exports = options.exports;
                    surface.carousel_tracks.settings = options.carousel;
                    surface.forced_dark = options.appearance.forced_dark();
                    surface
                });
                mounted_surface = Some(surface.clone());
                cx.new(|cx| {
                    let focus = cx.focus_handle();
                    window.focus(&focus, cx);
                    VisualRoot { surface, focus }
                })
            })
            .map_err(|error| window_error(error.to_string()))?;

        let surface = mounted_surface.ok_or_else(|| window_error("Missing mounted surface"))?;
        let mut host = Self {
            platform,
            context,
            window,
            surface,
        };
        host.redraw()?;
        Ok(host)
    }

    /// Set the appearance (`System`, `Light`, or `Dark`) and draw a fresh frame.
    ///
    /// # Errors
    /// Returns an error if the off-screen window is closed.
    pub fn set_appearance(&mut self, appearance: VisualAppearance) -> Result<(), DesktopError> {
        self.platform
            .set_window_appearance(appearance.window_appearance());
        let forced_dark = appearance.forced_dark();
        let surface = self.surface.clone();
        self.context
            .update_window(self.window.into(), |_, _, cx| {
                surface.update(cx, |surface, cx| {
                    surface.forced_dark = forced_dark;
                    cx.notify();
                });
            })
            .map_err(|error| window_error(error.to_string()))?;
        self.redraw()
    }

    /// Return whether the mounted surface renders in dark appearance.
    ///
    /// # Errors
    /// Returns an error if the off-screen window is closed.
    pub fn is_dark(&mut self) -> Result<bool, DesktopError> {
        let surface = self.surface.clone();
        self.context
            .update_window(self.window.into(), |_, window, cx| {
                surface.read(cx).is_dark(window)
            })
            .map_err(|error| window_error(error.to_string()))
    }

    /// Resize the off-screen window in logical points and draw a fresh frame.
    ///
    /// # Errors
    /// Returns an error if the off-screen window cannot reopen at the new size.
    pub fn resize(&mut self, viewport: Size<Pixels>) -> Result<(), DesktopError> {
        // `MacWindow::resize` dispatches `setContentSize:` through AppKit's main queue,
        // which does not drain without an active Cocoa run loop. Reopen the off-screen
        // window around the existing surface so the Metal layer matches `viewport` at once.
        let _closed = self
            .context
            .update_window(self.window.into(), |_, window, _| {
                window.remove_window();
            });
        self.context.run_until_parked();

        let surface = self.surface.clone();
        self.window = self
            .context
            .open_offscreen_window(viewport, |window, cx| {
                cx.new(|cx| {
                    let focus = cx.focus_handle();
                    window.focus(&focus, cx);
                    VisualRoot { surface, focus }
                })
            })
            .map_err(|error| window_error(error.to_string()))?;
        self.redraw()
    }

    /// Return the display scale factor of the off-screen window.
    ///
    /// # Errors
    /// Returns an error if the off-screen window is closed.
    pub fn scale_factor(&mut self) -> Result<f32, DesktopError> {
        self.context
            .update_window(self.window.into(), |_, window, _| window.scale_factor())
            .map_err(|error| window_error(error.to_string()))
    }

    /// Update the reduced-motion preference on the visual application context.
    pub fn set_reduce_motion(&mut self, reduce_motion: bool) {
        self.context
            .update(|cx| cx.set_reduce_motion(reduce_motion));
    }

    /// Drain pending tasks and draw the current frame into the window scene.
    ///
    /// # Errors
    /// Returns an error if the off-screen window is closed.
    pub fn redraw(&mut self) -> Result<(), DesktopError> {
        self.context.run_until_parked();
        self.context
            .update_window(self.window.into(), |_, window, cx| {
                window.draw(cx).clear(cx);
            })
            .map_err(|error| window_error(error.to_string()))?;
        self.context.run_until_parked();
        Ok(())
    }

    /// Advance the simulated clock and draw the next animation frame.
    ///
    /// # Errors
    /// Returns an error if the off-screen window is closed.
    pub fn advance_animation(&mut self, elapsed: Duration) -> Result<(), DesktopError> {
        self.context.advance_clock(elapsed);
        self.redraw()
    }

    /// Dispatch a GPUI action to the off-screen window and settle the frame.
    ///
    /// # Errors
    /// Returns an error if the off-screen window is closed.
    pub fn dispatch_action(&mut self, action: Box<dyn gpui::Action>) -> Result<(), DesktopError> {
        self.context
            .update_window(self.window.into(), |_, window, cx| {
                window.dispatch_action(action, cx);
            })
            .map_err(|error| window_error(error.to_string()))?;
        self.redraw()
    }

    /// Invoke the tap action on a visible named element and settle the frame.
    ///
    /// # Errors
    /// Returns an error if the off-screen window is closed.
    pub fn invoke_named(&mut self, name: &str) -> Result<bool, DesktopError> {
        let surface = self.surface.clone();
        let invoked = self
            .context
            .update_window(self.window.into(), |_, window, cx| {
                surface.update(cx, |surface, cx| {
                    let Some((reference, event)) = visible(surface, name)
                        .and_then(DesktopNode::tap_action)
                        .map(|(reference, event)| (reference.to_owned(), event))
                    else {
                        return false;
                    };
                    surface.activate(reference, event, window, cx);
                    true
                })
            })
            .map_err(|error| window_error(error.to_string()))?;
        self.redraw()?;
        Ok(invoked)
    }

    /// Focus an enabled visible named control in the off-screen window.
    ///
    /// # Errors
    /// Returns an error if the off-screen window is closed.
    pub fn focus_named(&mut self, name: &str) -> Result<bool, DesktopError> {
        let surface = self.surface.clone();
        let focused = self
            .context
            .update_window(self.window.into(), |_, window, cx| {
                surface.update(cx, |surface, cx| {
                    let Some(id) = visible(surface, name)
                        .filter(|node| node.is_enabled())
                        .map(DesktopNode::id)
                    else {
                        return false;
                    };
                    surface.focus_node(id, window, cx);
                    surface.focused_node(window) == Some(id)
                })
            })
            .map_err(|error| window_error(error.to_string()))?;
        self.redraw()?;
        Ok(focused)
    }

    /// Simulate one or more space-separated keystrokes on the off-screen window.
    ///
    /// # Errors
    /// Returns an error if any keystroke is invalid or if redrawing fails.
    pub fn press_key(&mut self, keystrokes: &str) -> Result<(), DesktopError> {
        let os = self.context.read(|cx| cx.platform_info().os);
        for token in keystrokes.split_whitespace() {
            let keystroke = Keystroke::parse_with_os(token, os)
                .map_err(|error| window_error(format!("Invalid keystroke {token}: {error}")))?;
            self.context
                .dispatch_keystroke(self.window.into(), keystroke);
        }
        self.redraw()
    }

    /// Simulate a left pointer click at a logical point in the window.
    ///
    /// # Errors
    /// Returns an error if redrawing fails.
    pub fn pointer_click(&mut self, position: Point<Pixels>) -> Result<(), DesktopError> {
        self.context
            .simulate_click(self.window.into(), position, Modifiers::default());
        self.redraw()
    }

    /// Simulate a left pointer press without releasing.
    ///
    /// # Errors
    /// Returns an error if redrawing fails.
    pub fn pointer_press(&mut self, position: Point<Pixels>) -> Result<(), DesktopError> {
        self.context.simulate_mouse_down(
            self.window.into(),
            position,
            MouseButton::Left,
            Modifiers::default(),
        );
        self.redraw()
    }

    /// Simulate releasing the left pointer button.
    ///
    /// # Errors
    /// Returns an error if redrawing fails.
    pub fn pointer_release(&mut self, position: Point<Pixels>) -> Result<(), DesktopError> {
        self.context.simulate_mouse_up(
            self.window.into(),
            position,
            MouseButton::Left,
            Modifiers::default(),
        );
        self.redraw()
    }

    /// Set the vertical scroll offset of a named viewport and draw the updated frame.
    ///
    /// # Errors
    /// Returns an error if the named viewport or its scroll handle is missing, or if redrawing fails.
    pub fn scroll_to_offset(&mut self, name: &str, offset: Pixels) -> Result<(), DesktopError> {
        let surface = self.surface.clone();
        self.context
            .update_window(self.window.into(), |_, _, cx| {
                surface.update(cx, |surface, cx| {
                    let node = visible(surface, name)
                        .ok_or_else(|| window_error(format!("Missing named viewport: {name}")))?;
                    let handle = surface
                        .scroll_handles
                        .get(&super::viewport::ScrollKey::in_tree(
                            surface.view.root(),
                            node,
                        ))
                        .ok_or_else(|| {
                            window_error(format!("Viewport has no mounted scroll handle: {name}"))
                        })?;
                    handle.set_offset(point(px(0.0), offset));
                    cx.notify();
                    Ok::<(), DesktopError>(())
                })
            })
            .map_err(|error| window_error(error.to_string()))??;
        self.redraw()
    }

    /// Dispatch a wheel scroll delta at a point in the off-screen window.
    ///
    /// # Errors
    /// Returns an error if redrawing fails.
    pub fn scroll_by(
        &mut self,
        position: Point<Pixels>,
        delta: Point<Pixels>,
    ) -> Result<(), DesktopError> {
        self.context.simulate_event(
            self.window.into(),
            ScrollEvent {
                position,
                delta: ScrollDelta::Pixels(delta),
                ..Default::default()
            },
        );
        self.redraw()
    }

    /// Read the vertical scroll offset of a named viewport.
    #[must_use]
    pub fn vertical_scroll_offset(&self, name: &str) -> Option<Pixels> {
        self.context.read(|cx| {
            let surface = self.surface.read(cx);
            let region = visible(surface, name)?;
            surface
                .scroll_handles
                .get(&super::viewport::ScrollKey::in_tree(
                    surface.view.root(),
                    region,
                ))
                .map(|handle| handle.offset().y)
        })
    }

    /// Apply a verified update frame to the mounted surface and draw the next frame.
    ///
    /// # Errors
    /// Returns an error if the update frame is invalid or if the window is closed.
    pub fn apply_frame(
        &mut self,
        frame: &foundation_ui_wire::OwnedFrame,
        limits: &foundation_ui_wire::WireLimits,
    ) -> Result<(), DesktopError> {
        let update = DesktopUpdate::from_frame(frame, limits)?;
        let surface = self.surface.clone();
        self.context
            .update_window(self.window.into(), |_, window, cx| {
                surface.update(cx, |surface, cx| {
                    surface.apply_update(update, None, window, cx)?;
                    cx.notify();
                    Ok::<(), DesktopError>(())
                })
            })
            .map_err(|error| window_error(error.to_string()))??;
        self.redraw()?;
        self.redraw()
    }

    /// Return the measured bounds of a named element in the latest drawn frame.
    #[must_use]
    pub fn named_bounds(&self, name: &str) -> Option<Bounds<Pixels>> {
        self.context.read(|cx| {
            self.surface
                .read(cx)
                .measured_bounds
                .borrow()
                .get(name)
                .copied()
        })
    }

    /// Return the device-pixel crop rectangle of a named element, if present.
    ///
    /// # Errors
    /// Returns an error if reading the window scale factor fails.
    pub fn named_crop_rect(&mut self, name: &str) -> Result<Option<VisualCropRect>, DesktopError> {
        let Some(bounds) = self.named_bounds(name) else {
            return Ok(None);
        };
        let scale = self.scale_factor()?;
        Ok(VisualCropRect::from_logical(
            f64::from(f32::from(bounds.origin.x)),
            f64::from(f32::from(bounds.origin.y)),
            f64::from(f32::from(bounds.size.width)),
            f64::from(f32::from(bounds.size.height)),
            scale,
        ))
    }

    /// Return the visible text of a named element.
    #[must_use]
    pub fn named_text(&self, name: &str) -> Option<String> {
        self.context.read(|cx| {
            let surface = self.surface.read(cx);
            let node = visible(surface, name)?;
            if crate::desktop::keyboard::has_class(node, "label-highlighted") {
                return Some(super::rich_label::runs(node, false).0);
            }
            surface.display_text(node).map(str::to_owned)
        })
    }

    /// Return the active surface error, if an action or stream failed.
    #[must_use]
    pub fn surface_error(&self) -> Option<String> {
        self.context.read(|cx| self.surface.read(cx).error.clone())
    }

    /// Access the mounted surface for custom element inspection when needed.
    #[must_use]
    pub fn has_node(&self, id: u32) -> bool {
        self.context
            .read(|cx| find_node_id(self.surface.read(cx).view.root(), id).is_some())
    }

    /// Render the off-screen window scene via Metal and return the Red Green Blue Alpha (RGBA) image.
    ///
    /// # Errors
    /// Returns an error if drawing or Metal texture readback fails.
    pub fn capture_image(&mut self) -> Result<RgbaImage, DesktopError> {
        self.redraw()?;
        self.context
            .capture_screenshot(self.window.into())
            .map_err(|error| window_error(error.to_string()))
    }

    /// Capture the current rendered frame and write it to `path` as a PNG file.
    ///
    /// # Errors
    /// Returns an error if rendering, directory creation, or PNG encoding fails.
    pub fn save_png(&mut self, path: &Path) -> Result<(), DesktopError> {
        let image = self.capture_image()?;
        save_rgba_png(&image, path).map_err(DesktopError::from)
    }

    /// Access the underlying GPUI `VisualTestAppContext` for advanced test hooks.
    pub fn context_mut(&mut self) -> &mut VisualTestAppContext {
        &mut self.context
    }

    /// Return the underlying GPUI window handle as `AnyElement` context target.
    #[must_use]
    pub fn window_handle(&self) -> gpui::AnyWindowHandle {
        self.window.into()
    }
}

impl Drop for VisualDesktop {
    fn drop(&mut self) {
        let _closed = self
            .context
            .update_window(self.window.into(), |_, window, _| {
                window.remove_window();
            });
        self.context.run_until_parked();
    }
}

fn window_error(detail: impl Into<String>) -> DesktopError {
    DesktopError::Window {
        detail: detail.into(),
    }
}

#[allow(
    dead_code,
    reason = "Used when inspecting or customizing root elements"
)]
fn _ensure_any_element(_: AnyElement) {}
