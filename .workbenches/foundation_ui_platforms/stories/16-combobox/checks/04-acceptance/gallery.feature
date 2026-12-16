Feature: Combobox in the component gallery

  Scenario: Open Combobox
    Given I have the component gallery open
    When I open Combobox
    Then Default prompts Select framework... and Multiple prompts Select frameworks...
    And Groups, Disabled items, Icons, Check icon, Footer and Custom trigger follow
    And Badges, Maximum selections, Pinned items, Rich items, Overflow, Count and Values complete the page

  Scenario: Open the framework list
    Given Default has no choice
    When I open the framework list
    Then Next.js, SvelteKit, Nuxt.js, Remix and Astro appear in order under Search…

  Scenario: Search for sVeLtE
    Given the framework list is open
    When I search for sVeLtE
    Then only SvelteKit remains

  Scenario: Press Enter
    Given SvelteKit is the only match
    When I press Enter
    Then the list closes and both the trigger and basic value identify SvelteKit

  Scenario: Add Remix
    Given the first choice in Multiple is Next.js
    When I add Remix
    Then Next.js and Remix remain selected together and Default stays independent

  Scenario: Open Groups
    Given Groups starts with Apples
    When I open Groups
    Then Fruits contains Apples, Bananas and Cherries
    And Vegetables contains Carrots, Broccoli and Spinach
    And Beverages contains Tea, Coffee and Juice in order

  Scenario: Choose Tea
    Given the grouped list is open
    When I choose Tea
    Then the trigger and grouped value both identify Tea

  Scenario: Choose unavailable Bananas
    Given Disabled items is open
    When I choose unavailable Bananas
    Then no selection changes and Broccoli also stays unavailable

  Scenario: Choose Healthcare
    Given Icons is open
    When I choose Healthcare
    Then the selected row and trigger use the same Healthcare icon

  Scenario: Reopen Check icon
    Given Check icon has a selection
    When I reopen Check icon
    Then only the selected item carries the custom mark

  Scenario: Read the university choices
    Given Footer is open
    When I read the university choices
    Then Harvard University, MIT, Stanford and Cambridge precede New university
    And the footer stays separate from the choices

  Scenario: Choose Select...
    Given Custom trigger is closed
    When I choose Select...
    Then the custom trigger opens the framework choices

  Scenario: Remove the first badge
    Given two badges are selected
    When I remove the first badge
    Then only the second stays selected and the badge value report agrees

  Scenario: Try to add a third
    Given two frameworks are selected under Maximum selections
    When I try to add a third
    Then only the original pair remains checked

  Scenario: Remove one choice at the limit
    Given the limit of two is reached
    When I remove one choice
    Then another unselected framework becomes available

  Scenario: Try to clear Next.js
    Given Pinned items is open
    When I try to clear Next.js
    Then Next.js and SvelteKit remain checked and unavailable

  Scenario: Inspect the featured option
    Given Rich items is open without a selection or a search query
    When I inspect the featured option
    Then Next.js appears first with a Featured badge and no check
    And the other four options have no Featured badge

  Scenario: Inspect the selected featured option
    Given I selected Next.js in Rich items
    When I reopen Rich items
    Then a muted check appears between Next.js and Featured

  Scenario: Read Overflow
    Given the selections exceed the visible badge limit
    When I read Overflow
    Then the visible badges retain their order and the additional count equals the number hidden

  Scenario: Remove one choice from Count
    Given Count has three choices
    When I remove one choice
    Then the summary now reports two and the Count value list contains the two remaining names

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | An autocomplete input paired with a searchable dropdown list. |
      | Default | Search and choose one option. |
      | Multiple | Select more than one option. |
      | Groups | Organize results into groups. |
      | Disabled items | Keep unavailable options visible. |
      | Icons | Show icons in options and the trigger. |
      | Check icon | Replace the default selection mark. |
      | Footer | Add an action below the option list. |
      | Custom trigger | Render custom trigger content. |
      | Badges | Show removable selected badges. |
      | Maximum selections | Limit how many items can be selected. |
      | Pinned items | Keep required items selected. |
      | Rich items | Render supporting content in option rows. |
      | Overflow | Collapse selections after a visible limit. |
      | Count | Summarize selections as a count. |
      | Values | Read selected values from each delegate. |

  Scenario: Read the initial group selection
    Given Groups has just opened
    When I read the initial group selection
    Then Apples is selected and only Broccoli and Coffee are unavailable

  Scenario: Try to choose Coffee
    Given Groups shows Apples
    When I try to choose Coffee
    Then Apples remains the only group selection

  Scenario: Choose Astro with the keyboard
    Given Default shows no selection
    When I choose Astro with the keyboard
    Then the list closes and the basic report reads Astro

  Scenario: Search for Northbridge College
    Given the university field shows Harvard University
    When I search for Northbridge College
    Then New university stays available below the empty results

  Scenario: Activate New university
    Given Northbridge College is the new university query
    When I activate New university
    Then Northbridge College joins the four universities and can be selected

  Scenario: Compare the badge summaries
    Given the example is unchanged
    When I compare the badge summaries
    Then Badges shows removable React and a plain +1 while Values lists React and Angular
    And Overflow shows React, Angular and +3 more without a remove control on the count
    And Overflow also contains Astro, SolidJS and Qwik
    And Values shows basic, grouped, multi_badges and multi_count in that order
    And Count reports six choices for React, Nextjs, Angular, VueJS, Django and Astro

  Scenario: Dismiss Default with Escape
    Given a search has narrowed Default to Remix
    When I dismiss Default with Escape
    Then the existing selection stays unchanged

  Scenario: Open Disabled items
    Given the standalone Disabled items control is closed
    When I open Disabled items
    Then Apples, Bananas, Cherries, Carrots and Broccoli appear in order with only Bananas and Broccoli unavailable
