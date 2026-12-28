//! Compare the complete ordered Alert example with the Kit story.
use super::protocol::{AlertDriver, Item, Page, Part};

pub(super) struct Alerts<'a, D> {
    driver: &'a mut D,
}

const SIZES: [(&str, &str); 4] = [
    ("size-xsmall", "XSmall"),
    ("size-small", "Small"),
    ("size-medium", "Medium"),
    ("size-large", "Large"),
];

struct Review<'a> {
    page: &'a Page,
    bottom: f64,
    count: usize,
}

impl<'a> Review<'a> {
    fn part(&mut self, id: &str, kind: Part, label: &str) -> &'a Item {
        let item = &self.page[id];
        assert_eq!(item.kind, kind, "{id}");
        assert_eq!(item.label, label, "{id}");
        assert!(
            item.x.is_finite()
                && item.y.is_finite()
                && item.width.is_finite()
                && item.height.is_finite()
                && item.width > 0.
                && item.height > 0.,
            "{id}: {item:?}"
        );
        self.count += 1;
        item
    }
    fn line(&mut self, id: &str, label: &str) -> &'a Item {
        let item = self.part(id, Part::Text, label);
        assert!(
            item.y >= self.bottom - 1.,
            "{id} overlaps the preceding line"
        );
        self.bottom = item.y + item.height;
        item
    }
    fn section(&mut self, key: &str, title: &str, description: &str) {
        self.line(&format!("{key}-heading"), title);
        self.line(&format!("{key}-description"), description);
    }
    fn notice(&mut self, key: &str, symbol: &str, lines: &[(&str, &str)]) {
        let icon = self.part(&format!("{key}-icon"), Part::Icon, symbol);
        let mut first = None;
        for &(id, label) in lines {
            let text = self.line(id, label);
            assert!(icon.x + icon.width <= text.x, "{key} icon covers text");
            first.get_or_insert(text);
        }
        let text = first.expect("Read the first line");
        assert!(
            icon.y < text.y + text.height && icon.y + icon.height > text.y,
            "{key} leading symbol"
        );
        if matches!(key, "maintenance" | "reporting") {
            let close = self.part(&format!("{key}-dismiss"), Part::Button, "Close");
            assert!(
                close.x >= text.x + text.width
                    && close.y < text.y + text.height
                    && close.y + close.height > text.y,
                "{key} trailing Close"
            );
        }
    }
}

pub(super) fn check_title(page: &Page) {
    page.get("panel-title")
        .expect("Missing panel-title observation with Text role and bounds");
    let mut review = Review {
        page,
        bottom: f64::NEG_INFINITY,
        count: 0,
    };
    review.line("panel-title", "Alert");
    assert!(
        page["panel-description"].y >= review.bottom - 1.,
        "Alert title overlaps the page description"
    );
}

fn check_banners(r: &mut Review<'_>, reporting: bool) {
    r.section("banner", "Banner", "Full-width and closable alerts.");
    if reporting {
        r.notice(
            "reporting",
            "Info",
            &[(
                "reporting-message",
                "Reporting is read-only while the nightly ledger closes.",
            )],
        );
    }
    r.notice(
        "update",
        "Info",
        &[(
            "update-message",
            "A new desktop update will install after you restart.",
        )],
    );
    r.notice(
        "import",
        "CircleCheck",
        &[("import-message", "All 1,284 records finished importing.")],
    );
    r.notice(
        "expiry",
        "TriangleAlert",
        &[(
            "expiry-message",
            "Your API key expires in 6 days. Rotate it before August 19.",
        )],
    );
    r.notice(
        "disconnected",
        "CircleX",
        &[(
            "disconnected-message",
            "Live updates are disconnected. Changes may be delayed.",
        )],
    );
}

fn check(page: &Page, reporting: bool, size: &str) {
    let mut r = Review {
        page,
        bottom: f64::NEG_INFINITY,
        count: 0,
    };
    r.line(
        "panel-description",
        "Communicate important status changes without interrupting the user's workflow.",
    );
    let toolbar = r.part("size", Part::Button, &format!("Size: {size}"));
    assert!(toolbar.y >= r.bottom - 1.);
    r.bottom = toolbar.y + toolbar.height;
    r.section("default", "Default", "Title, icon, and rich text content.");
    r.notice(
        "workspace",
        "Info",
        &[
            ("workspace-title", "Workspace settings saved"),
            ("workspace-message", "Your workspace is ready for the team."),
            ("members", "12 members"),
            ("billing", "Billing remains with the workspace owner"),
        ],
    );
    let access = r.part("members-access", Part::Text, "have access");
    let members = &page["members"];
    assert!(
        (members.y - access.y).abs() <= 1. && members.x + members.width <= access.x,
        "Keep the membership sentence on one line"
    );
    r.section(
        "variants",
        "Variants",
        "Info, success, warning, and error states.",
    );
    r.notice(
        "maintenance",
        "Info",
        &[
            ("maintenance-title", "Scheduled maintenance"),
            (
                "maintenance-message",
                "Maintenance starts Friday at 22:00 UTC.",
            ),
        ],
    );
    r.notice(
        "transfer",
        "CircleCheck",
        &[
            ("transfer-title", "Transfer submitted"),
            (
                "transfer-message",
                "The transfer is queued and usually settles within one business day.",
            ),
        ],
    );
    r.notice("recovery","TriangleAlert",&[("recovery-message","Two teammates still use recovery codes generated more than a year ago.\nAsk them to generate a fresh set in Security settings.")]);
    r.notice(
        "payment",
        "CircleX",
        &[
            ("payment-title", "Unable to process your payment."),
            (
                "payment-message",
                "Please verify your billing information and try again.",
            ),
            ("card", "Check your card details"),
            ("funds", "Ensure sufficient funds"),
            ("address", "Verify billing address"),
        ],
    );
    check_banners(&mut r, reporting);
    r.section("custom", "Custom icon", "Custom icon and long content.");
    r.notice("overlap","Calendar",&[("overlap-title","Two events overlap by 30 minutes"),("overlap-message","The quarterly planning review overlaps with the APAC operations call. Move one event or invite another owner before sending the agenda.")]);
    assert_eq!(
        page.keys()
            .filter(|id| id.as_str() != "panel-title")
            .count(),
        r.count,
        "Unexpected alert, control or status message: {:?}",
        page.keys()
    );
}

impl<'a, D: AlertDriver> Alerts<'a, D> {
    pub(super) fn new(driver: &'a mut D) -> Self {
        Self { driver }
    }
    pub(super) async fn open(&mut self) -> Page {
        let page = self.driver.open().await;
        check(&page, true, "Medium");
        page
    }
    pub(super) async fn check_status_fills(&mut self, banners: bool) {
        // Allow small capture differences while rejecting neutral and swapped tints.
        type Tint = (
            &'static str,
            &'static str,
            [u8; 3],
            [u8; 3],
            fn(u8, u8, u8) -> bool,
        );
        let mut rows = Vec::new();
        let tints: [Tint; 4] = [
            (
                "maintenance",
                "update",
                [245, 250, 253],
                [15, 19, 20],
                |r, g, b| b > g && g > r,
            ),
            (
                "transfer",
                "import",
                [246, 252, 248],
                [15, 19, 18],
                |r, g, b| g > r && g > b && (g - r > 1 || g - b <= 2),
            ),
            (
                "recovery",
                "expiry",
                [254, 251, 244],
                [22, 19, 14],
                |r, g, b| r.saturating_add(1) >= g && g > b && g - b > 2,
            ),
            (
                "payment",
                "disconnected",
                [253, 247, 247],
                [20, 16, 15],
                |r, g, b| r > g && r > b && g.abs_diff(b) <= 2,
            ),
        ];
        for (variant, banner, light, dark, matches) in tints {
            let mut colors = Vec::new();
            for [red, green, blue] in [light, dark] {
                let range = |value: u8| value.saturating_sub(3)..=value.saturating_add(3);
                for r in range(red) {
                    for g in range(green) {
                        for b in range(blue) {
                            if matches(r, g, b) {
                                colors.push([r, g, b]);
                            }
                        }
                    }
                }
            }
            rows.push((if banners { banner } else { variant }, colors));
        }
        self.driver.check_fills(&rows).await;
    }
    pub(super) async fn close(&mut self, target: &str, reporting: bool) -> Page {
        let page = self.driver.press(target, reporting).await;
        check(&page, reporting, "Medium");
        page
    }
    async fn menu(&mut self, current: &str) {
        let menu = self.driver.press("size", true).await;
        let mut r = Review {
            page: &menu,
            bottom: f64::NEG_INFINITY,
            count: 0,
        };
        for (id, name) in SIZES {
            let item = r.part(id, Part::Choice(name == current), name);
            assert!(item.y >= r.bottom, "Size menu order");
            r.bottom = item.y + item.height;
        }
        assert_eq!(menu.keys().filter(|k| k.starts_with("size-")).count(), 4);
    }
    async fn choose(&mut self, start: &str, choice: &str) -> Page {
        self.menu(start).await;
        let (id, _) = SIZES
            .iter()
            .find(|(_, name)| *name == choice)
            .expect("Find the requested size");
        let page = self.driver.press(id, true).await;
        check(&page, true, choice);
        page
    }

    pub(super) async fn change_size(&mut self, start: &str, choice: &str) {
        let initial = self.open().await;
        let pitch = |p: &Page| p["import-message"].y - p["update-message"].y;
        let previous = if start == "Medium" {
            pitch(&initial)
        } else {
            pitch(&self.choose("Medium", start).await)
        };
        let page = self.choose(start, choice).await;
        if choice == "Large" {
            assert!(pitch(&page) > previous);
        } else {
            assert!(pitch(&page) < previous);
        }
        let offset = match choice {
            "Small" | "XSmall" => -4.,
            "Large" => 4.,
            _ => 0.,
        };
        for (key, item) in page.iter().filter(|(key, _)| key.ends_with("-icon")) {
            assert!(
                (item.x - initial[key].x - offset).abs() <= 1.,
                "{key} {choice} padding"
            );
        }
        if choice == "Medium" {
            assert_eq!(pitch(&page), pitch(&initial));
        }
        self.menu(choice).await;
    }
}

pub(super) fn aligned(page: &Page, keys: &[&str]) {
    for &key in keys {
        assert!(
            (page[key].x - page[keys[0]].x).abs() <= 1.,
            "{key} left edge"
        );
    }
}

pub(super) fn bullets(page: &Page, body: &str, keys: &[&str]) {
    aligned(page, keys);
    assert!(
        page[keys[0]].x > page[body].x,
        "Indent the list below {body}"
    );
}
