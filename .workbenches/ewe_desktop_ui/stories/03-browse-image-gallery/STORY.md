---
status: approved
approved: true
approved-by: user
approval-quote: "Get it done, consider it approved"
session-id: 01a26a02-e2fb-7a62-8213-71ed47aee563
approval-time: 2026-12-12T18:29:05.412Z
content-sha256: 6541705841a52caf59f64e150a468869f0595f25177cf574beaabb481052c66b
---

# Browse an image gallery

## Context

The gallery shows one large current image and a row of smaller pictures called thumbnails.
Server images come from the gallery's server. Cached copies stay on the device and still count as Server images.
Local images come from files I select on my device. They remain private to my gallery.

## Product goal

[Share user interfaces across platforms](../../GOAL.md#what-we-want).

## Owner's outcome

I want to browse Server and Local images together and return to the image and theme I last used.
I want to keep browsing available images when the server cannot update my gallery.

## Start

I open a gallery. It can contain Server images, Local images, both sources, or no images.

## Behaviours

- The gallery shows the current image between Previous and Next, with faded thumbnails in one row below.
- Next brings the following image in from the right. Previous brings the preceding image in from the left.
- Selecting a different thumbnail slides its image into view from its direction in the row.
- Selecting the current thumbnail leaves the image in place.
- An empty gallery shows `No images available, load them` and has no current image. Adding its first image opens that image.
- At each end, the unavailable arrow is faded and disabled. A single image disables both arrows.
- Server images appear first in server order. Each new batch of Local images follows the existing Local images.
- I can move from the last Server image to the first Local image and back.
- A Server image and a Local image can have the same filename. Selecting the same Local file again keeps one entry.
- A cloud badge identifies a Server image, including a cached copy. A folder badge identifies a Local image.
- The crescent control changes the theme. The gallery restores its theme and selected image when I return.
- If the selected image is gone, the gallery uses the previous position when it exists. Otherwise, it opens the first available image.
- The gallery checks for Server changes when I open it, every 15 minutes, and when I select the sync ring.
- The ring pulses during sync, glows steadily after success, and stays unlit while offline.
- A refresh replaces the Server group in one change and preserves my Local images.
- I can browse cached Server images and available Local images while the gallery refreshes or retries.
- I can add selected files or scan a folder from the File menu. Adding images preserves my current selection.
- When a nearby Local file changes, the gallery reloads the picture in place.
- The gallery reports that a selected Local file cannot load and excludes it.
- On reopen, a deleted Local file is absent and the gallery restores the closest available selection.

## Examples

### I browse Server and Local images and return to my place

#### Narrative

I see Coast and Forest from the server, followed by Dunes from my device.
Coast has a cloud badge. Dunes has a folder badge.
I choose Dunes and set the dark theme. The next time I open the gallery, Dunes is still selected in the dark theme.

#### Activities

1. I open the gallery and see Coast.
2. I use Next to see Forest, then use Previous to return to Coast.
3. I select the Dunes thumbnail and change to the dark theme.
4. I reopen the gallery after the server puts Forest before Coast.
5. I see Dunes in the dark theme. I can browse the Server images in their new order.

### I add images from my device

#### Narrative

I want to see two files from one folder and the new pictures in another folder.
The second folder contains a picture already in my gallery and a folder with a name that starts with a dot.
The gallery adds the eligible new pictures after my older Local images.

#### Activities

1. I open **File**, select **Add Images…**, and choose two pictures from one folder.
2. I see only the two selected pictures added to my Local images.
3. I open **File**, select **Add Folder…**, and choose the other folder.
4. I keep browsing while the gallery scans.
5. I see its eligible new pictures once each. Pictures in the dot-prefixed folder stay out of the gallery.

### The server is unavailable

#### Narrative

I reopen the gallery while the server is unavailable.
I still see my Local images and any available Server copies from earlier visits.
A short message reports the sync failure and leaves the controls available.

#### Activities

1. I reopen the gallery with an unavailable server.
2. I select a cached Server image and then a Local image.
3. I see `unable to sync with server, retry later`.
4. I dismiss the message by selecting it, or I continue browsing until it disappears.
5. When the server is available again, the gallery can sync by retrying or when I select the sync ring.

### I reach an end of the gallery

#### Narrative

I return to the last available picture. Next is faded, so I cannot move past the end.
When only one picture is available, neither arrow moves me away from it.

#### Activities

1. I select the last thumbnail.
2. I see a faded Next arrow. Selecting it leaves the same picture in view.
3. I use Previous to go back when another image is available.

## End

I finish browsing and close the gallery. On return, I see my saved theme and the closest available image to my saved selection.

## Features

- [Show and browse the gallery](features/01-show-and-browse-the-gallery.md)

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | Executable specification | after-feature | Verify browsing, refresh, recovery, theme, and file selection through real hosts. |
| 02 | Consumer demonstration | after-story | Observe the same outcomes on desktop, web, iOS, and Android. |

## Pending

Full scenario mapping and passing host results are pending.
