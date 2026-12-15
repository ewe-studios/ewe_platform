//! Open the Explorer and register fresh desktop fixtures for its message samples.

use foundation_ui_native::desktop::{px, HeadlessDesktop};

pub(crate) async fn open(server: bool) -> HeadlessDesktop {
    crate::explorer(server).await
}

pub(crate) fn read_earlier_notes(app: &mut HeadlessDesktop) {
    app.scroll_to_offset("message-scroller-conversation", px(-64.));
}

macro_rules! register_message_sample_modes {
    ($driver:ident, $spec:ident; $($scenario:ident),+ $(,)?) => {
        mod desktop_local {
            use super::*;

            $(
                #[valtron_test]
                fn $scenario() {
                    block_on_future_scoped(async {
                        let mut driver = $driver::open(false).await;
                        $spec::new(&mut driver).$scenario().await;
                    });
                }
            )+
        }

        mod desktop_in_process_server {
            use super::*;

            $(
                #[valtron_test]
                fn $scenario() {
                    block_on_future_scoped(async {
                        let mut driver = $driver::open(true).await;
                        $spec::new(&mut driver).$scenario().await;
                    });
                }
            )+
        }
    };
}

pub(crate) use register_message_sample_modes;
