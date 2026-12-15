# Desktop Popover findings

## Where does focus go after dismissal?

[Story 07](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/07-interrupt/features/01-outcome.md) requires the draft to survive dismissal and focus to return to the opening command.
A trigger is the control that opens a popup. The [reference form and list](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L55-L150) each own a focus target.
The form keeps its input when it closes. The list has ten items, numbered 0 through 9.

The Back button and the initially open popup both request focus.
The desktop host previously picked the first new request. Back received Escape, so the original popup stayed open.
The host now prefers an explicit `popup-initial-focus` request among new form targets.
The test checks initial focus on Close. A separate test closes the popup with a pointer before checking the primary click.

## Which placement does the pane constrain?

A pane is the visible area around a trigger. An anchor selects the popup edge that meets the trigger.
The [boundary example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L397-L435) generates two panes with the same upper-right anchor.
The first popup extends left of its pane. The second uses the visible pane bounds to limit both coordinates.
Testing the window alone misses this difference.

The [anchor example](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L438-L479) generates three upper, two side and three lower positions.
Arrow starts off. One checkbox controls all eight positions.
The tests measure the tip and the edge. Visual comparison of the arrow shape remains open.

## What changes when a menu loads?

The [reference menu](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/popover_story.rs#L356-L394) starts loading when the menu opens.
Explorer starts the one-second delay when the user activates Async Submenu.
The desktop timer checks the original mounted pane before it sends an action.
Closing and reopening after half a second must leave the second menu loading when the first timer expires.
Copy reports a message. Each generated item reports its own number. The test does not verify clipboard contents.

## Why did the style and greeting checks fail?

The renderer paints a flat interior and separate rounded strips at the same bounds.
The first rectangle gives a zero radius. The corrected test compares colored strips that include the corners.

The template parser removes the space after the comma in `Hello, this`.
Both accessible greetings then differ from the reference. Explicit localized strings preserve the spaces.
[Issue 2477](https://github.com/ewe-studios/ewe_platform/issues/2477) tracks the parser correction and the hyphen regression check.
