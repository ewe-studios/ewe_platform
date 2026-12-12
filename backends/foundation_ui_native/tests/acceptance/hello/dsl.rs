//! The domain steps shared by the Hello host cases.

use crate::protocol::{
    HelloObservation, HelloProtocol, RemoteHelloProtocol, RemoteObservation,
};

pub(crate) struct HelloDsl<'a, D> {
    driver: &'a mut D,
    observed: Option<HelloObservation>,
}

impl<'a, D: HelloProtocol> HelloDsl<'a, D> {
    pub(crate) fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            observed: None,
        }
    }

    pub(crate) async fn when_i_open_it(&mut self) {
        self.observed = Some(self.driver.open_and_observe().await);
    }

    pub(crate) fn then_i_see_in_the_view(&self, text: &str) {
        let observed = self.observed.as_ref().expect("observe the open view");
        assert_eq!(observed.text, text);
    }

    pub(crate) fn then_i_see_in_the_window(&self, text: &str) {
        self.then_i_see_in_the_view(text);
        let observed = self.observed.as_ref().expect("observe the open view");
        assert!(observed.native_window, "open a real desktop window");
    }
}

pub(crate) struct RemoteHelloDsl<'a, D> {
    driver: &'a mut D,
    next_greeting: Option<String>,
    initial: Option<RemoteObservation>,
    updated: Option<RemoteObservation>,
}

impl<'a, D: RemoteHelloProtocol> RemoteHelloDsl<'a, D> {
    pub(crate) fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            next_greeting: None,
            initial: None,
            updated: None,
        }
    }

    pub(crate) async fn given_the_server_greeting_starts_at_and_later_changes_to(
        &mut self,
        initial: &str,
        update: &str,
    ) {
        self.driver.configure_service(initial).await;
        self.next_greeting = Some(update.to_owned());
    }

    pub(crate) async fn when_i_open_the_combined_demo(&mut self) {
        self.initial = Some(self.driver.open_and_observe().await);
    }

    pub(crate) fn then_i_see_the_local_greeting_above_the_server_greeting(
        &self,
        local: &str,
        text: &str,
    ) {
        let observed = self.initial.as_ref().expect("open the server demo");
        assert_eq!(observed.server_text, text);
        assert_eq!(observed.local_text, local);
        assert!(observed.local_top < observed.server_top);
        assert!(!observed.session.is_empty(), "observe the open host");
    }

    pub(crate) async fn when_the_server_publishes_its_next_greeting(&mut self) {
        let greeting = self.next_greeting.take().expect("supply the next greeting");
        self.updated = Some(self.driver.publish_and_observe(&greeting).await);
    }

    pub(crate) fn then_i_see_the_updated_server_greeting_below_the_same_local_greeting(
        &self,
        local: &str,
        text: &str,
    ) {
        let initial = self.initial.as_ref().expect("open the server demo");
        let updated = self.updated.as_ref().expect("observe the server update");
        assert_eq!(updated.server_text, text);
        assert_eq!(updated.local_text, local);
        assert_eq!(updated.local_text, initial.local_text);
        assert!(updated.local_top < updated.server_top);
        assert_eq!(updated.session, initial.session);
    }
}
