# Attachment — gallery acceptance plan

The owner approves the component review and implementation sequence on 20 December 2026.

[Feature](../features/03-story.md) · [Story](../STORY.md) · [Kit evidence](../research/01-source.md)

## Test plan

1. Run the [55 gallery examples](../features/03-story.md#scenarios) with fresh Local and signed Server fixtures.
2. Compare the [five sections](../checks/04-acceptance/visuals.md) with the three Kit images.
3. Check every message and verify unchanged sample states after retry and removal.
4. Compare both preview actions independently. Reject duplicate feedback.
5. Scroll both axes. Check clipped content, hover controls and all four sizes.

## Implementation plan

1. Keep fixed gallery samples separate from draft commands.
2. Use named controls for each item, status, action and notification.
3. Keep nested actions independent of the card click.
4. Repeat each case and inspect the remaining visual details in both themes.

## Evidence

Record the host, inputs, observed results and action counts. Attach captures for visible changes.
Run the [writing check](../checks/01-coverage/check.md) separately.

[Kit visual references](../research/01-source.md#reference-images)

## Desktop audit for issue 2750

Revision `eed85d97f` shows one draft file. Keep draft commands separate from gallery actions.
The gallery shows fixed samples. Retry and preview actions each show one message. Remove keeps all eight samples and shows no message.

![Light gallery](../../../design/explorer-review/reference/light/05-attachment.jpg)
![Lower sections](../../../design/explorer-review/reference/light/05-attachment-page2.jpg)
![Dark gallery](../../../design/explorer-review/reference/dark/05-attachment.jpg)

1. Use the [measured sections](../checks/04-acceptance/visuals.md) and the named targets from the gallery examples.
2. Keep the eight Composer items in one horizontal row. Show the clipped edges and hover actions.
3. Distinguish the two 62 percent indicators from the upload with unknown duration.
4. Test Open and the preview surface separately. Preserve the file after retry and removal.
5. Compare the four file sizes and the custom tile with the lower section image.
6. Register each gallery check in both modes. Keep the draft checks for removal during retry and late completion.
7. Record actual Mac captures and list any unverified motion or paint details.
