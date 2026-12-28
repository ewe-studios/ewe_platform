# Feature: RadarChart — Story

<!-- shared-kit-start -->
## Kit reference for this shared example

Use [cards 6–9 in the Chart story](../../102-chart/features/03-story.md#read-all-38-chart-cards-in-order).
Read Product Score and Alpha vs Beta above Review Grades and Beta Profile.

[Related Kit page](../../102-chart/features/03-story.md) · [Page measurements](../../102-chart/checks/04-acceptance/visuals.md)

[Kit source and scope](../research/01-source.md)

![Plan Mix and Revenue by Region above the four radar cards](../../../design/explorer-review/reference/light/13-chart-page2.jpg)

![Radar examples above Monthly Revenue and Revenue by Region](../../../design/explorer-review/reference/light/13-chart-page3.jpg)

![Monthly Revenue and regional bars above Visitors by Device and Signups](../../../design/explorer-review/reference/light/13-chart-page4.jpg)

### Read each spoke and grade

Use the [four radar cards](../../../design/explorer-review/reference/light/13-chart-page2.jpg) and [original scores](../../102-chart/checks/04-acceptance/values.md#product-scores).
Start at the top. Move clockwise in steps of 60 degrees.
All four cards use a maximum of 100. The first three show four grid rings. Beta Profile shows five.

| Position | Dimension | Alpha | Beta | Review Grades |
| --- | --- | ---: | ---: | --- |
| Top | Performance | 88 | 72 | A |
| Upper right | Reliability | 81 | 90 | B |
| Lower right | Security | 76 | 84 | B |
| Bottom | Usability | 92 | 68 | A |
| Lower left | Docs | 70 | 79 | B |
| Upper left | Support | 64 | 86 | C |

| Card | Subtitle | Bold summary | Muted note |
| --- | --- | --- | --- |
| Product Score | Alpha, Q2 review | Scores 78 on average | Six review dimensions, scored out of 100 |
| Alpha vs Beta | Q2 review | Beta leads by 8 points overall | Alpha wins on usability, Beta on reliability |
| Review Grades | Alpha, Q2 review | Two dimensions graded A | A from 85, B from 70, C below |
| Beta Profile | Q2 review | Strongest on reliability and support | Outline only, five grid rings |

Kit `chart_story.rs` gives Review Grades a 64-pixel radius and a 25% blue fill.
Center each semibold grade inside a 24-pixel circle four pixels below its name. Use the Alpha color at 10% for the background.
Kit `radar_chart.rs` selects the nearest spoke by angle. The pointer can stay between the center and the endpoint.

[See the scenarios for Radar inspection reports scores on the active spoke](#scenario-reference-1).

<!-- shared-kit-end -->

## Context

This example tracks the dimension and product score. This example shares `ChartStory`. Kit has no separate RadarChart registration. Compare Product Score, Alpha vs Beta, Review Grades and Beta Profile. Check the dots on Review Grades.

## Scenarios

```gherkin
Feature: Compare two product profiles

  Rule: The profile style distinguishes comparisons from an outline

    Scenario: B4 — I open Alpha vs Beta
      Given the profile cards use two products
      When I open Alpha vs Beta
      Then two filled profiles share the labeled spokes

    Scenario: B5 — I open Beta Profile
      Given the radar group is open
      When I open Beta Profile
      Then the outline has no visible interior fill
```

<a id="scenario-reference-1"></a>

### Kit reference – Radar inspection reports scores on the active spoke

```gherkin
Rule: Radar inspection reports scores on the active spoke
Scenario Outline: Compare two profiles on the same spoke
  Given Alpha vs Beta shows Alpha before Beta in the legend
  When I point halfway along the <dimension> spoke
  Then the tooltip title reads <dimension>
  And the Alpha row shows <alpha> above the Beta row with <beta>
  And a marker appears on each profile at its own score on that spoke

  Examples:
    | dimension   | alpha | beta |
    | Reliability | 81    | 90   |
    | Usability   | 92    | 68   |
    | Support     | 64    | 86   |

Scenario: Read a single score against its maximum
  Given Product Score shows the Alpha profile
  When I point along the lower left spoke
  Then the tooltip title reads Docs
  And the Alpha row reads 70 / 100

Scenario: Leave the comparison
  Given the comparison shows both markers on Reliability
  When I move the pointer to the card heading
  Then the tooltip and both temporary markers disappear
  And Review Grades still shows six dots
```

## Verbs (actions)

| Behaviour | Trigger | Effect |
| --- | --- | --- |
| B4 | I open Alpha vs Beta | two filled profiles share the labeled spokes |
| B5 | I open Beta Profile | the outline has no visible interior fill |

## Scope

The gallery owns the example data and navigation. The component supplies the visible result.

## Laws

L1. The profile style distinguishes comparisons from an outline.

## Invariants

I1. Scores belong to one product and dimension.
I2. Repeating an observation leaves the dimension and product score unchanged.

## Verification

Run each scenario with independent data. Repeat in Local and signed Server modes on supported hosts. Compare preview and detail where available.
Check every stated result. A reviewer compares the observations with the [source index](../research/01-source.md).
The [coverage check](../checks/01-coverage/check.md) verifies the records only.

Compare the relevant cards in the [Chart acceptance checks](../../102-chart/features/03-story.md#named-acceptance-checks).

## Code layout

See the [proposed plan](../plans/03-story.md) for the test and production boundaries.

## Implementation

Implementation requires owner approval. [Return to the story](../STORY.md).

### Follow a product between spokes

[Compare the four radar cards](../../../design/explorer-review/reference/light/13-chart-page2.jpg).
Use the [shared pointer behavior](../../102-chart/features/03-story.md#follow-the-selected-points) for each marker.

Given I select Performance on Alpha vs Beta, I see markers at 88 and 72.
When I move to Reliability, the Alpha marker moves to 81 and the Beta marker moves to 90.
Then each ring follows its own dot. The grid stays still.
Product Score and Review Grades show only Alpha. Beta Profile shows only Beta.
When I leave Review Grades, the temporary ring disappears and all six grade dots remain.

### Inspect the four desktop examples

Open the [desktop captures](../../102-chart/checks/04-acceptance/native/narrow-review/). Compare `radar-light.png` and `radar-dark.png`.

Compare Performance and Reliability. Check the two marker colors on Alpha vs Beta. Check all six fixed dots after exit.

For the signed session, compare `radar-signed-light.png` and `radar-signed-dark.png` in the same folder.
