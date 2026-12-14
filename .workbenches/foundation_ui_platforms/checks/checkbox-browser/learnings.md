# Checkbox browser learnings

The Checkbox uses a native browser checkbox input.
The browser exposes its mixed state through the `indeterminate` property.
The checked value stays false while the mixed flag is true.

The input's checked property supplies the Boolean action value.
A disabled input leaves the checkbox group unchanged.

The JavaScript frame tests verify these rules without starting a browser.
The Chromium acceptance tests still need to verify the accessible state and focus behavior.
