Feature: Button in the component gallery

  Scenario: Open Button
    Given I have the component gallery open
    When I open Button
    Then the controls show Size: Medium and Options above the Press me example
    And Variants presents Default, Primary, Secondary, Danger, Warning, Success, Info, Ghost, Link and Text in order

  Scenario: Compare labeled actions
    Given the icons example is visible
    When I compare labeled actions
    Then Confirm, Abort and Maximize retain their leading icons
    And Custom Child precedes ChevronDown and Eye
    And Check precedes ghost Confirm, Link and Text Button

  Scenario: Read the four Installing... actions
    Given Progress is visible
    When I read the four Installing... actions
    Then each ring precedes Installing...
    And the circular indicators show 25%, 35%, 68% and 85% in order

  Scenario: Press and hold Press me
    Given Press me shows a small shadow
    When I press and hold Press me
    Then the small shadow disappears while the pointer stays down

  Scenario: Enable Disabled
    Given the buttons are available
    When I enable Disabled
    Then Press me and the Horizontal and Vertical groups reject activation
    And the Disabled selection control stays available and reports a pressed state

  Scenario: Enable Loading
    Given Disabled is off
    When I enable Loading
    Then Press me shows a spinner before its label
    And the horizontal and vertical groups stay available
    And the four Installing... rings still show 25%, 35%, 68% and 85%

  Scenario: Hold Press me during loading
    Given Loading is active and Disabled and Selected are clear
    And Press me shows its small shadow
    When I hold the primary pointer button down on Press me
    Then the loading indicator remains and the shadow does not change

  Scenario Outline: Choose Selected with the keyboard
    Given the size is Medium and Multiple selection is off
    And Compact is the only selection
    And Selected has keyboard focus in Selection group
    When I press <key>
    Then only Selected shows the selected face and reports a pressed state
    And Default returns to its normal width

    Examples:
      | key |
      | Enter |
      | Space |

  Scenario: Remove one choice with Space
    Given Multiple selection is on with Selected and Compact active
    And Compact has keyboard focus in Selection group
    When I press Space
    Then only Selected remains active

  Scenario: Disable buttons during loading
    Given Loading is active and Disabled is clear
    When I enable Disabled in Options
    Then all six Icon-only positions keep their loading indicators
    And neither Horizontal group nor Vertical group accepts activation
    And the selection controls remain available

  Scenario: Enable Selected
    Given Loading is off
    When I enable Selected
    Then the affected variants show the selected state without changing their labels

  Scenario: Choose Compact
    Given the controls have normal spacing
    When I choose Compact
    Then button spacing decreases without losing icons or labels

  Scenario: Toggle Shadow
    Given the variants are visible
    When I toggle Shadow
    Then the shadow changes independently of the current selection

  Scenario: Inspect the outline row
    Given Outline is visible
    When I inspect the outline row
    Then the outlined buttons retain distinct treatments with these labels in order
      | Label |
      | Primary Button |
      | Normal Button |
      | Danger Button |
      | Warning Button |
      | Success Button |
      | Info Button |
      | Ghost Button |
      | Link Button |
      | Text Button |

  Scenario: Inspect the six dropdown examples
    Given Dropdown is visible
    When I inspect the six dropdown examples
    Then Primary, Default, Secondary, Ghost, Link and Small show a caret alongside each label

  Scenario: Compare the two groups
    Given the grouped examples are visible
    When I compare the two groups
    Then One, Two and Three run left to right in Horizontal group and top to bottom in Vertical group

  Scenario: Choose Selected in Selection group
    Given Multiple selection is off with Compact selected
    When I choose Selected in Selection group
    Then Selected replaces Compact as the sole selection

  Scenario: Choose Selected with multiple selection enabled
    Given Multiple selection is enabled with Compact selected
    When I choose Selected with multiple selection enabled
    Then Compact and Selected remain selected together

  Scenario: Scroll to Custom color
    Given the last group is below the viewport
    When I scroll to Custom color
    Then icon-only actions have no visible text
    And Custom Button, Outline Button and Icon Button use theme magenta
    And a bell precedes the Icon Button label

  Scenario: Read Options on Button
    Given the default theme is active
    When I read Options on Button
    Then Disabled, Loading, Selected, Compact and Shadow precede a separator and Multiple selection
    And only Shadow is checked and Size reads Medium

  Scenario: Release Press me
    Given Press me is held down
    When I release Press me
    Then the small shadow returns without opening another view or adding a status line

  Scenario: Read the leading symbols
    Given Icons is visible
    When I read the leading symbols
    Then Confirm has Check, Abort has Close and Maximize has four outward corners
    And the custom example pairs a downward chevron with an eye

  Scenario: Activate Primary Button in Dropdown
    Given Dropdown is visible
    When I activate Primary Button in Dropdown
    Then the caret stays visible and no menu opens

  Scenario: Read the six unlabeled actions
    Given Icon-only is visible
    When I read the six unlabeled actions
    Then Search, Info, Close, Search, Search and ArrowLeft appear from left to right

  Scenario: Inspect Custom size
    Given the six icon actions are visible
    When I inspect Custom size
    Then a separate ghost button shows a heart inside a 24 pixel square

  Scenario: Distinguish the Heart target from its drawing
    Given the Heart has a 24 pixel square target at Medium
    When I choose Large
    Then the Heart target still measures 24 pixels on each side
    And its drawing box grows from 16 to 24 pixels

  Scenario: Read the toggle order
    Given Selection group is visible
    When I read the toggle order
    Then Disabled, Loading, Selected and Compact appear from left to right without an initial selection

  Scenario: Choose Loading in single selection mode
    Given only Disabled is active in Selection group
    When I choose Loading in single selection mode
    Then only Loading stays selected and Options clears Disabled

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Displays a button or a component that looks like a button. |
      | Variants | Visual treatments communicate action priority. |
      | Icons | Icons can lead labels or appear in custom content. |
      | Progress | Buttons can show determinate progress. |
      | Outline | Outlined treatments keep actions visually quiet. |
      | Dropdown | A caret indicates an attached menu. |
      | Selection group | Groups support single or multiple selection. |
      | Icon-only | Compact actions can omit visible labels. |
      | Custom size | A fixed pixel size is available for compact icon actions. |

  Scenario: Enable Compact from Options
    Given Compact is clear
    When I enable Compact from Options
    Then Default takes less horizontal space while Press me keeps its original spacing

  Scenario: Read all six caret labels
    Given the dropdown examples are visible
    When I read all six caret labels
    Then Primary Button, Default Button, Secondary Button, Ghost Button, Link Button and Small Button appear in order

  Scenario Outline: Set Size to <size>
    Given the original example shows Medium
    When I select <size> in Size
    Then Default, Small Button and both primary Search buttons use <size>
    And the Heart target stays 24 pixels across and 24 pixels high
    And all six Icon-only squares measure <face> pixels with centered <icon> pixel symbols

    Examples:
      | size | face | icon |
      | XSmall | 20 | 12 |
      | Small | 24 | 14 |
      | Medium | 32 | 16 |
      | Large | 32 | 24 |

  Scenario Outline: Custom color · ready · <step>
    Given Disabled, Loading and Selected are clear
    And the pointer starts <position> relative to Outline Button
    When I <action>
    Then Outline Button uses magenta at <opacity> opacity
    And Custom Button and Icon Button keep the resting 20% fill

    Examples:
      | step | position | action | opacity |
      | Enter | outside | move the pointer inside | 10% |
      | Press | inside | press and hold the pointer | 20% |
      | Release | held inside | release the pointer inside | 10% |
      | Leave | inside after release | move the pointer outside | 20% |

  Scenario Outline: Custom color · disabled · <step>
    Given Disabled is checked and Loading is clear
    And the pointer starts <position>
    When I <action>
    Then Custom Button stays at 15% magenta opacity
    And Outline Button and Icon Button stay at 10% magenta opacity
    And no button accepts an action

    Examples:
      | step | position | action |
      | Enter | outside | move the pointer inside |
      | Press | inside | press and hold the pointer |
      | Release | held inside | release the pointer inside |
      | Leave | inside after release | move the pointer outside |

  Scenario Outline: Custom color · loading · <step>
    Given Loading is checked and both Disabled and Selected are clear
    And the pointer starts <position>
    When I <action>
    Then each button keeps its resting 20% magenta fill
    And each whole button uses 80% opacity including its label and border
    And each shows a spinner and rejects activation

    Examples:
      | step | position | action |
      | Enter | outside | move the pointer inside |
      | Press | inside | press and hold the pointer |
      | Release | held inside | release the pointer inside |
      | Leave | inside after release | move the pointer outside |

  Scenario Outline: Inspect resting Icon-only position <slot>
    Given Size is Medium and all four selection toggles are clear
    When I inspect position <slot> in Icon-only
    Then the enabled Button shows <symbol> on a <face> face without visible text
    And the 16 pixel symbol sits at the center of a 32 pixel square
    And adjacent squares have 16 pixel gaps
    And the stroke spans two units in the 24 unit drawing
    And no loading indicator appears

    Examples:
      | slot | symbol | face |
      | 1 | Search | primary |
      | 2 | Info | neutral |
      | 3 | Close | danger |
      | 4 | Search | primary |
      | 5 | Search | neutral outlined |
      | 6 | ArrowLeft | transparent ghost |

  Scenario Outline: Show Loading in Icon-only position <slot>
    Given the six Icon-only buttons are ready at Medium
    When I enable Loading in Options
    Then a rotating <loader> replaces the symbol at position <slot>
    And the centered indicator measures 16 pixels inside the unchanged square
    And the button rejects activation

    Examples:
      | slot | loader |
      | 1 | LoaderCircle |
      | 2 | Loader |
      | 3 | Loader |
      | 4 | Loader |
      | 5 | Loader |
      | 6 | LoaderCircle |

  Scenario Outline: Clear Loading in Icon-only position <slot>
    Given the six Icon-only buttons show activity at Medium
    When I clear Loading in Options
    Then position <slot> shows <symbol> again without a spinner
    And its square and symbol keep their original dimensions

    Examples:
      | slot | symbol |
      | 1 | Search |
      | 2 | Info |
      | 3 | Close |
      | 4 | Search |
      | 5 | Search |
      | 6 | ArrowLeft |
