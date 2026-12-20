# Alert on macOS

[Scenarios](../../../features/03-story.md#scenarios) · [Kit measurements](../visuals.md)

On 20 December 2026, the driver opens a 1141 by 923 point Mac window.
Each of the 17 local captures matches its signed server capture byte for byte.
The short window needs separate views of the top and bottom.
Foundation keeps its navigation, Reset sample button and related story link.

## Compare themes

| Position | Light | Dark |
| --- | --- | --- |
| Top | [Light page](Light-Top.png) | [Dark page](Dark-Top.png) |
| After scrolling 176 pixels | [Light continuation](Light-Continuation.png) | [Dark continuation](Dark-Continuation.png) |
| Bottom | [Light banners](Light-Bottom.png) | [Dark banners](Dark-Bottom.png) |

The five Medium banners each measure 45 pixels high. An eight-pixel gap separates adjacent banners.
The four variant cards have twelve-pixel gaps. The calendar icon uses the neutral color.
The Kit has no dark continuation or alternate size images. Those captures show the Foundation result only.

## Select a size

Only the active choice shows a check mark.

| Size | Menu | Result |
| --- | --- | --- |
| XSmall | [Checked XSmall](Menu2.png) | [XSmall](XSmall.png) |
| Small | [Checked Small](Menu3.png) | [Small](Small.png) |
| Medium | [Checked Medium](Menu.png) | [Medium](Medium.png) |
| Large | [Checked Large](Menu4.png) | [Large](Large.png) |

## Close a notice

[Scheduled maintenance stays visible](Maintenance.png). All five banners remain.
After the reporting banner closes, the desktop update moves to the first position.

![Five banners after the maintenance action](AfterMaintenance.png)

![Four banners after reporting closes](AfterReporting.png)

## Remaining differences

The Foundation header places the frames 33 pixels below their Kit positions.
The measured tints differ by up to four levels per color channel.

## Narrow windows

At 390 points, the title uses one line and ends with an ellipsis when necessary.
The accessibility tree retains the full title. The membership line wraps inside the card.
At 640 and 1141 points, all 17 images match the images before the narrow layout change.
All 51 local images match the corresponding server images.

| Width in points | Workspace and variants | Banners and calendar |
| --- | --- | --- |
| 390 | [Top](390-Top.png) | [Bottom](390-Bottom.png) |
| 640 | [Top](640-Top.png) | [Bottom](640-Bottom.png) |
