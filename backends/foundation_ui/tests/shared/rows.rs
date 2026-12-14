use std::num::NonZeroUsize;

use foundation_ui::shared::rows::Rows;

#[test]
fn bounded_rows_preserve_the_selected_key_after_an_earlier_insertion() {
    let mut items = (1..=100).collect::<Vec<_>>();
    let mut rows = Rows::new(NonZeroUsize::new(10).unwrap());
    rows.reveal(&items, 50);
    assert_eq!(rows.visible(&items), &items[40..50]);
    assert!(rows.select(&items, 50));
    rows.first_page();
    assert_eq!(rows.visible(&items), &items[..10]);
    assert_eq!(rows.selected(), Some(50));
    items.insert(0, 0);
    rows.reveal_selection(&items);
    assert_eq!(rows.visible(&items)[0], 50);
    rows.select_next(&items);
    assert_eq!(rows.selected(), Some(51));
    assert!(rows.visible(&items).contains(&51));
}

#[test]
fn bounded_rows_keep_the_empty_collection_unselected() {
    let mut rows = Rows::new(NonZeroUsize::new(4).unwrap());
    assert_eq!(rows.visible(&[]), [] as [u16; 0]);
    assert!(!rows.select(&[], 50));
    rows.select_next(&[]);
    assert_eq!(rows.selected(), None);
}
