//! Translate sample actions and observations into native desktop operations.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use crate::{
    sample_workflows::protocol::{Action, Key, Media, Priority, SampleRoutes, Target, Viewport},
    type_into,
};

impl SampleRoutes for HeadlessDesktop {
    async fn act(&mut self, action: Action) -> bool {
        perform(self, action)
    }

    async fn text(&mut self, target: Target) -> Option<String> {
        self.named_text(target_name(target))
    }

    async fn shown(&mut self, target: Target) -> bool {
        self.named_bounds(target_name(target)).is_some()
    }

    async fn checked(&mut self, target: Target) -> Option<bool> {
        self.checked_flag(target_name(target))
    }

    async fn selected(&mut self, target: Target) -> Option<bool> {
        self.selected_flag(target_name(target))
    }

    async fn focused(&mut self, target: Target) -> bool {
        self.focused_name().as_deref() == Some(target_name(target))
    }

    async fn in_view(&mut self, target: Target) -> bool {
        self.focus_row_is_visible(target_name(target))
    }

    async fn accessible_text(&mut self, text: &str) -> bool {
        self.current_accessibility_tree()
            .expect("Read the sample accessibility tree")
            .contains(text)
    }

    async fn priority(&mut self, target: Target) -> Option<Priority> {
        match format!("{:?}", self.live_priority(target_name(target))).as_str() {
            "Some(Polite)" => Some(Priority::Polite),
            "Some(Assertive)" => Some(Priority::Assertive),
            _ => None,
        }
    }

    async fn value(&mut self, target: Target) -> Option<String> {
        self.named_value(target_name(target))
    }

    async fn draft(&mut self, target: Target) -> Option<String> {
        self.draft_value(target_name(target))
    }

    async fn fallback(&mut self, target: Target) -> Option<String> {
        self.image_fallback(target_name(target))
    }

    async fn media(&mut self, target: Target) -> Option<Media> {
        match self.image_source(target_name(target)).as_deref() {
            Some("/explorer-media/visits.png") => Some(Media::Visits),
            Some("/explorer-media/trend.png") => Some(Media::Trend),
            Some("/explorer-media/shares.png") => Some(Media::Shares),
            Some("/explorer-media/unavailable.png") => Some(Media::Unavailable),
            _ => None,
        }
    }

    async fn clipboard(&mut self) -> Option<String> {
        self.clipboard_text()
    }

    async fn guide(&mut self, target: Target) -> Option<String> {
        self.plot_guide_label(target_name(target))
    }
}

pub(crate) fn perform(desktop: &mut HeadlessDesktop, action: Action) -> bool {
    let accepted = match action {
        Action::Enter(target) | Action::Reject(target) => desktop.enter_named(target_name(target)),
        Action::Invoke(target) => desktop.invoke_named(target_name(target)),
        Action::Focus(target) => desktop.focus_named(target_name(target)),
        Action::Pointer(target) => {
            let name = target_name(target);
            let point = desktop.named_bounds(name).expect(name).center();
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
            let start = desktop.named_bounds(from).expect(from).center();
            let finish = desktop.named_bounds(to).expect(to).center();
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
            let viewport = desktop.named_bounds(scroller).expect(scroller);
            let item = desktop.named_bounds(target).expect(target);
            desktop.scroll_to_offset(scroller, viewport.center().y - item.center().y);
            true
        }
        Action::ScrollIntroduction => {
            let viewport = desktop
                .named_bounds("welcome-scroll")
                .expect("Show the introduction");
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
    assert_eq!(desktop.surface_error(), None, "{action:?}");
    accepted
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

fn target_name(target: Target) -> &'static str {
    match target {
        Target::Accordion => "Accordion",
        Target::AccordionLocked => "accordion-locked",
        Target::AccordionLockedContent => "accordion-locked-content",
        Target::AccordionNotices => "accordion-notices",
        Target::AccordionReset => "accordion-reset",
        Target::AccordionRich => "accordion-rich",
        Target::AccordionRichContent => "accordion-rich-content",
        Target::Avatar => "Avatar",
        Target::AvatarFail => "avatar-fail",
        Target::AvatarJason => "avatar-jason",
        Target::AvatarOverflow => "avatar-overflow",
        Target::AvatarOverflowCount => "avatar-overflow-count",
        Target::AvatarReset => "avatar-reset",
        Target::Badge => "Badge",
        Target::BadgeAvailable => "badge-available",
        Target::BadgeCount => "badge-count",
        Target::BadgePinned => "badge-pinned",
        Target::BadgeReset => "badge-reset",
        Target::BadgeUnread => "badge-unread",
        Target::Breadcrumb => "Breadcrumb",
        Target::BreadcrumbCurrent => "breadcrumb-current",
        Target::BreadcrumbDocuments => "breadcrumb-documents",
        Target::BreadcrumbReset => "breadcrumb-reset",
        Target::BreadcrumbResult => "breadcrumb-result",
        Target::Carousel => "Carousel",
        Target::CarouselLoop => "carousel-loop",
        Target::CarouselMultiple => "carousel-multiple",
        Target::CarouselNext => "carousel-next",
        Target::CarouselPageThree => "carousel-page-three",
        Target::CarouselPrevious => "carousel-previous",
        Target::CarouselReset => "carousel-reset",
        Target::CarouselTrend => "carousel-trend",
        Target::CarouselVisits => "carousel-visits",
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
        Target::ChartReset => "chart-reset",
        Target::ChartStackedPlot => "chart-stacked-plot",
        Target::ChartTuesday => "chart-tuesday",
        Target::ChartUpdate => "chart-update",
        Target::ChartVisitSummary => "chart-visit-summary",
        Target::Collapsible => "Collapsible",
        Target::CollapsibleInner => "collapsible-inner",
        Target::CollapsibleInnerContent => "collapsible-inner-content",
        Target::CollapsibleOuter => "collapsible-outer",
        Target::CollapsibleReset => "collapsible-reset",
        Target::ComponentResultsScroll => "component-results-scroll",
        Target::ComponentSearch => "component-search",
        Target::ConcurrentList => "concurrent-list",
        Target::DescriptionList => "DescriptionList",
        Target::DescriptionListBordered => "description-list-bordered",
        Target::DescriptionListReset => "description-list-reset",
        Target::DescriptionListSeparator => "description-list-separator",
        Target::DescriptionListVertical => "description-list-vertical",
        Target::Dock => "Dock",
        Target::DockBottom => "dock-bottom",
        Target::DockExplorer => "dock-explorer",
        Target::DockProblems => "dock-problems",
        Target::DockProblemsPane => "dock-problems-pane",
        Target::DockReset => "dock-reset",
        Target::DockResult => "dock-result",
        Target::DockSplitTarget => "dock-split-target",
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
        Target::GridLayoutTarget => "grid-layout-target",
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
        }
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
        Target::TagAppearance => "tag-appearance",
        Target::TagDanger => "tag-danger",
        Target::TagReset => "tag-reset",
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
}
