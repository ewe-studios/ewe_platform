Feature: Chart in the component gallery

  Background:
    Given I use the English gallery in Local or signed Server mode

  Scenario Outline: Resize the chart panel to <width> pixels
    Given the chart gallery has a full row of cards
    When I resize the panel to <width> pixels
    Then the row has <columns> columns with 16 pixels between adjacent cards
    And each card measures 400 pixels high with a 16-pixel outer panel inset

    Examples:
      | width | columns |
      | 607 | 1 |
      | 608 | 2 |
      | 903 | 2 |
      | 904 | 3 |

  Scenario: Open Chart
    Given I have the component gallery open
    When I open Chart
    Then Visitors shows April through June 2025 with Desktop and Mobile in distinct colors
    And April 1 shows 222 desktop visits and 111 mobile visits and April 2 shows 97 and 48
    And the footer shows “Trending down by 19.4% this week” followed by TrendingDown
    And each stacked height equals its two series combined

  Scenario: Read Traffic Sources
    Given the round charts are visible
    When I read Traffic Sources
    Then Direct has 4,820 visitors, Organic Search 6,930 and Social 2,140
    And Referral has 1,580 visitors and Email has 960
    And each legend color matches its slice

  Scenario: Read the ring
    Given Browser Share is visible
    When I read the ring
    Then the center shows 63% above Chrome
    And the headline reads “Chrome leads by 44 points”
    And the centered note below it reads “Share of sessions by browser family”
    And the legend follows the slice order Chrome, Safari, Edge, Firefox and Other
    And the slices represent 63.4%, 19.8%, 7.6%, 5.9% and 3.3% respectively

  Scenario: Compare Plan Mix and Revenue by Region
    Given the pie cards are visible
    When I compare Plan Mix and Revenue by Region
    Then Plan Mix shows four separated sectors with Free at 6,420 accounts
    And Starter has 1,830 accounts, Pro 940 and Enterprise 120
    And the regional ring shows “Recognized revenue, in US dollars” below “$225K of $334K comes from the two largest regions”
    And N. America has 128,400, Europe 96,200, APAC 71,500, LatAm 23,800 and Middle East 14,100

  Scenario: Compare Product Score, Alpha vs Beta, Review Grades and Beta Profile
    Given the radar views are visible
    When I compare Product Score, Alpha vs Beta, Review Grades and Beta Profile
    Then the six dimensions follow this order with these scores and Alpha grade badges
      | Dimension | Alpha | Beta | Grade |
      | Performance | 88 | 72 | A |
      | Reliability | 81 | 90 | B |
      | Security | 76 | 84 | B |
      | Usability | 92 | 68 | A |
      | Docs | 70 | 79 | B |
      | Support | 64 | 86 | C |
    And Product Score reports an average of 78 out of 100
    And Alpha vs Beta shows two distinct filled outlines and reports Beta leads by 8 points overall
    And Review Grades places a badge below each dimension and a dot at each Alpha score
    And Beta Profile shows the Beta outline without fill over five grid rings

  Scenario: Inspect January
    Given Monthly Revenue shows 2025
    When I inspect January
    Then the revenue bar represents 38,400 and February follows it on the same scale

  Scenario: Compare the regional and stacked examples
    Given the bar cards are visible
    When I compare the regional and stacked examples
    Then Revenue by Region has one colored bar per region and no grouped subseries
    And its left-aligned note reads “One shade per region” below “N. America ahead of Europe by $32K”
    And regional colors follow their legend and Visitors by Device shows April 1 through April 8
    And each stack agrees with the device table and Signups has rounded ends

  Scenario: Compare Orders, Refunds, Top Products and Page Views
    Given the four directional examples are visible
    When I compare Orders, Refunds, Top Products and Page Views
    Then orders rise from below and refunds descend from above
    And product bars extend from the left and page views from the right
    And the Pro plan has 3,240 sales and /pricing has 18,400 views

  Scenario: Inspect January 2025
    Given Net Cash Flow is visible
    When I inspect January 2025
    Then the signed value is 9,000 above zero and months with net losses fall below zero
    And January shows Jan 2025 and Net $9.0K while June shows Jun 2025 and Net -$900

  Scenario: Read the next six cards
    Given the gradient examples are visible
    When I read the next six cards
    Then Downloads, Refunds, Page Views, Top Products, Sessions and Orders retain their data labels
    And each gradient follows its own direction without changing the length of a bar

  Scenario: Compare the four monthly series
    Given the line examples are visible
    When I compare the four monthly series
    Then Monthly Recurring Revenue starts at 39,206 and Conversion Rate starts at 2.33
    And Active Subscriptions changes in steps and Deploys marks the monthly points

  Scenario: Compare Active Users, Sessions and Revenue vs Last Year
    Given the area examples are visible
    When I compare Active Users, Sessions and Revenue vs Last Year
    Then the area fills end at their baselines and the two revenue series stay separate
    And January shows 38,400 against 31,900
    And its tooltip lists Jan, 2025 $38K, 2024 $32K and Change +20.4%

  Scenario: Choose Replay
    Given the visible charts have finished their opening animation
    And RotateCw precedes Replay on the fixed toolbar
    When I choose Replay
    Then the visible cards repeat their opening animations with the same data and scroll position

  Scenario: Inspect June 2
    Given the four ACME Daily examples are visible
    When I inspect June 2
    Then the opening value is 181.36, the high is 185.18, the low is 180.87 and the closing value is 184.10
    And the four presentations keep the same prices and dates
    And the widths and label intervals follow this order
      | Variant | Width as a share of each slot | Sessions between labels |
      | Daily | 80% | 5 |
      | Narrow bodies | 50% | 5 |
      | Wide bodies | 100% | 5 |
      | Every tenth label | 80% | 10 |

  Scenario: Inspect Automotive
    Given the 2025 income statement is visible
    When I inspect Automotive
    Then Automotive contributes 82,056,000,000 dollars through one band to Total Revenue
    And TSLA Income Statement shows FY 2025 above the diagram
    And the headline reads “$82056.0M of revenue, down 6.3% year over year”

  Scenario: Compare the two years
    Given the 2024 statement is visible
    When I compare the two years
    Then each year shows its own thirteen categories and matching flow amounts without reusing the other year
    And FY 2024 shows “$87604.0M of revenue, down 3.5% year over year”

  Scenario: Narrow the page
    Given the cards occupy several columns
    When I narrow the page
    Then complete cards move onto later rows without losing legends, dates or the final income statement

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Chart | Beautiful Charts & Graphs. |
    And there is no score editor, Tuesday update, Reset or zoom control

  Scenario: Read the last stack in Visitors by Device
    Given the April device chart is visible
    When I read the last stack in Visitors by Device
    Then April 8 shows Desktop 409, Mobile 205, Tablet 123 and Watch 51

  Scenario: Read January signups
    Given Signups is visible
    When I read January signups
    Then the rounded January bar represents 437 signups

  Scenario: Compare the trace with the time scale
    Given Intraday Price is visible
    When I compare the trace with the time scale
    Then the trace starts at 09:30 with 148.39 and ends at 14:41 with 150.00
    And the remaining time range from 14:42 to 16:00 has no price trace

  Scenario: Read two columns of charts
    Given the panel measures 608 pixels wide
    When I scroll through the chart groups
    Then Visitors spans its own row
    And the final diagonal Orders card fills the unpaired row
    And each card shows its own exact note immediately below its headline
    And separators precede the radar, bar, line, area, candlestick and income groups

  Scenario: Hover over Automotive
    Given the 2025 income statement is visible
    When I hover over Automotive
    Then the tooltip shows Automotive and $82.06B without the growth rate
    And the node shows $82.06B, “▼ -6.33%” and Automotive on three lines in order
    And its connected band stands out and unrelated bands fade

  Scenario: Hover over the 2024 Automotive node
    Given the 2024 income statement is visible
    When I hover over the 2024 Automotive node
    Then the tooltip shows Automotive and $87.60B without a growth figure
    And the node shows $87.60B above Automotive without a third line
