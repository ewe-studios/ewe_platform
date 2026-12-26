//! Check Sidebar placement and accessibility on the simulated desktop.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::desktop::{px, HeadlessDesktop};

use crate::{
    sidebar::{
        desktop::{
            context, disclosure, dynamic, narrow, project, retained, routes, wide, workspace,
        },
        infra::drivers::desktop::DesktopSidebar,
        protocol::{Action, SidebarPanel, Target},
        spec::Observation,
    },
    simulated_sidebar::{click, enter, open_detail, resize},
};

fn assert_placement(host: &HeadlessDesktop, width: f32, right: bool) {
    let rail = host
        .named_bounds("sidebar-sample")
        .expect("Find Sidebar navigation");
    let content = host
        .named_bounds("sidebar-content")
        .expect("Find Sidebar workspace content");
    if right {
        assert!(rail.left() >= content.right(), "Place Sidebar on the right");
    } else {
        assert!(rail.right() <= content.left(), "Place Sidebar on the left");
    }
    assert!(
        rail.left() >= px(0.) && rail.right() <= px(width),
        "Keep Sidebar within the window"
    );
}

#[valtron_test]
async fn sidebar_rail_stays_on_the_selected_side_at_both_widths() {
    for server in [false, true] {
        for (width, height) in [(1320., 1000.), (640., 760.)] {
            let mut host = open_detail(server).await;
            resize(&mut host, width, height);
            click(&mut host, "sidebar-playground");
            assert_placement(&host, width, false);
            assert!(enter(&mut host, "sidebar-options"));
            assert!(enter(&mut host, "sidebar-fixed"));
            assert!(enter(&mut host, "sidebar-options"));
            assert!(enter(&mut host, "sidebar-icon"));
            click(&mut host, "sidebar-toggle");
            assert!(host.focus_named("sidebar-playground"));
            assert!(enter(&mut host, "sidebar-toggle"));
            assert!(enter(&mut host, "sidebar-options"));
            assert!(enter(&mut host, "sidebar-right"));
            assert_placement(&host, width, true);
        }
    }
}

fn assert_toggled(host: &HeadlessDesktop, role: &str, label: &str) {
    let tree = host
        .current_accessibility_tree()
        .expect("Read the Sidebar accessibility tree");
    let tree: serde_json::Value =
        serde_json::from_str(&tree).expect("Parse the Sidebar accessibility tree");
    let count = tree["nodes"]
        .as_object()
        .expect("Read accessibility nodes")
        .values()
        .map(|node| &node["aria"])
        .filter(|aria| aria["role"] == role && aria["label"] == label && aria["toggled"] == "True")
        .count();
    assert_eq!(count, 1, "{role} {label} toggled True");
}

#[valtron_test]
fn sidebar_accessibility_tree_marks_selected_routes_and_enabled_notifications() {
    block_on_future_scoped(check_accessibility());
}

async fn check_accessibility() {
    let paths = [
        (retained::START, retained::STEPS),
        (wide::START, wide::STEPS),
        (narrow::START, narrow::STEPS),
        (routes::START, routes::STEPS),
        (dynamic::START, dynamic::STEPS),
        (project::START, project::STEPS),
        (workspace::START, workspace::STEPS),
        (disclosure::START, disclosure::STEPS),
        (context::START, context::STEPS),
    ];
    for server in [false, true] {
        for (start, steps) in paths {
            let mut desktop = DesktopSidebar::setup(server, start).await;
            for step in steps {
                let result = desktop.act(step.action).await;
                for observation in step.then {
                    match observation {
                        Observation::Accepted(expected) => {
                            assert_eq!(result, Some(*expected), "{:?}", step.action);
                        }
                        Observation::Route(_, label) => {
                            assert_toggled(desktop.host(), "Button", label);
                        }
                        _ => {}
                    }
                }
                if matches!(step.action, Action::Click(Target::Notifications)) {
                    assert_toggled(desktop.host(), "Switch", "Notifications");
                }
            }
        }
    }
}
