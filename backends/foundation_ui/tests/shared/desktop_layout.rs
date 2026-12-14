use std::num::NonZeroUsize;

use foundation_ui::components::navigation::{GridCell, GridLayout, GridTile, Resizable};

#[test]
fn grid_rejects_occupied_and_locked_moves_and_commits_one_available_move() {
    let mut grid = GridLayout::new("dashboard", NonZeroUsize::new(2).unwrap())
        .with_placements([
            GridTile::new("activity", GridCell::new(0, 0)),
            GridTile::new("recent", GridCell::new(1, 0)),
        ])
        .unwrap();

    assert!(!grid.move_tile("activity", GridCell::new(0, 1)));
    grid.set_editing(true);
    assert!(!grid.move_tile("activity", GridCell::new(1, 0)));
    assert!(!grid.move_tile("activity", GridCell::new(2, 0)));
    assert_eq!(grid.placement("activity"), Some(GridCell::new(0, 0)));
    assert!(grid.move_tile("activity", GridCell::new(0, 1)));
    assert!(!grid.move_tile("activity", GridCell::new(0, 1)));
    assert_eq!(grid.placement("activity"), Some(GridCell::new(0, 1)));
    assert_eq!(grid.placement("recent"), Some(GridCell::new(1, 0)));
}

#[test]
fn divider_programmatic_resize_and_reset_share_one_bounded_size() {
    let mut pane = Resizable::new("workspace", "files", 100..=350, 240).unwrap();

    assert!(pane.resize(10));
    assert_eq!(pane.size(), 100);
    assert!(!pane.resize(20));
    assert!(pane.resize(500));
    assert_eq!(pane.size(), 350);
    assert!(pane.reset());
    assert_eq!(pane.size(), 240);
    assert!(!pane.reset());
}

#[test]
fn dock_restore_checks_duplicate_panels_and_split_anchors() {
    use foundation_ui::components::dock::{DockEdge, DockGroup, DockLayout};

    let side = DockGroup::new("side", ["explorer", "search"], "explorer").unwrap();
    let editor = DockGroup::new("editor", ["document"], "document").unwrap();
    let repeated = DockGroup::new("other", ["document"], "document").unwrap();
    assert!(DockLayout::new([editor.clone(), repeated]).is_none());

    let mut dock = DockLayout::new([side, editor]).unwrap();
    assert!(dock.move_to_split("explorer", "editor", "split", DockEdge::Right));
    let saved = dock.snapshot();
    assert_eq!(DockLayout::restore(saved.clone()).unwrap(), dock);
    let mut invalid = saved;
    invalid.splits[0].anchor = "missing".into();
    assert!(DockLayout::restore(invalid).is_none());
}
