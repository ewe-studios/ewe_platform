//! Run the registered view action on the receiving platform.

use std::future::{ready, Future};

use foundation_errstacks::ErrorTrace;
use foundation_ui_wire::{ErrorCode, Platform};
use serde::{de::DeserializeOwned, Serialize};

use crate::action::{
    Action, ActionError, ActionFuture, ActionResult, Context, Interaction, Origin, Scope,
};

#[cfg(not(target_family = "wasm"))]
#[doc(hidden)]
pub trait RenderFuture: Future<Output = ActionResult> + Send {}
#[cfg(not(target_family = "wasm"))]
impl<F: Future<Output = ActionResult> + Send> RenderFuture for F {}

#[cfg(target_family = "wasm")]
#[doc(hidden)]
pub trait RenderFuture: Future<Output = ActionResult> {}
#[cfg(target_family = "wasm")]
impl<F: Future<Output = ActionResult>> RenderFuture for F {}

/// An action that presents a view to the receiving platform.
///
/// Register a view instance with the action registry. The receiver's platform
/// selects one method. The action origin and scope still govern routing.
pub trait RenderPlatform: Send + Sync + 'static {
    /// The component state decoded from the signed action request.
    type State: Serialize + DeserializeOwned + Send + 'static;
    /// The input decoded from the action event.
    type Input: DeserializeOwned + 'static;

    /// The action name used in the registry.
    const NAME: &'static str;
    /// Whether this build includes the handler.
    const IMPLEMENTED: bool = true;

    /// The endpoint that owns the action, if one endpoint owns it.
    #[must_use]
    fn origin() -> Option<Origin> {
        Some(Origin::Host)
    }
    /// The mount surfaces where the action can run.
    #[must_use]
    fn scope() -> Scope {
        Scope::All
    }

    /// Renders the shared presentation.
    fn web(&self, ctx: &Context, event: Interaction<Self::State, Self::Input>)
        -> impl RenderFuture;

    /// Renders the presentation for iOS and Android.
    fn mobile(
        &self,
        ctx: &Context,
        event: Interaction<Self::State, Self::Input>,
    ) -> impl RenderFuture {
        self.web(ctx, event)
    }

    /// Renders the presentation for desktop.
    fn desktop(
        &self,
        ctx: &Context,
        event: Interaction<Self::State, Self::Input>,
    ) -> impl RenderFuture {
        self.web(ctx, event)
    }
}

impl<V: RenderPlatform> Action<V::Input> for V {
    type State = <V as RenderPlatform>::State;

    const NAME: &'static str = <V as RenderPlatform>::NAME;
    const IMPLEMENTED: bool = <V as RenderPlatform>::IMPLEMENTED;

    fn origin() -> Option<Origin> {
        <V as RenderPlatform>::origin()
    }

    fn scope() -> Scope {
        <V as RenderPlatform>::scope()
    }

    fn call<'a>(
        &'a self,
        ctx: &'a Context,
        event: Interaction<<V as RenderPlatform>::State, V::Input>,
    ) -> ActionFuture<'a> {
        match ctx.platform() {
            Platform::Web => Box::pin(self.web(ctx, event)),
            Platform::Ios | Platform::Android => Box::pin(self.mobile(ctx, event)),
            Platform::Desktop => Box::pin(self.desktop(ctx, event)),
            platform => Box::pin(ready(Err(ErrorTrace::new(ActionError::new(
                ErrorCode::InvalidInput,
                format!("Unsupported rendering platform {}", platform.0),
            ))))),
        }
    }
}
