//! Define each group once for rendering and command validation.
pub(super) struct Row {
    pub key: String,
    pub label: String,
}
impl Row {
    fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
        }
    }
    pub(super) fn enabled(&self) -> bool {
        !matches!(
            self.key.as_str(),
            "" | "disabled-item" | "delete-permanently" | "this-is-a-label" | "total-100-items"
        )
    }
    pub(super) fn link(&self) -> bool {
        matches!(
            self.key.as_str(),
            "about" | "gpui-component" | "gpui-kit" | "zed" | "crates" | "rust-docs" | "docs-rs"
        )
    }
    pub(super) fn branch(&self) -> bool {
        matches!(
            self.key.as_str(),
            "links"
                | "other-links"
                | "nested"
                | "deeper"
                | "settings"
                | "more"
                | "even-more"
                | "deepest"
        ) || self
            .key
            .strip_prefix("more-")
            .is_some_and(|k| k.parse::<usize>().is_ok())
    }
    pub(super) fn report(&self) -> String {
        if let Some(n) = self
            .label
            .split_whitespace()
            .find_map(|s| s.parse::<usize>().ok())
        {
            format!("You have clicked info: {n}")
        } else {
            format!("You have clicked {}", self.label)
        }
    }
}
fn numbered(n: usize) -> Vec<Row> {
    let mut rows = vec![Row::new("total-100-items", "Total 100 items")];
    for i in 0..n {
        if n == 100 && i % 5 == 0 {
            rows.push(Row::new("", ""));
        }
        if i % 10 == 9 {
            rows.push(Row::new(format!("more-{i}"), format!("More {i}")));
        } else {
            rows.push(Row::new(i.to_string(), format!("Item {i}")));
        }
    }
    rows
}
fn entry(label: &str) -> Row {
    let key = match label {
        "Custom Element" => "custom-subtitle".into(),
        "Custom Element checked" => "custom-checked".into(),
        "Custom element" => "custom-info".into(),
        "Search (medium icon)" => "search-medium".into(),
        _ => label.to_ascii_lowercase().replace([' ', '.'], "-"),
    };
    Row::new(key, label)
}
pub(super) fn items(parent: &str) -> Vec<Row> {
    let labels=match parent{
 "edit"=>"About||Handle Click||Copy|Cut|Paste||Check Side||Search|Search (medium icon)||Custom Element|Custom Element checked|Custom element||Disabled Item||Links||Other Links",
 "destructive"=>"Copy|Search|Rename||Close|Delete|Delete Permanently",
 "context-1"=>"About||Cut|Copy|Paste||This is a label|Check Side||Settings||Search All",
 "context-2"|"context-3"=>"About||Item 1",
 "settings"=>"Info 0||Item 1|Item 2||More",
 "more"=>"More Item 1|More Item 2||Even More",
 "even-more"=>"Deep Item 1|Deep Item 2||Deepest",
 "deepest"=>"Leaf 1|Leaf 2",
 "links"=>"GPUI Component||GPUI Kit|Zed",
 "other-links"=>"Crates|Rust Docs||Nested",
 "nested"=>"Docs.rs||Deeper",
 "deeper"=>"GPUI Kit",
 "long"=>return numbered(100),
 "short"=>return numbered(5),
 _=>{let Some(n)=parent.strip_prefix("more-") else{return Vec::new()};return ["copy","duplicate"].map(|suffix|Row::new(format!("{n}-{suffix}"),format!("Item {n} {suffix}"))).into();}
 };
    labels.split('|').map(entry).collect()
}
