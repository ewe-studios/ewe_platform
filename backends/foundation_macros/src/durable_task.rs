//! Procedural macro `#[valtron::durable_task]` for durable task functions.
//!
//! This macro keeps the original asynchronous function callable in the value namespace.
//! It emits a same-named braced struct in the type namespace that implements `DurableTask`.

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::parse::Parser;

use crate::crate_paths::foundation_core_path;

/// Parsed optional attributes for `#[valtron::durable_task]`.
struct DurableTaskArgs {
    name: Option<(String, Span)>,
    version: Option<(String, Span)>,
    max_attempts: Option<(u32, Span)>,
    backoff_ms: Option<(u64, Span)>,
    quarantine_after: Option<(u32, Span)>,
    quarantine_probe_every: Option<(u32, Span)>,
    quarantine_recovery_successes: Option<(u32, Span)>,
}

/// Entry point for `#[valtron::durable_task]`.
pub(crate) fn durable_task(attr: TokenStream, item: TokenStream) -> TokenStream {
    let args = match parse_args(attr) {
        Ok(args) => args,
        Err(err) => return err.to_compile_error(),
    };
    let func = match syn::parse2::<syn::ItemFn>(item) {
        Ok(func) => func,
        Err(err) => return err.to_compile_error(),
    };
    expand(&args, &func).unwrap_or_else(|err| err.to_compile_error())
}

/// Parses a non-duplicate positive `u32` attribute into `slot`.
fn parse_positive_u32_attr(
    meta: &syn::meta::ParseNestedMeta<'_>,
    attr_name: &str,
    slot: &mut Option<(u32, Span)>,
) -> syn::Result<()> {
    if slot.is_some() {
        return Err(meta.error(format!(
            "duplicate `{attr_name}` attribute in #[durable_task]"
        )));
    }
    let lit: syn::LitInt = meta.value()?.parse()?;
    let parsed = lit.base10_parse::<u32>()?;
    if parsed == 0 {
        return Err(syn::Error::new(
            lit.span(),
            format!("#[durable_task] `{attr_name}` must be >= 1"),
        ));
    }
    *slot = Some((parsed, lit.span()));
    Ok(())
}

/// Parses a non-duplicate string attribute into `slot`.
fn parse_str_attr(
    meta: &syn::meta::ParseNestedMeta<'_>,
    attr_name: &str,
    slot: &mut Option<(String, Span)>,
) -> syn::Result<()> {
    if slot.is_some() {
        return Err(meta.error(format!(
            "duplicate `{attr_name}` attribute in #[durable_task]"
        )));
    }
    let value: syn::LitStr = meta.value()?.parse()?;
    *slot = Some((value.value(), value.span()));
    Ok(())
}

/// Parses optional attribute arguments for `#[valtron::durable_task]`.
fn parse_args(attr: TokenStream) -> syn::Result<DurableTaskArgs> {
    let mut args = DurableTaskArgs {
        name: None,
        version: None,
        max_attempts: None,
        backoff_ms: None,
        quarantine_after: None,
        quarantine_probe_every: None,
        quarantine_recovery_successes: None,
    };

    if attr.is_empty() {
        return Ok(args);
    }

    let parser = syn::meta::parser(|meta| {
        if meta.path.is_ident("name") {
            parse_str_attr(&meta, "name", &mut args.name)
        } else if meta.path.is_ident("version") {
            parse_str_attr(&meta, "version", &mut args.version)
        } else if meta.path.is_ident("max_attempts") {
            parse_positive_u32_attr(&meta, "max_attempts", &mut args.max_attempts)
        } else if meta.path.is_ident("backoff_ms") {
            if args.backoff_ms.is_some() {
                return Err(meta.error("duplicate `backoff_ms` attribute in #[durable_task]"));
            }
            let lit: syn::LitInt = meta.value()?.parse()?;
            args.backoff_ms = Some((lit.base10_parse::<u64>()?, lit.span()));
            Ok(())
        } else if meta.path.is_ident("quarantine_after") {
            parse_positive_u32_attr(&meta, "quarantine_after", &mut args.quarantine_after)
        } else if meta.path.is_ident("quarantine_probe_every") {
            parse_positive_u32_attr(
                &meta,
                "quarantine_probe_every",
                &mut args.quarantine_probe_every,
            )
        } else if meta.path.is_ident("quarantine_recovery_successes") {
            parse_positive_u32_attr(
                &meta,
                "quarantine_recovery_successes",
                &mut args.quarantine_recovery_successes,
            )
        } else {
            Err(meta.error(
                "unknown #[durable_task] attribute; expected `name`, `version`, `max_attempts`, `backoff_ms`, `quarantine_after`, `quarantine_probe_every`, or `quarantine_recovery_successes`",
            ))
        }
    });

    parser.parse2(attr)?;
    Ok(args)
}

/// Validates an action name string at compile time.
fn validate_action_name(value: &str, span: Span) -> syn::Result<()> {
    if value.trim().is_empty() {
        return Err(syn::Error::new(
            span,
            "#[durable_task] `name` must not be empty or whitespace",
        ));
    }
    if value
        .chars()
        .any(|ch| ch == '.' || ch == ':' || ch.is_whitespace() || ch.is_control())
    {
        return Err(syn::Error::new(
            span,
            "#[durable_task] `name` must not contain `.`, `:`, whitespace, or control characters",
        ));
    }
    Ok(())
}

/// Validates a version string at compile time.
fn validate_version(value: &str, span: Span) -> syn::Result<()> {
    if value.trim().is_empty() || value != value.trim() {
        return Err(syn::Error::new(
            span,
            "#[durable_task] `version` must be nonempty trimmed text",
        ));
    }
    Ok(())
}

/// Builds the `default_retry_policy` body expression from parsed macro attributes.
fn build_retry_policy_expr(args: &DurableTaskArgs, fc: &TokenStream) -> TokenStream {
    if args.max_attempts.is_none() && args.backoff_ms.is_none() {
        return quote! { ::core::option::Option::None };
    }
    let max_attempts = args.max_attempts.map_or(1u32, |(v, _)| v);
    let backoff_expr = if let Some((delay_ms, _)) = args.backoff_ms {
        quote! { #fc::durable::promises::BackoffStrategy::Fixed { delay_ms: #delay_ms } }
    } else {
        quote! {
            #fc::durable::promises::BackoffStrategy::Exponential {
                initial_delay_ms: 1_000,
                multiplier_bps: 20_000,
                max_delay_ms: 60_000,
            }
        }
    };
    quote! {
        ::core::option::Option::Some(#fc::durable::promises::RetryPolicy {
            max_attempts: #max_attempts,
            backoff: #backoff_expr,
            jitter_bps: 0,
        })
    }
}

/// Builds the `default_quarantine_policy` body expression from parsed macro attributes.
fn build_quarantine_policy_expr(args: &DurableTaskArgs, fc: &TokenStream) -> TokenStream {
    if args.quarantine_after.is_none()
        && args.quarantine_probe_every.is_none()
        && args.quarantine_recovery_successes.is_none()
    {
        return quote! { ::core::option::Option::None };
    }
    let failure_threshold = args.quarantine_after.map_or(5u32, |(v, _)| v);
    let probe_every_n = args.quarantine_probe_every.map_or(5u32, |(v, _)| v);
    let recovery_successes = args.quarantine_recovery_successes.map_or(3u32, |(v, _)| v);
    quote! {
        ::core::option::Option::Some(#fc::durable::promises::QuarantinePolicy {
            failure_threshold: #failure_threshold,
            probe_every_n: #probe_every_n,
            recovery_successes: #recovery_successes,
            window_ms: ::core::option::Option::None,
        })
    }
}

/// Validates that the annotated item is a non-generic two-argument `async fn` with a return type.
fn validate_fn_sig(func: &syn::ItemFn) -> syn::Result<()> {
    if func.sig.asyncness.is_none() {
        return Err(syn::Error::new_spanned(
            &func.sig,
            "#[durable_task] requires an `async fn`",
        ));
    }
    if !func.sig.generics.params.is_empty() || func.sig.generics.where_clause.is_some() {
        return Err(syn::Error::new_spanned(
            &func.sig.generics,
            "#[durable_task] does not support generic functions or where clauses",
        ));
    }
    if func.sig.inputs.len() != 2 {
        return Err(syn::Error::new_spanned(
            &func.sig.inputs,
            "#[durable_task] requires two arguments: `(ctx: TaskContext, payload: PromisePayload)`",
        ));
    }
    for input in &func.sig.inputs {
        if matches!(input, syn::FnArg::Receiver(_)) {
            return Err(syn::Error::new_spanned(
                input,
                "#[durable_task] does not support `self` receivers",
            ));
        }
    }
    if matches!(func.sig.output, syn::ReturnType::Default) {
        return Err(syn::Error::new_spanned(
            &func.sig,
            "#[durable_task] must return `Result<PromisePayload, PromisePayload>`",
        ));
    }
    Ok(())
}

/// Validates the annotated function and emits the braced `DurableTask` struct.
fn expand(args: &DurableTaskArgs, func: &syn::ItemFn) -> syn::Result<TokenStream> {
    validate_fn_sig(func)?;

    let fn_ident = &func.sig.ident;
    let vis = &func.vis;

    let (action_name, action_span) = match &args.name {
        Some((value, span)) => (value.clone(), *span),
        None => (fn_ident.to_string(), fn_ident.span()),
    };
    validate_action_name(&action_name, action_span)?;

    let (version, version_span) = match &args.version {
        Some((value, span)) => (value.clone(), *span),
        None => (String::from("0.0.1"), fn_ident.span()),
    };
    validate_version(&version, version_span)?;

    let fc = foundation_core_path();
    let default_retry_policy_body = build_retry_policy_expr(args, &fc);
    let default_quarantine_policy_body = build_quarantine_policy_expr(args, &fc);

    Ok(quote! {
        #func

        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, Debug, Default)]
        #vis struct #fn_ident {}

        impl #fn_ident {
            /// Returns the action name for this durable task.
            pub const ACTION_NAME: &'static str = #action_name;

            /// Returns the version string for this durable task.
            pub const VERSION: &'static str = #version;

            /// Creates a new handle for this durable task.
            #[must_use]
            pub const fn new() -> Self {
                Self {}
            }
        }

        impl #fc::durable::promises::ActionDescriptor for #fn_ident {
            fn action_name(&self) -> &str {
                Self::ACTION_NAME
            }

            fn version(&self) -> &str {
                Self::VERSION
            }
        }

        impl #fc::durable::promises::DurableTask for #fn_ident {
            fn action_name(&self) -> &str {
                Self::ACTION_NAME
            }

            fn version(&self) -> &str {
                Self::VERSION
            }

            fn run(
                &self,
                ctx: #fc::durable::promises::TaskContext,
                payload: #fc::durable::promises::PromisePayload,
            ) -> #fc::durable::promises::TaskRunFuture<'_> {
                ::std::boxed::Box::pin(async move {
                    #fn_ident(ctx, payload).await.map_err(|err| {
                        #fc::durable::promises::IntoTaskFailure::into_task_failure(err)
                            .into_payload()
                    })
                })
            }

            fn run_task(
                &self,
                ctx: #fc::durable::promises::TaskContext,
                payload: #fc::durable::promises::PromisePayload,
            ) -> #fc::durable::promises::TaskFailureRunFuture<'_> {
                ::std::boxed::Box::pin(async move {
                    #fn_ident(ctx, payload)
                        .await
                        .map_err(#fc::durable::promises::IntoTaskFailure::into_task_failure)
                })
            }

            fn default_retry_policy(&self) -> ::core::option::Option<#fc::durable::promises::RetryPolicy> {
                #default_retry_policy_body
            }

            fn default_quarantine_policy(&self) -> ::core::option::Option<#fc::durable::promises::QuarantinePolicy> {
                #default_quarantine_policy_body
            }
        }
    })
}
