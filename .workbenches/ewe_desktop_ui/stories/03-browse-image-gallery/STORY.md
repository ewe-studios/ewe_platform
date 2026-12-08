---
status: approved
approved: true
approved-by: user
approval-quote: "ok, approving research and stories, lets commit nad sign, then lets write the tests for the executable specification"
session-id: 01a20c97-a390-7911-819a-b54cd6877fce
approval-time: 2026-12-08T15:13:08.595Z
content-sha256: bdbf5005e5775e26c03ca92e34d52ea0cb332409a936037843874bc3467d1c96
---

# Browse an image gallery

## Context

I open an image gallery. I see one large image at a time.
I can move through the images with the controls beside the large image. I can also choose an image from the thumbnails below.

## Product goal

[Share user interfaces across platforms](../../GOAL.md#what-we-want).

## Owner's outcome

I want to browse the images in order and jump to an image by selecting its thumbnail.

## Examples

### I browse in order and jump to an image

I open a gallery with three images. I see a large image, arrows beside it, and a row of faded thumbnails below.
I click the right arrow and see the next image slide into view. I click the left arrow to return to the prior image.
I select the third thumbnail and see its image.

#### Activity — Open the gallery

1. I open the gallery.
2. I see the large current image and the controls beside it.
3. I see the row of faded thumbnails below the gallery.

#### Activity — Browse the images in order

4. I click the right arrow.
5. I see the next image slide into view.
6. I click the left arrow.
7. I see the previous image.

#### Activity — Jump to an image

8. I select the third thumbnail.
9. I see the image for that thumbnail.

## Behaviours

- The gallery shows one large current image, a left arrow on its left, and a right arrow on its right.
- The gallery shows a horizontal row of faded thumbnails below the gallery.
- The gallery slides the next image into view when I select the right arrow and a next image exists.
- The gallery shows the previous image when I select the left arrow and a previous image exists.
- The gallery shows the image for any thumbnail I select.

## Features

- [Show and browse the gallery](features/01-show-and-browse-the-gallery.md)

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | Framework tests | after-feature | Exercise shared image rendering, control events, and view updates. |
| 02 | Consumer demonstration | after-story | Observe the gallery layout, slide, and thumbnail selection on web, mobile, and desktop. |

## Pending

The negative example and the behaviour at the first and last images need the owner's decision.
