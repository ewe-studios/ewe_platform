//! Flat and sectioned list models with search, selection, lazy loading, and drag reordering.

use alloc::{
    borrow::Cow,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::num::{NonZeroU32, NonZeroUsize};

use foundation_ui_traits::Html;

use super::{KeyedRows, VirtualList};
use crate::{
    components::Button,
    shared::rows::{
        VirtualListViewport, LIST_DRAGGABLE_CLASS, LIST_RECORD_CLASS, LIST_VIEWPORT_CLASS,
    },
};

/// A collection with a stable row key, caller-defined action and searchable labels.
#[derive(Clone, Debug)]
pub struct List {
    rows: KeyedRows,
    query: String,
    viewport: Option<VirtualList>,
}

impl List {
    /// Create a list with named rows in input order.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        rows: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            rows: KeyedRows::new(name, rows, action),
            query: String::new(),
            viewport: None,
        }
    }

    /// Keep this list in a named viewport and bind its range action.
    #[must_use]
    pub fn with_viewport(
        mut self,
        name: impl Into<Cow<'static, str>>,
        length: NonZeroUsize,
        height: NonZeroU32,
        action: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.viewport = Some(
            VirtualList::new(name, length, self.rows.action.clone()).with_viewport(height, action),
        );
        self
    }

    /// Reveal the named visible row without changing selection.
    pub fn reveal(&mut self, key: &str) -> bool {
        let index = self.filtered().position(|(candidate, _)| candidate == key);
        self.viewport
            .as_mut()
            .zip(index)
            .is_some_and(|(viewport, index)| viewport.reveal_index(index))
    }

    /// Apply the measured viewport range to this list.
    pub fn update_viewport(&mut self, request: VirtualListViewport) -> bool {
        let count = self.filtered().count();
        self.viewport
            .as_mut()
            .is_some_and(|viewport| viewport.update_range(count, request))
    }

    /// Show only rows whose label contains the query without regard to case.
    pub fn filter(&mut self, query: &str) {
        let query = query.to_lowercase();
        if self.query != query {
            self.query = query;
            if let Some(viewport) = self.viewport.as_mut() {
                viewport.first_page();
            }
        }
    }

    /// Select a different row if it is visible.
    pub fn select(&mut self, key: &str) -> bool {
        let visible = self.filtered().any(|(candidate, _)| candidate == key);
        visible && self.rows.choose(key)
    }

    /// Render the visible rows in input order.
    #[must_use]
    pub fn render(&self) -> Html {
        if let Some(viewport) = self.viewport.as_ref() {
            let rows = self.filtered().collect::<Vec<_>>();
            viewport.render_window(rows.len(), |index| {
                let (key, label) = rows[index];
                Button::new(key.clone(), label.clone(), self.rows.action.clone())
                    .with_value(key.clone())
                    .with_selected(self.rows.selected.as_ref() == Some(key))
                    .render(true)
            })
        } else {
            self.rows.render(self.filtered())
        }
    }

    fn filtered(&self) -> impl Iterator<Item = &(String, String)> {
        self.rows
            .rows
            .iter()
            .filter(|(_, label)| label.to_lowercase().contains(&self.query))
    }
}

/// A single company quote record inside a sectioned list.
#[derive(Clone, Debug, PartialEq)]
pub struct ListCompany {
    /// Stable record key across sorting, filtering, and dragging.
    pub id: String,
    /// Original zero-based industry section index.
    pub section_index: usize,
    /// Industry heading displayed above the section's rows.
    pub industry: String,
    /// Company display name matched during search.
    pub name: String,
    /// Current share price in decimal currency units.
    pub price: f64,
    /// Fractional change ratio (for example `-0.1112` renders as `-11.12%`).
    pub change_ratio: f64,
}

impl ListCompany {
    /// Create a company record from raw price and percentage change (`-11.12` means `-11.12%`).
    #[must_use]
    pub fn from_percent(
        id: impl Into<String>,
        section_index: usize,
        industry: impl Into<String>,
        name: impl Into<String>,
        price: f64,
        change_percent: f64,
    ) -> Self {
        Self {
            id: id.into(),
            section_index,
            industry: industry.into(),
            name: name.into(),
            price,
            change_ratio: change_percent / 100.0,
        }
    }

    /// Format the current price with two decimal places.
    #[must_use]
    pub fn formatted_price(&self) -> String {
        format!("{:.2}", self.price)
    }

    /// Return the change sign (`1` positive, `-1` negative, `0` neutral).
    #[must_use]
    pub fn change_sign(&self) -> i8 {
        let percent = self.change_ratio * 100.0;
        if percent >= 0.005 {
            1
        } else if percent <= -0.005 {
            -1
        } else {
            0
        }
    }

    /// Format the change percentage without a leading plus sign.
    #[must_use]
    pub fn formatted_change(&self) -> String {
        let percent = self.change_ratio * 100.0;
        if percent.abs() < 0.005 {
            String::from("0.00%")
        } else {
            format!("{percent:.2}%")
        }
    }
}

/// Interactive options toggled from the list Options menu.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "List options represent five independent menu toggles"
)]
pub struct ListOptions {
    /// Allow click and arrow selection.
    pub selectable: bool,
    /// Show the search input inside the list frame.
    pub searchable: bool,
    /// Replace rows with three loading skeleton placeholders.
    pub loading: bool,
    /// Append batches of 200 records near the end up to 6,000 source records.
    pub lazy_load: bool,
    /// Allow dragging rows within and across sections.
    pub draggable: bool,
}

impl Default for ListOptions {
    fn default() -> Self {
        Self {
            selectable: true,
            searchable: true,
            loading: false,
            lazy_load: false,
            draggable: false,
        }
    }
}

/// A visible grouped industry section.
#[derive(Clone, Debug, PartialEq)]
pub struct ListSectionGroup {
    /// Original zero-based section index.
    pub section_index: usize,
    /// Industry heading label.
    pub industry: String,
    /// Visible company rows in display order.
    pub rows: Vec<ListCompany>,
}

/// A flattened visual entry inside the sectioned list viewport.
#[derive(Clone, Debug, PartialEq)]
pub enum ListEntry {
    /// Industry section header with folder icon and `(section: N)`.
    Header {
        /// Original zero-based section index.
        section_index: usize,
        /// Industry title.
        industry: String,
    },
    /// Company row with name, price, and signed percentage change.
    Row {
        /// Record identity.
        record: ListCompany,
    },
    /// Section total footer reading `Total N items in section.`.
    Footer {
        /// Original zero-based section index.
        section_index: usize,
        /// Visible count in this section.
        count: usize,
    },
}

/// Style classes required when rendering a `SectionedListState`.
#[derive(Clone, Copy, Debug)]
pub struct SectionedListClasses<'a> {
    /// Class on the outer `Scroll` viewport.
    pub viewport: &'a str,
    /// Class on each industry section header row.
    pub header: &'a str,
    /// Class on the folder icon in each header.
    pub header_icon: &'a str,
    /// Class on the industry title text.
    pub header_title: &'a str,
    /// Class on each company row button.
    pub row: &'a str,
    /// Class added to the selected row.
    pub row_selected: &'a str,
    /// Class added to a right-clicked row when it is not the primary selection.
    pub row_secondary: &'a str,
    /// Class on the row's inner horizontal layout.
    pub row_inner: &'a str,
    /// Class on the company name text.
    pub row_name: &'a str,
    /// Class on the right-aligned price column.
    pub row_price: &'a str,
    /// Class on positive change text.
    pub change_gain: &'a str,
    /// Class on negative change text.
    pub change_loss: &'a str,
    /// Class on neutral `0.00%` change text.
    pub change_flat: &'a str,
    /// Class on each section total footer.
    pub footer: &'a str,
    /// Class on the centered empty view container.
    pub empty_box: &'a str,
    /// Class on the centered empty inbox icon.
    pub empty_icon: &'a str,
    /// Class on each loading skeleton row.
    pub loading_row: &'a str,
    /// Class on the upper loading skeleton bar.
    pub loading_bar_long: &'a str,
    /// Class on the lower loading skeleton bar.
    pub loading_bar_short: &'a str,
}

/// Stateful controller for a grouped, searchable, virtualized, and draggable list.
#[derive(Clone, Debug)]
pub struct SectionedListState {
    source: Vec<ListCompany>,
    suppressed_sections: Vec<usize>,
    sections: Vec<ListSectionGroup>,
    query: String,
    options: ListOptions,
    selected_id: Option<String>,
    right_clicked_id: Option<String>,
    confirmed_id: Option<String>,
    refreshed: bool,
    lazy_batches_loaded: usize,
    pending_lazy_load: bool,
    lazy_batch_size: usize,
    lazy_threshold: usize,
    lazy_stop_total: usize,
    viewport: VirtualList,
    scroll_action: Cow<'static, str>,
    row_action: Cow<'static, str>,
    drag_action: Cow<'static, str>,
}

impl SectionedListState {
    /// Create a sectioned list controller with explicit source records and suppressed sections.
    #[must_use]
    pub fn new(
        viewport_id: impl Into<Cow<'static, str>>,
        source: Vec<ListCompany>,
        suppressed_sections: Vec<usize>,
        viewport_limit: NonZeroUsize,
        row_height: NonZeroU32,
    ) -> Self {
        let viewport_id = viewport_id.into();
        let viewport = VirtualList::new(viewport_id, viewport_limit, "")
            .with_viewport(row_height, "")
            .with_auto_hide_scrollbars(true);
        let mut state = Self {
            source,
            suppressed_sections,
            sections: Vec::new(),
            query: String::new(),
            options: ListOptions::default(),
            selected_id: None,
            right_clicked_id: None,
            confirmed_id: None,
            refreshed: false,
            lazy_batches_loaded: 0,
            pending_lazy_load: false,
            lazy_batch_size: 200,
            lazy_threshold: 150,
            lazy_stop_total: 6000,
            viewport,
            scroll_action: Cow::Borrowed(""),
            row_action: Cow::Borrowed(""),
            drag_action: Cow::Borrowed(""),
        };
        state.rebuild_sections();
        state
    }

    /// Configure action names on a freshly constructed sectioned list.
    #[must_use]
    pub fn with_actions(
        mut self,
        scroll_action: impl Into<Cow<'static, str>>,
        row_action: impl Into<Cow<'static, str>>,
        drag_action: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.set_actions(scroll_action, row_action, drag_action);
        self
    }

    /// Return the active query string.
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Return the current option flags.
    #[must_use]
    pub const fn options(&self) -> ListOptions {
        self.options
    }

    /// Return the currently selected record ID.
    #[must_use]
    pub fn selected_id(&self) -> Option<&str> {
        self.selected_id.as_deref()
    }

    /// Update action references for local or signed server rendering.
    pub fn set_actions(
        &mut self,
        scroll_action: impl Into<Cow<'static, str>>,
        row_action: impl Into<Cow<'static, str>>,
        drag_action: impl Into<Cow<'static, str>>,
    ) {
        self.scroll_action = scroll_action.into();
        self.row_action = row_action.into();
        self.drag_action = drag_action.into();
        self.viewport
            .set_actions(self.row_action.clone(), self.scroll_action.clone());
    }

    /// Return the currently right-clicked record ID.
    #[must_use]
    pub fn right_clicked_id(&self) -> Option<&str> {
        self.right_clicked_id.as_deref()
    }

    /// Return the last confirmed record ID.
    #[must_use]
    pub fn confirmed_id(&self) -> Option<&str> {
        self.confirmed_id.as_deref()
    }

    /// Return the current source record count (including suppressed sections).
    #[must_use]
    pub fn source_len(&self) -> usize {
        self.source.len()
    }

    /// Return true when a lazy load batch timer is pending.
    #[must_use]
    pub const fn is_lazy_load_pending(&self) -> bool {
        self.pending_lazy_load
    }

    /// Return true after the initial price refresh has completed.
    #[must_use]
    pub const fn is_refreshed(&self) -> bool {
        self.refreshed
    }

    /// Return the visible grouped sections.
    #[must_use]
    pub fn sections(&self) -> &[ListSectionGroup] {
        &self.sections
    }

    /// Return the flattened visible entries in display order.
    #[must_use]
    pub fn entries(&self) -> Vec<ListEntry> {
        let mut entries = Vec::new();
        for section in &self.sections {
            entries.push(ListEntry::Header {
                section_index: section.section_index,
                industry: section.industry.clone(),
            });
            for row in &section.rows {
                entries.push(ListEntry::Row {
                    record: row.clone(),
                });
            }
            entries.push(ListEntry::Footer {
                section_index: section.section_index,
                count: section.rows.len(),
            });
        }
        entries
    }

    /// Return the currently rendered range of flattened entries.
    #[must_use]
    pub fn visible_entry_range(&self) -> core::ops::Range<usize> {
        let total = self.entries().len();
        self.viewport.visible_range(total)
    }

    /// Configure batch size, proximity threshold, and stop total for lazy loading.
    pub const fn configure_lazy_load(
        &mut self,
        batch_size: usize,
        threshold: usize,
        stop_total: usize,
    ) {
        self.lazy_batch_size = batch_size;
        self.lazy_threshold = threshold;
        self.lazy_stop_total = stop_total;
    }

    /// Replace the source records and rebuild sections without changing query or options.
    pub fn replace_source(&mut self, source: Vec<ListCompany>) {
        self.source = source;
        self.rebuild_sections();
    }

    /// Apply a new query, rebuilding the original section grouping from source.
    pub fn set_query(&mut self, query: &str) {
        self.query = query.to_string();
        self.rebuild_sections();
        let trimmed = self.query.trim();
        if trimmed.is_empty() {
            if self.options.selectable && self.selected_id.is_none() {
                self.selected_id = self.first_visible_row_id();
            }
        } else if self.options.selectable {
            self.selected_id = self.first_visible_row_id();
        } else if self.selected_id.is_some()
            && !self
                .selected_id
                .as_deref()
                .is_some_and(|id| self.has_visible_row(id))
        {
            self.selected_id = None;
        }
        if self.first_visible_row_id().is_none() {
            self.selected_id = None;
        }
        self.right_clicked_id = None;
        self.viewport.jump_to_top();
    }

    /// Clear the search query and select the first visible row when selection is enabled.
    pub fn clear_search(&mut self) {
        self.query.clear();
        self.rebuild_sections();
        self.selected_id = if self.options.selectable {
            self.first_visible_row_id()
        } else {
            None
        };
        self.right_clicked_id = None;
        self.viewport.jump_to_top();
    }

    /// Toggle one of the five list options.
    pub fn toggle_option(&mut self, key: &str) -> bool {
        match key {
            "selectable" => self.options.selectable = !self.options.selectable,
            "searchable" => self.options.searchable = !self.options.searchable,
            "loading" => self.options.loading = !self.options.loading,
            "lazy-load" => {
                self.options.lazy_load = !self.options.lazy_load;
                if self.options.lazy_load {
                    let total = self.entries().len();
                    let visible_end = self.viewport.visible_range(total).end;
                    self.evaluate_lazy_load(visible_end, total);
                }
            }
            "draggable" => self.options.draggable = !self.options.draggable,
            _ => return false,
        }
        true
    }

    /// Scroll to the first visible entry without changing selection.
    pub fn go_top(&mut self) {
        if !self.entries().is_empty() {
            self.viewport.jump_to_top();
        }
    }

    /// Scroll to the currently selected row, or keep position if none is selected.
    pub fn go_selected(&mut self) -> bool {
        let Some(selected) = self.selected_id.as_deref() else {
            return false;
        };
        let entries = self.entries();
        let Some(index) = entries.iter().position(|entry| {
            matches!(entry, ListEntry::Row { record } if record.id == selected)
        }) else {
            return false;
        };
        self.viewport.center_row(entries.len(), index)
    }

    /// Center the row at zero-based `(section_index, row_index)`, or keep position if missing.
    pub fn go_section_row(&mut self, section_index: usize, row_index: usize) -> bool {
        let Some(section) = self
            .sections
            .iter()
            .find(|group| group.section_index == section_index)
        else {
            return false;
        };
        let Some(target) = section.rows.get(row_index) else {
            return false;
        };
        let entries = self.entries();
        let Some(index) = entries.iter().position(|entry| {
            matches!(entry, ListEntry::Row { record } if record.id == target.id)
        }) else {
            return false;
        };
        self.viewport.center_row(entries.len(), index)
    }

    /// Scroll to the last visible entry without changing selection.
    pub fn go_bottom(&mut self) -> bool {
        let entries = self.entries();
        if entries.is_empty() {
            return false;
        }
        let jumped = self.viewport.jump_to_bottom(entries.len());
        self.evaluate_lazy_load(entries.len(), entries.len());
        jumped
    }

    /// Select a visible row when selection is enabled and loading is off.
    pub fn select_row(&mut self, id: &str) -> bool {
        if !self.options.selectable || self.options.loading || !self.has_visible_row(id) {
            return false;
        }
        self.selected_id = Some(id.to_owned());
        self.right_clicked_id = None;
        true
    }

    /// Record a secondary right-click highlight without changing primary selection.
    pub fn right_click_row(&mut self, id: &str) -> bool {
        if !self.has_visible_row(id) {
            return false;
        }
        self.right_clicked_id = Some(id.to_owned());
        true
    }

    /// Clear the secondary right-click highlight.
    pub fn clear_right_click(&mut self) {
        self.right_clicked_id = None;
    }

    /// Move selection up or down across non-empty groups and wrap at the ends.
    pub fn step_selection(&mut self, down: bool) -> bool {
        if !self.options.selectable || self.options.loading {
            return false;
        }
        let ids: Vec<String> = self
            .sections
            .iter()
            .flat_map(|group| group.rows.iter().map(|row| row.id.clone()))
            .collect();
        if ids.is_empty() {
            return false;
        }
        let next = match self
            .selected_id
            .as_deref()
            .and_then(|cur| ids.iter().position(|id| id == cur))
        {
            None => {
                if down {
                    0
                } else {
                    ids.len() - 1
                }
            }
            Some(index) => {
                if down {
                    (index + 1) % ids.len()
                } else if index == 0 {
                    ids.len() - 1
                } else {
                    index - 1
                }
            }
        };
        self.selected_id = Some(ids[next].clone());
        self.right_clicked_id = None;
        true
    }

    /// Confirm the current selection without modifying rows or query.
    pub fn confirm_selection(&mut self) -> bool {
        let Some(selected) = self.selected_id.clone() else {
            return false;
        };
        self.confirmed_id = Some(selected);
        true
    }

    /// Clear selection on Escape while preserving rows and filter.
    pub fn cancel_selection(&mut self) -> bool {
        let had = self.selected_id.is_some() || self.right_clicked_id.is_some();
        self.selected_id = None;
        self.right_clicked_id = None;
        had
    }

    /// Update the measured viewport range and schedule lazy loading if within threshold.
    pub fn update_viewport(&mut self, request: VirtualListViewport) -> bool {
        let entries = self.entries();
        let total = entries.len();
        let changed = self.viewport.update_range(total, request);
        self.evaluate_lazy_load(request.end().min(total), total);
        changed
    }

    fn evaluate_lazy_load(&mut self, visible_end: usize, total_entries: usize) {
        if !self.options.lazy_load
            || self.options.loading
            || self.pending_lazy_load
            || self.source.len() >= self.lazy_stop_total
            || total_entries == 0
        {
            return;
        }
        let remaining = total_entries.saturating_sub(visible_end);
        if remaining <= self.lazy_threshold {
            self.pending_lazy_load = true;
        }
    }

    /// Apply a completed lazy-load batch using the provided records.
    pub fn apply_lazy_batch(&mut self, batch: Vec<ListCompany>) -> usize {
        self.pending_lazy_load = false;
        if self.source.len() >= self.lazy_stop_total {
            return 0;
        }
        let mut added = 0;
        let query = self.query.trim().to_lowercase();
        for record in batch {
            if self.source.iter().any(|existing| existing.id == record.id) {
                continue;
            }
            let matches = query.is_empty() || record.name.to_lowercase().contains(&query);
            let suppressed = self.suppressed_sections.contains(&record.section_index);
            self.source.push(record.clone());
            added += 1;
            if matches && !suppressed {
                if let Some(group) = self
                    .sections
                    .iter_mut()
                    .find(|group| group.section_index == record.section_index)
                {
                    group.rows.push(record);
                } else {
                    self.sections.push(ListSectionGroup {
                        section_index: record.section_index,
                        industry: record.industry.clone(),
                        rows: vec![record],
                    });
                }
            }
        }
        self.lazy_batches_loaded += 1;
        added
    }

    /// Generate and append the next default batch of 200 records.
    pub fn complete_default_lazy_load(&mut self) -> usize {
        if !self.pending_lazy_load {
            return 0;
        }
        let start = self.source.len();
        if start >= self.lazy_stop_total {
            self.pending_lazy_load = false;
            return 0;
        }
        let batch = (0..self.lazy_batch_size)
            .map(|offset| {
                let index = start + offset;
                let (section_index, industry) = match index % 4 {
                    0 => (1, "Staffing and Recruiting"),
                    1 => (4, "Commercial Real Estate"),
                    2 => (5, "Program Development"),
                    _ => (6, "Fine Art"),
                };
                let label_num = index + 1;
                ListCompany::from_percent(
                    format!("lazy-{label_num}"),
                    section_index,
                    industry,
                    format!("Batch Studio {label_num}"),
                    40.0 + f64::from(u32::try_from(offset % 25).unwrap_or(0)),
                    if offset % 2 == 0 { 4.25 } else { -2.15 },
                )
            })
            .collect();
        self.apply_lazy_batch(batch)
    }

    /// Refresh prices and changes once while preserving company names, industries, and order.
    pub fn apply_quote_refresh(&mut self, updates: &[(String, f64, f64)]) -> bool {
        if self.refreshed {
            return false;
        }
        for record in &mut self.source {
            if let Some((_, price, change_percent)) =
                updates.iter().find(|(id, _, _)| id == &record.id)
            {
                record.price = *price;
                record.change_ratio = *change_percent / 100.0;
            }
        }
        for group in &mut self.sections {
            for row in &mut group.rows {
                if let Some((_, price, change_percent)) =
                    updates.iter().find(|(id, _, _)| id == &row.id)
                {
                    row.price = *price;
                    row.change_ratio = *change_percent / 100.0;
                }
            }
        }
        self.refreshed = true;
        true
    }

    /// Perform the one-shot initial price refresh with deterministic adjustments.
    pub fn complete_initial_refresh(&mut self) -> bool {
        if self.refreshed {
            return false;
        }
        let updates: Vec<(String, f64, f64)> = self
            .source
            .iter()
            .enumerate()
            .map(|(idx, record)| {
                let delta = if idx % 2 == 0 { 1.25 } else { -0.85 };
                let next_price = (record.price + delta).max(1.0);
                let next_pct = (record.change_ratio * 100.0) + delta;
                (record.id.clone(), next_price, next_pct)
            })
            .collect();
        self.apply_quote_refresh(&updates)
    }

    /// Move `dragged_id` before or after `target_id` when dragging is enabled.
    pub fn move_row(&mut self, dragged_id: &str, target_id: &str, after: bool) -> bool {
        if !self.options.draggable || self.options.loading || dragged_id == target_id {
            return false;
        }
        let Some((src_sec, src_idx)) = self.find_row_pos(dragged_id) else {
            return false;
        };
        let Some((dst_sec, dst_idx)) = self.find_row_pos(target_id) else {
            return false;
        };
        if src_sec == dst_sec
            && (dst_idx == src_idx
                || (!after && dst_idx == src_idx + 1)
                || (after && dst_idx + 1 == src_idx))
        {
            return false;
        }

        let mut item = self.sections[src_sec].rows.remove(src_idx);
        let dst_section_index = self.sections[dst_sec].section_index;
        let dst_industry = self.sections[dst_sec].industry.clone();
        item.section_index = dst_section_index;
        item.industry = dst_industry;

        let mut insert_idx = if after { dst_idx + 1 } else { dst_idx };
        if src_sec == dst_sec && src_idx < insert_idx {
            insert_idx = insert_idx.saturating_sub(1);
        }
        self.sections[dst_sec].rows.insert(insert_idx, item);

        if self.sections[src_sec].rows.is_empty() {
            self.sections.remove(src_sec);
        }
        true
    }

    fn find_row_pos(&self, id: &str) -> Option<(usize, usize)> {
        for (sec_idx, section) in self.sections.iter().enumerate() {
            if let Some(row_idx) = section.rows.iter().position(|row| row.id == id) {
                return Some((sec_idx, row_idx));
            }
        }
        None
    }

    fn first_visible_row_id(&self) -> Option<String> {
        self.sections
            .first()
            .and_then(|group| group.rows.first())
            .map(|row| row.id.clone())
    }

    fn has_visible_row(&self, id: &str) -> bool {
        self.sections
            .iter()
            .any(|group| group.rows.iter().any(|row| row.id == id))
    }

    fn rebuild_sections(&mut self) {
        let query = self.query.trim().to_lowercase();
        let mut groups: Vec<ListSectionGroup> = Vec::new();
        for record in &self.source {
            if self.suppressed_sections.contains(&record.section_index) {
                continue;
            }
            if !query.is_empty() && !record.name.to_lowercase().contains(&query) {
                continue;
            }
            if let Some(group) = groups
                .iter_mut()
                .find(|group| group.section_index == record.section_index)
            {
                group.rows.push(record.clone());
            } else {
                groups.push(ListSectionGroup {
                    section_index: record.section_index,
                    industry: record.industry.clone(),
                    rows: vec![record.clone()],
                });
            }
        }
        self.sections = groups;
    }

    /// Render the grouped list viewport, loading skeletons, or empty view.
    #[must_use]
    pub fn render(
        &self,
        prefix: &str,
        folder_icon: &str,
        empty_icon: &str,
        classes: &SectionedListClasses<'_>,
        attach_state: bool,
    ) -> Html {
        if self.options.loading {
            return Self::render_loading(prefix, classes);
        }

        let entries = self.entries();
        if entries.is_empty() {
            return Self::render_empty(prefix, empty_icon, classes);
        }

        let mut viewport = self
            .viewport
            .clone()
            .with_utility_classes(format!("{LIST_VIEWPORT_CLASS} {}", classes.viewport));
        if attach_state {
            viewport = viewport.with_action_state();
        }
        viewport.render_range(entries.len(), |index| match &entries[index] {
            ListEntry::Header {
                section_index,
                industry,
            } => Self::render_header_entry(prefix, folder_icon, classes, *section_index, industry),
            ListEntry::Row { record } => {
                self.render_row_entry(prefix, classes, attach_state, record)
            }
            ListEntry::Footer {
                section_index,
                count,
            } => Self::render_footer_entry(prefix, classes, *section_index, *count),
        })
    }

    fn render_loading(prefix: &str, classes: &SectionedListClasses<'_>) -> Html {
        let mut box_node = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{prefix}-loading").into()),
                ("class".into(), String::from(classes.empty_box).into()),
            ],
            false,
        );
        for index in 0..3 {
            let mut row = Html::view_element(
                "Stack",
                vec![
                    ("id".into(), format!("{prefix}-loading-row-{index}").into()),
                    ("enabled".into(), "false".into()),
                    ("class".into(), String::from(classes.loading_row).into()),
                ],
                false,
            );
            let bar1 = Html::view_element(
                "Stack",
                vec![
                    (
                        "id".into(),
                        format!("{prefix}-loading-row-{index}-bar-1").into(),
                    ),
                    ("class".into(), String::from(classes.loading_bar_long).into()),
                ],
                false,
            );
            let bar2 = Html::view_element(
                "Stack",
                vec![
                    (
                        "id".into(),
                        format!("{prefix}-loading-row-{index}-bar-2").into(),
                    ),
                    ("class".into(), String::from(classes.loading_bar_short).into()),
                ],
                false,
            );
            row.children.extend([bar1, bar2]);
            box_node.children.push(row);
        }
        box_node
    }

    fn render_empty(prefix: &str, empty_icon: &str, classes: &SectionedListClasses<'_>) -> Html {
        let mut icon = super::super::visuals::Icon::new(format!("{prefix}-empty-icon"), "")
            .with_utility_classes(String::from(classes.empty_icon))
            .render(String::from(empty_icon));
        icon.attributes.push(("width".into(), "32".into()));
        icon.attributes.push(("height".into(), "32".into()));
        let mut box_node = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("{prefix}-empty").into()),
                ("align".into(), "center".into()),
                ("class".into(), String::from(classes.empty_box).into()),
            ],
            false,
        );
        box_node.children.push(icon);
        box_node
    }

    fn render_header_entry(
        prefix: &str,
        folder_icon: &str,
        classes: &SectionedListClasses<'_>,
        section_index: usize,
        industry: &str,
    ) -> Html {
        let mut icon = super::super::visuals::Icon::new(
            format!("{prefix}-section-{section_index}-icon"),
            "",
        )
        .with_utility_classes(String::from(classes.header_icon))
        .render(String::from(folder_icon));
        icon.attributes.push(("width".into(), "14".into()));
        icon.attributes.push(("height".into(), "14".into()));

        let mut label = super::text(format!("{industry}  (section: {section_index})").into());
        label.attributes.push((
            "id".into(),
            format!("{prefix}-section-{section_index}-title").into(),
        ));
        label
            .attributes
            .push(("class".into(), String::from(classes.header_title).into()));

        let mut header = Html::view_element(
            "Stack",
            vec![
                (
                    "id".into(),
                    format!("{prefix}-section-{section_index}-header").into(),
                ),
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("class".into(), String::from(classes.header).into()),
            ],
            false,
        );
        header.children.extend([icon, label]);
        header
    }

    fn render_row_entry(
        &self,
        prefix: &str,
        classes: &SectionedListClasses<'_>,
        attach_state: bool,
        record: &ListCompany,
    ) -> Html {
        let is_selected = self.selected_id.as_deref() == Some(record.id.as_str());
        let is_secondary =
            !is_selected && self.right_clicked_id.as_deref() == Some(record.id.as_str());

        let mut name_text = super::text(record.name.clone().into());
        name_text
            .attributes
            .push(("id".into(), format!("{prefix}-row-{}-name", record.id).into()));
        name_text
            .attributes
            .push(("class".into(), String::from(classes.row_name).into()));

        let mut price_text = super::text(record.formatted_price().into());
        price_text
            .attributes
            .push(("id".into(), format!("{prefix}-row-{}-price", record.id).into()));
        price_text
            .attributes
            .push(("class".into(), String::from(classes.row_price).into()));

        let change_class = match record.change_sign() {
            1 => classes.change_gain,
            -1 => classes.change_loss,
            _ => classes.change_flat,
        };
        let mut change_text = super::text(record.formatted_change().into());
        change_text.attributes.push((
            "id".into(),
            format!("{prefix}-row-{}-change", record.id).into(),
        ));
        change_text
            .attributes
            .push(("class".into(), String::from(change_class).into()));

        let mut inner = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("align".into(), "center".into()),
                ("class".into(), String::from(classes.row_inner).into()),
            ],
            false,
        );
        inner.children.extend([name_text, price_text, change_text]);

        let mut row_classes = format!("{LIST_RECORD_CLASS} {}", classes.row);
        if self.options.draggable {
            row_classes.push(' ');
            row_classes.push_str(LIST_DRAGGABLE_CLASS);
        }
        if is_selected {
            row_classes.push(' ');
            row_classes.push_str(classes.row_selected);
        } else if is_secondary {
            row_classes.push(' ');
            row_classes.push_str(classes.row_secondary);
        }

        let mut btn = Button::new(
            format!("{prefix}-row-{}", record.id),
            record.name.clone(),
            self.row_action.clone(),
        )
        .with_value(format!("row:{}", record.id))
        .with_selected(is_selected)
        .with_utility_classes(row_classes);
        if attach_state {
            btn = btn.with_action_state();
        }
        btn.render_with_content(inner, true)
    }

    fn render_footer_entry(
        prefix: &str,
        classes: &SectionedListClasses<'_>,
        section_index: usize,
        count: usize,
    ) -> Html {
        let mut footer = super::text(format!("Total {count} items in section.").into());
        footer.attributes.push((
            "id".into(),
            format!("{prefix}-section-{section_index}-footer").into(),
        ));
        footer
            .attributes
            .push(("class".into(), String::from(classes.footer).into()));
        footer
    }
}
