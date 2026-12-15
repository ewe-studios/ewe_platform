//! Check native form validation and keep both draft fields.

use foundation_context::Ctx;
use foundation_ui_native::{
    desktop::{DesktopControl, DesktopError},
    infrastructure::testing::desktop::{
        CurrentApplicationInspector, ElementRole, ElementSelector, WindowRequest,
    },
};

use super::{accessible_text, act, check, failure, wait_for_reply};

const NAME: &str = "customer-name";
const QUANTITY: &str = "order-quantity";
const PRIVATE_NAME: &str = "Ada {private}";

pub(super) async fn forms(
    app: &mut DesktopControl,
    ctx: &Ctx,
    observer: &CurrentApplicationInspector,
) -> Result<(), DesktopError> {
    for (case, invalid, message, correction) in [
        (
            "quantity-range",
            "2001",
            "Quantity must be between 1 and 2000.",
            None,
        ),
        (
            "quantity-correction",
            "2001",
            "Quantity must be between 1 and 2000.",
            Some("200"),
        ),
        (
            "quantity-trailing-text",
            "2x",
            "Quantity must contain a whole number.",
            Some("2"),
        ),
    ] {
        act(app, ctx, case).await?;
        app.focus(NAME)?;
        app.type_text(PRIVATE_NAME)?;
        app.focus(QUANTITY)?;
        app.type_text(invalid)?;
        if correction.is_none() {
            app.focus("submit-order")?;
        }
        submit(app, ctx).await?;
        let initial = accessible_text(
            observer,
            &[
                ("quantity-feedback", message),
                ("accepted-order-count", "Accepted orders: 0"),
            ],
        )
        .await?;
        drafts(observer, initial.window, invalid).await?;
        if let Some(corrected) = correction {
            check(
                app.is_focused(QUANTITY)?,
                "The quantity keeps keyboard focus after validation",
            )?;
            app.backspace()?;
            submit(app, ctx).await?;
            let receipt = format!("Order quantity: {corrected}");
            accessible_text(
                observer,
                &[
                    ("order-receipt", receipt.as_str()),
                    ("accepted-order-count", "Accepted orders: 1"),
                ],
            )
            .await?;
            drafts(observer, initial.window, corrected).await?;
            submit(app, ctx).await?;
            accessible_text(observer, &[("accepted-order-count", "Accepted orders: 1")]).await?;
        }
        act(app, ctx, "show-catalog").await?;
        println!("Native forms: {case} passed.");
    }
    println!("Native forms: range, correction, and trailing text passed.");
    Ok(())
}

async fn submit(app: &mut DesktopControl, ctx: &Ctx) -> Result<(), DesktopError> {
    app.enter()?;
    wait_for_reply(app, ctx).await
}

async fn drafts(
    observer: &CurrentApplicationInspector,
    window: u64,
    quantity: &str,
) -> Result<(), DesktopError> {
    let view = observer
        .observe(WindowRequest {
            window: Some(window),
            required: [NAME, QUANTITY]
                .into_iter()
                .map(|id| ElementSelector {
                    id: id.into(),
                    role: ElementRole::TextField,
                    require_bounds: true,
                    border: None,
                })
                .collect(),
            ..WindowRequest::default()
        })
        .await
        .map_err(|error| failure(error.to_string()))?;
    check(
        view.elements[NAME].text == PRIVATE_NAME && view.elements[QUANTITY].text == quantity,
        "The native window keeps both draft values",
    )
}
