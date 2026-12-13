//! Present the Foundation language cases through their shared application state.

use foundation_context::Ctx;
use foundation_ui_runtime::{
    action::{ActionRegistry, RegistrationError},
    view::ViewIds,
};

pub mod language;

#[cfg(all(feature = "server", not(target_family = "wasm")))]
pub mod server;

/// Install a fresh case state for one explorer application.
pub fn install(ctx: &Ctx) {
    ctx.store(ViewIds::default());
    language::install(ctx);
}

/// Register the same case actions for the selected application host.
///
/// # Errors
/// Return a registration error when action names conflict.
pub fn registry<const SERVER: bool>() -> Result<ActionRegistry, RegistrationError> {
    let mut actions = ActionRegistry::new();
    language::register::<SERVER>(&mut actions)?;
    Ok(actions)
}
