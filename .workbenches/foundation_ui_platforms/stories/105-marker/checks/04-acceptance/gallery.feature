Feature: Marker in the component gallery

  Scenario: Open Marker
    Given I have the component gallery open
    When I open Marker
    Then Plain status update, Earlier messages and Unread messages demonstrate plain, centered and bordered rows
    And alignment shows leading text, a centered encryption notice, Retry with failure text, trailing Delivered and centered Today

  Scenario: Read the four states
    Given Status is visible
    When I read the four states
    Then Online, Alice is typing…, Unread notifications and Message could not be delivered have distinct status treatments

  Scenario: Compare With icon
    Given the icon examples are visible
    When I compare With icon
    Then Conversation details updated and Pinned for your team have icons and No icon is required has none

  Scenario: Compare loading indicators
    Given Loading styles is visible
    And Reduce Motion is off
    When I compare loading indicators
    Then “shadcn/ui · Loading messages…” has a spinner and “ChatGPT · Thinking” has a moving highlight
    And an Info symbol precedes 正在探索 4 个文件… during motion
    And “Custom color, width, and direction” precedes “Reusable shimmer without a Marker”

  Scenario: Compare sweeps
    Given Shimmer settings is visible
    And Reduce Motion is off
    When I compare sweeps
    Then the faster example completes sooner and the wider example has a broader band
    And the reverse example moves right to left and the primary example uses the primary color

  Scenario: Continue observing playback
    Given the one-time highlight has completed
    And Reduce Motion is off
    When I continue observing playback
    Then the one-time and disabled rows stay still while the repeating example moves

  Scenario: Read Separator and Border
    Given the boundaries are visible
    When I read Separator and Border
    Then Pinned messages sits between two lines
    And 3 unread messages and New replies since your last visit keep their bottom boundaries

  Scenario: Read Links and buttons
    Given the final examples are visible
    When I read Links and buttons
    Then the documentation link targets https://gpui-kit.com/ and Open draft belongs to A saved draft is ready
    And Pinned message retains its distinct surface

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | A compact row for conversation status, notifications, and separators. |
      | Variants | Choose a plain row, a centered separator, or a bordered boundary. |
      | Alignment | Center a system notice or trail a delivery state; Separator centers by default. |
      | Status | Compose icons, spinners, and labels without a fixed status model. |
      | With icon | Icons can communicate sender activity, notices, and saved items. |
      | Loading styles | Choose a spinner or a sweeping, ChatGPT-style text shimmer. |
      | Shimmer settings | Customize timing, highlight width, direction, and playback independently. |
      | Separator | Place a conversation boundary between two semantic lines. |
      | Border | Use a bottom edge for an unread or section boundary. |
      | Links and buttons | Keep external destinations and in-app commands semantically distinct. |
      | Custom style | Caller refinements can replace spacing, color, and surface. |

  Scenario: Compare Alignment with Status
    Given the two failure examples are visible
    When I compare Alignment with Status
    Then Alignment offers Retry beside the failed send and Status shows red Info without Retry

  Scenario: Inspect the final visible loading example
    Given the loading treatments are visible
    When I inspect the final visible loading example
    Then the label reads Custom color, width, and direction

  Scenario: Read the shimmer examples in order
    Given Shimmer settings is visible
    When I read the examples from top to bottom
    Then the rows appear in this order
      | Position | Label |
      | 1 | Faster highlight sweep |
      | 2 | Wider highlight band |
      | 3 | Right-to-left sweep |
      | 4 | Semantic primary highlight |
      | 5 | Play the highlight once |
      | 6 | Loading is disabled |

  Scenario: Read the loading text with reduced motion
    Given Reduce Motion is on
    When I open Marker
    Then “ChatGPT · Thinking” stays readable without a moving highlight
