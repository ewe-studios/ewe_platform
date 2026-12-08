# Feature: Show and browse the gallery

## Context

I see the current image at a large size.
I use the controls beside the current image to move through the images. Each thumbnail leads me to its image.
See [Browse an image gallery](../STORY.md).

## Scenarios

```gherkin
Feature: Show and browse the gallery

  Rule: The gallery shows the current image, side controls, and thumbnails below

    Scenario: Open the gallery
      When I open the gallery
      Then I see one large current image
      And I see a left arrow on its left
      And I see a right arrow on its right
      And I see a horizontal row of faded thumbnails below the gallery

  Rule: Selecting the right arrow slides the next image into view when it exists

    Scenario: Move to the next image
      Given there is an image after the current image
      When I select the right arrow
      Then the next image slides into view as the current image
      AND the image thumbnail for the current is highlight and slides the thumbnail forward

  Rule: Selecting the left arrow shows the previous image when it exists

    Scenario: Move to the previous image
      Given there is an image before the current image
      When I select the left arrow
      Then the previous image becomes the current image
      AND the image thumbnail for the previous is highlight and slides the thumbnail back

  Rule: Selecting any thumbnail shows the image it represents

    Scenario: Select an image by its thumbnail
      Given the gallery shows thumbnails for its images
      When I select any thumbnail
      Then its corresponding image becomes the current image
```

## Verbs (actions)

| Action | Trigger | Observable result |
| --- | --- | --- |
| Open the gallery | I open the gallery. | I see the large current image, side controls, and thumbnails below. |
| Move forward | I select the right arrow when a next image exists. | The next image slides into view. |
| Move back | I select the left arrow when a previous image exists. | The previous image becomes current. |
| Select an image | I select one of the thumbnails. | The image it represents becomes current. |

## Scope

The consumer example owns its images, their order, their presentation, and the selection state.
The framework owns shared image rendering, control events, and view updates.
The behaviour at the first and last images needs the owner's decision.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Layout | The gallery shows the current image, side controls, and thumbnails below. |
| L2 | Ordering | Selecting the right arrow slides the next image into view when it exists. |
| L3 | Ordering | Selecting the left arrow shows the previous image when it exists. |
| L4 | Linkage | Selecting any thumbnail shows the image it represents. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | The open gallery has one current image from its ordered set. |
| I2 | Each thumbnail refers to its corresponding gallery image. |

## Verification

### Deterministic checks

- Formal proof is not applicable to the observed rendering, slide, and selection results. The executable specification checks the laws.
- Run [scenario parity](../../../checks/03-scenario-parity/check.md) after the Rust source and its Cargo test target have registrations. Expect one pass per scenario.
- Run the [Rust stack checks](../../../checks/10-stack-rust/check.md) after the scenario tests have a registered target.

### Agentic checks

Open the gallery that the server supplies through `ewe_ui` on web, mobile, and desktop. Observe the current image, control placement, and the horizontal row of faded thumbnails.
Select the right arrow when a next image exists. Observe that it slides into view.
Select the left arrow when a previous image exists. Observe the previous image.
Select thumbnails and observe that each corresponding image becomes current.

## Code layout

| Item | Location |
| --- | --- |
| Images, gallery view, and selection state | Consumer example production source. The package and path are pending. |
| Shared image rendering and control tests | Relevant framework crates' `tests/` directories. |
| Rust executable specification and its protocol driver | Consumer example's `tests/` directory. The test target is pending. |

## Implementation

The Rust executable specification must exercise the scenario actions through a protocol driver in `tests/`.
Each scenario needs its own `ewe_specs` test and a mapping to the test name that Cargo reports.
The target must cover the same outcomes on the three rendering targets.

| Scenario | Rust test |
| --- | --- |
| Open the gallery | Pending |
| Move to the next image | Pending |
| Move to the previous image | Pending |
| Select an image by its thumbnail | Pending |

No Rust acceptance source or target is registered. No scenario has executable acceptance evidence.

## Research

- [Selection across child views](../research/01-child-selection.md)
