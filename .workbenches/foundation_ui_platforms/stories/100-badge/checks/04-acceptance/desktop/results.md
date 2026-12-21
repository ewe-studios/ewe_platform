# Badge desktop comparison

The [Kit reference](../../../../../design/explorer-review/reference/light/07-badge.jpg) shows Medium in light mode.
The Mac window measures 1141 by 923 points. The lower view scrolls 266 points.
The measurements exclude the 33-point title bar. All twelve frame edges match the Kit rows.

| Section | Top | Bottom |
| --- | ---: | ---: |
| Icon | 220 | 269 |
| Count | 338 | 419 |
| Badge icon | 488 | 569 |
| Dot | 638 | 719 |
| Color | 788 | 869 |
| Nested | 938 | 1051 |

The local check finds 17 marker backgrounds at each size. The color tolerance is seven levels per channel.
Compare [light mode](local/Light-Medium-Top.png), [the Size menu](local/Light-Medium-Menu.png), [dark mode](local/Dark-Medium-Top.png) and [its lower sections](local/Dark-Medium-Bottom.png).

![Bell and Inbox at four sizes](local/glyphs.png)

Compare [XSmall](local/Light-XSmall-Bottom.png), [Small](local/Light-Small-Bottom.png), [Medium](local/Light-Medium-Bottom.png) and [Large](local/Light-Large-Bottom.png).

![Nested markers at four sizes](local/nested.jpg)

The upper marker moves only when it covers the lower symbol.
The first count moves up ten points at XSmall and two at Small.
The third count moves up four points at XSmall. The last dot moves up six at Large.
Medium keeps the reference offsets.
At Large, the 24-point sun covers the fixed 24-point portrait. Kit uses the same dimensions.

The locked Mac blocks the signed and narrow window comparisons.
