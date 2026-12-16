# Message — gallery acceptance plan

The owner approves this plan on 15 December 2026.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Test plan

Check each example separately. Use the [complete gallery cases](../checks/04-acceptance/gallery.feature) for all remaining observations.

- B3. Actions shows “The response could not be sent.”. I inspect its footer. Failed to send and Retry appear together below that response.
- B4. Attachment shows the sales dashboard reply. I inspect the file. The reply shows sales-dashboard.pdf, “PDF · 2.4 MB” and Open.

## Implementation plan

Retry belongs to the failed response. Open belongs to the attached document.
Compare the [Kit images](../features/03-story.md#kit-sections-and-images) with the corresponding sections in both delivery modes.
Record each input, visible result and difference. Repeat with one incorrect observation and verify that the check fails.

## Evidence

[Source record](../research/01-source.md) · [Visual check](../checks/02-visual-reference/check.md)
