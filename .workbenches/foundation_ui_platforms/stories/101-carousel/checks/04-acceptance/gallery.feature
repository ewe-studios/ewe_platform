Feature: Carousel in the component gallery

  Scenario: Open Carousel
    Given I have the component gallery open
    When I open Carousel
    Then Basic shows slide 1 with page 1 selected among 1, 2 and 3
    And Custom controls shows Back and Forward
    And Controlled starts on slide 2 with “Selected slide: 2”
    And Multiple items shows 1, 2 and 3 while Vertical shows 1 above 2

  Scenario: Press Right
    Given Basic has focus on slide 1
    When I press Right
    Then slide 2 and indicator 2 become current

  Scenario: Press Left
    Given Basic is on slide 2
    And Basic has keyboard focus
    When I press Left
    Then slide 1 becomes current and Previous is disabled

  Scenario: Choose indicator 3
    Given Basic is on slide 1
    When I choose indicator 3
    Then slide 3 becomes current and Next is disabled

  Scenario: Choose Forward
    Given Custom controls starts on 1
    When I choose Forward
    Then slide 2 appears and the control has the name Next project

  Scenario: Choose Back
    Given Custom controls shows 2
    When I choose Back
    Then slide 1 appears and the control has the name Previous project

  Scenario: Move forward
    Given Multiple items shows the first cards
    When I move forward
    Then slides 2, 3 and 4 settle into the three visible positions

  Scenario: Press Down
    Given Vertical has focus on slide 1
    When I press Down
    Then 2 appears above 3

  Scenario: Press Up
    Given Vertical has focus on slide 2
    When I press Up
    Then 1 appears above 2

  Scenario: Choose Next
    Given Looping shows 4
    When I choose Next
    Then slide 1 appears without disabling navigation

  Scenario: Press Left in Looping
    Given Looping shows 1
    And Looping has keyboard focus
    When I press Left in Looping
    Then slide 4 appears

  Scenario: Choose Go to last
    Given Controlled shows 2
    When I choose Go to last
    Then the slide and selected-slide report both show 3

  Scenario: Choose Go to first
    Given Controlled shows 3
    When I choose Go to first
    Then the slide and report both show 1

  Scenario: Advance one more item
    Given Multiple items shows 2, 3 and 4
    When I advance one more item
    Then 3, 4 and 5 fill the row and Next becomes unavailable

  Scenario: Move back one item
    Given Multiple items shows 3, 4 and 5
    When I move back one item
    Then 2, 3 and 4 fill the row again

  Scenario: Press Right in Vertical
    Given Vertical has focus and shows 1 above 2
    When I press Right in Vertical
    Then both cards keep their positions

  Scenario: Press Down in Basic
    Given Basic is on slide 1
    And Basic has keyboard focus
    When I press Down in Basic
    Then slide 1 remains current

  Scenario: Press Home in Basic
    Given Basic is on slide 3
    And Basic has keyboard focus
    When I press Home in Basic
    Then slide 1 and the first page indicator become current

  Scenario: Press End in Basic
    Given Basic is on slide 1
    And Basic has keyboard focus
    When I press End in Basic
    Then slide 3 and the final page indicator become current

  Scenario: Click page 1
    Given Basic is on slide 3
    When I click page 1
    Then only slide 1 and its indicator become current

  Scenario: Click page 2
    Given Basic is on slide 1
    When I click page 2
    Then slide 2 is current with both arrows available

  Scenario: Press Right in Controlled
    Given Controlled is on slide 2
    And Controlled has keyboard focus
    When I press Right in Controlled
    Then slide 3 appears with “Selected slide: 3” and the forward arrow becomes unavailable

  Scenario: Click Previous in Controlled
    Given Controlled is on slide 3
    When I click Previous in Controlled
    Then the report changes to “Selected slide: 2” with slide 2 visible

  Scenario: Drag left past the middle and release
    Given Basic is on slide 1
    And I hold the pointer after dragging left by 65 percent of the viewport width
    When I release the pointer
    Then slide 2 settles into view and indicator 2 becomes current

  Scenario: Cancel a short drag before changing slides
    Given Basic is on slide 1
    And I hold the pointer after dragging left by 10 percent of the viewport width
    When I release the pointer
    Then slide 1 returns to its original position and only indicator 1 stays current

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Carousel | A carousel for browsing a set of related items with keyboard and pointer navigation. |
      | Basic | Browse one full-width item at a time with Left and Right. |
      | Custom controls | Replace control content and accessibility labels while retaining navigation behavior. |
      | Multiple items | A fractional flex basis shows several items at once. Pair the content's negative margin with matching item padding to tune the gap between them. |
      | Vertical | Use Up and Down to navigate a vertical carousel. |
      | Looping | Looping navigation wraps from the last slide to the first. |
      | Controlled | The selected index is owned by application state and can be changed programmatically. |

  Scenario: Activate the Looping previous arrow
    Given Looping has just opened on slide 1
    When I activate its previous arrow
    Then slide 4 appears with both arrows available

  Scenario Outline: Change <start> to <choice> without losing any position
    Given Basic and Custom controls show 2 and Multiple items shows 2, 3 and 4
    And Vertical shows 2 above 3, Looping shows 4 and Controlled reports slide 3
    And the open size menu marks only <start>
    When I choose <choice>
    Then the menu closes and the toolbar reads “Size: <choice>”
    And Previous, Next, Back, Forward and the page buttons are <height> pixels high
    And every position, page selection, report and disabled direction stays unchanged
    And Go to first and Go to last stay 32 pixels high

    Examples:
      | start  | choice | height |
      | Medium | XSmall | 20     |
      | XSmall | Small  | 24     |
      | Small  | Large  | 32     |
      | Large  | Medium | 32     |

  Scenario: Keep horizontal slides independent of Vertical
    Given Vertical has focus with 1 above 2 and Basic shows 1
    And Multiple items shows 1, 2 and 3
    When I press End
    Then 2 appears above 3
    And Multiple items still shows 1, 2 and 3
    And Basic stays on 1

  Scenario Outline: Press <key> in <group> when it shows <before>
    Given <group> has focus and shows <before>
    When I press <key>
    Then <group> shows <after>

    Examples:
      | group          | before    | key   | after     |
      | Vertical       | 1 above 2 | Up    | 1 above 2 |
      | Vertical       | 2 above 3 | Down  | 2 above 3 |
      | Vertical       | 2 above 3 | Home  | 1 above 2 |
      | Vertical       | 2 above 3 | Up    | 1 above 2 |
      | Multiple items | 1, 2, 3   | End   | 3, 4, 5   |
      | Multiple items | 3, 4, 5   | Right | 3, 4, 5   |
      | Multiple items | 3, 4, 5   | Left  | 2, 3, 4   |

  Scenario: Move from a pointer click to an arrow key
    Given Basic shows slide 2 after a pointer click on Next from outside the group
    When I press Left
    Then Basic returns to 1 with only page 1 selected

  Scenario: Keep keyboard focus after activation
    Given the Next button in Basic has keyboard focus on slide 1
    When I press Space
    Then slide 2 appears with the keyboard focus outline still on Next

  Scenario: Stay on the selected page
    Given Basic shows slide 2
    When I click page 2
    Then only page 2 stays selected and both directions stay available

  Scenario: Inspect the custom forward control
    Given a pointer is available and Custom controls shows slide 1 with Back disabled
    When I hover over Forward
    Then the tooltip reads “Next project” and the button still reads Forward

  Scenario: Reject a cross-axis mouse drag
    Given Basic shows 1 and my first left-button movement is 12 pixels down and 3 pixels left
    When I continue left across the card
    Then Basic stays on 1

  Scenario: Pass a new outward gesture to the page
    Given Vertical shows 2 above 3 and the page can scroll farther down
    When I start a new downward scroll over Vertical
    Then the page moves down while Vertical keeps 2 above 3

  Scenario: Keep the remainder of an active gesture
    Given Vertical shows 1 above 2 with room below on the page
    When I scroll continuously through the second position and beyond it
    Then Vertical settles on 2 above 3 without moving the page

  Scenario: Cancel a continuous gesture
    Given Basic starts on 1 and a trackpad gesture moves it more than halfway toward 2
    When the system cancels the gesture
    Then slide 1 returns with only page 1 selected

  Scenario: Group consecutive wheel steps
    Given Multiple items shows 1, 2 and 3
    When two horizontal wheel steps toward the next card arrive 10 milliseconds apart
    Then Multiple items settles on 2, 3 and 4

  Scenario Outline: Release a <percent> percent drag <direction> from slide <start> in Looping
    Given Looping shows <start> and I hold a drag <direction> by <percent> percent of its visible width
    When I release the pointer
    Then Looping settles on <end> with both directions available

    Examples:
      | start | direction | percent | end |
      | 1     | right     | 20      | 1   |
      | 1     | right     | 25      | 4   |
      | 4     | left      | 25      | 1   |

  Scenario: Repeat the direct endpoint action
    Given Controlled shows 3 and Next is disabled
    When I choose Go to last
    Then slide 3 and “Selected slide: 3” stay together

  Scenario: Keep the report after a drag
    Given Controlled shows 2 and I hold a left drag across 65 percent of its width
    When I release the pointer
    Then slide 3 appears with “Selected slide: 3” and Next becomes unavailable

  Scenario: Skip animated travel
    Given reduced motion is active and Basic shows 1
    When I choose page 3
    Then slide 3 appears without animated travel and only page 3 is selected

  Scenario: Check the new size after changing it
    Given I select Large from Medium with Custom controls on 2
    When I reopen Size
    Then only Large has a check beside it
    And Back and Forward stay 32 pixels high
    And their horizontal padding increases from 10 to 12 pixels per side
    And Custom controls still shows 2
