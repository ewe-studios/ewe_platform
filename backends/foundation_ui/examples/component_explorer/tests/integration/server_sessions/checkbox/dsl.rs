use super::protocol::{Driver, Reading};

pub(super) struct Steps<D> {
    gallery: D,
    first: Reading,
    replies: Vec<Reading>,
}
impl<D: Driver> Steps<D> {
    pub(super) async fn given_the_signed_gallery_is_open() -> Self {
        let gallery = D::open().await;
        Self {
            first: gallery.read(),
            gallery,
            replies: Vec::new(),
        }
    }
    pub(super) fn then_only_readme_is_selected(&self) {
        assert_eq!(self.first.files, [true, false, false]);
        assert!(self.first.mixed);
        assert!(!self.first.all);
        assert_eq!(self.first.size, "Size: Medium");
        assert!(self.first.signed);
    }
    pub(super) async fn when_i_select_all_files_twice(&mut self) {
        for _ in 0..2 {
            self.gallery.select_all().await;
            self.replies.push(self.gallery.read());
        }
    }
    pub(super) fn then_all_files_are_checked_once(&self) {
        assert_eq!(self.replies.len(), 2);
        for r in &self.replies {
            assert_eq!(r.id, self.first.id);
            assert_eq!(r.files, [true; 3]);
            assert!(r.all && !r.mixed);
        }
    }
    pub(super) async fn when_i_choose_large(&mut self) {
        self.gallery.enlarge().await;
        self.replies.push(self.gallery.read());
    }
    pub(super) fn then_large_keeps_the_files(&self) {
        let r = self.replies.last().unwrap();
        assert_eq!(r.files, [true; 3]);
        assert!(r.all && !r.mixed);
        assert_eq!(r.size, "Size: Large");
        assert!(r.signed);
    }
}
