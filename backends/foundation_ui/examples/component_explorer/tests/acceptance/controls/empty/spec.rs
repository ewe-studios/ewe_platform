//! Verify all `Empty` acceptance scenarios against the Kit specification.

use super::{dsl::EmptySteps, protocol::EmptyPanel};

const DOCS_URL: &str = "https://github.com/ewe-studios/ewe_platform";

pub(super) struct EmptySpec<'a, P> {
    steps: EmptySteps<'a, P>,
}

impl<'a, P: EmptyPanel> EmptySpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self {
            steps: EmptySteps::new(panel),
        }
    }

    pub(super) async fn open_empty(&mut self) {
        self.steps.open().await;
        self.steps.expect_text("panel-title", "Empty").await;
        self.steps
            .expect_text(
                "panel-description",
                "Compose empty states with icons, avatars, actions, and custom content.",
            )
            .await;

        self.steps
            .expect_icon_suffix("empty-default-icon", "folder.svg")
            .await;
        self.steps
            .expect_text("empty-default-title", "No projects yet")
            .await;
        self.steps
            .expect_text(
                "empty-default-description",
                "You haven't created any projects yet. Get started by creating your first project.",
            )
            .await;
        self.steps
            .expect_text("empty-create-project", "Create project")
            .await;
        self.steps
            .expect_text("empty-import-sample", "Import sample")
            .await;
        self.steps
            .expect_text("empty-learn-more", "Learn more")
            .await;

        let tile = self.steps.bounds("empty-default-tile").await;
        assert!((tile.width - 32.0).abs() <= 1.0);
        assert!((tile.height - 32.0).abs() <= 1.0);
        let create = self.steps.bounds("empty-create-project").await;
        let import = self.steps.bounds("empty-import-sample").await;
        let learn = self.steps.bounds("empty-learn-more").await;
        assert!(create.right() <= import.left + 1.0);
        assert!(learn.top >= create.bottom() - 1.0);

        self.steps.expect_dashed("empty-outline").await;
        self.steps.expect_muted_fill("empty-background").await;

        self.steps.scroll_to("empty-avatar-alex").await;
        let alex = self.steps.bounds("empty-avatar-alex").await;
        assert!((alex.width - 48.0).abs() <= 1.0);
        assert!((alex.height - 48.0).abs() <= 1.0);

        self.steps.scroll_to("empty-avatar-group-media").await;
        let g1 = self.steps.bounds("empty-group-alex").await;
        let g2 = self.steps.bounds("empty-group-taylor").await;
        let g3 = self.steps.bounds("empty-group-sam").await;
        assert!(g1.left < g2.left && g2.left < g3.left);
        assert!(g2.left < g1.right() && g3.left < g2.right());
        self.steps
            .expect_icon_suffix("empty-invite-members-icon", "plus.svg")
            .await;

        self.steps.scroll_to("empty-minimal").await;
        self.steps
            .expect_text("empty-minimal-title", "No recent activity")
            .await;
        self.steps
            .expect_text(
                "empty-minimal-description",
                "New activity will appear here.",
            )
            .await;
        assert!(!self.steps.has_node("empty-minimal-content").await);
        assert!(!self.steps.has_node("empty-minimal-extra").await);

        self.steps.scroll_to("empty-default").await;
        self.steps.click("empty-learn-more").await;
        assert_eq!(self.steps.take_links().await, vec![DOCS_URL.to_owned()]);
    }

    pub(super) async fn create_project(&mut self) {
        self.steps.open().await;
        self.steps.click("empty-create-project").await;
        self.steps
            .expect_icon_suffix("empty-default-project-icon", "folder.svg")
            .await;
        self.steps
            .expect_text("empty-default-project", "Untitled project")
            .await;
        self.steps
            .expect_text("empty-reset-example", "Reset example")
            .await;
        assert!(!self.steps.has_node("empty-create-project").await);
        assert!(!self.steps.has_node("empty-import-sample").await);
        assert!(!self.steps.has_node("empty-learn-more").await);
        self.steps
            .expect_text("empty-outline-title", "Cloud storage is empty")
            .await;
    }

    pub(super) async fn reset_example(&mut self) {
        self.steps.open().await;
        self.steps.click("empty-create-project").await;
        self.steps
            .expect_text("empty-default-project", "Untitled project")
            .await;
        self.steps.click("empty-reset-example").await;
        self.steps
            .expect_text("empty-default-title", "No projects yet")
            .await;
        self.steps
            .expect_text("empty-create-project", "Create project")
            .await;
        self.steps
            .expect_text("empty-import-sample", "Import sample")
            .await;
        self.steps
            .expect_text("empty-learn-more", "Learn more")
            .await;
    }

    pub(super) async fn import_sample(&mut self) {
        self.steps.open().await;
        self.steps.click("empty-import-sample").await;
        self.steps
            .expect_icon_suffix("empty-default-project-icon", "folder.svg")
            .await;
        self.steps
            .expect_text("empty-default-project", "Starter project")
            .await;
        self.steps
            .expect_text("empty-reset-example", "Reset example")
            .await;
    }

    pub(super) async fn upload_files(&mut self) {
        self.steps.open().await;
        self.steps.click("empty-upload-files").await;
        self.steps
            .expect_text("empty-dialog-title", "Upload files")
            .await;
        self.steps
            .expect_text(
                "empty-dialog-message",
                "Connect your file picker to this action to choose files for upload.",
            )
            .await;
        self.steps.click("empty-dialog-close").await;
        assert!(!self.steps.has_node("empty-dialog").await);
        self.steps
            .expect_text("empty-outline-title", "Cloud storage is empty")
            .await;
    }

    pub(super) async fn refresh(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_icon_suffix("empty-refresh-icon", "rotate-cw.svg")
            .await;
        let icon = self.steps.bounds("empty-refresh-icon").await;
        let label = self.steps.bounds("empty-refresh-label").await;
        assert!(icon.right() <= label.left + 1.0);
        self.steps.click("empty-refresh").await;
        self.steps
            .expect_text("empty-refresh-notice-title", "No new notifications")
            .await;
        self.steps
            .expect_text("empty-background-title", "No notifications")
            .await;
        self.steps.click("empty-refresh-notice-close").await;
        assert!(!self.steps.has_node("empty-refresh-notice-title").await);
    }

    pub(super) async fn leave_message(&mut self) {
        self.steps.open().await;
        self.steps.click("empty-leave-message").await;
        self.steps
            .expect_text("empty-dialog-title", "Message Alex")
            .await;
        self.steps
            .expect_text(
                "empty-dialog-message",
                "Your message composer can open here while the empty state stays in the background.",
            )
            .await;
        self.steps.click("empty-dialog-close").await;
        assert!(!self.steps.has_node("empty-dialog").await);
        self.steps
            .expect_text("empty-avatar-title", "Alex is offline")
            .await;
    }

    pub(super) async fn invite_members(&mut self) {
        self.steps.open().await;
        self.steps.click("empty-invite-members").await;
        self.steps
            .expect_text("empty-dialog-title", "Invite members")
            .await;
        self.steps
            .expect_text(
                "empty-dialog-message",
                "Your invitation form can compose the existing Input and Button components here.",
            )
            .await;
        self.steps.click("empty-dialog-close").await;
        assert!(!self.steps.has_node("empty-dialog").await);
        self.steps
            .expect_text("empty-avatar-group-title", "No team members")
            .await;
    }

    pub(super) async fn archive(&mut self) {
        self.steps.open().await;
        self.steps.scroll_to("empty-search").await;
        self.steps.expect_draft("empty-search", "Archive").await;
        self.steps
            .expect_text("empty-search-empty-title", "No projects found")
            .await;
        assert!(!self.steps.has_node("empty-project-row-0").await);

        self.steps.click("empty-clear-search").await;
        self.steps
            .expect_text("empty-project-row-0-label", "Design system")
            .await;
        self.steps.type_into("empty-search", "Archive").await;
        self.steps
            .expect_text("empty-search-empty-title", "No projects found")
            .await;
        assert!(!self.steps.has_node("empty-project-row-0").await);
    }

    pub(super) async fn clear_search(&mut self) {
        self.steps.open().await;
        self.steps.scroll_to("empty-search").await;
        self.steps.click("empty-clear-search").await;
        self.steps.expect_draft("empty-search", "").await;
        self.steps.expect_focused("empty-search").await;
        self.steps
            .expect_icon_suffix("empty-project-row-0-icon", "folder.svg")
            .await;
        self.steps
            .expect_text("empty-project-row-0-label", "Design system")
            .await;
        self.steps
            .expect_text("empty-project-row-1-label", "Website")
            .await;
        self.steps
            .expect_text("empty-project-row-2-label", "Mobile app")
            .await;
        assert!(!self.steps.has_node("empty-search-empty").await);
        let row0 = self.steps.bounds("empty-project-row-0").await;
        let row1 = self.steps.bounds("empty-project-row-1").await;
        assert!((row1.top - row0.bottom() - 8.0).abs() <= 2.0);
    }

    pub(super) async fn search_pages(&mut self) {
        self.steps.open().await;
        self.steps.scroll_to("empty-page-search").await;
        self.steps.type_into("empty-page-search", "guide").await;
        self.steps.expect_draft("empty-page-search", "guide").await;
        self.steps.expect_draft("empty-search", "Archive").await;
        self.steps
            .expect_text("empty-custom-help", "Need help?")
            .await;
        self.steps
            .expect_text("empty-read-docs", "Read the documentation")
            .await;
        let help = self.steps.bounds("empty-custom-help").await;
        let docs = self.steps.bounds("empty-read-docs").await;
        assert!(help.right() <= docs.left + 2.0);

        self.steps.click("empty-read-docs").await;
        assert_eq!(self.steps.take_links().await, vec![DOCS_URL.to_owned()]);

        self.steps.click("empty-page-search-clear").await;
        self.steps.expect_draft("empty-page-search", "").await;
        self.steps
            .expect_placeholder("empty-page-search", "Search pages…")
            .await;
        self.steps.expect_draft("empty-search", "Archive").await;
    }

    pub(super) async fn constrained_layout(&mut self) {
        self.steps.open().await;
        self.steps.scroll_to("empty-constrained").await;
        self.steps.expect_dashed("empty-constrained").await;
        self.steps
            .expect_icon_suffix("empty-constrained-icon", "inbox.svg")
            .await;
        self.steps
            .expect_text("empty-constrained-title", "还没有共享文件")
            .await;
        self.steps
            .expect_text(
                "empty-constrained-description",
                "将文件添加到此项目后，团队成员就能在这里查看、讨论和继续编辑。较长的说明也应该完整显示。",
            )
            .await;
        self.steps
            .expect_text("empty-add-shared-file", "添加文件…")
            .await;
        let panel = self.steps.bounds("empty-constrained").await;
        let icon_tile = self.steps.bounds("empty-constrained-tile").await;
        let title = self.steps.bounds("empty-constrained-title").await;
        let desc = self.steps.bounds("empty-constrained-description").await;
        let btn = self.steps.bounds("empty-add-shared-file").await;
        assert!(panel.width <= 322.0);
        assert!((icon_tile.left - title.left).abs() <= 2.0);
        assert!((title.left - desc.left).abs() <= 2.0);
        assert!((desc.left - btn.left).abs() <= 2.0);
        assert!(desc.bottom() <= btn.top + 1.0);
    }

    pub(super) async fn headings(&mut self) {
        self.steps.open().await;
        let expected = [
            (
                "empty-default",
                "empty-default-section",
                "Default",
                "A named header, multiple actions, and an extra child below the content. Actions update this example.",
            ),
            (
                "empty-outline",
                "empty-outline-section",
                "Outline",
                "Add a border through Styled; the component already supplies the dashed treatment.",
            ),
            (
                "empty-background",
                "empty-background-section",
                "Background",
                "A semantic background can blend an empty state into its surrounding surface.",
            ),
            (
                "empty-avatar",
                "empty-avatar-section",
                "Avatar",
                "Default media keeps the Avatar component's own size and appearance.",
            ),
            (
                "empty-avatar-group",
                "empty-avatar-group-section",
                "Avatar group",
                "Compose AvatarGroup inside the same media slot; no new Empty variant is needed.",
            ),
            (
                "empty-search",
                "empty-search-section",
                "Search",
                "The parent owns search state. Clear the query or search for Design, Website, or Mobile to show results.",
            ),
            (
                "empty-custom",
                "empty-custom-section",
                "Custom content",
                "An existing Input can live in EmptyContent, with rich supporting content beneath it.",
            ),
            (
                "empty-constrained",
                "empty-constrained-section",
                "Constrained layout",
                "Refine each named slot independently. Long text wraps in this compact, leading-aligned panel.",
            ),
            (
                "empty-minimal",
                "empty-minimal-section",
                "Minimal",
                "Media and content slots are optional.",
            ),
        ];
        for (id, section_id, heading, description) in expected {
            self.steps.scroll_to(section_id).await;
            self.steps
                .expect_text(&format!("{id}-section-heading"), heading)
                .await;
            self.steps
                .expect_text(&format!("{id}-section-description"), description)
                .await;
        }
    }

    pub(super) async fn initial_search(&mut self) {
        self.steps.open().await;
        self.steps.scroll_to("empty-search").await;
        self.steps.expect_draft("empty-search", "Archive").await;
        self.steps
            .expect_placeholder("empty-search", "Search projects…")
            .await;
        self.steps
            .expect_icon_suffix("empty-search-icon", "search.svg")
            .await;
        assert!(self.steps.has_node("empty-search-clear").await);
        self.steps
            .expect_text("empty-search-empty-title", "No projects found")
            .await;
        self.steps
            .expect_text(
                "empty-search-empty-description",
                "Try a different search or clear the query to see all projects.",
            )
            .await;
        self.steps
            .expect_text("empty-clear-search", "Clear search")
            .await;
    }

    pub(super) async fn clear_field(&mut self) {
        self.steps.open().await;
        self.steps.scroll_to("empty-search").await;
        self.steps.click("empty-search-clear").await;
        self.steps.expect_draft("empty-search", "").await;
        self.steps
            .expect_placeholder("empty-search", "Search projects…")
            .await;
        self.steps.expect_focused("empty-search").await;
        self.steps
            .expect_text("empty-project-row-0-label", "Design system")
            .await;
        self.steps
            .expect_text("empty-project-row-1-label", "Website")
            .await;
        self.steps
            .expect_text("empty-project-row-2-label", "Mobile app")
            .await;
    }

    pub(super) async fn mixed_case(&mut self) {
        self.steps.open().await;
        self.steps.scroll_to("empty-search").await;
        self.steps.type_into("empty-search", "wEb").await;
        assert!(!self.steps.has_node("empty-project-row-0").await);
        self.steps
            .expect_icon_suffix("empty-project-row-1-icon", "folder.svg")
            .await;
        self.steps
            .expect_text("empty-project-row-1-label", "Website")
            .await;
        assert!(!self.steps.has_node("empty-project-row-2").await);

        self.steps.type_into("empty-search", "wEb ").await;
        assert!(!self.steps.has_node("empty-project-row-1").await);
        self.steps
            .expect_text("empty-search-empty-title", "No projects found")
            .await;
    }

    pub(super) async fn add_file(&mut self) {
        self.steps.open().await;
        self.steps.click("empty-add-shared-file").await;
        self.steps
            .expect_text("empty-dialog-title", "添加文件")
            .await;
        self.steps
            .expect_text("empty-dialog-message", "选择要与团队共享的文件。")
            .await;
    }

    pub(super) async fn dismiss_file(&mut self) {
        self.steps.open().await;
        self.steps.click("empty-add-shared-file").await;
        self.steps
            .expect_text("empty-dialog-title", "添加文件")
            .await;
        self.steps.click("empty-dialog-close").await;
        assert!(!self.steps.has_node("empty-dialog").await);
        self.steps
            .expect_text("empty-constrained-title", "还没有共享文件")
            .await;
        assert!(!self.steps.has_node("empty-current-file").await);
    }
}
