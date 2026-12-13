//! Read decoded images and browser navigation timing.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{Page, Result};

/// Dimensions of a decoded image in a visible viewport.
#[derive(Debug, Deserialize, Serialize)]
pub struct DecodedImage {
    /// The natural width in pixels.
    pub width: u32,
    /// The natural height in pixels.
    pub height: u32,
}

/// Resource Timing measurements for a document or one of its resources.
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceTiming {
    /// The resource path.
    pub name: String,
    /// Fetch start in milliseconds from the navigation time origin.
    pub start_time: f64,
    /// First response byte in milliseconds from the navigation time origin.
    pub response_start: f64,
    /// Last response byte in milliseconds from the navigation time origin.
    pub response_end: f64,
    /// Header and encoded body bytes transferred over the network.
    pub transfer_size: u64,
    /// Body bytes after decoding the transfer encoding.
    pub decoded_body_size: u64,
}

/// Navigation Timing measurements for the current document.
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NavigationTiming {
    /// The navigation kind supplied by the browser.
    #[serde(rename = "type")]
    pub kind: String,
    /// End of the document content loaded event from the time origin.
    pub dom_content_loaded_event_end: f64,
    /// End of the load event from the time origin.
    pub load_event_end: f64,
    /// Timing of the main document request.
    #[serde(flatten)]
    pub document: ResourceTiming,
}

/// Performance measurements from one document.
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NavigationPerformance {
    /// Navigation time origin in milliseconds since the Unix epoch.
    pub time_origin: f64,
    /// Timing of the current navigation.
    pub navigation: NavigationTiming,
    /// Resource timing records still retained by the document.
    pub resources: Vec<ResourceTiming>,
}

impl Page<'_> {
    /// Wait for a matching image to decode and appear within the viewport.
    ///
    /// The image must intersect the viewport and pass the browser visibility check.
    /// The method waits for a frame after decoding.
    ///
    /// # Errors
    /// The image fails to decode, the deadline expires, or the browser returns a protocol error.
    pub fn wait_for_decoded_image(
        &self,
        selector: &str,
        timeout: Duration,
    ) -> Result<DecodedImage> {
        let input = json!([selector, timeout.as_millis()]);
        let result = self.eval(&format!(
            r"(async ([selector, budget]) => {{
                const start = performance.now();
                while (performance.now() - start < budget) {{
                    const image = document.querySelector(selector);
                    if (image instanceof HTMLImageElement && image.complete && image.naturalWidth) {{
                        await image.decode();
                        await new Promise(requestAnimationFrame);
                        const box = image.getBoundingClientRect();
                        if (image.isConnected
                            && image.checkVisibility({{opacityProperty:true, visibilityProperty:true}})
                            && box.bottom > 0 && box.top < innerHeight
                            && box.right > 0 && box.left < innerWidth) {{
                            return {{width:image.naturalWidth, height:image.naturalHeight}};
                        }}
                    }}
                    await new Promise(requestAnimationFrame);
                }}
                throw new Error('The matching image did not decode and become visible');
            }})({input})"
        ))?;
        Ok(serde_json::from_value(result)?)
    }

    /// Read the current Navigation Timing and Resource Timing records.
    ///
    /// # Errors
    /// The document has no navigation record or the browser cannot read its timings.
    pub fn navigation_performance(&self) -> Result<NavigationPerformance> {
        let timing = self.eval(
            r"(() => {
                const resources = performance.getEntriesByType('resource');
                const navigation = performance.getEntriesByType('navigation')[0];
                return {
                    timeOrigin: performance.timeOrigin,
                    navigation: navigation?.toJSON(),
                    resources: resources.map(resource => {
                        const timing = resource.toJSON();
                        timing.name = new URL(resource.name).pathname;
                        return timing;
                    })
                };
            })()",
        )?;
        Ok(serde_json::from_value(timing)?)
    }
}
