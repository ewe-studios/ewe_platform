Feature: Command in the component gallery

  Scenario: Open Command
    Given I have the component gallery open
    When I open Command
    Then Inline, Dialog, Quick actions, Scrollable, Variable-height rows and Search panel appear in order
    And Last confirmed is absent until the first confirmation

  Scenario: Read Suggestions
    Given Inline is open
    When I read Suggestions
    Then Calendar, Search Emoji and Calculator appear in order with their icons
    And the Settings group lists Profile, Billing and Settings in order

  Scenario: Search for smile
    Given Inline has focus
    When I search for smile
    Then Search Emoji remains available through its alternate name

  Scenario: Confirm the alternate name
    Given Inline highlights Search Emoji for smile
    When I press Enter
    Then Last confirmed reads section 0, row 1

  Scenario: Choose Open Menu
    Given the dialog is closed
    When I choose Open Menu
    Then the Commands dialog focuses its search field and reports the match count
    And Up and Down mean Navigate, Enter means Select and Escape means Close

  Scenario: Search for Calculator
    Given the dialog is open
    When I search for Calculator
    Then only Calculator matches and the counter reads “1 matches”

  Scenario: Press Enter
    Given the enabled Calendar command is highlighted
    When I press Enter
    Then the dialog closes and Last confirmed reads section 0, row 0

  Scenario: Dismiss the next dialog with Escape
    Given a result is already confirmed
    When I dismiss the next dialog with Escape
    Then the previous confirmation stays unchanged

  Scenario: Press Down
    Given Quick actions has focus and Last confirmed reads section 0, row 0
    When I press Down
    Then the current action changes from New File to Duplicate without a search field
    And Last confirmed still reads section 0, row 0

  Scenario: Replace the earlier confirmation
    Given Duplicate has focus in Quick actions
    When I press Enter
    Then one Last confirmed section follows Search panel
    And it reads "section 0, row 1"

  Scenario: Move down past the visible commands
    Given the first scrollable command is visible
    When I move down past the visible commands
    Then after twelve Down presses Globe stays highlighted in view while the surrounding page stays in place

  Scenario: Read both custom rows
    Given the variable rows are visible
    When I read both custom rows
    Then Compact custom row occupies less height than Expanded custom row
    And the expanded row shows “Its extra detail gives this row a different height.”

  Scenario: Search for tesla
    Given Search Stocks is open
    When I search for tesla
    Then the result shows TSLA.US, Tesla, Inc. and 251.44 together

  Scenario: Search for hk
    Given the stock panel is open
    When I search for hk
    Then 700.HK shows Tencent Holdings Ltd. at 412.60
    And 9988.HK shows Alibaba Group Holding Ltd. at 82.15
    And 3690.HK shows Meituan at 128.90

  Scenario: Search for a nonexistent symbol
    Given the stock panel is open
    When I search for a nonexistent symbol
    Then a Search icon appears above “No stock found.” without any stock rows
    And the palette keeps its 320 pixel height and Enter confirms nothing

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A searchable list of commands and quick actions. |
      | Inline | A palette rendered in place, with groups, icons and shortcuts. |
      | Dialog | A dialog palette with its search field focused, a live match count and key hints. |
      | Quick actions | A no-search palette focused on arrow-key navigation. |
      | Scrollable | More commands than fit, capped at 220px. |
      | Variable-height rows | Each custom row keeps its own intrinsic height while the list remains virtualized. |
      | Search panel | A palette used as a search panel whose custom filter checks symbols before company names — try "a", "hk" or "tesla". |
      | Last confirmed | The value reported by the last on_confirm callback. |

  Scenario: Press Enter on Calculator
    Given the dialog search shows only the disabled Calculator
    When I press Enter on Calculator
    Then the dialog stays open and Last confirmed keeps its prior value

  Scenario: Read the command groups
    Given Inline is visible
    When I read the command groups
    Then Search Emoji is checked and Calculator is disabled
    And Settings lists Profile, Billing and Settings in that order

  Scenario: Read its three actions
    Given Quick actions is visible
    When I read its three actions
    Then New File, Duplicate and Move to Trash appear in order
    And Enter on New File reports section 0, row 0

  Scenario: Read the four groups
    Given Scrollable is visible
    When I read the four groups
    Then Navigation precedes Actions, Account and Tools
    And Navigation contains Home, Inbox, Documents and Folders
    And Actions contains New File, Copy and Delete
    And Account contains Profile, Notifications and Help & Support
    And Tools contains Palette, Terminal and Globe

  Scenario: Read Popular
    Given Search Stocks has no query
    When I read Popular
    Then the field reads “Search stocks...”
    And AAPL.US, NVDA.US, TSLA.US, MSFT.US and AMZN.US appear in order

  Scenario: Confirm TSLA.US
    Given the stock search has one Tesla result
    When I confirm TSLA.US
    Then the dialog closes and Last confirmed reads TSLA.US
    And reopening Search Stocks restores the empty field and five Popular quotes

  Scenario: Read the five Popular rows
    Given the search panel has no query
    When I read the five Popular rows
    Then each price and signed change belongs to its company
      | Symbol | Company | Price | Change |
      | AAPL.US | Apple Inc. | 228.52 | +1.24% |
      | NVDA.US | NVIDIA Corporation | 134.81 | -0.62% |
      | TSLA.US | Tesla, Inc. | 251.44 | +3.18% |
      | MSFT.US | Microsoft Corporation | 428.02 | +0.41% |
      | AMZN.US | Amazon.com, Inc. | 186.33 | -1.07% |

  Scenario: Read its empty query
    Given the general command dialog opens
    When I read its empty query
    Then the placeholder reads Type a command or search... and the counter reads “6 matches”

  Scenario: Search for 600519.SH
    Given Search Stocks is open with an empty field
    When I search for "600519.sh" and the results arrive
    Then I see only these quotes in order without a Popular heading
      | Symbol | Company | Price | Change |
      | 600519.SH | Kweichow Moutai Co., Ltd. | 1482.00 | -0.34% |

  Scenario: Search for Kweichow Moutai by company
    Given Search Stocks is open with an empty field
    When I search for "kweichow moutai co., ltd." and the results arrive
    Then I see only these quotes in order without a Popular heading
      | Symbol | Company | Price | Change |
      | 600519.SH | Kweichow Moutai Co., Ltd. | 1482.00 | -0.34% |

  Scenario: Search for 000858.SZ
    Given Search Stocks is open with an empty field
    When I search for "000858.sz" and the results arrive
    Then I see only these quotes in order without a Popular heading
      | Symbol | Company | Price | Change |
      | 000858.SZ | Wuliangye Yibin Co., Ltd. | 142.77 | +0.19% |

  Scenario: Search for Wuliangye Yibin by company
    Given Search Stocks is open with an empty field
    When I search for "wuliangye yibin co., ltd." and the results arrive
    Then I see only these quotes in order without a Popular heading
      | Symbol | Company | Price | Change |
      | 000858.SZ | Wuliangye Yibin Co., Ltd. | 142.77 | +0.19% |

  Scenario: Search for the shared company suffix
    Given Search Stocks is open with an empty field
    When I search for "co., ltd." and the results arrive
    Then I see only these quotes in order without a Popular heading
      | Symbol | Company | Price | Change |
      | 600519.SH | Kweichow Moutai Co., Ltd. | 1482.00 | -0.34% |
      | 000858.SZ | Wuliangye Yibin Co., Ltd. | 142.77 | +0.19% |
