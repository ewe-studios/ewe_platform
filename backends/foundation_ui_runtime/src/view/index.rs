//! Render one registered action as index content for a host.

use foundation_errstacks::ErrorTrace;
use foundation_ui_wire::ErrorCode;

use crate::action::{Action, ActionError, ActionResult, Context, Interaction};

use super::{full_view, template_types::Html, RenderPlatform};

/// The index content before the host chooses its representation.
pub type IndexResult = Result<Html, ErrorTrace<ActionError>>;

/// Queue the complete view in the receiver of this index action.
///
/// # Errors
/// Returns any view, allocation, or output error.
pub async fn index_content(ctx: &Context, view: Html) -> ActionResult {
    full_view(ctx, ctx.receiver(), &view, None::<&()>)
}

/// Run the registered index implementation for the receiving platform.
///
/// The action must write one complete view without an attached state value.
/// The host can then serve the content as a document or a frame.
///
/// # Errors
/// Returns a scope, platform, handler, or index output error.
pub async fn render_index<V: RenderPlatform<State = (), Input = String>>(
    view: &V,
    ctx: &Context,
) -> IndexResult {
    if !V::IMPLEMENTED {
        return Err(ErrorTrace::new(ActionError::new(
            ErrorCode::UnavailableOrigin,
            "This output only declares the index action",
        )));
    }
    if !V::scope().supports_platform(ctx.surface(), ctx.platform()) {
        return Err(ErrorTrace::new(ActionError::new(
            ErrorCode::UnsupportedAction,
            "The index action does not support this receiver",
        )));
    }

    let call = ctx.for_index_action();
    let event = Interaction {
        node_id: 0,
        event_name: String::new(),
        input_value: String::new(),
        state: (),
    };
    <V as Action<String>>::call(view, &call, event).await?;
    call.into_receiver().into_index()
}
