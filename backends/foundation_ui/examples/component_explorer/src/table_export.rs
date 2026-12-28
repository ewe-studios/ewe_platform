//! Desktop export hook for the shared stock sample.

pub use foundation_ui::stories::explorer::table_export::*;

#[cfg(feature = "desktop")]
pub use desktop::configure;

#[cfg(feature = "desktop")]
mod desktop {
    use super::TableExport;
    use foundation_context::Ctx;
    use foundation_ui_native::desktop::LaunchAssets;

    /// Register the local destination for a successful stock export in either delivery mode.
    #[must_use]
    pub fn configure(assets: LaunchAssets, ctx: Ctx) -> LaunchAssets {
        let write = move |value: String| {
            let service = ctx.get::<TableExport>();
            async move {
                let service =
                    service.ok_or("Set the export directory with EWE_EXPLORER_EXPORT_DIR")?;
                service.export(value).await
            }
        };
        assets
            .with_export("stock-export", write.clone())
            .with_export("gallery-stock-export", write)
    }
}
