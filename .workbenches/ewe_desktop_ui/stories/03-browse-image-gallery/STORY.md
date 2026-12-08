# Browse an image gallery

## Product goals

[Share user interfaces across platforms](../../GOAL.md#what-we-want).

## Context

The server renders the gallery through `ewe_ui`.
The current image is the large image in the gallery.
A thumbnail is a small preview that selects its corresponding image.

## Owner's outcome

As a user, I want to browse the images in order and jump to an image by selecting its thumbnail.

## Start

The server supplies a gallery with several images and one current image.

## Behaviours

- The gallery shows a large current image, the `< Previous` control on the left, and the `> Next` control on the right.
- The next image slides into view when the user selects `> Next`.
- Selecting `< Previous` shows the previous image when it exists.
- Faded thumbnails appear in a horizontal row below the gallery. Selecting any thumbnail shows its corresponding image.

## Examples

### Example - Browse in order and jump to an image

I open a gallery with three images. I see a large image, arrows beside it, and a row of faded thumbnails below. I click Next and see the next image slide into view. I click Previous to return to the prior image. I select the third thumbnail and see its image.

#### Narratives

1. I see the large current image, the arrow controls, and the thumbnails.
2. I click Next and see the next image slide into view.
3. I click Previous and see the previous image.
4. I select the third thumbnail and see its image.

#### Activities

- Open the gallery and identify its controls.
- Browse adjacent images with the arrows.
- Select an image by its thumbnail.

## Entities and aggregates

The gallery contains an ordered set of images and one current image. Each thumbnail refers to one gallery image.

## Acceptance scenarios

Run each scenario on web, mobile, and desktop.

```gherkin
Feature: Browse an image gallery

  Scenario: Show the gallery and its controls
    Given the server supplies an image gallery through ewe_ui
    When I open the gallery
    Then I see a large current image
    And I see "< Previous" on its left
    And I see "> Next" on its right
    And I see a horizontal row of faded thumbnails below the gallery

  Scenario: Move to the next image
    Given there is an image after the current image
    When I select "> Next"
    Then the next image slides into view as the current image

  Scenario: Move to the previous image
    Given there is an image before the current image
    When I select "< Previous"
    Then the previous image becomes the current image

  Scenario: Select an image by its thumbnail
    Given the gallery shows thumbnails for its images
    When I select any thumbnail
    Then its corresponding image becomes the current image
```

## End

The user sees the image they reach with an arrow or select with a thumbnail.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | Framework tests | after-feature | Exercise shared image rendering, control events, and view updates. |
| 02 | Consumer demonstration | after-story | Observe the gallery layout, slide, and thumbnail selection on web, mobile, and desktop. |

## Authority and boundaries

The framework crates own reusable rendering and event tests in their `tests/` directories.
A separate consumer example owns its images and the gallery's selection state. The target checks are pending.
