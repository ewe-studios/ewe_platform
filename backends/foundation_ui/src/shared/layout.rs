//! Host markers for named layout actions.

/// Marks a handle that moves one named dock panel.
pub const DOCK_PANEL_DRAG_CLASS: &str = "dock-panel-drag";
/// Marks a button that accepts a dock panel at a split.
pub const DOCK_SPLIT_DROP_CLASS: &str = "dock-split-drop";
/// Marks the handle of an editable grid tile.
pub const GRID_TILE_DRAG_CLASS: &str = "grid-tile-drag";
/// Marks an available grid cell that accepts a tile.
pub const GRID_CELL_DROP_CLASS: &str = "grid-cell-drop";
/// Marks a divider that adjusts a pane width.
pub const SPLITTER_HORIZONTAL_CLASS: &str = "layout-splitter-horizontal";
/// Marks a divider that adjusts a pane height.
pub const SPLITTER_VERTICAL_CLASS: &str = "layout-splitter-vertical";
/// Marks the pane affected by a divider.
pub const RESIZABLE_PANE_CLASS: &str = "resizable-pane";
/// Marks a pane that keeps its committed size when the viewport changes.
pub const RESIZABLE_FIXED_PANE_CLASS: &str = "resizable-fixed-pane";
