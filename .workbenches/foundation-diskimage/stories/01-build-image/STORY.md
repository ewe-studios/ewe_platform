# Story 01. Build a verified Linux root filesystem

## Acceptance story

Given ordered changes from an image archive, the crate must produce a disk that preserves the final Linux file tree.
The caller supplies input streams, limits and private output storage. The crate returns a verified image or a specific failure.
A failed build must leave the previous image usable. No archive entry may change a host file.

## Examples

A base layer contains Python, an old configuration file and a temporary cache.
The next layer changes the configuration and removes the cache. A third layer adds an application.
The disk contains Python, the new configuration and the application. The cache and deletion markers are absent.

A second archive includes a link to a host directory followed by a write through that link.
The builder rejects the write. The host directory and any existing published image remain unchanged.

## Activities and behaviours

| Activity | Required result |
| --- | --- |
| B1. Combine layers | Later changes win. Deletions hide earlier entries. The base stays unchanged. |
| B2. Preserve file identity | Keep content, case, owners, modes, hard links, symbolic links and device records. |
| B3. Contain input | Resolve each path inside the image. Never execute an imported program. |
| B4. Bound resource use | Stream file contents and enforce configured limits during copying and expansion. |
| B5. Select capacity | Compute guest disk capacity from final contents, filesystem overhead and configured free space. Respect explicit capacity. |
| B6. Publish safely | Check the disk before publishing. Preserve the previous image after any failure or cancellation. |
| B7. Prove portability | Compare native outputs, real guest boots and performance against guest extraction. |

[Goal](../../GOAL.md) · [Feature and checks](features/01-compose.md) · [Comparison](../../RELEASE.md)
