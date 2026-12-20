//! Check fresh desktop connections against the public catalog and story registries.

use super::{
    named, named_action_at, ActionInputT, ActionRequestT, ClientCaps, Connection, MountSurface,
    Platform, RefStore, SessionConfig, SessionServer,
};
use foundation_core::valtron::valtron_test;

struct Window {
    connection: Connection,
    view: RefStore,
}

impl Window {
    async fn open(server: &SessionServer, stream: u64, route: &str) -> Self {
        let connection = Connection::stateless(
            ClientCaps::native_current(Platform::Desktop),
            MountSurface::Native,
            stream,
        );
        // Initial navigation has no signed state from an earlier document.
        let mut input = ActionInputT::default();
        input.value = Some(format!("live:{route}"));
        let mut request = ActionRequestT::default();
        request.action = Some("server:component_catalog".into());
        request.input = Some(Box::new(input));
        let frame = server.dispatch_request(&connection, request).await;
        let mut view = RefStore::new();
        assert!(view.receive(&frame), "Open {route}");
        Self { connection, view }
    }

    fn check_route(&self, route: &str) {
        let reload = named(&self.view, "reload-catalog");
        assert_eq!(reload["text"], "Reload catalog");
        assert_eq!(reload["props"]["VALUE"], route);
    }

    async fn activate(&mut self, server: &SessionServer, name: &str) {
        let frame = named_action_at(server, &self.connection, &self.view, name).await;
        assert!(self.view.receive(&frame), "Open {name}");
    }
}

#[valtron_test]
async fn live_windows_restore_components_and_keep_separate_sessions() {
    let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
    let mut first = Window::open(&server, 1, "component/Accordion").await;
    let mut second = Window::open(&server, 2, "component/Accordion").await;
    first.check_route("component/Accordion");
    assert_eq!(named(&first.view, "panel-title")["text"], "Accordion");
    assert_ne!(
        named(&first.view, "panel-back")["props"]["VALUE"],
        named(&second.view, "panel-back")["props"]["VALUE"]
    );
    first.activate(&server, "panel-back").await;
    first.check_route("catalog");
    second.activate(&server, "panel-side-Button").await;
    second.check_route("component/Button");
    assert_eq!(named(&second.view, "panel-title")["text"], "Button");
    first.activate(&server, "catalog-stories").await;
    first.check_route("stories");
    first.activate(&server, "product-updates").await;
    first.check_route("story/product-updates");
}

#[valtron_test]
async fn live_windows_restore_each_story_family_and_return_to_stories() {
    let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
    let stories = Window::open(&server, 1, "stories").await;
    stories.check_route("stories");
    assert_eq!(named(&stories.view, "gallery-heading")["text"], "Stories");
    for story in [
        "focused-command",
        "product-updates",
        "quantity-range",
        "workspace-return",
        "collection-empty",
        "visual-description",
        "interrupt-draft",
        "message-retry",
    ] {
        let route = format!("story/{story}");
        let mut window = Window::open(&server, 2, &route).await;
        window.check_route(&route);
        window.activate(&server, "show-catalog").await;
        window.check_route("stories");
    }
}

#[valtron_test]
async fn live_windows_fall_back_to_components_when_the_route_disappears() {
    let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
    for route in [
        "component/Removed",
        "story/removed",
        "story/../catalog",
        "component/accordion",
    ] {
        let mut window = Window::open(&server, 1, route).await;
        window.check_route("catalog");
        assert_eq!(named(&window.view, "gallery-heading")["text"], "Components");
        window.activate(&server, "Button").await;
        window.check_route("component/Button");
    }
}

#[valtron_test]
async fn regular_desktop_requests_omit_the_live_controls() {
    let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
    let mut view = RefStore::new();
    assert!(view.receive(&server.action("server:component_catalog", None).await));
    assert!(!view.snapshot_json().contains("reload-catalog"));
}
