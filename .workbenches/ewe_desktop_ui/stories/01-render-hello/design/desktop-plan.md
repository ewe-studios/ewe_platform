# Shared Hello design

The current window places small black text against its upper left edge.
The proposal uses Material 3 type and surface colors to give the greeting a clear place in the window.

## Presentation

- Keep the native title bar.
- Center a rounded lavender surface in the available content area.
- Use about 300 by 180 logical points at the baseline window size.
- Center the existing lowercase greeting inside the surface.
- Use the Material display medium scale with regular weight, size 45, and line height 52.
- Use deep plum for the greeting and a pale neutral color behind the lavender surface.
- Reduce the panel width in narrow windows and preserve space around the text.

## Framework and verification

Express one shared presentation through Foundation layout and style properties for web, iOS, Android, and desktop.
Use one shared greeting with the existing named accessibility target.
Map the required properties to native desktop rendering.
Keep application colors and text in the fixture.
Compare the running desktop window with the proposed preview at normal and narrow widths.
Check text contrast and read the greeting through the existing desktop acceptance driver.
Run the shared source check and all four Hello cases.

The owner approves the preview and requests the same presentation on all four hosts.
Verify each host at its available content size and preserve native system controls.
