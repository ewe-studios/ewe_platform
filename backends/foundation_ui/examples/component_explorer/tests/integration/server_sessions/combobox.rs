//! Verify the signed service independently from the desktop.
use super::{named, Panel};
use foundation_core::valtron::valtron_test;

#[valtron_test]
async fn signed_combobox_preserves_independent_reports() {
    let mut steps = Steps::given_the_gallery().await;
    steps.given_the_default_is_empty();
    steps.when_i_choose_sveltekit().await;
    steps.then_the_default_reports_sveltekit();
    steps.when_i_choose_tea().await;
    steps.then_the_default_reports_sveltekit();
    steps.then_the_group_reports_tea();
}

struct Driver(Panel);
impl Driver {
    async fn open() -> Self {
        Self(Panel::open("Combobox").await)
    }
    async fn choose_framework(&mut self) {
        self.0.tap("combobox-default-trigger").await;
        self.0.tap("combobox-default-row-1").await;
    }
    async fn choose_food(&mut self) {
        self.0.tap("combobox-groups-trigger").await;
        self.0.tap("combobox-groups-row-6").await;
    }
    fn basic(&self) -> String {
        named(&self.0.view, "combobox-values-basic")["text"]
            .as_str()
            .unwrap()
            .to_owned()
    }
    fn grouped(&self) -> String {
        named(&self.0.view, "combobox-values-grouped")["text"]
            .as_str()
            .unwrap()
            .to_owned()
    }
}
struct Reports {
    basic: String,
    grouped: String,
}
impl Driver {
    fn reports(&self) -> Reports {
        Reports {
            basic: self.basic(),
            grouped: self.grouped(),
        }
    }
}
struct Steps {
    session: Driver,
    reports: Reports,
}
impl Steps {
    async fn given_the_gallery() -> Self {
        let session = Driver::open().await;
        let reports = session.reports();
        Self { session, reports }
    }
    fn given_the_default_is_empty(&self) {
        assert_eq!(self.reports.basic, "basic: []");
    }
    async fn when_i_choose_sveltekit(&mut self) {
        self.session.choose_framework().await;
        self.reports = self.session.reports();
    }
    fn then_the_default_reports_sveltekit(&self) {
        assert_eq!(self.reports.basic, r#"basic: ["SvelteKit"]"#);
    }
    async fn when_i_choose_tea(&mut self) {
        self.session.choose_food().await;
        self.reports = self.session.reports();
    }
    fn then_the_group_reports_tea(&self) {
        assert_eq!(self.reports.grouped, r#"grouped: ["Tea"]"#);
    }
}
