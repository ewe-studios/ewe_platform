# Hello mobile layout revision

Status pending owner approval.

The current mobile apps show both greetings. Equal height regions leave a large gap. Long server text sits near the card edge on Android. The Refresh button appears separate from the server greeting.

[Open the layout preview](hello-mobile.html) · [View the design image](hello-mobile.png)

The preview shows a short message at 390 points and a long message at 320 points of available width. It shows the proposed layout in a browser. Native controls and system chrome will follow each host.

## Proposed layout

- Place both cards in one vertical stack below the system controls. Use 20 units around the stack and 16 units between cards.
- Let both cards grow with their contents. Center the local greeting at its current display size.
- Give the server greeting a smaller type role. Align wrapped lines to the leading edge with 24 units of space inside the card.
- Put Refresh greeting in that same card, 12 units below the text. Keep the control visible after either greeting loads.
- Use a hit area of at least 44 by 44 points on iPhone and 48 by 48 density-independent pixels on Android.
- Let the host use one vertical scroll surface when large text exceeds the available height. Apply system insets once.

Use the shared Hello colors, text roles, spacing, and card styles. The host applies its system insets and button interaction styles. Keep the two existing views and their action names. A refresh replaces only the lower content.

```mermaid
flowchart TD
  A[Content below the system controls] --> B[Local Hello card]
  B --> C[Server card]
  C --> D[Server greeting]
  D --> E[Refresh greeting button]
```

The server card keeps the greeting and its action together.

## Verification after approval

- Capture short and long messages on iPhone and Android. Include a narrow width, large text, and light and dark appearances.
- Review captured pixels for gaps, insets, line wrapping, contrast, and the distance from the server text to its button.
- Check that the server card grows with its text. Confirm the action remains reachable when the stack scrolls.
- Measure the accessible action bounds and test their focus order. Activate Refresh from the device and confirm the upper greeting stays visible.
- Run the existing behavioral scenarios and capture web and desktop for shared styling regressions.
- Use the screenshot review for visual signoff. Passing text assertions prove the greeting and action behavior.
