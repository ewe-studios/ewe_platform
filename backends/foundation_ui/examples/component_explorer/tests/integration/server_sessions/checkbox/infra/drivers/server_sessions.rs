use crate::server_sessions::{
    named, named_action_at, signed_action, signed_field_input, ClientCaps, Connection,
    MountSurface, Platform, RefStore, SessionConfig, SessionServer,
};

use super::super::super::protocol::{Driver, Reading};

pub(in crate::server_sessions::checkbox) struct Gallery {
    server: SessionServer,
    connection: Connection,
    view: RefStore,
    frame: Vec<u8>,
}
impl Driver for Gallery {
    async fn open() -> Self {
        let server = SessionServer::new(foundation_core::env::host(), SessionConfig::default());
        let caps = ClientCaps::native_current(Platform::Desktop);
        let connection = Connection::stateless(caps, MountSurface::Native, 7);
        let mut view = RefStore::new();
        let catalog = server
            .dispatch(&connection, "server:component_catalog", None)
            .await;
        view.receive(&catalog).then_some(()).expect("Mount catalog");
        let frame = named_action_at(&server, &connection, &view, "Checkbox").await;
        view.receive(&frame).then_some(()).expect("Open Checkbox");
        Self {
            server,
            connection,
            view,
            frame,
        }
    }
    fn read(&self) -> Reading {
        let all = named(&self.view, "checkbox-all");
        let event = signed_field_input(&self.frame, &self.view, "checkbox-all");
        Reading {
            files: ["checkbox-readme", "checkbox-cargo", "checkbox-main"]
                .map(|id| named(&self.view, id)["props"]["CHECKED"] == "true"),
            id: all["id"].as_u64().unwrap(),
            all: all["props"]["CHECKED"] == "true",
            mixed: all["props"]["INDETERMINATE"] == "true",
            size: named(&self.view, "checkbox-size")["text"]
                .as_str()
                .unwrap()
                .to_owned(),
            signed: foundation_ui_runtime::state::verify_state(&self.server.ctx, &event.state)
                .is_ok(),
        }
    }
    async fn select_all(&mut self) {
        let mut event = signed_field_input(&self.frame, &self.view, "checkbox-all");
        event.event_name = "change".into();
        event.value = "true".into();
        event.checked = true;
        let all = named(&self.view, "checkbox-all");
        let change = signed_action(all["actions"]["CHANGE"].as_str().unwrap(), event);
        let reply = self.server.dispatch_request(&self.connection, change).await;
        self.view
            .receive(&reply)
            .then_some(())
            .expect("Apply checkbox change");
    }
    async fn enlarge(&mut self) {
        for id in ["checkbox-size", "checkbox-size-large"] {
            let btn = named(&self.view, id);
            let mut event = signed_field_input(&self.frame, &self.view, id);
            event.event_name = "tap".into();
            event.value = btn["props"]["VALUE"]
                .as_str()
                .unwrap_or_default()
                .to_owned();
            let action = signed_action(btn["actions"]["TAP"].as_str().unwrap(), event);
            self.frame = self.server.dispatch_request(&self.connection, action).await;
            self.view
                .receive(&self.frame)
                .then_some(())
                .expect("Update Size");
        }
    }
}
