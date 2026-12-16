Feature: Accordion in the component gallery

  Scenario: Open Accordion
    Given I have the component gallery open
    When I open Accordion
    Then Default shows Is it accessible?, Can it hold any content?, Is it animated? and Disabled item in order
    And only the accessibility answer starts expanded
    And Custom style shows Account Settings with New, Privacy & Security and Help & Support
    And the account description starts open independently
    And both groups measure 480 pixels across and share a center line
    And neither group shows a Reset button or a Notices row

  Scenario: Expand Can it hold any content?
    Given Multiple is off
    When I expand Can it hold any content?
    Then the first answer closes and Switch and Or a Checkbox appear
    And the account answer stays open

  Scenario: Activate Switch
    Given the second answer is open
    When I activate Switch
    Then the switch stays off and the answer stays open with its checkbox clear

  Scenario: Select Or a Checkbox
    Given the second answer is open
    When I select Or a Checkbox
    Then the checkbox stays clear and the switch stays off

  Scenario: Expand Is it animated?
    Given Multiple is enabled and the first answer is open
    When I expand Is it animated?
    Then the accessibility and animation answers are visible together

  Scenario: Close Is it animated? in multiple mode
    Given Multiple is enabled with accessibility, animation and Account Settings open
    When I close Is it animated?
    Then accessibility and Account Settings stay open

  Scenario: Activate Disabled item
    Given the animation answer is open
    When I activate Disabled item
    Then no answer opens for that item and the animation answer stays open

  Scenario: Expand Privacy & Security
    Given the account description is open
    When I expand Privacy & Security
    Then the privacy text replaces the account description without changing Default

  Scenario: Enable Disabled in Options
    Given the accordion has open answers
    When I enable Disabled in Options
    Then the headers become unavailable and the current answers stay visible
    And all trailing chevrons disappear

  Scenario: Activate Can it hold any content? while disabled
    Given Disabled is enabled with accessibility and Account Settings open
    When I activate Can it hold any content?
    Then neither group changes its open answers

  Scenario: Toggle Icons
    Given Icons is clear and Default has no leading icons
    When I toggle Icons
    Then Default shows Info for accessibility, Inbox for content and Moon for animation
    And Disabled item has no leading symbol or trailing chevron and Custom style keeps its three icons

  Scenario: Toggle Bordered
    Given Default is visible
    When I toggle Bordered
    Then only Default gains a border and both groups retain their open answers

  Scenario: Read Options
    Given the gallery has just opened
    When I read Options
    Then Multiple, Icons, Disabled and Bordered appear in order with all four clear

  Scenario: Activate Is it accessible? again
    Given the accessibility answer is open
    When I activate Is it accessible? again
    Then the answer folds away and its chevron returns to the closed position
    And Account Settings stays expanded

  Scenario: Press Enter on Is it accessible?
    Given the accessibility header has keyboard focus
    When I press Enter on Is it accessible?
    Then the first answer closes and the header reports collapsed

  Scenario: Press Space on Is it accessible?
    Given the first header is closed and focused
    When I press Space on Is it accessible?
    Then the answer opens and the header reports expanded

  Scenario: Press Tab after the animation header
    Given Is it animated? has focus and all Default answers are closed
    When I press Tab after the animation header
    Then focus skips Disabled item and reaches Account Settings

  Scenario: Read the custom header icons
    Given Custom style is visible
    When I read the custom header icons
    Then a gear precedes Account Settings and its green outlined New tag
    And an eye precedes Privacy & Security and a circled information mark precedes Help & Support
    And each icon sits in the center of a 32 pixel square eight pixels before its title

  Scenario: Open Help & Support
    Given Account Settings is open in single mode
    When I open Help & Support
    Then only “Browse the documentation, or get in touch with the support team.” appears in Custom style

  Scenario: Open Privacy & Security in multiple mode
    Given Multiple is enabled and Account Settings is open
    When I open Privacy & Security in multiple mode
    Then the account description remains above “Control who can see your profile and how your data is used.”

  Scenario: Try to open Help & Support
    Given Disabled is enabled
    When I try to open Help & Support
    Then neither group changes its open answers

  Scenario Outline: Set the sample size to <size>
    Given Size offers XSmall, Small, Medium and Large in order with Medium initially checked
    When I choose <size>
    Then the toolbar reads Size: <size> and only that size is checked
    And only Default changes size and both groups keep their open answers

    Examples:
      | size |
      | XSmall |
      | Small |
      | Medium |
      | Large |

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | The accordion uses collapse internally to make it collapsible. |
      | Default | Expand one item at a time by default. |

  Scenario: Disable Icons
    Given Default shows Info, Inbox and Moon
    When I disable Icons
    Then those three icons disappear and the three Custom style icons remain

  Scenario: Read Is it accessible?
    Given the accessibility answer is visible
    When I read Is it accessible?
    Then the full answer reads
      | Yes. Each item is a button with an aria-expanded state, so screen readers announce whether the section is open, and the whole group can be reached with the keyboard. |

  Scenario: Read Can it hold any content?
    Given the content answer is visible
    When I read Can it hold any content?
    Then the full answer above the two controls reads
      | An item takes any element as its content, not just text. The height animation measures whatever you put in it. |

  Scenario: Read Is it animated?
    Given the animation answer is visible
    When I read Is it animated?
    Then the full answer reads
      | Yes. Expanding and collapsing animates the height of the content, and the chevron rotates to follow. Items below move along with it. |

  Scenario: Read the account instructions
    Given the first custom answer is open
    When I read the account instructions
    Then the complete text reads
      | Manage your account preferences, security settings, and personal information. You can also configure two-factor authentication here. |
