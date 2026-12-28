//! Translate sample actions and observations into native desktop operations.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use std::future::{ready, Future};

use crate::{
    sample_workflows::protocol::{Action, Key, Media, Priority, SampleRoutes, Target, Viewport},
    type_into,
};

impl SampleRoutes for HeadlessDesktop {
    fn act(&mut self, action: Action) -> impl Future<Output = Result<bool, String>> {
        ready(dispatch(self, action))
    }

    fn text(&mut self, target: Target) -> impl Future<Output = Option<String>> {
        ready(self.named_text(target_name(target)))
    }

    fn shown(&mut self, target: Target) -> impl Future<Output = bool> {
        ready(self.named_bounds(target_name(target)).is_some())
    }

    fn checked(&mut self, target: Target) -> impl Future<Output = Option<bool>> {
        ready(self.checked_flag(target_name(target)))
    }

    fn selected(&mut self, target: Target) -> impl Future<Output = Option<bool>> {
        ready(self.selected_flag(target_name(target)))
    }

    fn focused(&mut self, target: Target) -> impl Future<Output = bool> {
        ready(self.focused_name().as_deref() == Some(target_name(target)))
    }

    fn in_view(&mut self, target: Target) -> impl Future<Output = bool> {
        ready(self.focus_row_is_visible(target_name(target)))
    }

    fn accessible_text(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.current_accessibility_tree())
    }

    fn priority(&mut self, target: Target) -> impl Future<Output = Option<Priority>> {
        ready(
            match format!("{:?}", self.live_priority(target_name(target))).as_str() {
                "Some(Polite)" => Some(Priority::Polite),
                "Some(Assertive)" => Some(Priority::Assertive),
                _ => None,
            },
        )
    }

    fn value(&mut self, target: Target) -> impl Future<Output = Option<String>> {
        ready(self.named_value(target_name(target)))
    }

    fn draft(&mut self, target: Target) -> impl Future<Output = Option<String>> {
        ready(self.draft_value(target_name(target)))
    }

    fn fallback(&mut self, target: Target) -> impl Future<Output = Option<String>> {
        ready(self.image_fallback(target_name(target)))
    }

    fn media(&mut self, target: Target) -> impl Future<Output = Option<Media>> {
        ready(match self.image_source(target_name(target)).as_deref() {
            Some("/explorer-media/visits.png") => Some(Media::Visits),
            Some("/explorer-media/trend.png") => Some(Media::Trend),
            Some("/explorer-media/shares.png") => Some(Media::Shares),
            Some("/explorer-media/unavailable.png") => Some(Media::Unavailable),
            _ => None,
        })
    }

    fn clipboard(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.clipboard_text())
    }

    fn guide(&mut self, target: Target) -> impl Future<Output = Option<String>> {
        ready(self.plot_guide_label(target_name(target)))
    }
}

pub(crate) fn perform(desktop: &mut HeadlessDesktop, action: Action) -> bool {
    matches!(dispatch(desktop, action), Ok(true))
}
fn reveal(desktop: &mut HeadlessDesktop, scroller: &str, name: &str) -> Result<(), String> {
    let viewport = desktop
        .named_bounds(scroller)
        .ok_or_else(|| format!("Missing viewport {scroller}"))?;
    let item = desktop
        .named_bounds(name)
        .ok_or_else(|| format!("Missing control {name}"))?;
    if !viewport.contains(&item.center()) {
        let movement = viewport.center().y - item.center().y;
        if let Some(offset) = desktop.vertical_scroll_offset(scroller) {
            desktop.scroll_to_offset(scroller, offset + movement);
        } else {
            desktop.scroll_event(gpui::ScrollEvent {
                position: viewport.center(),
                delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), movement)),
                modifiers: gpui::Modifiers::default(),
                touch_phase: gpui::TouchPhase::Moved,
                source: gpui::ScrollSource::Pointer,
            });
        }
        desktop.redraw();
    }
    let shown = desktop
        .named_bounds(name)
        .ok_or_else(|| format!("Lost {name} after scrolling"))?;
    if shown.is_empty() || !viewport.contains(&shown.center()) {
        return Err(format!("{name} {shown:?} outside {scroller} {viewport:?}"));
    }
    Ok(())
}

fn reveal_input(desktop: &mut HeadlessDesktop, name: &str) -> Result<(), String> {
    for region in ["component-results-scroll", "panel-detail-scroll"] {
        if desktop.named_bounds(region).is_some()
            && desktop
                .displayed_descendants(region)
                .iter()
                .any(|(id, _)| id == name)
        {
            return reveal(desktop, region, name);
        }
    }
    Ok(())
}

fn dispatch(desktop: &mut HeadlessDesktop, action: Action) -> Result<bool, String> {
    if let Action::Enter(target)
    | Action::Reject(target)
    | Action::Focus(target)
    | Action::Pointer(target)
    | Action::Type(target, _) = action
    {
        let name = target_name(target);
        if desktop.named_bounds(name).is_some() {
            reveal_input(desktop, name)?;
        } else if !matches!(action, Action::Reject(_)) {
            return Err(format!("Missing rendered input {name}"));
        }
    }
    let accepted = match action {
        Action::Enter(target) | Action::Reject(target) => desktop.enter_named(target_name(target)),
        Action::Invoke(target) => desktop.invoke_named(target_name(target)),
        Action::Focus(target) => desktop.focus_named(target_name(target)),
        Action::Pointer(target) => {
            let name = target_name(target);
            let point = desktop.named_bounds(name).ok_or(name)?.center();
            desktop.pointer_press(point);
            desktop.pointer_release(point);
            true
        }
        Action::Key(key) => {
            desktop.press_key(key_name(key));
            true
        }
        Action::Type(target, value) => {
            type_into(desktop, target_name(target), value);
            true
        }
        Action::Drag(from, to) => {
            let from = target_name(from);
            let to = target_name(to);
            let start = desktop.named_bounds(from).ok_or(from)?.center();
            let finish = desktop.named_bounds(to).ok_or(to)?.center();
            desktop.pointer_press(start);
            desktop.pointer_drag(gpui::point(start.x + px(20.), start.y));
            desktop.pointer_drag(finish);
            desktop.pointer_release(finish);
            desktop.redraw();
            true
        }
        Action::ScrollTo(scroller, target) => {
            let scroller = target_name(scroller);
            let target = target_name(target);
            reveal(desktop, scroller, target)?;
            true
        }
        Action::ScrollIntroduction => {
            let viewport = desktop
                .named_bounds("welcome-scroll")
                .ok_or("Show the introduction")?;
            desktop.scroll_event(gpui::ScrollEvent {
                position: viewport.center(),
                delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-90.))),
                ..Default::default()
            });
            true
        }
        Action::ReduceMotion => {
            desktop.set_reduce_motion(true);
            true
        }
        Action::Resize(viewport) => {
            let (width, height) = match viewport {
                Viewport::Wide => (1320., 900.),
                Viewport::CompactWorkspace => (640., 760.),
                Viewport::CompactTabs => (640., 900.),
                Viewport::ShortStories => (1320., 530.),
                Viewport::ShortComponents => (1320., 590.),
            };
            desktop.resize(size(px(width), px(height)));
            true
        }
    };
    desktop.surface_error().map_or(Ok(accepted), Err)
}

fn key_name(key: Key) -> &'static str {
    match key {
        Key::Tab => "tab",
        Key::ShiftTab => "shift-tab",
        Key::End => "end",
        Key::Enter => "enter",
        Key::Right => "right",
        Key::SelectAll if cfg!(target_os = "macos") => "cmd-a",
        Key::SelectAll => "ctrl-a",
        Key::Copy if cfg!(target_os = "macos") => "cmd-c",
        Key::Copy => "ctrl-c",
    }
}

target_names! {

    Target::Accordion => "Accordion",
    Target::AccordionAccessibleAnswer => "accordion-accessible-answer",
    Target::AccordionAccountAnswer => "accordion-account-answer",
    Target::AccordionContent => "accordion-content",
    Target::AccordionContentAnswer => "accordion-content-answer",
    Target::AccordionDisabled => "accordion-disabled-item",
    Target::Avatar => "Avatar",
    Target::AvatarFail => "gallery-avatar-fail",
    Target::AvatarJason => "gallery-avatar-jason",
    Target::AvatarEllipsis => "avatar-ellipsis",
    Target::AvatarReset => "gallery-avatar-reset",
    Target::Badge => "Badge",
    Target::BadgeAvailable => "gallery-badge-available",
    Target::BadgeCount => "gallery-badge-count",
    Target::BadgePinned => "gallery-badge-pinned",
    Target::BadgeReset => "gallery-badge-reset",
    Target::BadgeUnread => "gallery-badge-unread",
    Target::BadgeCurrentSize => "badge-current-size",
    Target::BadgeFirstCount => "badge-first-count",
    Target::BadgeSecondCount => "badge-second-count",
    Target::BadgeSizeLarge => "badge-size-large",
    Target::Breadcrumb => "Breadcrumb",
    Target::BreadcrumbCurrent => "breadcrumb-current",
    Target::BreadcrumbDocuments => "breadcrumb-documents",
    Target::BreadcrumbProjects => "breadcrumb-projects",
    Target::BreadcrumbResult => "breadcrumb-result",
    Target::Carousel => "Carousel",
    Target::CarouselLoop => "gallery-carousel-loop",
    Target::CarouselMultiple => "gallery-carousel-multiple",
    Target::CarouselNext => "gallery-carousel-next",
    Target::CarouselPageThree => "gallery-carousel-page-three",
    Target::CarouselPrevious => "gallery-carousel-previous",
    Target::CarouselReset => "gallery-carousel-reset",
    Target::CarouselTrend => "gallery-carousel-trend",
    Target::CarouselVisits => "gallery-carousel-visits",
    Target::CatalogComponents => "catalog-components",
    Target::CatalogStories => "catalog-stories",
    Target::CategoryLanguage => "category-language",
    Target::CategoryNavigation => "category-navigation",
    Target::CategoryVisuals => "category-visuals",
    Target::Chart => "Chart",
    Target::ChartAreaPlot => "chart-area-plot",
    Target::ChartCandlesPlot => "chart-candles-plot",
    Target::ChartFlowsPlot => "chart-flows-plot",
    Target::ChartLinePlot => "chart-line-plot",
    Target::ChartPiePlot => "chart-pie-plot",
    Target::ChartRadarSummary => "chart-radar-summary",
    Target::ChartReset => "gallery-chart-reset",
    Target::ChartStackedPlot => "chart-stacked-plot",
    Target::ChartTuesday => "gallery-chart-tuesday",
    Target::ChartUpdate => "gallery-chart-update",
    Target::ChartVisitSummary => "gallery-chart-visit-summary",
    Target::Collapsible => "Collapsible",
    Target::CollapsibleOrder => "collapsible-order",
    Target::CollapsibleInner => "gallery-collapsible-inner",
    Target::CollapsibleInnerContent => "gallery-collapsible-inner-content",
    Target::CollapsibleOuter => "gallery-collapsible-outer",
    Target::CollapsibleReset => "gallery-collapsible-reset",
    Target::ComponentResultsScroll => "component-results-scroll",
    Target::ComponentSearch => "component-search",
    Target::ConcurrentList => "concurrent-list",
    Target::DescriptionList => "DescriptionList",
    Target::DescriptionListName => "description-list-name-value",
    Target::DescriptionListDetailReset => "description-list-reset",
    Target::DescriptionListBordered => "gallery-description-list-bordered",
    Target::DescriptionListReset => "gallery-description-list-reset",
    Target::DescriptionListSeparator => "gallery-description-list-separator",
    Target::DescriptionListVertical => "gallery-description-list-vertical",
    Target::Dock => "Dock",
    Target::DockBottom => "dock-bottom",
    Target::DockExplorer => "dock-explorer",
    Target::DockProblems => "dock-problems",
    Target::DockProblemsPane => "dock-problems-pane",
    Target::DockReset => "dock-reset",
    Target::DockResult => "dock-result",
    Target::DockSplit => "dock-split-target",
    Target::DockTerminal => "dock-terminal",
    Target::FileCommand => "file-command",
    Target::FileMenuCount => "file-menu-count",
    Target::FocusedCommand => "focused-command",
    Target::GalleryCardAccordion => "gallery-card-Accordion",
    Target::GalleryCategory => "gallery-category",
    Target::GalleryChartSignedPlot => "gallery-chart-signed-plot",
    Target::GalleryTabsDetails => "gallery-tabs-details",
    Target::GalleryTabsMore => "gallery-tabs-more",
    Target::GalleryTabsProfile => "gallery-tabs-profile",
    Target::GalleryTabsSelected => "gallery-tabs-selected",
    Target::GridLayout => "GridLayout",
    Target::GridLayoutActivity => "grid-layout-activity",
    Target::GridLayoutColumns => "grid-layout-columns",
    Target::GridLayoutEdit => "grid-layout-edit",
    Target::GridLayoutOccupied => "grid-layout-occupied",
    Target::GridLayoutReset => "grid-layout-reset",
    Target::GridLayoutResult => "grid-layout-result",
    Target::GridLayoutDrop => "grid-layout-target",
    Target::GroupBox => "GroupBox",
    Target::GroupBoxNotices => "group-box-notices",
    Target::GroupBoxReset => "group-box-reset",
    Target::GroupBoxSummaries => "group-box-summaries",
    Target::Icon => "Icon",
    Target::IconReplace => "icon-replace",
    Target::IconReset => "icon-reset",
    Target::IconResult => "icon-result",
    Target::IconSearch => "icon-search",
    Target::Image => "Image",
    Target::ImageDemo => "image-demo",
    Target::ImageDescription => "image-description",
    Target::ImageFail => "image-fail",
    Target::ImageNext => "image-next",
    Target::ImagePrevious => "image-previous",
    Target::ImageReset => "image-reset",
    Target::ImageRetry => "image-retry",
    Target::ImageSample => "image-sample",
    Target::Label => "Label",
    Target::LabelHighlight => "label-highlight",
    Target::LabelMask => "label-mask",
    Target::LabelReset => "label-reset",
    Target::LabelValue => "label-value",
    Target::LanguageAr => "language-ar",
    Target::LanguageEn => "language-en",
    Target::LanguageFr => "language-fr",
    Target::LanguageJa => "language-ja",
    Target::LayoutDirection => "LayoutDirection",
    Target::LayoutDirectionDetails => "layout-direction-details",
    Target::LayoutDirectionFlip => "layout-direction-flip",
    Target::LayoutDirectionOverview => "layout-direction-overview",
    Target::LayoutDirectionReset => "layout-direction-reset",
    Target::LayoutDirectionResult => "layout-direction-result",
    Target::LayoutDirectionSave => "layout-direction-save",
    Target::LiveRegion => "LiveRegion",
    Target::LiveRegionErrorStatus => "live-region-error-status",
    Target::LiveRegionFail => "live-region-fail",
    Target::LiveRegionReset => "live-region-reset",
    Target::LiveRegionSave => "live-region-save",
    Target::LiveRegionSaveStatus => "live-region-save-status",
    Target::Marker => "Marker",
    Target::MarkerBusyIndicator => "marker-busy-indicator",
    Target::MarkerReset => "marker-reset",
    Target::MarkerShimmer => "marker-shimmer",
    Target::MarkerSpinner => "marker-spinner",
    Target::MarkerStatus => "marker-status",
    Target::MissingCommand => "missing-command",
    Target::MissingCounter => "missing-counter",
    Target::NextFile => "next-file",
    Target::OrderQuantity => "order-quantity",
    Target::OrderReceipt => "order-receipt",
    Target::PanelBack => "panel-back",
    Target::PhotoCounter => "photo-counter",
    Target::PhotoOrder => "photo-order",
    Target::PrivateFileName => "private-file-name",
    Target::PrivateName => "private-name",
    Target::QuantityCorrection => "quantity-correction",
    Target::QuantityFeedback => "quantity-feedback",
    Target::QuantityRange => "quantity-range",
    Target::QuantityTrailingText => "quantity-trailing-text",
    Target::RefreshFileList => "refresh-file-list",
    Target::Resizable => "Resizable",
    Target::ResizableCompact => "resizable-compact",
    Target::ResizableDivider => "resizable-divider",
    Target::ResizableReset => "resizable-reset",
    Target::ResizableWidth => "resizable-width",
    Target::RevealTabFocus => "RevealTabFocus",
    Target::RevealTabFocusField1 => "reveal-tab-focus-field-1",
    Target::RevealTabFocusField10 => "reveal-tab-focus-field-10",
    Target::RevealTabFocusField11 => "reveal-tab-focus-field-11",
    Target::RevealTabFocusField12 => "reveal-tab-focus-field-12",
    Target::RevealTabFocusField13 => "reveal-tab-focus-field-13",
    Target::RevealTabFocusField14 => "reveal-tab-focus-field-14",
    Target::RevealTabFocusField2 => "reveal-tab-focus-field-2",
    Target::RevealTabFocusField3 => "reveal-tab-focus-field-3",
    Target::RevealTabFocusField4 => "reveal-tab-focus-field-4",
    Target::RevealTabFocusField5 => "reveal-tab-focus-field-5",
    Target::RevealTabFocusField6 => "reveal-tab-focus-field-6",
    Target::RevealTabFocusField7 => "reveal-tab-focus-field-7",
    Target::RevealTabFocusField8 => "reveal-tab-focus-field-8",
    Target::RevealTabFocusField9 => "reveal-tab-focus-field-9",
    Target::RevealTabFocusReset => "reveal-tab-focus-reset",
    Target::SelectedPhoto => "selected-photo",
    Target::Separator => "Separator",
    Target::SeparatorContextual => "separator-contextual",
    Target::SeparatorDocs => "separator-docs",
    Target::SeparatorHorizontalSample => "separator-horizontal-sample",
    Target::SeparatorOverview => "separator-overview",
    Target::SeparatorReset => "separator-reset",
    Target::SeparatorResult => "separator-result",
    Target::Shell => "Shell",
    Target::ShellActivityFeed => "shell-activity-feed",
    Target::ShellChanges => "shell-changes",
    Target::ShellEvents => "shell-events",
    Target::ShellEventsFeed => "shell-events-feed",
    Target::ShellReset => "shell-reset",
    Target::ShowCatalog => "show-catalog",
    Target::Sidebar => "Sidebar",
    Target::SidebarCurrent => "sidebar-current",
    Target::SidebarFooter => "sidebar-footer",
    Target::SidebarHeader => "sidebar-header",
    Target::SidebarMode => "sidebar-mode",
    Target::SidebarNotes => "sidebar-notes",
    Target::SidebarReset => "sidebar-reset",
    Target::SidebarToggle => "sidebar-toggle",
    Target::StatusBar => "StatusBar",
    Target::StatusBarEnd => "status-bar-end",
    Target::StatusBarLanguage => "status-bar-language",
    Target::StatusBarReset => "status-bar-reset",
    Target::StoryPreviewConcurrentListUpdate => "story-preview-concurrent-list-update",
    Target::StoryPreviewFocusedCommandSecondary => "story-preview-focused-command-secondary",
    Target::StoryPreviewMissingCommandFallback => "story-preview-missing-command-fallback",
    Target::StoryPreviewMissingCounterFallback => "story-preview-missing-counter-fallback",
    Target::StoryPreviewPhotoOrderSecondary => "story-preview-photo-order-secondary",
    Target::StoryPreviewPrivateNameValue => "story-preview-private-name-value",
    Target::StoryPreviewUpdatedListUpdate => "story-preview-updated-list-update",
    Target::StoryQuantityHintQuantityCorrection => "story-quantity-hint-quantity-correction",
    Target::StoryQuantityHintQuantityRange => "story-quantity-hint-quantity-range",
    Target::StoryQuantityHintQuantityTrailingText => {
        "story-quantity-hint-quantity-trailing-text"
    },
    Target::StoryResultsScroll => "story-results-scroll",
    Target::StorySearch => "story-search",
    Target::Tabs => "Tabs",
    Target::TabsDetails => "tabs-details",
    Target::TabsMore => "tabs-more",
    Target::TabsProfile => "tabs-profile",
    Target::TabsReset => "tabs-reset",
    Target::TabsSelected => "tabs-selected",
    Target::TabsSelectionCount => "tabs-selection-count",
    Target::Tag => "Tag",
    Target::TagAppearance => "tag-size",
    Target::TagDanger => "tag-filled-danger",
    Target::TagReset => "sample-reset-tag",
    Target::ThemeColors => "ThemeColors",
    Target::ThemeColorsApply => "theme-colors-apply",
    Target::ThemeColorsCandidate => "theme-colors-candidate",
    Target::ThemeColorsCurrent => "theme-colors-current",
    Target::ThemeColorsPreview => "theme-colors-preview",
    Target::ThemeColorsReset => "theme-colors-reset",
    Target::UpdatedList => "updated-list",
    Target::VisualCase => "visual-case",
    Target::VisualChange => "visual-change",
    Target::VisualDescription => "visual-description",
    Target::VisualImage => "visual-image",
    Target::VisualNext => "visual-next",
    Target::VisualNextImage => "visual-next-image",
    Target::VisualPosition => "visual-position",
    Target::VisualPrevious => "visual-previous",
    Target::VisualRecovery => "visual-recovery",
    Target::Welcome => "Welcome",
    Target::WelcomeOpen => "welcome-open",
    Target::WelcomeParagraph1 => "welcome-paragraph-1",
    Target::WelcomeReset => "welcome-reset",
    Target::WelcomeScroll => "welcome-scroll",
    Target::WorkspaceMenu => "workspace-menu",
    Target::WorkspaceMore => "workspace-more",
    Target::WorkspaceNarrow => "workspace-narrow",
    Target::WorkspaceNotesDraft => "workspace-notes-draft",
    Target::WorkspaceNotesPanel => "workspace-notes-panel",
    Target::WorkspaceOverflow => "workspace-overflow",
    Target::WorkspaceOverflowNotes => "workspace-overflow-notes",
    Target::WorkspaceReturn => "workspace-return",
    Target::WorkspaceSelections => "workspace-selections",
    Target::WorkspaceTabNotes => "workspace-tab-notes",
    Target::WorkspaceTabPhotos => "workspace-tab-photos",
}

use crate::sample_workflows::protocol::{Visual, VisualRoutes};
pub(crate) async fn gallery_session(server: bool) -> impl NavigationRoutes {
    crate::explorer(server).await
}
impl VisualRoutes for HeadlessDesktop {
    fn reveal_card(&mut self, component: Visual) -> Result<(), String> {
        let card = match component {
            Visual::Avatar => "gallery-card-Avatar",
            Visual::Badge => "gallery-card-Badge",
            Visual::Carousel => "gallery-card-Carousel",
            Visual::Chart => "gallery-card-Chart",
            Visual::DescriptionList => "gallery-card-DescriptionList",
            Visual::Icon => "gallery-card-Icon",
            Visual::Image => "gallery-card-Image",
            Visual::Marker => "gallery-card-Marker",
            Visual::Tag => "gallery-card-Tag",
        };
        reveal(self, "component-results-scroll", card)
    }
    fn reveal_example(&mut self, component: Visual) -> Result<(), String> {
        let control = match component {
            Visual::Avatar => "avatar-current-size",
            Visual::Badge => "badge-current-size",
            Visual::Carousel => "carousel-horizontal-next",
            Visual::Chart => "chart-area-stacked-plot",
            Visual::DescriptionList => "description-list-sample",
            Visual::Icon => "icon-search",
            Visual::Image => "image-fail",
            Visual::Marker => "marker-sample",
            Visual::Tag => "tag-filled-danger",
        };
        reveal(self, "panel-detail-scroll", control)
    }
}

use crate::sample_workflows::protocol::{NavigationExample, NavigationRoutes};
impl NavigationRoutes for HeadlessDesktop {
    fn find_navigation_card(&mut self, example: NavigationExample) -> Result<(), String> {
        let card = match example {
            NavigationExample::Accordion => "gallery-card-Accordion",
            NavigationExample::Breadcrumb => "gallery-card-Breadcrumb",
            NavigationExample::Collapsible => "gallery-card-Collapsible",
            NavigationExample::Dock => "gallery-card-Dock",
            NavigationExample::GridLayout => "gallery-card-GridLayout",
            NavigationExample::GroupBox => "gallery-card-GroupBox",
            NavigationExample::Resizable => "gallery-card-Resizable",
            NavigationExample::Separator => "gallery-card-Separator",
            NavigationExample::Shell => "gallery-card-Shell",
            NavigationExample::Sidebar => "gallery-card-Sidebar",
            NavigationExample::StatusBar => "gallery-card-StatusBar",
            NavigationExample::Tabs => "gallery-card-Tabs",
            NavigationExample::Welcome => "gallery-card-Welcome",
            NavigationExample::RevealTabFocus => "gallery-card-RevealTabFocus",
        };
        reveal(self, "component-results-scroll", card)
    }
    fn show_navigation_example(&mut self, example: NavigationExample) -> Result<(), String> {
        let target = match example {
            NavigationExample::Accordion => "accordion-accessible",
            NavigationExample::Breadcrumb => "breadcrumb-documents",
            NavigationExample::Collapsible => "collapsible-order",
            NavigationExample::Dock => "dock-bottom",
            NavigationExample::GridLayout => "grid-layout-edit",
            NavigationExample::GroupBox => "group-box-notices",
            NavigationExample::Resizable => "resizable-divider",
            NavigationExample::Separator => "separator-docs",
            NavigationExample::Shell => "shell-events",
            NavigationExample::Sidebar => "sidebar-notes",
            NavigationExample::StatusBar => "status-bar-end",
            NavigationExample::Tabs => "tabs-details",
            NavigationExample::Welcome => "welcome-open",
            NavigationExample::RevealTabFocus => "reveal-tab-focus-field-14",
        };
        reveal(self, "panel-detail-scroll", target)
    }
    fn finish_navigation_example(&mut self, example: NavigationExample) {
        if matches!(example, NavigationExample::Accordion) {
            self.set_reduce_motion(false);
        }
    }
}
