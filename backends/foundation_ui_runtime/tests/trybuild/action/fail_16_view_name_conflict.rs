use foundation_ui_runtime::view_defaults;

struct IndexView;

#[view_defaults(name = "override")]
impl foundation_ui_runtime::view::RenderPlatform for IndexView {
    const NAME: &'static str = "explicit";
}

fn main() {}
