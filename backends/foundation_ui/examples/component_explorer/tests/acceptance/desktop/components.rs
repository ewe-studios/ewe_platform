//! Exercise the shared settings in the owned explorer window.

use foundation_context::Ctx;
use foundation_ui_native::{
    desktop::{DesktopControl, DesktopError},
    infrastructure::testing::desktop::CurrentApplicationInspector,
};

use super::{accessible_text, act, check, expect, wait_for_reply};

const SWITCH: &str = "product-updates-switch";
const COUNT: &str = "accepted-setting-changes";

pub(super) async fn settings(
    app: &mut DesktopControl,
    ctx: &Ctx,
    observer: &CurrentApplicationInspector,
) -> Result<(), DesktopError> {
    act(app, ctx, "product-updates").await?;
    let initial = accessible_text(observer, &[(COUNT, "Accepted changes: 0")]).await?;
    app.focus(SWITCH)?;
    for count in [1, 2] {
        app.enter()?;
        wait_for_reply(app, ctx).await?;
        let text = format!("Accepted changes: {count}");
        let observation = accessible_text(observer, &[(COUNT, text.as_str())]).await?;
        check(
            observation.window == initial.window,
            "The switch updates the owned settings window",
        )?;
        check(
            app.is_focused(SWITCH)?,
            "The switch keeps keyboard focus after the change",
        )?;
    }
    act(app, ctx, "reset-settings").await?;
    expect(app, COUNT, "Accepted changes: 0")?;
    act(app, ctx, "show-catalog").await?;

    for case in ["locked-updates-off", "locked-updates-on"] {
        act(app, ctx, case).await?;
        check(
            app.focus(SWITCH).is_err(),
            "A locked switch has no keyboard focus handle",
        )?;
        check(
            app.invoke(SWITCH).is_err(),
            "A locked switch has no available action",
        )?;
        accessible_text(observer, &[(COUNT, "Accepted changes: 0")]).await?;
        act(app, ctx, "show-catalog").await?;
    }
    println!("Native settings: enabled, locked off, locked on, and reset passed.");
    Ok(())
}
