Feature: List in the component gallery

  Scenario: Open List
    Given I have the component gallery open
    When I open List
    Then the heading reads List above “A list displays a series of items.”
    And Go To and Options sit together above the bordered list on the right
    And the search icon and Search field sit above the first section inside the border
    And each industry heading has a folder, an industry name and its section number
    And each footer counts that section alone
    And no company starts selected and the empty search field reads Search...
    And company names align left and prices and percentages align in two separate columns on the right

  Scenario: Read the Staffing and Recruiting section
    Given the five reference companies appear in the four visible industries
    When I read the Staffing and Recruiting section
    Then Feeney and Hartmann Group shows 951.77 and a red -11.12%
    And Veum Group follows with 66.80 and a green 31.78%
    And the footer reads “Total 2 items in section.”

  Scenario: Read its row
    Given a company has no change and a price of 40
    When I read its row
    Then the price reads 40.00
    And the change reads 0.00% in the normal text color

  Scenario: Open Go To
    Given List has just opened
    When I open Go To
    Then the menu contains Top, Selected, “Section 5, Row 1” and Bottom in that order

  Scenario: Open Options
    Given List has just opened
    When I open Options
    Then Selectable and Searchable are checked
    And Loading, Lazy Load and Draggable are unchecked

  Scenario: Choose Top
    Given the first company is outside the visible area
    When I choose Top
    Then the first company appears at the top
    And the selected company and search text do not change

  Scenario: Choose Selected
    Given I search for Studio and select Studio 2 before going to Bottom
    When I choose Selected
    Then Studio 2 returns as the only selected company with 40.00 and 0.00%
    And the query and selection stay unchanged

  Scenario: Choose Selected without a selection
    Given no company is selected and Harbor Labs is centered
    When I choose Selected without a selection
    Then the same rows stay in view and no row becomes selected

  Scenario: Choose Bottom
    Given the jump example has 24 additional Fine Art companies after Littel and Harris Group
    When I choose Bottom
    Then Gallery 24 appears in Fine Art with 40.00 and 0.00%
    And the final section total is 25

  Scenario: Search for “  vEuM  ”
    Given the five company example is open
    When I search for “  vEuM  ”
    Then only Veum Group appears in Staffing and Recruiting with 66.80 and 31.78%
    And the group total is one and Veum Group is selected

  Scenario: Search for zzzz
    Given Veum Group is selected
    When I search for zzzz
    Then the empty result replaces every heading, row and total
    And no company remains selected

  Scenario: Press Down
    Given Veum Group is selected
    When I press Down
    Then selection moves to Brekke and Witting Group across the empty groups
    And the displayed numbers still belong to that company

  Scenario: Press Up
    Given the first row is selected
    When I press Up
    Then selection wraps to the last visible company

  Scenario: Press Down at the end
    Given the last row is selected
    When I press Down at the end
    Then selection wraps to the first visible company

  Scenario: Press Escape
    Given Veum Group is selected
    When I press Escape
    Then the selection clears and all five rows keep their values

  Scenario: Click the Fine Art company
    Given Veum Group is selected and Selectable is off
    When I click the Fine Art company
    Then Veum Group stays selected and no company opens

  Scenario: Press Down with selection disabled
    Given Selectable is off
    When I press Down with selection disabled
    Then the selection does not move

  Scenario: Turn Searchable off
    Given Searchable is on with an empty query
    When I turn Searchable off
    Then the search field disappears and the same grouped rows remain

  Scenario: Turn Searchable on
    Given Searchable is off
    When I turn Searchable on
    Then the search field returns above the rows

  Scenario: Turn Loading on
    Given the five reference companies are visible with search enabled
    When I turn Loading on
    Then three disabled placeholders each show two bars instead of company rows
    And the search field stays visible

  Scenario: Turn Loading off
    Given Loading is on
    When I turn Loading off
    Then the same five companies return in the four original groups with their original totals

  Scenario: Scroll near the end
    Given Lazy Load is on and all 200 new companies qualify for visible sections and the first refresh has finished
    When I scroll near the end
    Then the list grows by exactly 200 records
    And each previous record remains once with its earlier values

  Scenario: Scroll to the next batch
    Given Lazy Load is on with Group in Search and the next batch has one matching company in Fine Art
    When I scroll to the next batch
    Then only that match joins the four matching companies
    And the Fine Art count increases from one to two
    And the other section totals stay unchanged

  Scenario: Reach the end of the list
    Given Lazy Load is off
    When I reach the end of the list
    Then no new records appear

  Scenario: Drag Veum Group above the center of the first company
    Given Draggable is on
    When I drag Veum Group above the center of the first company
    Then the dragged name reads Veum Group and one blue line marks the gap above the first row

  Scenario: Start another drag
    Given Draggable is on and a drag was released outside the list
    When I start another drag
    Then the previous insertion line disappears
    And the abandoned drag leaves the company order unchanged

  Scenario: Drop Veum Group before Feeney and Hartmann Group
    Given Draggable is on
    When I drop Veum Group before Feeney and Hartmann Group
    Then Veum Group appears first with 66.80 and 31.78%
    And the second row shows Feeney and Hartmann Group with 951.77 and -11.12%
    And the section total stays two

  Scenario: Read the next five industry groups below Fine Art
    Given the complete reference company list is open
    When I read the next five industry groups below Fine Art
    Then each company shows these values in order
      | Section | Industry | Company | Price | Change |
      | 7 | Printing | Ortiz Inc | 325.11 | -66.98% |
      | 7 | Printing | Hand and Rippin LLC | 724.78 | -94.14% |
      | 7 | Printing | Stiedemann LLC | 548.54 | -71.94% |
      | 8 | Education Management | Marks and Morar Inc | 696.07 | 11.70% |
      | 8 | Education Management | Considine and Gleason and Sons | 361.33 | -13.51% |
      | 9 | Higher Education | Ryan and Mante and Sons | 309.06 | -20.46% |
      | 10 | Writing and Editing | McDermott and Hessel Inc | 452.60 | 15.42% |
      | 10 | Writing and Editing | Veum Group | 40.19 | 29.78% |
      | 10 | Writing and Editing | D'Amore and Gerlach and Sons | 855.77 | 17.33% |
      | 11 | Chemicals | Lockman LLC | 799.58 | 20.85% |

  Scenario: Compare the section footers
    Given the next five industries are visible
    When I compare the section footers
    Then Printing, Education Management, Higher Education and Writing and Editing show totals of 3, 2, 1 and 3
    And gains are green without a plus sign and losses are red with a minus sign

  Scenario: Search for Veum
    Given two companies share the name Veum Group
    When I search for Veum
    Then Staffing and Recruiting shows 66.80 and 31.78%
    And Writing and Editing shows 40.19 and 29.78%
    And both totals are one and the first match is selected

  Scenario: Click the row priced 40.19
    Given both Veum Group rows are visible
    When I click the row priced 40.19
    Then only the Writing and Editing company becomes selected
    And the list remains open without a new window

  Scenario: Choose the clear button
    Given the search contains Veum
    When I choose the clear button
    Then Search... returns and the original industries and counts return in order
    And the first available row becomes selected

  Scenario: Turn search back on
    Given Searchable is off after searching for Veum
    When I turn search back on
    Then Veum remains in the field and both matching companies retain their distinct values

  Scenario: Look at the empty result
    Given the query matches no company
    When I look at the empty result
    Then a centered inbox icon appears alone without text, group headings, totals or selected rows

  Scenario: Choose Bottom with the filter applied
    Given the query hides every row of the final section
    When I choose Bottom with the filter applied
    Then the filtered rows and scroll position stay unchanged

  Scenario: Right-click Feeney and Hartmann Group
    Given Veum Group is selected
    When I right-click Feeney and Hartmann Group
    Then only Veum Group retains the selection highlight
    And Feeney and Hartmann Group has no separate selection mark

  Scenario: Click outside the list
    Given I have right-clicked Feeney and Hartmann Group with Veum Group selected
    When I click outside the list
    Then Veum Group remains the only selected company

  Scenario: Press Down without a selection
    Given the search has results and nothing is selected
    When I press Down without a selection
    Then the first available row becomes selected

  Scenario: Press Up without a selection
    Given the search has results and nothing is selected
    When I press Up without a selection
    Then the last available row becomes selected

  Scenario: Press Enter
    Given Veum Group is highlighted
    When I press Enter
    Then Veum Group stays selected without opening a detail window or changing the filter

  Scenario: Press Command and Enter
    Given Veum Group is highlighted on a Mac
    When I press Command and Enter
    Then the same company stays selected and the gallery remains open

  Scenario: Press Control and Enter
    Given Veum Group is highlighted on Windows
    When I press Control and Enter
    Then the same company stays selected and the gallery remains open

  Scenario: Enable Selectable
    Given Selectable is off
    When I enable Selectable
    Then the option gains a check and a subsequent row choice is available

  Scenario: Press Down during loading
    Given three loading placeholders are visible
    When I press Down during loading
    Then no placeholder takes the selection

  Scenario: Wait for the initial price update
    Given the original companies are visible before the first price update
    When I wait for the initial price update
    Then prices and changes refresh without changing company names or industries

  Scenario: Wait through a second refresh interval
    Given the first refresh is complete and the companies are idle
    When I leave the list idle for another second
    Then the displayed values stay unchanged

  Scenario: Search again for Group after moving a row
    Given I moved Veum Group ahead of Feeney and Hartmann Group
    When I search again for Group after moving a row
    Then the original industry grouping returns with Feeney and Hartmann Group before Veum Group

  Scenario: Scroll the empty results
    Given Lazy Load is on and the search has no results
    When I scroll the empty results
    Then the empty view remains without a loading row

  Scenario: Reach the final visible company again
    Given Lazy Load has 5900 companies including one hidden company before the final batch
    And the final batch brings the total to 6100
    When I reach the final visible company again
    Then Fine Art keeps 6099 visible companies without another loading row

  Scenario: Open the company list
    Given the example receives the interleaved records in the input table
    When I open List
    Then the visible sections and totals in order are
      | Section | Industry                | Count |
      | 1       | Staffing and Recruiting | 2     |
      | 4       | Commercial Real Estate  | 1     |
      | 5       | Program Development     | 1     |
      | 6       | Fine Art                | 1     |
    And each section shows exactly these rows in this order
      | Section | Company                  | Price  | Change  |
      | 1       | Feeney and Hartmann Group | 951.77 | -11.12% |
      | 1       | Veum Group                | 66.80  | 31.78%  |
      | 4       | Brekke and Witting Group  | 743.29 | -16.81% |
      | 5       | Rippin and Yost and Sons  | 240.26 | 30.28%  |
      | 6       | Littel and Harris Group   | 451.83 | -49.87% |
    And sections 0, 2 and 3 show no rows, headings or totals

  Scenario: Search across industries without regard to case
    Given the five reference companies are visible
    When I enter "gRoUp" in Search
    Then the exact results in order are
      | Section | Company                   | Price  | Change  |
      | 1       | Feeney and Hartmann Group | 951.77 | -11.12% |
      | 1       | Veum Group                | 66.80  | 31.78%  |
      | 4       | Brekke and Witting Group  | 743.29 | -16.81% |
      | 6       | Littel and Harris Group   | 451.83 | -49.87% |
    And the section totals are 2, 1 and 1
    And Program Development has no visible heading or footer

  Scenario: Clear a search with no matches
    Given the query "zzzz" leaves no visible rows or sections
    When I clear Search
    Then all five reference rows return once in their original sections and order
    And each company has its original price and change
    And the four section totals are 2, 1, 1 and 1

  Scenario: Refresh the current values
    Given the five reference companies are visible
    And the other four companies receive their current prices and changes again
    When a refresh changes Veum Group to 70.20 and -2.50%
    Then Veum Group stays second in Staffing and Recruiting with 70.20 and -2.50%
    And all four other rows keep their original values and positions
    And all four section totals stay the same

  Scenario: Move a company to a different section
    Given Draggable is on for the five reference companies
    When I drop Veum Group before Brekke and Witting Group
    Then Staffing and Recruiting contains only Feeney and Hartmann Group
    And Commercial Real Estate contains Veum Group followed by Brekke and Witting Group
    And the four section totals are 1, 2, 1 and 1
    And Veum Group still shows 66.80 and 31.78%
    And no company loses its own price or change

  Scenario: Center the exact named row
    Given Harbor Labs follows Rippin and Yost and Sons in Program Development
    And enough groups follow that section to permit centering
    And Veum Group is selected with Go To open
    When I choose “Section 5, Row 1”
    Then Harbor Labs is fully visible at the center of the list
    And Veum Group stays selected in Staffing and Recruiting

  Scenario: Jump to a row that does not exist
    Given Program Development has one row at section index 5
    And Go To is open with Veum Group selected
    When I choose “Section 5, Row 1”
    Then the viewport stays in place
    And Veum Group stays selected

  Scenario: Disable Searchable with Veum in the field
    Given both Veum Group matches are visible
    When I disable Searchable with Veum in the field
    Then the field disappears and only the matches priced 66.80 and 40.19 remain

  Scenario: Search for Fine Art
    Given the five reference companies are visible
    When I search for Fine Art
    Then no companies match the industry name

  Scenario: Search for 951.77
    Given the five reference companies are visible
    When I search for 951.77
    Then the price alone returns no company

  Scenario: Disable Loading after filtering
    Given Loading hides the Group results with Veum Group selected
    When I disable Loading after filtering
    Then Group remains in Search with four matches and Veum Group still selected

  Scenario: Drag Veum Group before the first row with dragging disabled
    Given Draggable is off
    When I drag Veum Group before the first row with dragging disabled
    Then no insertion line appears and Feeney and Hartmann Group stays first

  Scenario: Drag Brekke and Witting Group over the lower half of Feeney and Hartmann Group
    Given Draggable is on with the five reference companies
    When I drag Brekke and Witting Group over the lower half of Feeney and Hartmann Group
    Then a single blue line marks the gap before Veum Group

  Scenario: Move across the gap to the upper half of Veum Group
    Given Brekke and Witting Group is over the gap before Veum Group
    When I move across the gap to the upper half of Veum Group
    Then the same single line stays between the companies without a second line

  Scenario: Drop Feeney and Hartmann Group after Veum Group
    Given Draggable is on and the first section has two rows
    When I drop Feeney and Hartmann Group after Veum Group
    Then Veum Group now precedes Feeney and Hartmann Group and the section total stays two
    And Feeney and Hartmann Group shows the selection highlight in its new position

  Scenario: Drop Veum Group immediately after Feeney and Hartmann Group
    Given Draggable is on with both Staffing and Recruiting companies in their original order
    When I drop Veum Group immediately after Feeney and Hartmann Group
    Then neither position changes and the insertion line disappears

  Scenario: Drop Brekke and Witting Group after Littel and Harris Group
    Given Draggable is on with the five reference companies
    When I drop Brekke and Witting Group after Littel and Harris Group
    Then Commercial Real Estate loses its heading and footer
    And Fine Art ends with Littel and Harris Group at 451.83 followed by Brekke and Witting Group at 743.29
    And Fine Art counts two companies and the list still contains five
    And Brekke and Witting Group shows the selection highlight below Littel and Harris Group

  Scenario: Reach the loading threshold
    Given Lazy Load is on and all 200 new companies match in visible sections
    When I scroll until 150 entries remain below the visible area
    Then the current companies stay visible while more load
    And 200 additional companies appear after about one second

  Scenario: Stay outside the loading threshold
    Given Lazy Load is on and the list counts headings, rows and footers as entries
    When I scroll until 151 entries remain below the visible area
    Then the section totals stay unchanged after one second

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | List | A list displays a series of items. |

  Scenario: Inspect the opening data before the refresh
    Given the original Kit example opens without a filter
    When I inspect the opening data before the refresh
    Then the example starts with 100 generated companies before it hides sections 0, 2 and 3
