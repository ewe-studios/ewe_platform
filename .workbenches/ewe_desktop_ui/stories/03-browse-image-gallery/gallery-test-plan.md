# Image gallery implementation plan

Status. The owner needs to decide the first and last image behavior and approve the plan.

[Browse an image gallery](STORY.md) defines the outcome.
[Show and browse the gallery](features/01-show-and-browse-the-gallery.md) defines the current scenarios.

## Design

![The current image, side controls, faded thumbnails, and a forward slide](design/gallery.png)

Use three images with distinct shapes and colors. Give each image a stable name and an accessible label.
Place one image in the main area. Place Previous to its left and Next to its right.
Place a single horizontal row of faded thumbnails below. Mark which thumbnail represents the current image.
During Next, clip the outgoing and incoming images to the same main area.
At the end of the slide, show only the incoming image in that area.
Keep the arrows and thumbnail row in place during the update. [Design preview](design/gallery.html)

## Shared application

Put the consumer fixture under `backends/foundation_ui_native/tests/acceptance/gallery/`.
Use the same gallery view, images, and selection actions for every host.
The service owns the ordered images. Each open gallery has its own selection.
When I select an arrow, use the current image to find the next or previous image.
When I choose a thumbnail, use its image identity to choose the current image.
Update the current image and its thumbnail marker in one reply. Target both by name.
Use the existing theme and action transport paths. Serve the images from the example service.

```mermaid
flowchart LR
    A[Show the current image] --> B[Receive an arrow or thumbnail action]
    B --> C[Select its image from the ordered set]
    C --> D[Update the main image and thumbnail marker]
    D --> A
```

An arrow or thumbnail action updates the image selection for the open gallery.

## Framework changes

| Scope | Change |
| --- | --- |
| Shared image | Use one image source and label for a main image or thumbnail. Keep layout and style separate from the source. |
| Shared button | Accept an image as the visible content of a named thumbnail button. Keep its accessible label and tap action. |
| Desktop | Add image rendering and source loading to the production desktop view. Keep loading off the window thread. |
| Theme | Use the same thumbnail opacity and image bounds across the hosts. |
| Transition | Add a horizontal slide to the existing transition support. Preserve existing transitions and honor the host's reduced motion setting. |
| Observations | Reuse named controls and screenshots. Add access to image identity and intermediate bounds where a host lacks them. |

## Executable specification

Put the acceptance entry point in `gallery_spec.rs` with the registered Cargo target `gallery_spec`.
Use one `ewe_specs` specification and four asynchronous fixtures for desktop, web, iOS, and Android.
The domain-specific language (DSL) checks the result of each scenario from observations collected through the host.

| Scenario method | Observation |
| --- | --- |
| `open_the_gallery` | Read one main image, both arrows on their correct sides, and a faded thumbnail row below. |
| `move_to_the_next_image` | Read the image before, during, and after Next. Confirm movement and the next image identity. |
| `move_to_the_previous_image` | Read the previous image after Previous. |
| `select_an_image_by_its_thumbnail` | Select a thumbnail and read its matching main image. |

Use actual pointer input and visible observations. Capture the transition while it occurs.
Use a fresh service and application for each case.
Use `desktop`, `web`, `ios`, and `android` as the Cargo test module names.
Map each scenario to its exact host tests. Record each host's revision, test results, and captures.

## Check order

1. Resolve the behavior at both ends with the owner. Update the plan and design for review.
2. Register each approved scenario. Check that the scenario fails before its feature works.
3. Build the shared gallery and exercise its actions through the service routes.
4. Run the acceptance cases on Chromium, iPhone, Android, and desktop.
5. Verify image identity, geometry, opacity, and visible movement.
6. Run scenario parity, Rust formatting, lint, and the workbench document check.
