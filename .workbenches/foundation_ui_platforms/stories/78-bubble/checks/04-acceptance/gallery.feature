Feature: Bubble in the component gallery

  Scenario: Open Bubble
    Given I have the component gallery open
    When I open Bubble
    Then seven examples show Primary, Secondary, Muted, Tinted, Outline, Destructive and Ghost in order
    And Incoming message aligns left and Outgoing message aligns right
    And the centered column measures 680 pixels inside each 854 pixel frame at the reference width

  Scenario: Inspect both reaction examples
    Given Reactions is visible
    When I inspect both reaction examples
    Then the first attaches a thumbs-up count of 2 and the second a sparkle count of 1 on the opposite edge

  Scenario: Read the conversation
    Given Group is visible
    When I read the conversation
    Then two incoming messages ask about changes and name the stale route
    And two outgoing replies describe removing the route and preparing the updated registry

  Scenario: Inspect the guide link
    Given Links and buttons is visible
    When I inspect the guide link
    Then “The implementation guide is available online.” appears above “Open the component documentation”
    And the link points to https://gpui-kit.com/
    And the outlined guide bubble and muted report bubble share a left edge
    And the guide sentence and its underlined link have an 8 point vertical gap at the default scale
    And the report bubble starts 12 points below the guide bubble at the default scale
    And “The generated report is ready.” and Open report share one row with a 12 point gap

  Scenario: Choose Show more
    Given the accessibility review is collapsed
    When I choose Show more
    Then the extra text discusses dialog and sheet focus rings and the menu focus token
    And Show less replaces Show more

  Scenario: Choose Show less
    Given the review is expanded
    When I choose Show less
    Then the review retains “The accessibility review found two focus states that need more contrast.”
    And both recommendations disappear and Show more returns with its paired chevrons
    And all four grouped messages keep their text and order

  Scenario: Hover over the read indicator
    Given the message reads “The updated registry route is live.”
    When I hover over its circled check
    Then the tooltip reads Read today at 4:32 PM

  Scenario: Choose Show error details
    Given the build error is visible
    When I press the primary pointer button on Show error details
    Then the popover shows “Build command failed” above “The workspace lockfile could not be found.”

  Scenario: Release the error details button
    Given the primary pointer button stays down on Show error details with the panel open
    When I release it over the same control
    Then the same panel stays open with the lockfile explanation

  Scenario: Click outside the popover
    Given the error details are open
    When I click the Popover heading outside the open details
    Then the details close and the message remains

  Scenario: Scroll to Rich content
    Given the error example is visible
    When I scroll to Rich content
    Then design-notes.pdf shows “2.4 MB · PDF”
    And the long message wraps inside its bubble and the custom semantic color example remains distinct

  Scenario: Compare each treatment and sentence
    Given Variants is visible
    When I compare each treatment and sentence
    Then the seven examples pair these texts with their treatments
      | Treatment | Sentence |
      | Primary | A strong primary bubble. |
      | Secondary | The neutral secondary bubble. |
      | Muted | A lower-emphasis muted bubble. |
      | Tinted | A softly tinted primary bubble. |
      | Outline | A bordered bubble for rich content. |
      | Destructive | A failed action with its reason in text. |
      | Ghost | Ghost content is unframed and can use the full row width. |

  Scenario: Read the four consecutive messages
    Given Group is visible
    When I read the four consecutive messages
    Then the two left messages read “Can you tell me what changed?” and “The registry route was stale.”
    And the two right messages read “I removed the stale route.” and “The updated registry is ready to review.”

  Scenario: Compare reaction placement
    Given Reactions is visible
    When I compare reaction placement
    Then “👍 2” sits at the bottom of “This bubble has reaction feedback.”
    And “✨ 1” sits at the upper start of “Reactions can attach to any edge.”

  Scenario: Activate the thumbs-up
    Given the Like this message control reads 👍 2
    When I click the thumbs-up
    Then the count stays at 2 and the sparkle stays at 1

  Scenario: Click Open report
    Given The generated report is ready. appears in Links and buttons
    When I click Open report
    Then the same content stays visible without a new window or result

  Scenario: Open failure details
    Given the failure example says The build command could not finish.
    When I open failure details
    Then Build command failed appears over “The workspace lockfile could not be found.”

  Scenario: Press Escape in the popover
    Given I open the failure details with Enter from the focused information button
    And Show less appears below both focus recommendations
    When I press Escape in the popover
    Then the details close and focus returns to Show error details
    And both recommendations stay visible above Show less
    And the counts stay at 👍 2 and ✨ 1

  Scenario: Read the secondary bubble
    Given Rich content is visible
    When I read the secondary bubble
    Then the following text wraps into three lines at the reference width and stays aligned at the start
      | A longer message wraps naturally within the bubble's available width, preserving the shared text scale, comfortable reading rhythm, and leading alignment. |

  Scenario: Compare the custom bubble
    Given Custom style is visible
    When I compare the custom bubble
    Then Custom semantic color uses green text and a green border over a lighter green fill

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A styleable chat surface for text, rich content, and reactions. |
      | Variants | Semantic variants match the Base UI bubble treatments. |
      | Alignment | Use the same alignment value as Message. |
      | Reactions | Use action for integrated Button controls; child keeps emoji and arbitrary reactions composable. |
      | Group | Group consecutive bubbles using the shared spacing scale. |
      | Links and buttons | Compose external links and application actions inside a bubble. |
      | Collapsible content | Keep long responses readable with an explicit disclosure action. |
      | Tooltip | Label icon-only reaction controls with their concrete meaning. |
      | Popover | Use a semantic popover for contextual failure details. |
      | Rich content | Any GPUI element can be placed directly in the surface. |
      | Custom style | Caller refinements override the surface defaults. |

  Scenario: Expand the focus review
    Given the opening review line is visible
    When I expand the focus review
    Then the three sentences appear in this order
      | The accessibility review found two focus states that need more contrast. |
      | Dialog and sheet controls already keep their focus rings visible. |
      | Update the menu focus token separately from its pointer hover state. |

  Scenario: Activate Open the component documentation
    Given the component documentation link is visible
    When I click Open the component documentation
    Then the browser opens https://gpui-kit.com/

  Scenario: Read the seven light surfaces
    Given I open Bubble in the light theme
    When I compare the seven messages from top to bottom
    Then Primary has white text on black and Secondary and Muted have light gray surfaces
    And Tinted has darker gray fill and Outline has a thin border
    And Destructive has red text on pale red and Ghost has no frame or inset

  Scenario: Compare spacing within Group
    Given I read the four messages in Group
    When I compare the gaps between messages
    Then each pair has an 8 pixel gap and the gap between pairs measures 20 pixels
    And the incoming pair shares a left edge and the outgoing pair shares a right edge

  Scenario: Focus Like this message
    Given the Reactions example is visible
    And Like this message is unselected with 👍 2 and the other reply shows ✨ 1
    When I move keyboard focus to Like this message with Tab
    Then Like this message has visible keyboard focus
    And the counts stay at 👍 2 and ✨ 1 without a selection change

  Scenario: Focus Open report
    Given Like this message has focus with 👍 2 and ✨ 1 unchanged
    When I press Tab once
    Then Open report has visible keyboard focus
    And the sparkle receives no keyboard focus
    And the documentation link sends no browser request

  Scenario: Focus the collapsed review
    Given Open report has focus and the review shows only the opening sentence
    When I press Tab once
    Then Show more has visible keyboard focus
    And both extra sentences stay hidden

  Scenario: Focus the read indicator
    Given Show more has focus and the review is collapsed
    When I press Tab once
    Then the circled check on “The updated registry route is live.” has visible keyboard focus
    And the review stays collapsed

  Scenario: Focus the failure control
    Given the circled check has focus and the failure popover is closed
    When I press Tab once
    Then Show error details has visible keyboard focus
    And “The build command could not finish.” stays visible without the failure details

  Scenario: Press Space on Like this message
    Given Like this message has keyboard focus
    And the button is unselected with 👍 2 and the other reply shows ✨ 1
    When I press Space
    Then the counts stay at 👍 2 and ✨ 1 and the button stays unselected

  Scenario: Read the reaction hint
    Given the outlined message has a thumbs-up
    When I hover over the thumbs-up
    Then the hint reads Like this message

  Scenario: Leave the thumbs-up
    Given the thumbs-up shows the hint Like this message
    When I move the pointer onto “This bubble has reaction feedback.”
    Then the hint disappears
    And the counts stay at 👍 2 and ✨ 1 without a selection change

  Scenario: Leave the read indicator
    Given the read time appears over the circled check
    When I move the pointer away
    Then the time disappears and the outgoing message stays visible

  Scenario: Identify the failure control
    Given the red message describes the failed build
    When I hover over the circled information icon
    Then the hint reads Show error details

  Scenario: Leave the failure control
    Given the information icon shows the hint Show error details
    When I move the pointer onto “The build command could not finish.”
    Then the hint disappears
    And the failure message stays visible with the popover closed

  Scenario: Compare the attachment with its caption
    Given Rich content shows a dark file tile
    When I inspect the file preview
    Then a 40 pixel square precedes design-notes.pdf above 2.4 MB · PDF
    And the long paragraph appears below the file tile in a separate gray bubble

  Scenario: Keep the read status unchanged
    Given the circled check belongs to “The updated registry route is live.”
    When I click the circled check
    Then the outgoing reply keeps its circled check
    And no failure panel opens

  Scenario Outline: Open failure details from the keyboard
    Given Show error details has keyboard focus and the popover is closed
    When I press <key>
    Then “Build command failed” appears above “The workspace lockfile could not be found.”
    And the red bubble still reads “The build command could not finish.”

    Examples:
      | key   |
      | Enter |
      | Space |
