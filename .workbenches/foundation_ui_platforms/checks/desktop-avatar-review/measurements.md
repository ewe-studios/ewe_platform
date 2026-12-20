# Avatar group measurements

The headless desktop renders the Avatar panel on macOS. The Server cases use the in-process service.
All dimensions use logical pixels. The comparison allows one pixel for rounding. The centers give horizontal positions.
The row gap runs from the bottom of the upper row to the top of the lower row.
The pair gap separates the two example portraits. The marker gap starts at the fifth portrait.

| Mode | Diameter | Upper width | Lower width | Marker gap | Row gap | Pair gap | Upper center | Lower center | Custom center |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Local | 16.00 | 38.00 | 80.00 | 4.00 | 20.00 | 16.00 | 537.00 | 537.00 | 537.00 |
| Local | 24.00 | 58.00 | 120.00 | 4.00 | 20.00 | 16.00 | 537.00 | 537.00 | 537.00 |
| Local | 48.00 | 115.00 | 234.00 | 4.00 | 20.00 | 16.00 | 537.00 | 537.00 | 537.00 |
| Local | 80.00 | 192.00 | 388.00 | 4.00 | 20.00 | 16.00 | 537.00 | 537.00 | 537.00 |
| Server | 16.00 | 38.00 | 80.00 | 4.00 | 20.00 | 16.00 | 537.00 | 537.00 | 537.00 |
| Server | 24.00 | 58.00 | 120.00 | 4.00 | 20.00 | 16.00 | 537.00 | 537.00 | 537.00 |
| Server | 48.00 | 115.00 | 234.00 | 4.00 | 20.00 | 16.00 | 537.00 | 537.00 | 537.00 |
| Server | 80.00 | 192.00 | 388.00 | 4.00 | 20.00 | 16.00 | 537.00 | 537.00 | 537.00 |

The focused run covers four cases. Both modes verify the five source fingerprints and fallback outlines at Medium.
The two integration cases check paint order at Medium and geometry at each size in both modes.
The earlier run passed three additional Server cases before the focused run replaced it.
The full target lists 48 Avatar cases. The other 41 cases have no result from these runs.
These checks do not cover a physical display, browser or owner review.
