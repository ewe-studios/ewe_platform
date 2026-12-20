//! Remove the button and bring it back in the same example.

use super::dsl::TooltipDsl;
use super::protocol::TooltipProtocol;
use ewe_specs::{scenario, specification, AsyncFixture};

pub(super) struct TooltipSpec<'a, F: AsyncFixture> {
    example: TooltipDsl<'a, F::ProtocolDriver>,
}

#[specification(tests = tooltip_cases, async_fixture)]
impl<'a, F> TooltipSpec<'a, F>
where
    F: AsyncFixture,
    F::ProtocolDriver: TooltipProtocol,
{
    pub(super) fn new(fixture: &'a mut F) -> Self {
        Self {
            example: TooltipDsl::new(fixture.protocol_driver()),
        }
    }

    #[scenario]
    #[valtron::test]
    pub async fn removing_the_button_offers_a_way_to_restore_it(&mut self) {
        self.example.given_i_see_remove_me().await;
        self.example.when_i_remove_the_button().await;
        self.example.then_restore_button_replaces_remove_me();
    }

    #[scenario]
    #[valtron::test]
    pub async fn restoring_the_button_brings_back_remove_me(&mut self) {
        self.example.given_i_have_removed_the_button().await;
        self.example.when_i_restore_the_button().await;
        self.example.then_remove_me_replaces_restore_button();
    }
}

pub(super) use tooltip_cases as cases;
