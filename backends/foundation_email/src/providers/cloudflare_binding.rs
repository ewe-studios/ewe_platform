//! Cloudflare Workers `send_email` JavaScript binding provider.
//!
//! This module compiles only on WebAssembly (Wasm) targets when the
//! `wasm-cf-binding` feature is enabled.

use std::future::Future;
use std::pin::Pin;

use foundation_compact::SendWrapper;
use foundation_context::Ctx;
use js_sys::{Array, Function, Object, Promise, Reflect};
use tracing::{debug, info, warn};
use wasm_bindgen::{JsCast as _, JsValue};
use wasm_bindgen_futures::JsFuture;

use crate::error::EmailError;
use crate::sender::EmailSender;
use crate::types::{
    accepted_at_ms, next_message_id, EmailAddress, EmailLimits, EmailMessage, EmailReceipt,
};

/// Sends emails through a Cloudflare Workers `send_email` binding object.
pub struct CloudflareBindingEmailSender {
    binding: SendWrapper<JsValue>,
    limits: EmailLimits,
}

impl std::fmt::Debug for CloudflareBindingEmailSender {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CloudflareBindingEmailSender")
            .field("limits", &self.limits)
            .finish_non_exhaustive()
    }
}

impl CloudflareBindingEmailSender {
    /// Creates a sender wrapping a Cloudflare Workers `send_email` binding.
    #[must_use]
    pub fn new(binding: JsValue) -> Self {
        Self::with_limits(binding, EmailLimits::default())
    }

    /// Creates a sender with explicit validation limits.
    #[must_use]
    pub fn with_limits(binding: JsValue, limits: EmailLimits) -> Self {
        Self {
            binding: SendWrapper::new(binding),
            limits,
        }
    }

    /// Replaces the validation limits for this sender.
    #[must_use]
    pub fn limits(mut self, limits: EmailLimits) -> Self {
        self.limits = limits;
        self
    }

    async fn send_inner(
        &self,
        message: &EmailMessage,
        ctx: &Ctx,
    ) -> Result<EmailReceipt, EmailError> {
        let span = tracing::info_span!(
            "send",
            provider = "cloudflare_binding",
            recipient_count = message.to.len()
        );
        let _entered = span.enter();

        message.validate(&self.limits)?;
        let payload = build_js_payload(message)?;

        let send_prop = Reflect::get(&self.binding, &JsValue::from_str("send"))
            .map_err(|err| EmailError::WasmBinding(format_js_error(&err)))?;
        let send_fn = send_prop.dyn_into::<Function>().map_err(|_| {
            EmailError::WasmBinding(
                "Cloudflare send_email binding lacks a send function".to_string(),
            )
        })?;

        debug!(
            provider = "cloudflare_binding",
            "invoking Cloudflare send_email binding"
        );
        let promise_value = send_fn.call1(&self.binding, &payload).map_err(|err| {
            warn!(
                provider = "cloudflare_binding",
                "Cloudflare send_email call threw"
            );
            EmailError::WasmBinding(format_js_error(&err))
        })?;
        let promise = promise_value.dyn_into::<Promise>().map_err(|_| {
            EmailError::WasmBinding("Cloudflare send_email did not return a Promise".to_string())
        })?;

        let result = JsFuture::from(promise).await.map_err(|err| {
            warn!(
                provider = "cloudflare_binding",
                "Cloudflare send_email promise rejected"
            );
            EmailError::WasmBinding(format_js_error(&err))
        })?;

        let message_id = extract_message_id(&result).map_or_else(|| next_message_id(ctx), Ok)?;
        let receipt = EmailReceipt {
            message_id,
            provider: "cloudflare_binding".to_string(),
            accepted_at_ms: accepted_at_ms(ctx)?,
        };
        info!(
            provider = "cloudflare_binding",
            message_id = %receipt.message_id,
            "email accepted by Cloudflare binding"
        );
        Ok(receipt)
    }
}

impl EmailSender for CloudflareBindingEmailSender {
    fn send<'life0, 'life1, 'life2, 'async_trait>(
        &'life0 self,
        message: &'life1 EmailMessage,
        ctx: &'life2 Ctx,
    ) -> Pin<Box<dyn Future<Output = Result<EmailReceipt, EmailError>> + Send + 'async_trait>>
    where
        'life0: 'async_trait,
        'life1: 'async_trait,
        'life2: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(SendWrapper::new(self.send_inner(message, ctx)))
    }
}

fn build_js_payload(message: &EmailMessage) -> Result<JsValue, EmailError> {
    let payload = Object::new();
    set_prop(&payload, "from", &address_to_js(&message.from)?)?;
    set_prop(&payload, "to", &addresses_to_js(&message.to)?)?;
    if !message.cc.is_empty() {
        set_prop(&payload, "cc", &addresses_to_js(&message.cc)?)?;
    }
    if !message.bcc.is_empty() {
        set_prop(&payload, "bcc", &addresses_to_js(&message.bcc)?)?;
    }
    if let Some(reply_to) = &message.reply_to {
        set_prop(&payload, "replyTo", &address_to_js(reply_to)?)?;
    }
    set_prop(&payload, "subject", &JsValue::from_str(&message.subject))?;
    if let Some(text) = &message.text {
        set_prop(&payload, "text", &JsValue::from_str(text))?;
    }
    if let Some(html) = &message.html {
        set_prop(&payload, "html", &JsValue::from_str(html))?;
    }
    if !message.headers.is_empty() {
        let headers = Object::new();
        for (name, value) in &message.headers {
            set_prop(&headers, name, &JsValue::from_str(value))?;
        }
        set_prop(&payload, "headers", &headers.into())?;
    }
    Ok(payload.into())
}

fn address_to_js(addr: &EmailAddress) -> Result<JsValue, EmailError> {
    if let Some(name) = addr
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
    {
        let obj = Object::new();
        set_prop(&obj, "email", &JsValue::from_str(&addr.email))?;
        set_prop(&obj, "name", &JsValue::from_str(name))?;
        Ok(obj.into())
    } else {
        Ok(JsValue::from_str(&addr.email))
    }
}

fn addresses_to_js(addresses: &[EmailAddress]) -> Result<JsValue, EmailError> {
    let array = Array::new();
    for addr in addresses {
        array.push(&address_to_js(addr)?);
    }
    Ok(array.into())
}

fn set_prop(target: &Object, key: &str, value: &JsValue) -> Result<(), EmailError> {
    Reflect::set(target, &JsValue::from_str(key), value)
        .map(|_| ())
        .map_err(|err| EmailError::WasmBinding(format_js_error(&err)))
}

fn extract_message_id(result: &JsValue) -> Option<String> {
    if !result.is_object() {
        return None;
    }
    let value = Reflect::get(result, &JsValue::from_str("messageId")).ok()?;
    let id = value.as_string()?;
    let trimmed = id.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn format_js_error(error: &JsValue) -> String {
    error
        .as_string()
        .or_else(|| {
            Reflect::get(error, &JsValue::from_str("message"))
                .ok()
                .and_then(|value| value.as_string())
        })
        .unwrap_or_else(|| format!("{error:?}"))
}
