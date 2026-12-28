//! Exercise the desktop surface on GPUI's simulated platform.

use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap},
    future::Future,
    num::NonZeroUsize,
    path::PathBuf,
    pin::pin,
    rc::Rc,
    sync::{Arc, Mutex, OnceLock},
    task::{Context, Poll, Waker},
    time::SystemTime,
};

use gpui::{
    AnyElement, App, AppContext, Asset, Bounds, Element, ElementId, GlobalElementId,
    ImageAssetLoader, ImageCache, ImageCacheError, ImgResourceLoader, InspectorElementId,
    IntoElement, LayoutId, Pixels, RenderImage, Resource, ScrollEvent, Size, TestApp,
    TestAppWindow, Window, WindowBounds, WindowOptions, point, px,
};

use foundation_theme::compiled::{CompiledNativeTheme, KnownProp};

use super::{
    DesktopNode, DesktopView, GeneratedTheme, ImagePathLookup, LaunchAssets, NativeCore, Surface,
    bind_focus_keys, find_node_id,
};

static DEFAULT_PLATFORM_TEXT_SYSTEM: OnceLock<Arc<dyn gpui::PlatformTextSystem>> = OnceLock::new();

fn default_platform_text_system() -> Arc<dyn gpui::PlatformTextSystem> {
    Arc::clone(DEFAULT_PLATFORM_TEXT_SYSTEM.get_or_init(gpui_platform::current_text_system))
}

type ImageCacheKey = (PathBuf, Option<SystemTime>, u64);
type CachedImageEntry = Result<Arc<RenderImage>, String>;
type CachedSvgEntry = Option<Arc<[u8]>>;

static HEADLESS_IMAGE_CACHE: OnceLock<Mutex<HashMap<ImageCacheKey, CachedImageEntry>>> =
    OnceLock::new();
static HEADLESS_SVG_CACHE: OnceLock<Mutex<HashMap<ImageCacheKey, CachedSvgEntry>>> =
    OnceLock::new();

/// Read an SVG file once per file version so headless frames avoid async `SvgAsset` redraws.
pub(super) fn read_svg_bytes(path: &std::path::Path) -> Option<Arc<[u8]>> {
    let metadata = std::fs::metadata(path).ok()?;
    let key = (
        path.to_path_buf(),
        metadata.modified().ok(),
        metadata.len(),
    );
    let cache = HEADLESS_SVG_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some(entry) = guard.get(&key) {
            return entry.clone();
        }
    }
    let bytes = std::fs::read(path).ok().map(Arc::<[u8]>::from);
    if let Ok(mut guard) = cache.lock() {
        guard.insert(key, bytes.clone());
    }
    bytes
}

/// Load local images synchronously on the simulated host to avoid one full redraw per image.
pub(super) struct SyncImageCache;

impl ImageCache for SyncImageCache {
    fn load(
        &mut self,
        resource: &Resource,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
        let Resource::Path(path) = resource else {
            return window.use_asset::<ImgResourceLoader>(resource, cx);
        };
        let metadata = match std::fs::metadata(path.as_ref()) {
            Ok(metadata) => metadata,
            Err(error) => return Some(Err(ImageCacheError::Io(Arc::new(error)))),
        };
        let key = (
            path.to_path_buf(),
            metadata.modified().ok(),
            metadata.len(),
        );
        let cache = HEADLESS_IMAGE_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        if let Ok(guard) = cache.lock() {
            if let Some(entry) = guard.get(&key) {
                return Some(
                    entry
                        .clone()
                        .map_err(|message| ImageCacheError::Asset(message.into())),
                );
            }
        }
        let mut future = pin!(ImageAssetLoader::load(resource.clone(), cx));
        let mut task_cx = Context::from_waker(Waker::noop());
        match future.as_mut().poll(&mut task_cx) {
            Poll::Ready(result) => {
                let cached = result
                    .as_ref()
                    .map(Arc::clone)
                    .map_err(ToString::to_string);
                if let Ok(mut guard) = cache.lock() {
                    guard.insert(key, cached);
                }
                Some(result)
            }
            Poll::Pending => window.use_asset::<ImgResourceLoader>(resource, cx),
        }
    }
}

/// The desktop renderer with a simulated window and a fixed viewport.
pub struct HeadlessDesktop(TestAppWindow<Surface>, Rc<RefCell<Vec<String>>>);

pub(super) type PaintedGrids = Rc<RefCell<BTreeMap<String, Vec<Bounds<Pixels>>>>>;

pub(super) type EditorLines = RefCell<BTreeMap<String, Vec<(usize, usize, gpui::TextLayout)>>>;

pub(super) type FindButtons = Rc<RefCell<BTreeMap<&'static str, Bounds<Pixels>>>>;

impl HeadlessDesktop {
    /// Count action requests sent by this surface, including requests that fail.
    #[must_use]
    pub fn action_count(&self) -> usize {
        self.0.read(|surface, _| surface.action_count)
    }

    /// Hold the next successful action reply until the caller releases it.
    ///
    /// # Errors
    /// A previous reply hold still awaits an action.
    pub fn hold_next_reply(&mut self) -> Result<super::DesktopReplyHold, super::DesktopError> {
        self.0
            .update(|surface, _, _| super::control::arm_reply_hold(surface))
    }

    /// Read the position of a Find button in the current frame.
    #[must_use]
    pub fn find_button(&self, label: &str) -> Option<Bounds<Pixels>> {
        self.0
            .read(|surface, _| surface.find_buttons.borrow().get(label).copied())
    }

    /// Read the current match number and the number of matches in an open search.
    #[must_use]
    pub fn editor_find_count(&self, name: &str) -> Option<(usize, usize)> {
        self.0.read(|surface, _| {
            let search = surface.editor_drafts.get(name)?.find.as_ref()?;
            Some(search.count())
        })
    }

    /// Select the word under the pointer through the window event dispatcher.
    pub fn pointer_double_click(&mut self, position: gpui::Point<Pixels>) {
        self.pointer_press(position);
        self.pointer_release(position);
        self.0.simulate_event(gpui::MouseDownEvent {
            position,
            button: gpui::MouseButton::Left,
            modifiers: gpui::Modifiers::default(),
            click_count: 2,
            first_mouse: false,
        });
        self.pointer_release(position);
    }

    /// Select the line under the pointer through the window event dispatcher.
    pub fn pointer_triple_click(&mut self, position: gpui::Point<Pixels>) {
        self.pointer_double_click(position);
        self.0.simulate_event(gpui::MouseDownEvent {
            position,
            button: gpui::MouseButton::Left,
            modifiers: gpui::Modifiers::default(),
            click_count: 3,
            first_mouse: false,
        });
        self.pointer_release(position);
    }

    /// Locate a document byte in the last layout. Folded lines have no text position.
    #[must_use]
    pub fn editor_position(&self, name: &str, offset: usize) -> Option<gpui::Point<Pixels>> {
        self.0.read(|surface, _| {
            let lines = surface.editor_lines.borrow();
            let (start, _, layout) = lines
                .get(name)?
                .iter()
                .find(|(start, end, _)| (*start..=*end).contains(&offset))?;
            let mut point = layout.position_for_index(offset - start)?;
            point.y += layout.line_height() / 2.;
            Some(point)
        })
    }
    /// Return the current appearance after the window applies the selected theme.
    pub fn is_dark(&mut self) -> bool {
        self.0.update(|surface, window, _| surface.is_dark(window))
    }

    /// Read the bounds of the dots painted behind a visible stack.
    #[must_use]
    pub fn painted_dots(&self, name: &str) -> Vec<Bounds<Pixels>> {
        self.0.read(|surface, _| {
            surface
                .painted_grids
                .borrow()
                .get(name)
                .cloned()
                .unwrap_or_default()
        })
    }

    /// Return the opacity passed to the named text element in this frame.
    #[must_use]
    pub fn label_opacity(&self, name: &str) -> Option<f32> {
        self.0
            .read(|surface, _| surface.label_opacities.borrow().get(name).copied())
    }

    /// Read the drawing width inside its reveal mask before the enclosing viewport clips it.
    #[must_use]
    pub fn plot_paint_width(&self, plot: &str) -> Option<Pixels> {
        self.0.read(|surface, _| {
            let paints = surface.painted_plots.borrow();
            paints.iter().find_map(|((name, _), paint)| {
                (name == plot && paint.color.is_some()).then_some(paint.paint_width)
            })
        })
    }

    /// Read the stroke width in points from the last paint of a named path.
    #[must_use]
    pub fn plot_stroke_width(&self, plot: &str, mark: &str) -> Option<Pixels> {
        self.0.read(|surface, _| {
            surface
                .painted_plots
                .borrow()
                .get(&(plot.to_owned(), mark.to_owned()))
                .map(|paint| paint.stroke)
        })
    }

    /// Return the last painted path endpoints for a named mark.
    #[must_use]
    pub fn plot_mark_points(&self, plot: &str, mark: &str) -> Option<Vec<gpui::Point<Pixels>>> {
        self.0.read(|surface, _| {
            surface
                .painted_plots
                .borrow()
                .get(&(plot.to_owned(), mark.to_owned()))
                .map(|paint| paint.points.clone())
        })
    }

    /// Read the red, green, blue and alpha bytes passed to the last path paint.
    #[must_use]
    pub fn plot_mark_color(&self, plot: &str, mark: &str) -> Option<u32> {
        self.0.read(|surface, _| {
            surface
                .painted_plots
                .borrow()
                .get(&(plot.to_owned(), mark.to_owned()))
                .and_then(|paint| paint.color)
        })
    }

    /// Return the gradient angle in degrees and the two red, green, blue and alpha color stops.
    #[must_use]
    pub fn plot_mark_gradient(&self, plot: &str, mark: &str) -> Option<(f32, u32, u32)> {
        self.0.read(|surface, _| {
            surface
                .painted_plots
                .borrow()
                .get(&(plot.to_owned(), mark.to_owned()))
                .and_then(|paint| paint.gradient)
        })
    }

    /// Read the named value selected on a chart.
    #[must_use]
    pub fn plot_guide_label(&self, plot: &str) -> Option<String> {
        self.0.read(|surface, _| {
            let choice = surface.plot_guides.get(plot)?;
            visible(surface, &choice.name)?.text().map(str::to_owned)
        })
    }

    /// Shape a label at its requested size before clipping or spacing adjustments.
    pub fn shape_plot_text(&mut self, text: &str, point_size: Pixels) -> gpui::ShapedLine {
        self.0.update(|_, window, _| {
            let run = gpui::TextRun {
                len: text.len(),
                font: window.text_style().font(),
                color: gpui::black(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            window
                .text_system()
                .shape_line(text.to_owned().into(), point_size, &[run], None)
        })
    }

    /// Read the text painted at a named chart label after width fitting.
    #[must_use]
    pub fn painted_plot_label(&self, plot: &str, label: &str) -> Option<String> {
        self.0.read(|surface, _| {
            surface
                .painted_plots
                .borrow()
                .get(&(plot.to_owned(), label.to_owned()))
                .and_then(|mark| mark.tooltip.clone())
        })
    }

    /// Read the tooltip that accompanies the guide in the last painted plot.
    #[must_use]
    pub fn painted_plot_tooltip(&self, plot: &str) -> Option<String> {
        self.0.read(|surface, _| {
            surface
                .painted_plots
                .borrow()
                .get(&(plot.to_owned(), "$guide".into()))
                .and_then(|mark| mark.tooltip.clone())
        })
    }

    /// Mount a verified view in the simulated platform.
    #[must_use]
    pub fn open(view: DesktopView, viewport: Size<Pixels>) -> Self {
        Self::open_with_core(view, None, viewport)
    }

    /// Mount a verified view with its optional application action core.
    #[must_use]
    pub fn open_with_core(
        view: DesktopView,
        core: Option<Arc<NativeCore>>,
        viewport: Size<Pixels>,
    ) -> Self {
        Self::open_fixture(
            TestApp::new(),
            view,
            core,
            viewport,
            None,
            super::route_history::DEFAULT_CAPACITY,
            CompiledNativeTheme::empty(),
        )
    }

    /// Mount with the same registered image path lookup as a desktop application.
    #[must_use]
    pub fn open_with_image_paths(
        view: DesktopView,
        core: Option<Arc<NativeCore>>,
        viewport: Size<Pixels>,
        lookup: impl Fn(&str) -> Option<Arc<std::path::Path>> + 'static,
    ) -> Self {
        Self::open_fixture(
            TestApp::new(),
            view,
            core,
            viewport,
            Some(Rc::new(lookup)),
            super::route_history::DEFAULT_CAPACITY,
            CompiledNativeTheme::empty(),
        )
    }

    /// Mount a server view with the same image policy as the desktop launcher.
    #[must_use]
    pub fn open_with_server_assets(
        view: DesktopView,
        core: Option<Arc<NativeCore>>,
        viewport: Size<Pixels>,
        launch: &LaunchAssets,
    ) -> Self {
        Self::open_fixture(
            TestApp::new(),
            view,
            core,
            viewport,
            launch.image_paths_for(false),
            launch.route_history_capacity,
            CompiledNativeTheme::empty(),
        )
    }

    /// Mount a desktop view with the production theme utilities.
    #[must_use]
    pub fn open_with_theme(
        view: DesktopView,
        core: Option<Arc<NativeCore>>,
        viewport: Size<Pixels>,
        theme: GeneratedTheme,
    ) -> Self {
        let utilities = theme.compiled_native_theme();
        drop(theme);
        Self::open_fixture(
            TestApp::new(),
            view,
            core,
            viewport,
            None,
            super::route_history::DEFAULT_CAPACITY,
            utilities,
        )
    }

    /// Mount with the theme and image policy supplied to the desktop launch entry point.
    #[must_use]
    pub fn open_with_launch(
        view: DesktopView,
        core: Option<Arc<NativeCore>>,
        viewport: Size<Pixels>,
        theme: GeneratedTheme,
        launch: &LaunchAssets,
        local: bool,
    ) -> Self {
        Self::open_launch_in(TestApp::new(), view, core, viewport, theme, launch, local)
    }

    /// Mount a simulated window that measures text with the operating system's fonts.
    /// Use this for reference layouts that depend on the actual width of each glyph.
    #[must_use]
    pub fn open_with_launch_and_platform_text(
        view: DesktopView,
        core: Option<Arc<NativeCore>>,
        viewport: Size<Pixels>,
        theme: GeneratedTheme,
        launch: &LaunchAssets,
        local: bool,
    ) -> Self {
        let app = TestApp::with_text_system(default_platform_text_system());
        Self::open_launch_in(app, view, core, viewport, theme, launch, local)
    }

    /// Mount a simulated window with a caller-supplied text system.
    /// Use this when a test installs a custom text system such as `FoundationTextSystem`.
    #[must_use]
    pub fn open_with_launch_and_text_system(
        view: DesktopView,
        core: Option<Arc<NativeCore>>,
        viewport: Size<Pixels>,
        theme: GeneratedTheme,
        launch: &LaunchAssets,
        local: bool,
        text_system: Arc<dyn gpui::PlatformTextSystem>,
    ) -> Self {
        let app = TestApp::with_text_system(text_system);
        Self::open_launch_in(app, view, core, viewport, theme, launch, local)
    }

    fn open_launch_in(
        app: TestApp,
        view: DesktopView,
        core: Option<Arc<NativeCore>>,
        viewport: Size<Pixels>,
        theme: GeneratedTheme,
        launch: &LaunchAssets,
        local: bool,
    ) -> Self {
        let utilities = theme.compiled_native_theme();
        drop(theme);
        let mut host = Self::open_fixture(
            app,
            view,
            core,
            viewport,
            launch.image_paths_for(local),
            launch.route_history_capacity,
            utilities,
        );
        host.0.update(|surface, _, _| {
            surface.carousel_tracks.settings = launch.carousel;
            surface.external_links = launch.external_links.clone();
            surface.exports = launch.exports.clone();
            if let Some(backend) = launch.native_picker_backend.clone() {
                surface.native_picker_backend = backend;
            }
        });
        if launch.reduce_motion {
            host.set_reduce_motion(true);
        }
        host
    }

    /// Mount a view with a specific inactive-route history capacity.
    #[must_use]
    pub fn open_with_route_history_capacity(
        view: DesktopView,
        core: Option<Arc<NativeCore>>,
        viewport: Size<Pixels>,
        capacity: NonZeroUsize,
    ) -> Self {
        Self::open_fixture(
            TestApp::new(),
            view,
            core,
            viewport,
            None,
            capacity,
            CompiledNativeTheme::empty(),
        )
    }

    fn open_fixture(
        mut app: TestApp,
        view: DesktopView,
        core: Option<Arc<NativeCore>>,
        viewport: Size<Pixels>,
        image_paths: Option<ImagePathLookup>,
        route_history_capacity: NonZeroUsize,
        utilities: CompiledNativeTheme,
    ) -> Self {
        let requests = Rc::new(RefCell::new(Vec::new()));
        let recorded = Rc::clone(&requests);
        app.update(bind_focus_keys);
        let bounds = Bounds::new(point(px(0.0), px(0.0)), viewport);
        let mut window = app.open_window_with_options(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                show: false,
                ..WindowOptions::default()
            },
            |_, cx| {
                let mut surface = Surface::new(view, core, utilities, route_history_capacity);
                surface.image_paths = image_paths;
                surface.headless_image_cache = Some(cx.new(|_| SyncImageCache));
                surface.open_link = Some(Rc::new(move |address, _| {
                    recorded.borrow_mut().push(address.to_owned());
                }));
                surface
            },
        );
        window.draw();
        Self(window, requests)
    }

    /// Return each recorded link request since the previous read. The simulated host opens no browser.
    #[must_use]
    pub fn take_link_requests(&self) -> Vec<String> {
        self.1.take()
    }

    /// Read the disabled flag from the accessibility node of a rendered checkbox.
    #[must_use]
    pub fn checkbox_accessibility_disabled(&self, name: &str) -> Option<bool> {
        self.checked_control_accessibility_disabled(name)
    }

    /// Read the disabled flag from a checkbox, switch or toggle button accessibility node.
    #[must_use]
    pub fn checked_control_accessibility_disabled(&self, name: &str) -> Option<bool> {
        self.0
            .read(|surface, _| surface.checked_control_disabled.borrow().get(name).copied())
    }

    /// Read the text painted in place of a named image that cannot load.
    #[must_use]
    pub fn image_fallback(&self, name: &str) -> Option<String> {
        self.0
            .read(|surface, _| surface.image_fallbacks.borrow().get(name).cloned())
    }

    /// Read the current resource key for a named image.
    #[must_use]
    pub fn image_source(&self, name: &str) -> Option<String> {
        self.0.read(|surface, _| {
            surface
                .clipboard
                .source(visible(surface, name)?)
                .map(str::to_owned)
        })
    }

    /// Resolve one image key through the mounted view's configured registry.
    #[must_use]
    pub fn resolved_image_path(&self, name: &str) -> Option<Arc<std::path::Path>> {
        self.0.read(|surface, _| {
            surface.image_paths.as_ref()?(surface.clipboard.source(visible(surface, name)?)?)
        })
    }

    /// Return the current selected flag of a named row.
    #[must_use]
    pub fn selected_flag(&self, name: &str) -> Option<bool> {
        self.0
            .read(|surface, _| visible(surface, name)?.tab_selected())
    }

    /// Return the checked state of a named choice control.
    #[must_use]
    pub fn checked_flag(&self, name: &str) -> Option<bool> {
        self.0
            .read(|surface, _| visible(surface, name).map(DesktopNode::is_checked))
    }

    /// Read the native live priority assigned to a visible named region.
    #[must_use]
    pub fn live_priority(&self, name: &str) -> Option<accesskit::Live> {
        self.0.read(|surface, _| {
            let node = visible(surface, name)?;
            let mut accessible = accesskit::Node::new(accesskit::Role::GenericContainer);
            node.apply_live_region_accessibility(&mut accessible)
                .then(|| accessible.live())
                .flatten()
        })
    }

    /// Paint the current frame on the simulated platform and inspect its accessibility data.
    #[must_use]
    pub fn current_accessibility_tree(&self) -> Option<String> {
        let (view, drafts, focus, utilities, notices) = self.0.read(|surface, cx| {
            (
                surface.view.clone(),
                surface.inputs.clone(),
                surface.focused_draft,
                surface.utilities.clone(),
                surface.clipboard.remaining(cx),
            )
        });
        Self::accessibility_frame(view, None, drafts, focus, utilities, notices)
    }

    /// Seed the isolated test clipboard without invoking a copy action.
    pub fn seed_clipboard(&mut self, text: &str) {
        self.0.update(|_, _, cx| {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.to_owned()));
        });
    }

    /// Count copy callbacks dispatched to the application, including rejected requests.
    #[must_use]
    pub fn clipboard_request_count(&self) -> usize {
        self.0.read(|surface, _| surface.clipboard.requests)
    }

    /// Count accepted copy commands that wrote to the simulated clipboard.
    #[must_use]
    pub fn clipboard_write_count(&self) -> usize {
        self.0.read(|surface, _| surface.clipboard.writes)
    }

    /// Read text copied to the simulated platform clipboard.
    #[must_use]
    pub fn clipboard_text(&self) -> Option<String> {
        self.0.read(|_, cx| {
            let item = cx.read_from_clipboard()?;
            // ClipboardItem::text merges an empty string and an absent entry.
            match item.entries.as_slice() {
                [gpui::ClipboardEntry::String(value)] => Some(value.text.clone()),
                _ => item.text(),
            }
        })
    }

    /// Read the active command error from the simulated desktop surface.
    #[must_use]
    pub fn surface_error(&self) -> Option<String> {
        self.0.read(|surface, _| surface.error.clone())
    }

    /// Override the native picker backend on the simulated desktop surface.
    pub fn set_native_picker_backend(
        &mut self,
        backend: Arc<dyn super::native_picker::NativePickerBackend>,
    ) {
        self.0.update(|surface, _, _| {
            surface.native_picker_backend = backend;
            surface.active_native_popup = None;
            surface.native_popup_declined.clear();
            surface.native_popup_closing.clear();
        });
        self.0.draw();
    }

    /// Return the anchor name currently owned by a native picker backend, if any.
    #[must_use]
    pub fn active_native_popup(&self) -> Option<String> {
        self.0
            .read(|surface, _| surface.active_native_popup.clone())
    }

    /// Install an application key binding on the simulated desktop platform.
    pub fn bind_key(&mut self, binding: gpui::KeyBinding) {
        self.0.update(|_, _, cx| cx.bind_keys([binding]));
    }

    /// Install the configured menu bar through the same setup as a desktop launch.
    pub fn install_system_menus(&mut self, launch: &mut LaunchAssets) {
        self.0.update(|_, _, cx| launch.install_system_menus(cx));
    }

    /// Read the menu tree installed on the simulated platform.
    #[must_use]
    pub fn system_menus(&self) -> Vec<gpui::OwnedMenu> {
        self.0.read(|_, cx| cx.get_menus().unwrap_or_default())
    }

    /// Send an application action through the simulated desktop window.
    pub fn dispatch_action(&mut self, action: Box<dyn gpui::Action>) {
        self.0
            .update(|_, window, cx| window.dispatch_action(action, cx));
        self.0.draw();
    }

    /// Send a key through the native bindings and settle the view layout.
    pub fn press_key(&mut self, key: &str) {
        self.0.simulate_keystroke(key);
        self.0.draw();
    }

    /// Send each keystroke in `keys` and draw one frame at the end.
    pub fn press_keys(&mut self, keys: &[&str]) {
        for key in keys {
            self.0.simulate_keystroke(key);
        }
        self.0.draw();
    }

    /// Send each character in `text` as a keystroke and draw one frame at the end.
    pub fn type_text(&mut self, text: &str) {
        let mut key = String::with_capacity(4);
        for ch in text.chars() {
            if ch == ' ' {
                self.0.simulate_keystroke("space");
            } else {
                key.clear();
                key.push(ch);
                self.0.simulate_keystroke(&key);
            }
        }
        self.0.draw();
    }

    /// Send a scroll input through the native event dispatcher.
    pub fn scroll_event(&mut self, event: ScrollEvent) {
        self.0.simulate_event(event);
        self.0.draw();
    }

    /// Read the explicit font weight for a named element in the current appearance.
    #[must_use]
    pub fn named_font_weight(&mut self, name: &str) -> Option<u16> {
        self.0.update(|surface, window, _| {
            let node = visible(surface, name)?;
            super::super::style::int(
                node,
                &surface.utilities,
                KnownProp::FontWeight,
                surface.is_dark(window),
            )
            .and_then(|weight| u16::try_from(weight).ok())
        })
    }

    /// Read the horizontal padding utility for the named element and current appearance.
    #[must_use]
    pub fn named_horizontal_padding(&mut self, name: &str) -> Option<Pixels> {
        use super::super::style;
        self.0.update(|surface, window, _| {
            let node = visible(surface, name)?;
            style::points(
                node,
                &surface.utilities,
                KnownProp::PaddingHorizontal,
                surface.is_dark(window),
            )
        })
    }

    /// Read the named text element's theme color for the active window appearance.
    #[must_use]
    pub fn named_text_color(&mut self, name: &str) -> Option<String> {
        self.0.update(|surface, window, _| {
            let node = visible(surface, name)?;
            super::image::color_value(node, surface, surface.is_dark(window))
                .and_then(super::super::style::format_color)
        })
    }

    /// Read the prompt of a visible input field.
    #[must_use]
    pub fn named_input_placeholder(&self, name: &str) -> Option<String> {
        self.0
            .read(|surface, _| visible(surface, name)?.placeholder().map(str::to_owned))
    }

    /// Read a static label after the renderer wraps or shortens its text.
    #[must_use]
    pub fn named_label_layout(&self, name: &str) -> Option<gpui::TextLayout> {
        self.named_bounds(name)?;
        self.0
            .read(|surface, _| surface.label_layouts.borrow().get(name).cloned())
    }

    /// Read the font that shapes the first run of a static label.
    #[must_use]
    pub fn named_label_font(&self, name: &str) -> Option<gpui::Font> {
        let lines = self.named_label_layout(name)?.line_layouts();
        let id = lines.first()?.unwrapped_layout.runs.first()?.font_id;
        self.0.read(|_, cx| cx.text_system().get_font_for_id(id))
    }

    /// Return the text of a visible named element.
    pub fn named_text(&mut self, name: &str) -> Option<String> {
        self.0.update(|surface, _, _| {
            let node = visible(surface, name)?;
            if crate::desktop::keyboard::has_class(node, "label-highlighted") {
                return Some(super::rich_label::runs(node, false).0);
            }
            surface.display_text(node).map(str::to_owned)
        })
    }

    /// Return the text of a named element even when it is hidden from layout and paint.
    #[must_use]
    pub fn hidden_text(&self, name: &str) -> Option<String> {
        fn find<'a>(node: &'a DesktopNode, name: &str) -> Option<&'a DesktopNode> {
            if node.name() == Some(name) {
                return Some(node);
            }
            node.children().iter().find_map(|child| find(child, name))
        }
        self.0.read(|surface, _| {
            let node = find(surface.view.root(), name)?;
            surface.display_text(node).map(str::to_owned)
        })
    }

    /// Read the bold spans from the same styled text runs that the host paints.
    #[must_use]
    pub fn bold_spans(&self, name: &str) -> Option<Vec<String>> {
        self.0.read(|surface, _| {
            let node = visible(surface, name)?;
            if !crate::desktop::keyboard::has_class(node, "label-highlighted") {
                return None;
            }
            let (text, runs) = super::rich_label::runs(node, false);
            Some(
                runs.into_iter()
                    .filter_map(|(range, style)| {
                        (style.font_weight == Some(gpui::FontWeight::BOLD))
                            .then(|| text[range].to_owned())
                    })
                    .collect(),
            )
        })
    }

    /// Read whether a visible control is enabled without moving keyboard focus.
    #[must_use]
    pub fn named_enabled(&self, name: &str) -> Option<bool> {
        self.0
            .read(|surface, _| visible(surface, name).map(DesktopNode::is_enabled))
    }

    /// Give focus to an enabled named control on the simulated platform.
    pub fn focus_named(&mut self, name: &str) -> bool {
        let focused = self.0.update(|surface, window, cx| {
            let Some(id) = visible(surface, name)
                .filter(|node| node.is_enabled())
                .map(DesktopNode::id)
            else {
                return false;
            };
            surface.focus_node(id, window, cx);
            surface.focused_node(window) == Some(id)
        });
        self.0.draw();
        focused
    }

    /// Focus a named control and send Enter through its native key path.
    pub fn enter_named(&mut self, name: &str) -> bool {
        if !self.focus_named(name) {
            return false;
        }
        self.press_key("enter");
        true
    }

    /// Run the current named tap action without moving focus to the control.
    pub fn invoke_named(&mut self, name: &str) -> bool {
        let invoked = self.0.update(|surface, window, cx| {
            let Some((reference, event)) = visible(surface, name)
                .and_then(DesktopNode::tap_action)
                .map(|(reference, event)| (reference.to_owned(), event))
            else {
                return false;
            };
            surface.activate(reference, event, window, cx);
            true
        });
        self.0.draw();
        invoked
    }

    /// Settle pending simulated work and draw the next frame.
    pub fn redraw(&mut self) {
        self.0.update(|_, _, _| {});
        self.0.draw();
    }

    /// Resize the simulated viewport through the native window.
    pub fn resize(&mut self, size: Size<Pixels>) {
        self.0.update(|_, window, cx| {
            window.resize(size);
            window.bounds_changed(cx);
        });
        self.0.draw();
    }

    /// Change the motion preference of the simulated application.
    pub fn set_reduce_motion(&mut self, reduce_motion: bool) {
        self.0
            .update(|_, _, cx| cx.set_reduce_motion(reduce_motion));
        self.0.draw();
    }

    /// Return the angle in radians from the downward position of a named disclosure chevron.
    #[must_use]
    pub fn disclosure_angle(&self, name: &str) -> Option<f32> {
        self.0.read(|surface, _| surface.disclosures.angle(name))
    }

    /// Advance the simulated executor clock and draw the next frame.
    pub fn advance_animation(&mut self, elapsed: std::time::Duration) {
        let executor = self.0.read(|_, cx| cx.background_executor().clone());
        executor.advance_clock(elapsed);
        self.0.draw();
    }

    /// Read the rectangles painted in the current simulated frame.
    #[must_use]
    pub fn painted_quads(&mut self) -> Vec<gpui::Quad> {
        self.0.update(|_, window, _| window.painted_quads())
    }

    /// Read the symbol painted beside the named menu choice in the current frame.
    #[must_use]
    pub fn named_menu_mark(&self, name: &str) -> Option<String> {
        self.0
            .read(|surface, _| surface.menu_marks.borrow().get(name).cloned())
    }

    /// Return monochrome glyphs and icons in scaled pixels for the current frame.
    pub fn painted_monochrome_sprites(&mut self) -> Vec<gpui::MonochromeSprite> {
        self.0
            .update(|_, window, _| window.rendered_scene().monochrome_sprites.clone())
    }

    /// Read the visible underline colors inside a named element, in red, green, blue and alpha order.
    #[must_use]
    pub fn named_underline_colors(&mut self, name: &str) -> Vec<[f32; 4]> {
        let Some(area) = self.named_bounds(name) else {
            return Vec::new();
        };
        self.0.update(|_, window, _| {
            let bounds = area.scale(window.scale_factor());
            window
                .rendered_scene()
                .underlines
                .iter()
                .filter_map(|line| {
                    let center = line.bounds.center();
                    let color = line.color.to_rgb();
                    (bounds.contains(&center)
                        && line.content_mask.bounds.contains(&center)
                        && line.thickness.0 > 0.
                        && color.a > 0.)
                        .then_some([color.r, color.g, color.b, color.a])
                })
                .collect()
        })
    }

    /// Return the painted shadows of the last frame in scaled pixels.
    pub fn painted_shadows(&mut self) -> Vec<gpui::Shadow> {
        self.0
            .update(|_, window, _| window.rendered_scene().shadows.clone())
    }

    /// Return the device scale used by the simulated window.
    #[must_use]
    pub fn scale_factor(&mut self) -> f32 {
        self.0.update(|_, window, _| window.scale_factor())
    }

    /// Read the value of a visible named control.
    #[must_use]
    pub fn named_value(&self, name: &str) -> Option<String> {
        self.0
            .read(|surface, _| visible(surface, name)?.value().map(str::to_owned))
    }

    /// Read the current native text edit, including an uncommitted draft.
    #[must_use]
    pub fn draft_value(&self, name: &str) -> Option<String> {
        self.0.read(|surface, _| {
            let node = visible(surface, name)?;
            node.is_text_field().then(|| surface.input_value(node.id()))
        })
    }

    /// Read the expanded state of a visible named control.
    #[must_use]
    pub fn named_expanded(&self, name: &str) -> Option<bool> {
        self.0
            .read(|surface, _| visible(surface, name)?.expanded_state())
    }

    /// Start a pointer gesture in the simulated window.
    pub fn pointer_press(&mut self, position: gpui::Point<Pixels>) {
        self.0
            .simulate_mouse_down(position, gpui::MouseButton::Left);
        self.0.draw();
    }

    /// Press and release the primary pointer button at one location and draw one frame.
    pub fn pointer_click(&mut self, position: gpui::Point<Pixels>) {
        self.0
            .simulate_mouse_down(position, gpui::MouseButton::Left);
        self.0.simulate_mouse_up(position, gpui::MouseButton::Left);
        self.0.draw();
    }

    /// Press and release the secondary pointer button at the same location.
    pub fn pointer_secondary_click(&mut self, position: gpui::Point<Pixels>) {
        self.0
            .simulate_mouse_down(position, gpui::MouseButton::Right);
        self.0.simulate_mouse_up(position, gpui::MouseButton::Right);
        self.0.draw();
    }

    /// Move the pointer without carrying a pressed button.
    pub fn pointer_hover(&mut self, position: gpui::Point<Pixels>) {
        self.0.simulate_mouse_move(position);
        self.0.draw();
    }

    /// Send a pointer move with the primary button held.
    pub fn pointer_drag(&mut self, position: gpui::Point<Pixels>) {
        self.0.simulate_event(gpui::MouseMoveEvent {
            position,
            pressed_button: Some(gpui::MouseButton::Left),
            ..Default::default()
        });
        self.0.draw();
    }

    /// Release the primary pointer button in the simulated window.
    pub fn pointer_release(&mut self, position: gpui::Point<Pixels>) {
        self.0.simulate_mouse_up(position, gpui::MouseButton::Left);
        self.0.draw();
    }

    /// Paint a view on the simulated platform and read its accessibility tree.
    #[must_use]
    pub fn accessibility_tree(view: DesktopView) -> Option<String> {
        Self::accessibility_tree_with_core(view, None)
    }

    /// Read accessibility nodes with the application's action handlers bound.
    #[must_use]
    pub fn accessibility_tree_with_core(
        view: DesktopView,
        core: Option<Arc<NativeCore>>,
    ) -> Option<String> {
        Self::accessibility_frame(
            view,
            core,
            BTreeMap::new(),
            None,
            CompiledNativeTheme::empty(),
            BTreeMap::new(),
        )
    }

    fn accessibility_frame(
        view: DesktopView,
        core: Option<Arc<NativeCore>>,
        drafts: BTreeMap<u32, String>,
        focus: Option<u32>,
        utilities: CompiledNativeTheme,
        notices: BTreeMap<String, std::time::Duration>,
    ) -> Option<String> {
        let mut cx = gpui::TestAppContext::single();
        let (_, window) = cx.add_window_view(move |_, cx| {
            let mut surface = Surface::new(
                view,
                core,
                utilities,
                super::route_history::DEFAULT_CAPACITY,
            );
            surface.clipboard.restore(notices, cx);
            surface.inputs = drafts;
            surface.focused_draft = focus;
            surface
        });
        window.simulate_accessibility_activation();
        window.update(|window, cx| {
            window.draw(cx).clear(cx);
            window.debug_a11y_tree_json()
        })
    }

    /// Return the measured bounds of one named element in the last drawn frame.
    #[must_use]
    pub fn named_bounds(&self, name: &str) -> Option<Bounds<Pixels>> {
        self.0
            .read(|surface, _| surface.measured_bounds.borrow().get(name).copied())
    }

    /// Read buttons and editors in document order. Include controls without names.
    /// Each pair contains the editor flag and the control label.
    #[must_use]
    pub fn displayed_controls(&self, root: &str) -> Vec<(bool, String)> {
        fn visit(node: &DesktopNode, hovered: Option<u32>, controls: &mut Vec<(bool, String)>) {
            use super::NodeKind;
            for child in node.children() {
                if child.is_hidden() || !super::interactive::shown(node, child, hovered) {
                    continue;
                }
                let editor = child.is_text_field()
                    || matches!(child.kind(), NodeKind::SLIDER | NodeKind::RANGE_SLIDER);
                let button = matches!(
                    child.kind(),
                    NodeKind::BUTTON
                        | NodeKind::TOOLBAR_BUTTON
                        | NodeKind::CHECKMARK_BUTTON
                        | NodeKind::DESTRUCTIVE_BUTTON
                        | NodeKind::SUBMIT_BUTTON
                        | NodeKind::CANCEL_BUTTON
                        | NodeKind::TOGGLE_BUTTON
                );
                if editor || button || child.tap_action().is_some() {
                    controls.push((
                        editor,
                        child
                            .label()
                            .or_else(|| child.text())
                            .unwrap_or_default()
                            .to_owned(),
                    ));
                }
                visit(child, hovered, controls);
            }
        }
        self.0.read(|surface, _| {
            let mut result = Vec::new();
            if let Some(node) = visible(surface, root) {
                visit(node, surface.hovered_group, &mut result);
            }
            result
        })
    }

    /// List each displayed descendant and its nearest named ancestor in document order.
    #[must_use]
    pub fn displayed_descendants(&self, name: &str) -> Vec<(String, String)> {
        fn visit(
            node: &DesktopNode,
            parent: &str,
            hovered: Option<u32>,
            result: &mut Vec<(String, String)>,
        ) {
            for child in node.children() {
                if child.is_hidden() || !super::interactive::shown(node, child, hovered) {
                    continue;
                }
                let ancestor = if let Some(id) = child.name() {
                    result.push((id.to_owned(), parent.to_owned()));
                    id
                } else {
                    parent
                };
                visit(child, ancestor, hovered, result);
            }
        }
        self.0.read(|surface, _| {
            let mut result = Vec::new();
            if let Some(root) = visible(surface, name) {
                visit(root, name, surface.hovered_group, &mut result);
            }
            result
        })
    }

    /// Read the vertical displacement of a mounted viewport.
    #[must_use]
    pub fn vertical_scroll_offset(&self, name: &str) -> Option<Pixels> {
        self.0.read(|surface, _| {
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

    /// Set the offset in a named viewport and draw its next frame.
    ///
    /// # Panics
    /// Panics when the named viewport has no mounted scroll handle.
    pub fn scroll_to_offset(&mut self, name: &str, offset: Pixels) {
        self.0.update(|surface, _, cx| {
            let node = visible(surface, name).expect("Named viewport");
            let handle = surface
                .scroll_handles
                .get(&super::viewport::ScrollKey::in_tree(
                    surface.view.root(),
                    node,
                ))
                .expect("Tracked viewport");
            handle.set_offset(point(px(0.), offset));
            cx.notify();
        });
        self.0.draw();
    }

    /// Apply a verified update through the same path the desktop uses for action replies.
    ///
    /// # Errors
    /// Returns an error if the frame or its update is invalid.
    pub fn apply_frame(
        &mut self,
        frame: &foundation_ui_wire::OwnedFrame,
        limits: &foundation_ui_wire::WireLimits,
    ) -> Result<(), super::DesktopError> {
        let update = super::DesktopUpdate::from_frame(frame, limits)?;
        self.0.update(|surface, window, cx| {
            surface.apply_update(update, None, window, cx)?;
            cx.notify();
            Ok::<(), super::DesktopError>(())
        })?;
        self.0.draw();
        self.0.draw();
        Ok(())
    }

    /// Return the name of the focused control.
    pub fn focused_name(&mut self) -> Option<String> {
        self.0.update(|surface, window, _| {
            let id = surface.focused_node(window)?;
            find_node_id(surface.view.root(), id)?
                .name()
                .map(str::to_owned)
        })
    }

    /// Check whether a named focus row fits in the current scroll viewport.
    pub fn focus_row_is_visible(&mut self, name: &str) -> bool {
        self.0.read(|surface, _| {
            let Some(node) = visible(surface, name) else {
                return false;
            };
            let chain = surface.view.focus_reveal_chain(node.id());
            if chain.is_empty() {
                return false;
            }
            chain.into_iter().all(|(region, row)| {
                let Some(handle) =
                    surface
                        .scroll_handles
                        .get(&super::viewport::ScrollKey::in_tree(
                            surface.view.root(),
                            region,
                        ))
                else {
                    return false;
                };
                let Some(bounds) = handle.bounds_for_item(row) else {
                    return false;
                };
                let viewport = handle.bounds();
                let offset = handle.offset().y;
                bounds.top() + offset >= viewport.top()
                    && bounds.bottom() + offset <= viewport.bottom()
            })
        })
    }
}

pub(super) fn visible<'a>(surface: &'a Surface, name: &str) -> Option<&'a DesktopNode> {
    fn visit<'a>(node: &'a DesktopNode, name: &str, surface: &Surface) -> Option<&'a DesktopNode> {
        if surface.app_menu_bar.is_hidden(surface.view.root(), node)
            || !surface.clipboard.shown(node)
            || (super::overlay_input::is_local(node)
                && node
                    .popup_anchor()
                    .is_none_or(|anchor| !surface.overlay_input.shows(anchor)))
        {
            return None;
        }
        if node.name() == Some(name) {
            return Some(node);
        }
        node.children()
            .iter()
            .filter(|child| super::interactive::shown(node, child, surface.hovered_group))
            .find_map(|child| visit(child, name, surface))
    }
    visit(surface.view.root(), name, surface)
}

pub(super) type MeasuredBounds = Rc<RefCell<BTreeMap<String, Bounds<Pixels>>>>;

pub(super) fn measure(surface: &Surface, node: &DesktopNode, element: AnyElement) -> AnyElement {
    let Some(name) = node.name() else {
        return element;
    };
    MeasureElement {
        name: name.to_owned(),
        child: element,
        record: Record::Bounds(surface.measured_bounds.clone()),
    }
    .into_any_element()
}

struct MeasureElement {
    name: String,
    child: AnyElement,
    record: Record,
}

impl Element for MeasureElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Record::Bounds(measured) = &self.record {
            measured.borrow_mut().insert(self.name.clone(), bounds);
        }
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
        if let Record::Mark(marks, symbol) = &self.record {
            if bounds.intersects(&window.content_mask().bounds) {
                marks.borrow_mut().insert(self.name.clone(), symbol.clone());
            }
        }
    }
}

pub(super) type MenuMarks = Rc<RefCell<BTreeMap<String, String>>>;

enum Record {
    Bounds(MeasuredBounds),
    Mark(MenuMarks, String),
}

pub(super) fn menu_mark(surface: &Surface, node: &DesktopNode, symbol: String) -> AnyElement {
    let Some(name) = node.name() else {
        return symbol.into_any_element();
    };
    MeasureElement {
        name: name.to_owned(),
        child: symbol.clone().into_any_element(),
        record: Record::Mark(surface.menu_marks.clone(), symbol),
    }
    .into_any_element()
}
