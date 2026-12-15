# Desktop Pagination findings

## 15 December 2026

The final page number alone cannot show whether a command ran twice.
The [agreed checks](progress.md) use a visible count of accepted page changes.
The [protocol](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/pagination/protocol.rs) returns the current page, total, accepted change count and availability of Next.
The [macOS observer](../../../../mobile/ios/Sources/EweMacOSObservations/Observations.swift#L294-L303) must provide the enabled state of Next. A missing value fails the observation.
The [domain steps](../../../../backends/foundation_ui/examples/component_explorer/tests/acceptance/controls/pagination/dsl.rs) check the initial state before each action.
Each action captures one result. All subsequent checks use that same result.
For enabled navigation, the inspector waits until the count differs from the initial observation.
For disabled navigation, it presses Next and reads the resulting summary and count.
The count measures accepted page changes. It cannot detect a rejected request or count network messages.

The original [sample](../../../../backends/foundation_ui/examples/component_explorer/src/panels/collections.rs) uses one page position for both enabled and disabled controls.
The [reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/pagination_story.rs#L117-L126) fixes the disabled example at page four of ten.
That example must remain independent of the result set with 50 pages.
