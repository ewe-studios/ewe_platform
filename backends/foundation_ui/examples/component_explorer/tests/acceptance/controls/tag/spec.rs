//! Readers can identify danger in either tag style.

use super::{dsl::TagDsl, protocol::TagReader};
use ewe_specs::{scenario, specification, AsyncFixture};

pub(super) struct TagSpec<'a, F: AsyncFixture> {
    tags: TagDsl<'a, F::ProtocolDriver>,
}

#[specification(tests = tag_cases, async_fixture)]
impl<'a, F> TagSpec<'a, F>
where
    F: AsyncFixture,
    F::ProtocolDriver: TagReader,
{
    pub(super) fn new(fixture: &'a mut F) -> Self {
        Self {
            tags: TagDsl::new(fixture.protocol_driver()),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn open_tag_with_aligned_default_and_outline_rows(&mut self) {
        let page = self.tags.open().await;
        for (filled, outline) in page.groups[0].iter().zip(&page.groups[1]) {
            assert_eq!(filled.label, outline.label);
            assert_eq!(filled.x, outline.x);
            assert_eq!(filled.width, outline.width);
            assert!(
                filled.edge.is_some() && outline.edge.is_some(),
                "Missing edge color for {filled:?} or {outline:?}"
            );
        }
    }
    #[scenario]
    #[valtron::test]
    pub async fn compare_the_six_matching_labels(&mut self) {
        let page = self.tags.open().await;
        for (rounded, square) in page.groups[2].iter().zip(&page.groups[3]) {
            assert_eq!(rounded.label, square.label);
            assert_eq!(rounded.x, square.x);
            assert_eq!(rounded.width, square.width);
            TagDsl::<F::ProtocolDriver>::matching_edges(rounded, square);
        }
    }
    #[scenario]
    #[valtron::test]
    pub async fn choose_small_then_extra_small(&mut self) {
        let page = self.tags.open().await;
        let small = self.tags.choose(&page, "Small").await;
        TagDsl::<F::ProtocolDriver>::smaller(&small, &page);
        let tiny = self.tags.choose(&small, "XSmall").await;
        TagDsl::<F::ProtocolDriver>::same_layout(&small, &tiny);
    }
    #[scenario]
    #[valtron::test]
    pub async fn compare_the_visible_headings_and_description(&mut self) {
        let page = self.tags.open().await;
        let title = page
            .title
            .as_ref()
            .expect("Missing panel-title with Text role and visible bounds");
        assert_eq!(title.label, "Tag");
        assert_eq!(title.x, page.description.x);
        assert!(title.y + title.height <= page.description.y);
        assert_eq!(page.description.x, page.headings[0].x);
    }
    #[scenario]
    #[valtron::test]
    pub async fn custom_ends_only_default_and_outline(&mut self) {
        let page = self.tags.open().await;
        let positions = page
            .groups
            .iter()
            .enumerate()
            .flat_map(|(row, items)| {
                items
                    .iter()
                    .enumerate()
                    .filter(|(_, tag)| tag.label == "Custom")
                    .map(move |(column, _)| (row, column))
            })
            .collect::<Vec<_>>();
        assert_eq!(positions, [(0, 6), (1, 6)]);
    }
    #[scenario]
    #[valtron::test]
    pub async fn choose_large_then_restore_medium(&mut self) {
        let page = self.tags.open().await;
        let large = self.tags.choose(&page, "Large").await;
        TagDsl::<F::ProtocolDriver>::smaller(&page, &large);
        let restored = self.tags.choose(&large, "Medium").await;
        TagDsl::<F::ProtocolDriver>::same_layout(&restored, &page);
    }
    #[scenario]
    #[valtron::test]
    pub async fn read_colors_across_wrapped_lines(&mut self) {
        let page = self.tags.open().await;
        let colors = &page.groups[4];
        let split = colors
            .iter()
            .position(|item| item.y > colors[0].y)
            .expect("Colors wrap onto a second line");
        assert!(
            split >= 8 && split < colors.len(),
            "Unexpected wrap at {split}"
        );
        for item in &colors[..split] {
            assert_eq!(item.y, colors[0].y);
        }
        for item in &colors[split..] {
            assert_eq!(item.y, colors[split].y);
        }
        assert!(colors[split].y > colors[0].y);
        assert_eq!(colors[split].x, colors[0].x);
    }
}
pub(super) use tag_cases as cases;
