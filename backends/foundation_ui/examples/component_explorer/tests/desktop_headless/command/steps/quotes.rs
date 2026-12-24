//! Compare each visible stock quote with the four fields from Kit.
use super::{Reading, Steps};
type Fields = [&'static str; 4];
const TESLA: Fields = ["TSLA.US", "Tesla, Inc.", "251.44", "+3.18%"];
const MOUTAI: Fields = [
    "600519.SH",
    "Kweichow Moutai Co., Ltd.",
    "1482.00",
    "-0.34%",
];
const YIBIN: Fields = ["000858.SZ", "Wuliangye Yibin Co., Ltd.", "142.77", "+0.19%"];
fn panel(read: &Reading) {
    assert_eq!(read.height, Some(320.));
    assert_eq!(read.result_height, Some(320.));
}
fn quotes(read: &Reading, expected: &[Fields]) {
    panel(read);
    assert!(!read.busy && read.empty.is_none());
    assert_eq!(read.quotes.len(), expected.len(), "{read:?}");
    for (item, want) in read.quotes.iter().zip(expected) {
        assert_eq!(&item.fields, want);
        assert!(
            item.left_error <= 1.
                && item.right_error <= 1.
                && item.line_error <= 1.
                && item.line_gap >= 0.
                && item.column_gap > 0.,
            "{item:?}"
        );
        let ink = if want[3].starts_with('+') {
            [0x16, 0xa3, 0x4a]
        } else {
            [0xdc, 0x26, 0x26]
        };
        assert_eq!(item.color, Some(ink), "{item:?}");
    }
    assert!(read.quotes[0].selected);
    if expected.len() > 1 {
        assert_ne!(read.quotes[0].color, read.quotes[1].color);
    }
}
impl<D> Steps<D> {
    pub(in crate::command) fn then_dark_quotes(&self) {
        assert!(!self.before.page.dark && self.now.page.dark);
        self.then_popular_quotes();
    }
    pub(in crate::command) fn then_popular_quotes(&self) {
        assert_eq!(self.now.placeholder.as_deref(), Some("Search stocks..."));
        assert_eq!(self.now.query.as_deref(), Some(""));
        assert_eq!(self.now.groups, ["Popular"]);
        quotes(
            &self.now,
            &[
                ["AAPL.US", "Apple Inc.", "228.52", "+1.24%"],
                ["NVDA.US", "NVIDIA Corporation", "134.81", "-0.62%"],
                TESLA,
                ["MSFT.US", "Microsoft Corporation", "428.02", "+0.41%"],
                ["AMZN.US", "Amazon.com, Inc.", "186.33", "-1.07%"],
            ],
        );
    }
    pub(in crate::command) fn then_stock_focus(&self) {
        assert!(self.now.search_focused);
    }
    pub(in crate::command) fn then_trigger_focus(&self) {
        assert!(self.now.trigger_focused && self.now.height.is_none());
    }
    pub(in crate::command) fn then_loading(&self) {
        panel(&self.now);
        assert!(self.now.busy && self.now.empty.is_none() && self.now.quotes.is_empty());
    }
    pub(in crate::command) fn then_empty_search(&self) {
        panel(&self.now);
        assert_eq!(self.now.empty.as_deref(), Some("No stock found."));
        assert_eq!(self.now.empty_icon.as_deref(), Some("search.svg"));
        assert!(self.now.empty_gap.is_some_and(|gap| gap >= 0.));
        assert!(!self.now.busy && self.now.quotes.is_empty() && self.now.page.last.is_none());
    }
    pub(in crate::command) fn then_tesla_closes(&self) {
        quotes(&self.before, &[TESLA]);
        assert!(self.now.height.is_none());
        assert_eq!(self.now.page.last.as_deref(), Some("TSLA.US"));
    }
    pub(in crate::command) fn then_tesla_quote(&self) {
        self.filtered(&[TESLA]);
    }
    pub(in crate::command) fn then_selected_tesla(&self) {
        self.filtered(&[TESLA]);
    }
    pub(in crate::command) fn then_moutai_quote(&self) {
        self.filtered(&[MOUTAI]);
    }
    pub(in crate::command) fn then_wuliangye_quote(&self) {
        self.filtered(&[YIBIN]);
    }
    pub(in crate::command) fn then_two_mainland_quotes(&self) {
        self.filtered(&[MOUTAI, YIBIN]);
    }
    pub(in crate::command) fn then_hong_kong(&self) {
        self.filtered(&[
            ["700.HK", "Tencent Holdings Ltd.", "412.60", "+0.87%"],
            ["9988.HK", "Alibaba Group Holding Ltd.", "82.15", "-2.31%"],
            ["3690.HK", "Meituan", "128.90", "+1.66%"],
        ]);
    }
    fn filtered(&self, expected: &[Fields]) {
        assert_eq!(self.now.groups, Vec::<String>::new());
        quotes(&self.now, expected);
    }
}
