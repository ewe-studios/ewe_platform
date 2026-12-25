//! Host markers for named layout actions.

/// Marks a handle that moves one named dock panel.
pub const DOCK_PANEL_DRAG_CLASS: &str = "dock-panel-drag";
/// Marks a button that accepts a dock panel at a split.
pub const DOCK_SPLIT_DROP_CLASS: &str = "dock-split-drop";
/// Marks a dock group container that accepts center joins and edge splits.
pub const DOCK_GROUP_DROP_CLASS: &str = "dock-group-drop";
/// Marks the handle of an editable grid tile.
pub const GRID_TILE_DRAG_CLASS: &str = "grid-tile-drag";
/// Marks an available grid cell that accepts a tile.
pub const GRID_CELL_DROP_CLASS: &str = "grid-cell-drop";
/// Marks a coordinate-placed grid layout canvas.
pub const GRID_CANVAS_CLASS: &str = "grid-layout-canvas";
/// Marks a tile inside a coordinate-placed grid canvas.
pub const GRID_TILE_CLASS: &str = "grid-layout-tile";
/// Marks the draggable header handle inside a grid tile.
pub const GRID_TILE_HANDLE_CLASS: &str = "grid-tile-handle";
/// Marks the bottom-right resize handle of an editable grid tile.
pub const GRID_TILE_RESIZE_CLASS: &str = "grid-tile-resize";
/// Marks a divider that adjusts a pane width.
pub const SPLITTER_HORIZONTAL_CLASS: &str = "layout-splitter-horizontal";
/// Marks a divider that adjusts a pane height.
pub const SPLITTER_VERTICAL_CLASS: &str = "layout-splitter-vertical";
/// Marks a divider that resizes the trailing sibling pane instead of the leading one.
pub const SPLITTER_REVERSE_CLASS: &str = "layout-splitter-reverse";
/// Marks a divider whose 1-pixel visible rule is hidden while keeping its drag band.
pub const SPLITTER_HIDDEN_CLASS: &str = "layout-splitter-hidden";
/// Prefix on a divider class naming the target resizable pane ID.
pub const SPLITTER_TARGET_PREFIX: &str = "splitter-pane-";
/// Marks the pane affected by a divider.
pub const RESIZABLE_PANE_CLASS: &str = "resizable-pane";
/// Marks a pane that keeps its committed size when the viewport changes.
pub const RESIZABLE_FIXED_PANE_CLASS: &str = "resizable-fixed-pane";
