//! Verify transitions between independent examples on one mounted page.
use crate::bubble::protocol::{
    BubblePage,
    Part::{Delivery, Disclosure, Documentation, Failure, Heading, Info, OpenReport, Read},
};
use crate::simulated_bubble::{open, preview};
use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::desktop::{HeadlessDesktop, px};

fn expanded(host: &mut HeadlessDesktop) {
    assert_eq!(
        host.named_text("bubble-toggle-details").as_deref(),
        Some("Show less")
    );
    assert_eq!(
        host.named_text("bubble-menu-advice").as_deref(),
        Some("Update the menu focus token separately from its pointer hover state.")
    );
    assert_eq!(
        host.named_text("bubble-focus-rings").as_deref(),
        Some("Dialog and sheet controls already keep their focus rings visible.")
    );
    assert_eq!(host.named_text("bubble-like").as_deref(), Some("👍 2"));
    assert_eq!(host.named_text("bubble-sparkle").as_deref(), Some("✨ 1"));
}

#[valtron_test]
fn both_dismissal_methods_keep_the_review_expanded() {
    block_on_future_scoped(async {
        for server in [false, true] {
            let mut host = open(server).await;
            host.click(Disclosure).await;
            expanded(&mut host);
            for escape in [true, false] {
                host.click(Info).await;
                assert_eq!(
                    host.named_text("bubble-error-title").as_deref(),
                    Some("Build command failed")
                );
                expanded(&mut host);
                if escape {
                    host.press("escape").await;
                } else {
                    host.click(Heading(8)).await;
                }
                assert!(host.named_bounds("bubble-error-title").is_none());
                assert!(host.named_bounds("bubble-error-reason").is_none());
                expanded(&mut host);
                if escape {
                    assert!(host.focused(Info).await);
                }
                assert_eq!(host.surface_error(), None);
            }
            host.click(Disclosure).await;
            assert!(host.named_bounds("bubble-menu-advice").is_none());
        }
    });
}

#[valtron_test]
fn only_the_guide_requests_one_browser_visit_per_activation() {
    block_on_future_scoped(async {
        for server in [false, true] {
            let mut host = open(server).await;
            for _ in 0..2 {
                host.click(OpenReport).await;
                assert_eq!(host.take_link_requests(), Vec::<String>::new());
                host.click(Documentation).await;
                assert_eq!(host.take_link_requests(), ["https://gpui-kit.com/"]);
                assert_eq!(host.surface_error(), None);
            }
        }
    });
}

#[valtron_test]
async fn all_ten_frames_center_the_message_column() {
    for server in [false, true] {
        let host = open(server).await;
        for i in 1..=10 {
            let frame = host
                .named_bounds(&format!("bubble-frame-{i}"))
                .expect("Find section frame");
            let column = host
                .named_bounds(&format!("bubble-column-{i}"))
                .expect("Find section column");
            assert!(
                (frame.left() - px(271.)).abs() <= px(1.)
                    && (frame.size.width - px(854.)).abs() <= px(1.),
                "{i} frame {frame:?}"
            );
            assert!(
                (column.left() - px(358.)).abs() <= px(1.)
                    && (column.size.width - px(680.)).abs() <= px(1.),
                "{i} column {column:?}"
            );
            if i == 1 {
                assert!(
                    (frame.top() - px(235.)).abs() <= px(2.),
                    "First frame {frame:?}"
                );
            }
        }
    }
}

#[valtron_test]
async fn editable_like_stays_separate_from_gallery_reactions() {
    for server in [false, true] {
        let mut host = preview(server).await;
        let key = "gallery-bubble-react";
        assert!(host.enter_named(key));
        host.redraw();
        assert_eq!(host.selected_flag(key), Some(true));
        assert!(host.enter_named("Bubble"));
        host.redraw();
        assert_eq!(host.named_text("bubble-like").as_deref(), Some("👍 2"));
        assert!(host.enter_named("panel-back"));
        host.redraw();
        assert_eq!(host.focused_name().as_deref(), Some("Bubble"));
        assert_eq!(host.selected_flag(key), Some(true));
        assert!(host.enter_named("gallery-bubble-reset"));
        host.redraw();
        assert_eq!(host.selected_flag(key), Some(false));
    }
}

#[valtron_test]
fn read_activation_preserves_the_check_and_opens_no_failure() {
    block_on_future_scoped(async {
        for server in [false, true] {
            let mut host = open(server).await;
            host.click(Read).await;
            assert_eq!(host.icon(Read).await.as_deref(), Some("circle-check.svg"));
            assert_eq!(
                host.text(Delivery).await.as_deref(),
                Some("The updated registry route is live.")
            );
            assert!(host.named_bounds("bubble-error-title").is_none());
            assert_eq!(host.take_link_requests(), Vec::<String>::new());
        }
    });
}

#[valtron_test]
fn enter_and_space_open_the_error_after_five_tabs() {
    block_on_future_scoped(async {
        for server in [false, true] {
            for key in ["enter", "space"] {
                let mut host = open(server).await;
                for _ in 0..5 {
                    host.press("tab").await;
                }
                assert!(host.focused(Info).await);
                assert!(host.named_bounds("bubble-error-title").is_none());
                host.press(key).await;
                assert_eq!(
                    host.named_text("bubble-error-title").as_deref(),
                    Some("Build command failed")
                );
                assert_eq!(
                    host.named_text("bubble-error-reason").as_deref(),
                    Some("The workspace lockfile could not be found.")
                );
                assert_eq!(
                    host.text(Failure).await.as_deref(),
                    Some("The build command could not finish.")
                );
                let title = host.named_bounds("bubble-error-title").unwrap();
                let reason = host.named_bounds("bubble-error-reason").unwrap();
                assert!(title.bottom() <= reason.top());
            }
        }
    });
}

#[valtron_test]
fn pointer_press_opens_failure_and_release_leaves_it_open() {
    block_on_future_scoped(async {
        for server in [false, true] {
            let mut host = open(server).await;
            host.reveal(Info).await;
            let center = host.named_bounds("bubble-show-error").unwrap().center();
            host.pointer_press(center);
            host.redraw();
            assert_eq!(
                host.named_text("bubble-error-title").as_deref(),
                Some("Build command failed"),
                "Open on primary press"
            );
            let before = host.named_bounds("bubble-error-reason").unwrap();
            host.pointer_release(center);
            host.redraw();
            assert_eq!(host.named_bounds("bubble-error-reason"), Some(before));
            assert_eq!(
                host.named_text("bubble-error-reason").as_deref(),
                Some("The workspace lockfile could not be found.")
            );
        }
    });
}

#[valtron_test]
async fn guide_and_report_use_the_measured_gaps() {
    for server in [false, true] {
        let host = open(server).await;
        let bounds = |name: &str| {
            host.named_bounds(name)
                .unwrap_or_else(|| panic!("Measure {name}"))
        };
        let guide = bounds("bubble-guide-surface");
        let report = bounds("bubble-report-surface");
        assert_eq!(guide.left(), report.left());
        assert_eq!(report.top() - guide.bottom(), px(12.));
        assert_eq!(
            bounds("bubble-documentation-link").top() - bounds("bubble-guide").bottom(),
            px(8.)
        );
        assert_eq!(
            bounds("bubble-open-report").left() - bounds("bubble-report").right(),
            px(12.)
        );
    }
}
