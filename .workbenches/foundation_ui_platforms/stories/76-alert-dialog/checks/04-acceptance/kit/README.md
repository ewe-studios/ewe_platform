# Kit AlertDialog measurements

The Mac headless renderer opens each example in a fresh Kit window.
The driver mounts the unmodified AlertDialogStory inside Root without the gallery shell.
The local Kit snapshot identifies revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The light window measures 1000 × 1750 logical pixels. Each logical pixel spans two device pixels.
The driver clicks at x 500 and the listed y position. It advances 30 frames of 17 milliseconds each.
The table gives logical dimensions across the outer edges of the gray border.
The first and last gray rows include the border. Each screenshot measures 2000 × 3500 device pixels.

| Capture | Click y | Left | Top | Width | Height |
|---|---:|---:|---:|---:|---:|
| [default](default.png) | 83 | 276 | 175 | 448 | 149.5 |
| [imperative](imperative.png) | 248 | 276 | 174.5 | 448 | 151 |
| [icon](icon.png) | 410 | 276 | 175 | 448 | 265.5 |
| [destructive](destructive.png) | 578 | 276 | 174.5 | 448 | 155 |
| [untitled](untitled.png) | 743 | 276 | 175 | 448 | 108 |
| [expiry](expiry.png) | 908 | 276 | 174.5 | 448 | 151 |
| [update](update.png) | 1073 | 276 | 174.5 | 448 | 155 |
| [keyboard](keyboard.png) | 1238 | 276 | 174.5 | 448 | 128.5 |
| [confirm](confirm.png) | 1403 | 276 | 175 | 448 | 136 |
| [sync](sync.png) | 1568 | 276 | 174.5 | 448 | 151 |

[Closed gallery](gallery.png)

The default footer has a full-width top line at device rows 517 and 518.
The update footer has no line. Its muted background only fills the button row within the white page padding.
At device row 591, the gap at x 1000 is #F5F5F5. The side at x 570 is #FFFFFF.
The icon prompt measures 448 logical pixels despite its 320-pixel style request.
