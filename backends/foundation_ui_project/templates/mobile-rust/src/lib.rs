use foundation_context::Ctx;
use foundation_ui_native::{CoreError, NativeCore, NativePlatform};
use foundation_ui_runtime::{
    action::{ActionError, ActionRegistry, ActionResult, Context, Interaction},
    action, html,
    view::{full_view, index_content, template_types::Html, RenderPlatform, ViewIds},
};
use std::sync::{Arc, atomic::{AtomicU64, Ordering}};

uniffi::setup_scaffolding!();

fn counter(ctx: &Context) -> Result<Arc<AtomicU64>, foundation_errstacks::ErrorTrace<ActionError>> {
    ctx.get::<AtomicU64>().ok_or_else(|| foundation_errstacks::ErrorTrace::new(
        ActionError::new(foundation_ui_wire::ErrorCode::ActionFailed, "Missing counter"),
    ))
}

fn screen(count: u64) -> Html {
    html! { <Stack>{% if COMPOSED %}<Text>{app_identity::TITLE.trim()}</Text>{% endif %}<Text>{count.to_string()}</Text>
        <Button on:tap={increment}>Increment</Button></Stack> }
}

struct IndexView;

#[foundation_ui_runtime::index_view]
impl RenderPlatform for IndexView {
    const NAME: &'static str = "show";

    async fn web(&self, ctx: &Context, _event: Interaction<()>) -> ActionResult {
        index_content(ctx, screen(counter(ctx)?.load(Ordering::Relaxed))).await
    }
}

#[action(host)]
async fn increment(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let count = counter(ctx)?.fetch_add(1, Ordering::Relaxed);
    full_view(ctx, ctx.receiver(), &screen(count.wrapping_add(1)), None::<&()>)
}

#[uniffi::export]
pub fn create_counter_core(platform: NativePlatform) -> Result<Arc<NativeCore>, CoreError> {
    let ctx = Ctx::host();
    ctx.store(AtomicU64::new(0));
    ctx.store(ViewIds::range(1, u32::MAX));
    let mut actions = ActionRegistry::new();
    actions.register(IndexView).and_then(|()| actions.register(increment))
        .map_err(|e| CoreError::BadReference { detail: e.to_string() })?;
    Ok(NativeCore::builder(platform, ctx, actions).build())
}

#[uniffi::export]
pub async fn initial_counter_frame(core: Arc<NativeCore>) -> Result<Vec<u8>, CoreError> {
    core.open_index::<IndexView>().await
}
