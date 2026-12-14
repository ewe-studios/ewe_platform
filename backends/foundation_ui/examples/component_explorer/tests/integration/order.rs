use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::reference::RefStore;

use super::{named, tap};

const CUSTOMER: &str = "customer-name";
const QUANTITY: &str = "order-quantity";
const COUNT: &str = "accepted-order-count";

fn input(view: &RefStore, field: &str, kind: &str, value: &str) -> EventInput {
    let mut event = EventInput::receiving_view();
    event.node_id = u32::try_from(named(view, field)["id"].as_u64().unwrap()).unwrap();
    event.event_name = kind.into();
    event.value = value.into();
    event
}

#[valtron_test]
async fn invalid_quantities_update_feedback_and_keep_the_named_fields() {
    for platform in [
        NativePlatform::Desktop,
        NativePlatform::Ios,
        NativePlatform::Android,
    ] {
        let ctx = foundation_core::env::host();
        component_explorer::install(&ctx);
        let actions = component_explorer::registry::<false>().unwrap();
        let core = NativeCore::builder(platform, ctx, actions).build();
        let mut view = RefStore::new();
        let catalog = core
            .trigger(
                "host:component_catalog".into(),
                EventInput::receiving_view(),
            )
            .await
            .unwrap()
            .unwrap();
        assert!(view.receive(&catalog));
        for (case, invalid, error) in [
            (
                "quantity-range",
                "2,001",
                "Quantity must be between 1 and 2000.",
            ),
            (
                "quantity-correction",
                "2,001",
                "Quantity must be between 1 and 2000.",
            ),
            (
                "quantity-trailing-text",
                "15x",
                "Quantity must contain a whole number.",
            ),
        ] {
            tap(&core, &mut view, case).await;
            let rejected = input(&view, QUANTITY, "submit", invalid);
            let original_name = named(&view, CUSTOMER);
            let original_quantity = named(&view, QUANTITY);
            let reply = core
                .trigger("host:submit_order".into(), rejected)
                .await
                .unwrap()
                .unwrap();
            assert!(view.receive(&reply));
            assert_eq!(named(&view, CUSTOMER), original_name);
            assert_eq!(named(&view, QUANTITY), original_quantity);
            assert_eq!(named(&view, "quantity-feedback")["text"], error);
            assert_eq!(named(&view, COUNT)["text"], "Accepted orders: 0");
            let accepted = input(&view, QUANTITY, "submit", "1,250");
            let reply = core
                .trigger("host:submit_order".into(), accepted.clone())
                .await
                .unwrap()
                .unwrap();
            assert!(view.receive(&reply));
            assert_eq!(
                named(&view, "order-receipt")["text"],
                "Order quantity: 1250"
            );
            assert_eq!(named(&view, COUNT)["text"], "Accepted orders: 1");
            if let Some(reply) = core
                .trigger("host:submit_order".into(), accepted)
                .await
                .unwrap()
            {
                assert!(view.receive(&reply));
            }
            assert_eq!(named(&view, COUNT)["text"], "Accepted orders: 1");
            tap(&core, &mut view, "show-catalog").await;
        }
    }
}
