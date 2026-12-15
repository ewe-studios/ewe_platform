//! Observe the page summary and whether Next can receive focus.

pub(super) trait PaginationNavigation {
    async fn prepare_narrow_results(&mut self);
    async fn click_next(&mut self) -> Option<String>;
    async fn focus_locked_next(&mut self) -> bool;
    async fn focus_editable_next(&mut self) -> bool;
    async fn press_enter(&mut self) -> Option<String>;
}
