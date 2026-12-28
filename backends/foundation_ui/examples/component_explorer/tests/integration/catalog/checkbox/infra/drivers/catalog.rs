use super::super::super::protocol::{Driver, Preview, Selection};
use crate::catalog::{change, named, tap, EventInput, NativeCore, NativePlatform, RefStore};

pub(in crate::catalog::checkbox) struct Catalog {
    core: std::sync::Arc<NativeCore>,
    store: RefStore,
}
impl Catalog {
    fn files(&self) -> Selection {
        let all = named(&self.store, "checkbox-all");
        Selection {
            files: ["checkbox-readme", "checkbox-cargo", "checkbox-main"]
                .map(|k| named(&self.store, k)["props"]["CHECKED"] == "true"),
            mixed: all["props"]["INDETERMINATE"] == "true",
            checked: all["props"]["CHECKED"] == "true",
            id: all["id"].as_u64().unwrap(),
        }
    }
}
impl Driver for Catalog {
    async fn open() -> Self {
        let ctx = foundation_core::env::host();
        component_explorer::install(&ctx);
        let registry = component_explorer::registry::<false>().unwrap();
        let core = NativeCore::builder(NativePlatform::Desktop, ctx, registry).build();
        let mut store = RefStore::new();
        let full = core
            .trigger(
                "host:component_catalog".into(),
                EventInput::receiving_view(),
            )
            .await
            .unwrap()
            .expect("Receive catalog");
        store.receive(&full).then_some(()).expect("Load catalog");
        Self { core, store }
    }
    fn preview(&self) -> Preview {
        let locked = named(&self.store, "gallery-checkbox-locked");
        Preview {
            locked: (
                locked["props"]["ENABLED"] == "true",
                locked["props"]["CHECKED"] == "true",
                !locked["actions"]["CHANGE"].is_null(),
            ),
            mixed: named(&self.store, "gallery-checkbox-all")["props"]["INDETERMINATE"] == "true",
            switch: named(&self.store, "gallery-switch-enabled")["props"]["CHECKED"] == "true",
            activations: named(&self.store, "gallery-checkbox-activation-count")["text"]
                .as_str()
                .unwrap()
                .to_owned(),
            count: named(&self.store, "gallery-checkbox-selected-count")["text"]
                .as_str()
                .unwrap()
                .to_owned(),
        }
    }
    async fn choose_notes(&mut self) {
        change(&self.core, &mut self.store, "gallery-checkbox-notes", true).await;
    }
    async fn add_cargo(&mut self) -> Selection {
        tap(&self.core, &mut self.store, "Checkbox").await;
        change(&self.core, &mut self.store, "checkbox-cargo", true).await;
        self.files()
    }
    async fn visit_settings(&mut self) -> (String, Selection) {
        let snapshot: serde_json::Value =
            serde_json::from_str(&self.store.snapshot_json()).unwrap();
        assert!(!snapshot["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|node| node["props"]["ID"] == "related-product-updates"));
        tap(&self.core, &mut self.store, "panel-back").await;
        tap(&self.core, &mut self.store, "catalog-stories").await;
        tap(&self.core, &mut self.store, "product-updates").await;
        let status = named(&self.store, "accepted-setting-changes")["text"]
            .as_str()
            .unwrap()
            .to_owned();
        tap(&self.core, &mut self.store, "show-catalog").await;
        tap(&self.core, &mut self.store, "catalog-components").await;
        tap(&self.core, &mut self.store, "Checkbox").await;
        (status, self.files())
    }
    async fn select_group(&mut self) -> Selection {
        change(&self.core, &mut self.store, "checkbox-all", true).await;
        self.files()
    }
    async fn back(&mut self) -> Preview {
        tap(&self.core, &mut self.store, "panel-back").await;
        self.preview()
    }
    async fn choose_group(&mut self) -> Preview {
        change(&self.core, &mut self.store, "gallery-checkbox-all", true).await;
        self.preview()
    }
    async fn reset(&mut self) -> Preview {
        tap(&self.core, &mut self.store, "gallery-checkbox-reset").await;
        self.preview()
    }
}
