use super::{
    dsl::Notification,
    protocol::{Input::*, NotificationPanel},
};

pub(super) struct NotificationSpec<'a, D> {
    notice: Notification<'a, D>,
}

impl<'a, D: NotificationPanel> NotificationSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            notice: Notification::new(panel),
        }
    }

    pub(super) async fn open_notification(&mut self) {
        self.notice.given(&[OpenNotification]).await;
        self.notice
            .then_text("notif-placement-btn", "Placement: TopRight")
            .await;
        self.notice
            .then_text("notif-max-btn", "Max items: 10")
            .await;
        self.notice
            .then_present("notif-stack-root-top-right", false)
            .await;

        let mut prev_top = 0.0_f32;
        for index in 1..=11 {
            let rect = self
                .notice
                .then_bounds(&format!("notif-heading-{index}"))
                .await;
            assert!(rect.top > prev_top);
            prev_top = rect.top;
        }
        let toolbar = self.notice.then_bounds("notif-toolbar").await;
        let first_heading = self.notice.then_bounds("notif-heading-1").await;
        assert!(toolbar.top <= first_heading.top);

        let expected_rgb = [
            ("info", [203, 236, 245]),
            ("success", [209, 241, 218]),
            ("warning", [249, 240, 201]),
            ("error", [248, 214, 213]),
        ];
        for prefix in ["type", "titled"] {
            for (kind, rgb) in expected_rgb {
                self.notice
                    .then_fill_near(&format!("notif-{prefix}-{kind}"), rgb)
                    .await;
            }
        }
    }

    pub(super) async fn default_and_types_notifications(&mut self) {
        self.notice.given(&[OpenNotification]).await;
        self.notice.when(Click("notif-default")).await;
        self.notice.then_focused("notif-default").await;
        self.notice
            .then_text("notif-default-1-message", "This is a notification.")
            .await;
        self.notice
            .then_present("notif-default-1-title", false)
            .await;
        self.notice
            .then_present("notif-default-1-icon", false)
            .await;
        let card = self.notice.then_bounds("notif-default-1").await;
        assert!((card.width - 382.0).abs() <= 2.0);
        self.notice.when(AdvanceMs(5300)).await;
        self.notice.then_present("notif-default-1", false).await;

        let cases = [
            (
                "notif-type-info",
                "notif-info-2",
                "You have been saved file successfully.",
            ),
            (
                "notif-type-success",
                "notif-success-3",
                "We have received your payment successfully.",
            ),
            (
                "notif-type-warning",
                "notif-warning-4",
                "The network is not stable, please check your connection.",
            ),
            (
                "notif-type-error",
                "notif-error-5",
                "There have some error occurred. Please try again later.",
            ),
        ];
        for (btn, card_id, msg) in cases {
            self.notice.when(Click(btn)).await;
            self.notice
                .then_text(&format!("{card_id}-message"), msg)
                .await;
            self.notice
                .then_present(&format!("{card_id}-icon"), true)
                .await;
            self.notice
                .then_present(&format!("{card_id}-title"), false)
                .await;
            self.notice.when(AdvanceMs(5300)).await;
            self.notice.then_present(card_id, false).await;
        }
    }

    pub(super) async fn titled_notifications_and_hover_pause(&mut self) {
        self.notice.given(&[OpenNotification]).await;
        let cases = [
            (
                "notif-titled-info",
                "notif-t-info-1",
                "All changes saved",
                "Your changes have been saved to the cloud and will sync across all of your devices.",
            ),
            (
                "notif-titled-success",
                "notif-t-success-2",
                "Payment received",
                "Your payment of $99.00 was processed and a receipt has been emailed to you.",
            ),
            (
                "notif-titled-warning",
                "notif-t-warning-3",
                "Connection unstable",
                "Your network connection is unstable. Some changes may take longer to save.",
            ),
            (
                "notif-titled-error",
                "notif-t-error-4",
                "Request failed",
                "We couldn't reach the server. Check your internet connection and try again.",
            ),
        ];
        for (btn, card_id, title, msg) in cases {
            self.notice.when(Click(btn)).await;
            self.notice.when(AdvanceMs(400)).await;
            self.notice
                .then_text(&format!("{card_id}-title"), title)
                .await;
            self.notice
                .then_text(&format!("{card_id}-message"), msg)
                .await;
            let icon = self.notice.then_bounds(&format!("{card_id}-icon")).await;
            let heading = self.notice.then_bounds(&format!("{card_id}-title")).await;
            assert!((icon.top - heading.top).abs() <= 4.0);
            self.notice.when(AdvanceMs(4800)).await;
            self.notice
                .then_present("notif-stack-root-top-right", false)
                .await;
        }

        // Hover pauses auto-dismiss past 6 seconds, then resumes on leave.
        self.notice.when(Click("notif-titled-info")).await;
        self.notice.when(AdvanceMs(400)).await;
        self.notice.when(Hover("notif-t-info-5")).await;
        self.notice.when(AdvanceMs(6000)).await;
        self.notice.then_present("notif-t-info-5", true).await;
        self.notice.when(HoverAway).await;
        self.notice.when(AdvanceMs(5300)).await;
        self.notice.then_present("notif-t-info-5", false).await;
    }

    pub(super) async fn unique_and_keyed_stacking_and_limits(&mut self) {
        self.notice.given(&[OpenNotification]).await;
        self.notice.when(Click("notif-unique")).await;
        self.notice
            .then_text(
                "notif-unique-card-message",
                "This is a unique notification.",
            )
            .await;
        self.notice.when(Click("notif-unique")).await;
        self.notice
            .then_text_count("This is a unique notification.", 1)
            .await;
        self.notice.when(AdvanceMs(5300)).await;

        self.notice.when(Click("notif-keyed-a")).await;
        self.notice.when(Click("notif-keyed-b")).await;
        self.notice
            .then_text("notif-key-a-message", "This is A unique notification.")
            .await;
        self.notice
            .then_text("notif-key-b-message", "This is B unique notification.")
            .await;
        let a_collapsed = self.notice.then_bounds("notif-key-a").await;
        let b_collapsed = self.notice.then_bounds("notif-key-b").await;
        assert!(((a_collapsed.top - b_collapsed.top) - 14.0).abs() <= 2.0);
        assert!(a_collapsed.width < b_collapsed.width);

        // Hovering expands stack with B on top and 14px gap above A.
        self.notice.when(Hover("notif-stack-root-top-right")).await;
        let b_exp = self.notice.then_bounds("notif-key-b").await;
        let a_exp = self.notice.then_bounds("notif-key-a").await;
        assert!((b_exp.width - 382.0).abs() <= 2.0);
        assert!((a_exp.width - 382.0).abs() <= 2.0);
        assert!(((a_exp.top - b_exp.bottom()) - 14.0).abs() <= 2.0);

        // Repeat A while hovered: A becomes newest above B.
        self.notice.when(Invoke("notif-keyed-a")).await;
        let a_new = self.notice.then_bounds("notif-key-a").await;
        let b_keep = self.notice.then_bounds("notif-key-b").await;
        assert!(a_new.top < b_keep.top);
        self.notice
            .then_text_count("This is A unique notification.", 1)
            .await;
        self.notice
            .then_text_count("This is B unique notification.", 1)
            .await;

        // Limit to 1 keeps newest (A), restoring 2 brings back A above B.
        self.notice.when(Invoke("notif-max-btn")).await;
        self.notice.when(Invoke("notif-menu-max-1")).await;
        self.notice.then_present("notif-key-a", true).await;
        self.notice.then_present("notif-key-b", false).await;

        self.notice.when(Invoke("notif-max-btn")).await;
        self.notice.when(Invoke("notif-menu-max-2")).await;
        self.notice.then_present("notif-key-a", true).await;
        self.notice.then_present("notif-key-b", true).await;

        // Repeat B: B becomes newest above A, then Unique replaces oldest (A).
        self.notice.when(Invoke("notif-keyed-b")).await;
        let b_newest = self.notice.then_bounds("notif-key-b").await;
        let a_older = self.notice.then_bounds("notif-key-a").await;
        assert!(b_newest.top < a_older.top);

        self.notice.when(Invoke("notif-unique")).await;
        self.notice.then_present("notif-key-a", false).await;
        self.notice.then_present("notif-key-b", true).await;
        self.notice.then_present("notif-unique-card", true).await;
    }

    pub(super) async fn inline_action_and_lifecycle(&mut self) {
        self.notice.given(&[OpenNotification]).await;
        self.notice.when(Click("notif-action")).await;
        self.notice
            .then_text("notif-action-1-title", "Uh oh! Something went wrong.")
            .await;
        self.notice
            .then_text(
                "notif-action-1-message",
                "There was a problem with your request.",
            )
            .await;
        self.notice.then_text("notif-inline-retry", "Retry").await;
        self.notice.when(Click("notif-inline-retry")).await;
        self.notice.then_present("notif-action-1", false).await;

        // Lifecycle: body click dismisses; close button on hover also dismisses.
        self.notice.when(Click("notif-lifecycle")).await;
        self.notice
            .then_text("notif-lifecycle-card-title", "on_click vs on_close")
            .await;
        self.notice.when(Click("notif-lifecycle-card")).await;
        self.notice
            .then_present("notif-lifecycle-card", false)
            .await;

        self.notice.when(Click("notif-lifecycle")).await;
        self.notice.when(Hover("notif-lifecycle-card")).await;
        self.notice
            .then_present("notif-lifecycle-card-close", true)
            .await;
        self.notice.when(Click("notif-lifecycle-card-close")).await;
        self.notice
            .then_present("notif-lifecycle-card", false)
            .await;
    }

    pub(super) async fn placement_system_custom_and_manual(&mut self) {
        self.notice.given(&[OpenNotification]).await;
        self.notice.when(Click("notif-override-bottom-left")).await;
        self.notice
            .then_text("notif-override-1-title", "Placement Override")
            .await;
        self.notice
            .then_text(
                "notif-override-1-message",
                "This notification is placed at BottomLeft",
            )
            .await;
        let bl = self
            .notice
            .then_bounds("notif-stack-root-bottom-left")
            .await;
        assert!((bl.left - 16.0).abs() <= 2.0);
        assert!(bl.top > 900.0);
        self.notice
            .then_text("notif-placement-btn", "Placement: TopRight")
            .await;
        self.notice.when(AdvanceMs(5300)).await;

        // System notification: System only adds no in-app toast; In-app and system shows one.
        self.notice.when(Click("notif-sys-only")).await;
        self.notice
            .then_present("notif-stack-root-top-right", false)
            .await;
        self.notice.when(Click("notif-sys-both")).await;
        self.notice
            .then_text("notif-sys-both-2-title", "Build finished")
            .await;
        self.notice
            .then_text(
                "notif-sys-both-2-message",
                "Shown as a toast and in the notification center.",
            )
            .await;
        self.notice.when(Click("notif-sys-both-2-close")).await;

        // Custom content with link target.
        self.notice.when(Click("notif-custom")).await;
        self.notice
            .then_text("notif-custom-intro", "This is a custom notification.")
            .await;
        let intro = self.notice.then_bounds("notif-custom-intro").await;
        let item1 = self.notice.then_bounds("notif-custom-item-1").await;
        let item2 = self.notice.then_bounds("notif-custom-item-2").await;
        let link = self.notice.then_bounds("notification-custom-link").await;
        assert!(
            intro.bottom() <= item1.top
                && item1.bottom() <= item2.top
                && item2.bottom() <= link.top
        );
        self.notice.then_present("notif-custom-3-icon", false).await;
        self.notice.when(Click("notification-custom-link")).await;
        self.notice
            .then_link_requested("https://github.com/longbridge/gpui-kit")
            .await;
        self.notice.when(AdvanceMs(5300)).await;

        // Manual close vs unrelated persistent Click vs Close.
        self.notice.when(Click("notif-lifecycle")).await;
        self.notice.when(Click("notif-manual-show")).await;
        self.notice
            .then_text(
                "notif-manual-4-message",
                "You can close this notification by clicking the Close button.",
            )
            .await;
        self.notice.when(Click("notif-manual-dismiss-all")).await;
        self.notice.then_present("notif-manual-4", false).await;
        self.notice.then_present("notif-lifecycle-card", true).await;
        self.notice.when(Click("notif-manual-dismiss-all")).await;
        self.notice.then_present("notif-lifecycle-card", true).await;
    }

    pub(super) async fn toolbar_menus_and_headings(&mut self) {
        self.notice.given(&[OpenNotification]).await;
        self.notice.when(Click("notif-max-btn")).await;
        for limit in ["1", "2", "3", "5"] {
            self.notice
                .then_present(&format!("notif-menu-max-{limit}-check"), false)
                .await;
        }
        self.notice
            .then_present("notif-menu-max-10-check", true)
            .await;

        for (limit, item_id) in [
            ("1", "notif-menu-max-1"),
            ("2", "notif-menu-max-2"),
            ("3", "notif-menu-max-3"),
            ("5", "notif-menu-max-5"),
            ("10", "notif-menu-max-10"),
        ] {
            self.notice.when(Click(item_id)).await;
            self.notice.then_present("notif-max-menu", false).await;
            self.notice
                .then_text("notif-max-btn", &format!("Max items: {limit}"))
                .await;
            self.notice
                .then_text("notif-placement-btn", "Placement: TopRight")
                .await;
            if limit != "10" {
                self.notice.when(Click("notif-max-btn")).await;
            }
        }

        self.notice.then_text("panel-title", "Notification").await;
        self.notice
            .then_text(
                "panel-description",
                "Show transient feedback without interrupting the current task.",
            )
            .await;
        let expected = [
            (1, "Default", "Show a short message."),
            (2, "Types", "Use semantic treatments for common outcomes."),
            (3, "Title and description", "Pair a concise title with supporting detail."),
            (4, "Unique", "Replace duplicate notifications by type."),
            (5, "Keyed", "Keep separate unique notifications with keys."),
            (6, "Action", "Add an inline action to the notification."),
            (7, "Lifecycle", "Handle body clicks and close events independently."),
            (8, "Placement per notification", "Override the global placement for a single notification."),
            (
                9,
                "System notification",
                "Deliver to the OS notification center; click the system notification to refocus the app. macOS shows them only when running from a bundled .app; Windows requires cx.set_app_identity().",
            ),
            (10, "Custom content", "Render application-owned notification content."),
            (11, "Manual close", "Keep a notification visible until it is dismissed."),
        ];
        for (index, heading, caption) in expected {
            self.notice
                .then_text(&format!("notif-heading-{index}"), heading)
                .await;
            self.notice
                .then_text(&format!("notif-caption-{index}"), caption)
                .await;
        }
    }
}
