# Feature: Shell — Story

## Context

This example tracks the feed and board snapshots. Kit registers `ShellStory` for this panel. Use the desktop gallery only. Compare Off, both quote rates and repaint alone. Repainting alone must not change prices. Compare the Rust and JavaScript boards.

<!-- kit-reference-start -->
## Kit reference for Shell

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/shell_story.rs`.

Page title — **Shell**

Page description — “Run a ticking JavaScript quote board beside a Rust one, sharing state through a native module.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Rust | — |
| JavaScript · gpui-shell | — |
| Render frequency | A script render and a GPUI frame are not the same event. Change the feed and watch the two counters come apart. |
| Native motion · gpui-shell | A separate ScriptView with pixel targets. Clicking a control retargets transition or spring tracks; GPUI owns every in-between frame. |
| Where the boundary is | The script holds no host object. Market data crosses the one native module this story registered; appearance comes from gpui-shell's call-scoped context. |

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/63-shell-visual-only.jpg](../../../design/explorer-review/reference/light/63-shell-visual-only.jpg) | 1141 × 1399 | 184, 548, 651, 826, 914, 1229, 1332 |
| [light/63-shell-visual-only-page2.jpg](../../../design/explorer-review/reference/light/63-shell-visual-only-page2.jpg) | 1141 × 1399 | 444, 547, 722, 810, 1125, 1228, 1329 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 63-shell-visual-only](../../../design/explorer-review/reference/light/63-shell-visual-only.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Shell | 272 | 61 | 52 | 19 |
| Rust | 272 | 156 | 31 | 12 |
| Pause | 672 | 157 | 33 | 9 |
| Live quotes | 745 | 204 | 71 | 13 |
| Last | 487 | 251 | 21 | 8 |
| Volume | 634 | 251 | 38 | 8 |
| Last | 943 | 251 | 21 | 8 |
| Volume | 1090 | 251 | 38 | 8 |
| Apple | 382 | 285 | 30 | 10 |
| AAPL.US | 752 | 285 | 46 | 8 |
| Apple | 838 | 285 | 30 | 10 |
| NVIDIA | 383 | 306 | 36 | 8 |
| NVIDIA | 839 | 306 | 36 | 8 |
| MSFT.US | 297 | 327 | 46 | 8 |
| Microsoft | 383 | 327 | 48 | 8 |
| MSFT.US | 753 | 327 | 46 | 8 |
| Microsoft | 839 | 327 | 48 | 8 |
| Tesla | 382 | 348 | 26 | 8 |
| Tesla | 838 | 348 | 26 | 8 |
| Alphabet | 382 | 390 | 47 | 10 |
| Alphabet | 838 | 390 | 47 | 10 |
| Meta | 383 | 411 | 24 | 8 |
| Meta | 839 | 411 | 24 | 8 |
| 700.HK | 296 | 432 | 38 | 8 |
| Tencent | 382 | 432 | 41 | 8 |
| 700.HK | 752 | 432 | 38 | 8 |
| Tencent | 838 | 432 | 41 | 8 |
| 9988.HK | 296 | 453 | 46 | 8 |
| Alibaba | 382 | 453 | 38 | 8 |
| 9988.HK | 752 | 453 | 46 | 8 |
| Alibaba | 838 | 453 | 38 | 8 |
| 0005.HK | 296 | 474 | 46 | 8 |
| 0005.HK | 752 | 474 | 46 | 8 |
| Watch all | 593 | 517 | 51 | 9 |
| Watch all | 1042 | 517 | 47 | 9 |
| Nothing on the watchlist | 289 | 518 | 126 | 10 |
| Nothing on the watchlist | 745 | 518 | 126 | 10 |
| Summary | 971 | 518 | 48 | 10 |
| Render frequency | 272 | 579 | 128 | 32 |
| feed and watch the two counters come apart. | 271 | 627 | 252 | 11 |
| Script renders | 289 | 674 | 79 | 11 |
| Frames drawn | 546 | 674 | 78 | 9 |
| Feed | 650 | 674 | 26 | 9 |
| Reload motion | 1040 | 868 | 79 | 9 |
| Native motion | 289 | 937 | 92 | 11 |
| OPEN | 309 | 1060 | 25 | 7 |
| Where the boundary is | 272 | 1269 | 163 | 16 |
| context. | 272 | 1308 | 41 | 9 |

[Light · 63-shell-visual-only-page2](../../../design/explorer-review/reference/light/63-shell-visual-only-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Shell | 272 | 61 | 52 | 19 |
| Last | 487 | 147 | 21 | 8 |
| Change | 542 | 147 | 40 | 10 |
| Volume | 634 | 147 | 38 | 8 |
| Last | 943 | 147 | 21 | 8 |
| Change | 998 | 147 | 40 | 10 |
| Volume | 1090 | 147 | 38 | 8 |
| Apple | 382 | 181 | 30 | 10 |
| AAPL.US | 752 | 181 | 46 | 8 |
| Apple | 838 | 181 | 30 | 10 |
| NVIDIA | 383 | 202 | 36 | 8 |
| NVIDIA | 839 | 202 | 36 | 8 |
| MSFT.US | 297 | 223 | 46 | 8 |
| Microsoft | 383 | 223 | 48 | 8 |
| MSFT.US | 753 | 223 | 46 | 8 |
| Microsoft | 839 | 223 | 48 | 8 |
| Tesla | 382 | 244 | 26 | 8 |
| Tesla | 838 | 244 | 26 | 8 |
| Alphabet | 382 | 286 | 47 | 10 |
| Alphabet | 838 | 286 | 47 | 10 |
| Meta | 383 | 307 | 24 | 8 |
| Meta | 839 | 307 | 24 | 8 |
| 700.HK | 296 | 328 | 38 | 8 |
| Tencent | 382 | 328 | 41 | 8 |
| 700.HK | 752 | 328 | 38 | 8 |
| Tencent | 838 | 328 | 41 | 8 |
| 9988.HK | 296 | 349 | 46 | 8 |
| Alibaba | 382 | 349 | 38 | 8 |
| 9988.HK | 752 | 349 | 46 | 8 |
| Alibaba | 838 | 349 | 38 | 8 |
| 0005.HK | 296 | 370 | 46 | 8 |
| 0005.HK | 752 | 370 | 46 | 8 |
| Watch all | 593 | 412 | 51 | 10 |
| Watch all | 1042 | 413 | 47 | 9 |
| Nothing on the watchlist | 289 | 414 | 126 | 10 |
| Nothing on the watchlist | 745 | 414 | 126 | 10 |
| Summary | 971 | 414 | 48 | 10 |
| Render frequency | 272 | 475 | 132 | 32 |
| feed and watch the two counters come apart. | 271 | 523 | 252 | 11 |
| Script renders | 289 | 570 | 79 | 11 |
| Frames drawn | 546 | 570 | 78 | 9 |
| Feed | 650 | 570 | 26 | 9 |
| Reload motion | 1040 | 764 | 79 | 9 |
| Native motion | 289 | 833 | 92 | 11 |
| OPEN | 309 | 956 | 25 | 7 |
| Where the boundary is | 272 | 1165 | 163 | 16 |
| context. | 272 | 1204 | 41 | 9 |
| read-only semantic colors, spacing, radius and mode | 493 | 1275 | 298 | 11 |
| Editing main.js | 289 | 1298 | 81 | 12 |
| needs no rebuild: press Reload script above | 493 | 1299 | 246 | 11 |

</details>

### Watch the entire quote board

The board contains ten symbols. The initial feed moves prices every 50 milliseconds. Quotes also offers 16 milliseconds.
Repaint only redraws every 16 milliseconds without moving prices. Off stops the feed. The sampling interval is one second.

[See the scenarios for Watch all selects all ten symbols](#scenario-reference-1).

### Open Shell from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/63-shell-visual-only.jpg)

The desktop sidebar places **Shell** at position 63, counting Introduction as the first page.
Searching for `shell` leaves only **Shell**. Keep the heading and status name equal to the selected row.

### Quote data and position rules

Kit defines the opening data in `shell_story.rs`. The moving board usually shows later prices.
Both halves use this order. Start with zero volume and no watched rows.

| Symbol | Company | Opening price |
| --- | --- | ---: |
| AAPL.US | Apple | 214.29 |
| NVDA.US | NVIDIA | 118.11 |
| MSFT.US | Microsoft | 421.53 |
| TSLA.US | Tesla | 249.83 |
| AMZN.US | Amazon | 186.34 |
| GOOGL.US | Alphabet | 165.27 |
| META.US | Meta | 502.18 |
| 700.HK | Tencent | 372.40 |
| 9988.HK | Alibaba | 78.15 |
| 0005.HK | HSBC | 62.05 |

At the default 16-pixel text scale, use the following widths from `js/quotes/ui.js`.
Keep eight pixels between columns and at each side. Give the company name the remaining width.

| Heading | Width in pixels | Contents |
| --- | ---: | --- |
| Symbol | 78 | Left-aligned symbol |
| No heading | Flexible | Muted company name |
| Last | 68 | Right-aligned price with two decimal places |
| Change | 66 | Signed percentage from the opening price, with two decimal places |
| Volume | 82 | Right-aligned integer with commas between groups of three digits |
| No heading | 6 | Round primary-color mark for a watched row. Reserve the space even when clear. |

A gain above 0.0005 uses green. Use `#16a34a` in light mode and `#4ade80` in dark mode.
A loss greater than 0.0005 uses the destructive color. Smaller changes and both exact boundaries use the foreground color.
Use the unrounded difference to choose the color. Keep the price and percentage the same color.
Each update changes the whole board. Individual prices can round to the previous value.
A row takes a muted background under the pointer. Its action name starts with Watch and includes the company name.

### Pause and summary actions

The feed choices read “Off”, “Quotes · 50 ms”, “Quotes · 16 ms” and “Repaint only · 16 ms”.
The label “ms” means milliseconds. Off stops updates. Repaint only leaves prices, volume and the tick count unchanged.
Each board has its own outlined Pause button. It reads Resume while that board holds its values.
Both boards can pause together. The feed continues independently. Resume refreshes the script board immediately.

The script board gives Summary, Watch all and Clear in that order.
Summary reads the changes at the time of the click. Kit waits 900 milliseconds before returning the result.
During that interval, show “Reading the session…” and disable Summary. The quote feed continues.
Show the leading symbol and percentage, the trailing symbol and percentage, then “avg” and the mean percentage.
Separate these three parts with centered dots. Without a summary or watched rows, show “Nothing on the watchlist”.

[See the scenarios for Quote updates and board drawing can pause independently](#scenario-reference-2).

### Motion positions and timing

Kit `js/motion/main.js` defines a 176-pixel-high stage. Clip the contents to its rounded one-pixel border.
Use the stage origin for the following coordinates. Labels OPEN and LIVE TICK start at (20,18) and (200,18).
The horizontal line starts at (24,88) and measures 316 by 1 pixels.
The eight-pixel circles start at (20,84) and (340,84). Keep these markers still.

| Card property | Initial position | Active position |
| --- | --- | --- |
| Left edge | 20 pixels | 200 pixels |
| Top edge | 48 pixels | 48 pixels |
| Width | 132 pixels | 148 pixels |
| Height | 80 pixels | 80 pixels |
| Opacity | 72 percent | 100 percent |
| Action | Run motion | Send back |

Keep 12 pixels inside the card and eight pixels between rows.
The card reads “AAPL”, “Live”, “$228.26” and “+1.84%”. Its values stay separate from the moving quotes.
The caption starts at (20,144). Leave 20 pixels on the right for wrapping.
It reads “Native frames interpolate the card; JavaScript only changes its target.”

Transition starts checked. Append a check to the selected policy name. Changing the policy preserves the current target.
A spring response describes the speed of movement. Damping controls how quickly the movement settles.

| Property | Transition in milliseconds | Curve | Spring response in milliseconds | Damping |
| --- | ---: | --- | ---: | ---: |
| Left edge | 340 | Ease in and out | 360 | 0.72 |
| Width | 260 | Ease out | 300 | 0.8 |
| Opacity | 180 | Ease out | 220 | 1 |

[See the scenarios for The motion card uses a transition outward and a spring on return](#scenario-reference-3).


### Live Kit observation on Mac

The visual preview uses the pinned Kit revision at 953 by 1038 pixels.
It omits the graphics library debug assertions because of [issue 2441](https://github.com/ewe-studios/ewe_platform/issues/2441).
Use this observation for visible results only. It cannot establish accessibility behavior.

The first board spans x=271–710. The second starts at x=727 and extends beyond the window at this width.
The ten row centers start near y=289 and advance by 21 pixels. The first four text columns start with Symbol, Last, Change and Volume.
The initial heading shows “0 / 10 watched”. Choosing Apple gives “1 / 10 watched”.
Watch all changes the count to “10 / 10 watched”, disables Watch all and enables Clear.
Pause on the Rust side changes its label to Resume. The script continues to refresh.
One sample shows 19 script renders and 46 frames per second. Another shows 20 and 52. These rates depend on the machine.

After scrolling to the end, the stage spans x=288–919 and y=572–747.
The resting card starts at (309,621). Run motion moves it to (489,621) and changes the action to Send back.
The price remains $228.26. The small Live label and percentage have very low contrast in Default Light.
Selecting Spring and choosing Send back returns the card toward OPEN. Spring retains its check. The action reads Run motion again.
The Rust pause message stays visible throughout. The timing table above gives the source values.

[See the scenarios for Card motion operates independently of quote updates](#scenario-reference-4).

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Shell in the component gallery

  Background:
    Given a fresh desktop session in Local or in-process Server mode

  Rule: Rust and JavaScript quote boards share the same market

    Scenario: Open Shell
      Given I have the component gallery open
      When I open Shell
      Then Rust and JavaScript quote boards share the same market
      And Render frequency, Native motion · gpui-shell and Where the boundary is follow in order
      And no Activity or Events feed appears
      And the initial feed updates quotes every 50 milliseconds

  Rule: Apple AAPL.US, NVIDIA NVDA.US, Microsoft MSFT.US, Tesla TSLA.US and Amazon AMZN.US appear first

    Scenario: Read the company and symbol pairs
      Given the market is visible
      When I read the company and symbol pairs
      Then Apple AAPL.US, NVIDIA NVDA.US, Microsoft MSFT.US, Tesla TSLA.US and Amazon AMZN.US appear first
      And Alphabet GOOGL.US, Meta META.US, Tencent 700.HK, Alibaba 9988.HK and HSBC 0005.HK follow

  Rule: Both boards show the same Last, signed percentage under Change, Volume, direction and watched state

    Scenario: Compare each quote
      Given the boards show the same update
      When I compare each quote
      Then both boards show the same Last, signed percentage under Change, Volume, direction and watched state
      And the first tick shows AAPL.US 214.46 +0.08% 1,408 and TSLA.US 249.55 -0.11% 77
      And no separate amount column appears

  Rule: Both boards show 1 / 10 watched and one dot beside AAPL.US

    Scenario: Watch Apple
      Given the watchlist is empty
      When I watch Apple
      Then both boards show 1 / 10 watched and one dot beside AAPL.US

  Rule: Both boards show 10 / 10 watched with one dot per row and Watch all disabled

    Scenario: Choose Watch all
      Given one quote is watched
      When I choose Watch all
      Then both boards show 10 / 10 watched with one dot per row and Watch all disabled

  Rule: Both boards clear their marks and show Nothing on the watchlist with Clear disabled

    Scenario: Choose Clear
      Given all quotes are watched
      When I choose Clear
      Then both boards clear their marks and show Nothing on the watchlist with Clear disabled

  Rule: Resume replaces Pause only on that board

    Scenario: Pause the board
      Given quotes are moving
      When I pause the board
      Then Resume replaces Pause only on that board
      And its tick and quotes stay fixed while the other board advances

  Rule: Pause returns and the board matches the live tick and quotes before another tick

    Scenario: Choose Resume
      Given the board is paused
      When I choose Resume
      Then Pause returns and the board matches the live tick and quotes before another tick

  Rule: Both ticks, prices and volumes stay fixed and the detail reads “nothing is driving the board”

    Scenario: Choose Off
      Given the feed is active
      When I choose Off
      Then both ticks, prices and volumes stay fixed and the detail reads “nothing is driving the board”
      And the panel explains “No feed: hovering the script panel draws frames and runs no script.”

  Rule: The frame count increases while prices stay unchanged

    Scenario: Choose Repaint only at 16 milliseconds
      Given the feed is off
      When I choose Repaint only at 16 milliseconds
      Then the frame count increases while prices stay unchanged

  Rule: Only Quotes · 16 ms is selected and the next tick arrives after 16 milliseconds

    Scenario: Choose Quotes at 16 milliseconds
      Given the feed is repainting
      When I choose Quotes at 16 milliseconds
      Then only Quotes · 16 ms is selected and the next tick arrives after 16 milliseconds
      And selecting it again keeps two boards and one feed

  Rule: The script summary clears and both boards keep Apple watched at tick 1

    Scenario: Reload script
      Given I watch Apple and stop the feed at tick 1
      And Summary shows “MSFT.US +0.08% · TSLA.US -0.11% · avg +0.02%”
      When I reload script
      Then the script summary clears and both boards keep Apple watched at tick 1

  Rule: Transition ✓ and Run motion return with the card at OPEN and Apple still watched

    Scenario: Reload motion
      Given I watch Apple and run Spring to LIVE TICK
      When I reload motion
      Then Transition ✓ and Run motion return with the card at OPEN and Apple still watched

  Rule: Only the chosen mode shows ✓ and neither the card nor feed changes

    Scenario: Change the motion mode
      Given the quote feed is active
      When I change the motion mode
      Then only the chosen mode shows ✓ and neither the card nor feed changes

  Rule: Frames drawn shows a positive rate while Script renders reads 0/s

    Scenario: Read the settled repaint counters
      Given Repaint only · 16 ms is selected and no other input changes the view
      When I observe the next complete reporting interval
      Then Frames drawn shows a positive rate while Script renders reads 0/s
      And the feed reads “the view is redrawn every 16 ms”
```

<!-- gallery-cases-end -->

```gherkin
Feature: Compare live and paused prices

  Rule: A pause only freezes the selected board

    Scenario: B4 — I pause one board while quotes change
      Given both desktop boards receive live prices
      When I pause one board while quotes change
      Then its prices stay fixed while the other board updates

    Scenario: B5 — I resume the paused board
      Given one board is paused
      When I resume the paused board
      Then it shows current quotes again
```

<a id="scenario-reference-1"></a>

### Kit reference – Watch all selects all ten symbols

```gherkin
Rule: Watch all selects all ten symbols
Scenario: Watch the entire quote board
  Given no symbols are watched and Clear is disabled
  When I choose Watch all
  Then all ten symbols become watched
  And Watch all becomes unavailable
  And Clear becomes available
```

<a id="scenario-reference-2"></a>

### Kit reference – Quote updates and board drawing can pause independently

```gherkin
Rule: Quote updates and board drawing can pause independently
Scenario: Keep one board still
  Given both boards show live quotes
  When I pause the script board
  Then its button reads "Resume"
  And its tick count and values stay fixed
  And the Rust board continues to receive quotes

Scenario: Stop price changes but keep drawing
  Given both boards follow the feed
  When I choose Repaint only · 16 ms
  Then both boards retain their prices and volumes
  And the frame count increases
  And the script render rate reaches zero after a full quiet sample
```

<a id="scenario-reference-3"></a>

### Kit reference – The motion card uses a transition outward and a spring on return

```gherkin
Rule: The motion card uses a transition outward and a spring on return
Scenario: Move the card toward LIVE TICK
  Given Transition has the check
  And the card starts below OPEN
  When I choose Run motion
  Then the action reads "Send back"
  And the card reaches full opacity before it reaches full width
  And the left edge finishes last at 200 pixels
  And the right edge stops at 348 pixels

Scenario: Return with a spring
  Given the card rests below LIVE TICK
  And Spring has the check
  When I choose Send back
  Then the left edge settles at 20 pixels
  And the width settles at 132 pixels
  And opacity returns to 72 percent
  And the action reads "Run motion"
```

<a id="scenario-reference-4"></a>

### Kit reference – Card motion operates independently of quote updates

```gherkin
Rule: Card motion operates independently of quote updates
Scenario: Keep motion independent of the quote board
  Given the Rust board shows Resume
  And the motion card rests at LIVE TICK
  And Spring has the check
  When I choose Send back
  Then the card returns to OPEN
  And the button reads "Run motion"
  And the Rust board remains paused
  And the script board continues to receive quotes
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I pause one board while quotes change | its prices stay fixed while the other board updates |
| B5 | I resume the paused board | it shows current quotes again |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. A pause only freezes the selected board.

## Invariants

I1. A feed choice replaces the previous choice.
I2. Reading a paused board preserves its frozen prices until the board resumes.

## Kit sections and images

[Section measurements and visual checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Rust and JavaScript · gpui-shell | The boards distinguish positive and negative changes with green and red signed text. Pause, Reload script, Watch all and Clear use text labels. |
| Native motion · gpui-shell | The captured Transition control shows a text check mark. The selected motion mode carries ✓. Run motion and Reload motion are text actions. |

### Light · Rust, JavaScript · gpui-shell, Render frequency, Native motion · gpui-shell, Where the boundary is (partial)

[![Light · Rust, JavaScript · gpui-shell, Render frequency, Native motion · gpui-shell, Where the boundary is (partial)](../../../design/explorer-review/reference/light/63-shell-visual-only.jpg)](../../../design/explorer-review/reference/light/63-shell-visual-only.jpg)

### Light · Rust and JavaScript · gpui-shell (continued), Render frequency, Native motion · gpui-shell, Where the boundary is

[![Light · Rust and JavaScript · gpui-shell (continued), Render frequency, Native motion · gpui-shell, Where the boundary is](../../../design/explorer-review/reference/light/63-shell-visual-only-page2.jpg)](../../../design/explorer-review/reference/light/63-shell-visual-only-page2.jpg)

<!-- end Kit sections -->

## Verification

Run each scenario with independent data. Repeat in Local and in-process Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

### Named acceptance checks

[Explorer sections](../../../checks/explorer-coverage/04-navigation.md#shell) · [Reference images](../research/01-source.md#reference-images)

Record the actual observation and capture for each row in Local and in-process Server modes.
Compare preview and detail. Report any missing example separately.
The observations below define expectations. They do not report product results.

| Named check | Expected observation | Source |
| --- | --- | --- |
| 01 Rust | Choose Watch all and then Clear. The watched count returns to zero. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1395-L1402) |
| 02 JavaScript · gpui-shell | Pause the script board. Its prices remain fixed while the Rust board changes. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1407-L1427) |
| 03 Render frequency | Choose Repaint only. Redraws continue while prices remain fixed. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1432-L1462) |
| 04 Native motion · gpui-shell | Choose Spring. Only the selection changes. Run motion moves the card. Send back restores it. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1465-L1480) |
| 05 Where the boundary is | Read the boundary description. It separates market operations from read-only theme values. | [Reference](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/shell_story.rs#L1483-L1509) |

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).
