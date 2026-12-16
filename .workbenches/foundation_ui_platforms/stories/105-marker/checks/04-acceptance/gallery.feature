Feature: Marker in the component gallery

  Background:
    Given I use the English gallery in each of Local and signed Server modes

  Scenario: Open Marker
    Given I have the component gallery open
    When I open Marker
    Then Plain status update, Earlier messages and Unread messages demonstrate plain, centered and bordered rows
    And Alignment shows leading text, a centered encryption notice and Retry beside the failure
    And Delivered and Today trail with only a preceding line for Today
    And the centered long answer wraps between encryption and failed send

  Scenario: Read the four states
    Given Status is visible
    When I read the four states
    Then Online uses success CircleCheck and Alice is typing… uses an extra-small Spinner
    And Unread notifications uses Bell and Message could not be delivered uses danger Info
    And Default Light uses these colors for the label and its icon
      | Label | Color |
      | Online | #22c55e |
      | Alice is typing… | #737373 |
      | Unread notifications | #737373 |
      | Message could not be delivered | #ef4444 |
    And the four row centers are 33 pixels apart at the reference size

  Scenario: Compare With icon
    Given the icon examples are visible
    When I compare With icon
    Then Conversation details updated and Pinned for your team use Info and Star respectively and No icon is required has none

  Scenario: Compare loading indicators
    Given Loading styles is visible
    And Reduce Motion is off
    When I compare loading indicators
    Then “shadcn/ui · Loading messages…” has a spinner and “ChatGPT · Thinking” has a moving highlight
    And an Info symbol precedes 正在探索 4 个文件… during motion
    And the custom primary sweep runs in reverse for 3 seconds with half-width 45%
    And “Custom color, width, and direction” precedes “Reusable shimmer without a Marker”

  Scenario: Compare sweeps
    Given Shimmer settings is visible
    And Reduce Motion is off
    When I compare sweeps
    Then the faster sweep takes 900 milliseconds and the wider half-width spans 55% instead of 30%
    And the reverse example moves right to left and the primary example uses the primary color

  Scenario: Continue observing playback
    Given the one-time highlight has completed
    And Reduce Motion is off
    When I continue observing playback
    Then the one-time and disabled rows stay still while the repeating example moves

  Scenario: Read Separator and Border
    Given the boundaries are visible
    When I read Separator and Border
    Then Today sits between equal lines and Star precedes Pinned messages between primary lines at 35% opacity
    And 3 unread messages has a default bottom edge only
    And New replies since your last visit has only a bottom edge at 40% primary opacity

  Scenario: Read Links and buttons
    Given the final examples are visible
    When I read Links and buttons
    Then the documentation link targets https://gpui-kit.com/ and Open draft belongs to A saved draft is ready
    And an information circle precedes the underlined link
    And an outline star precedes “A saved draft is ready” on the next row

  Scenario: Retry a failed send
    Given Alignment shows “The message could not be sent.” beside Retry
    When I choose Retry
    Then the failed send stays visible without opening an external address

  Scenario: Choose Open draft
    Given “A saved draft is ready” appears beside Open draft
    When I choose Open draft
    Then the draft row stays visible without opening an external address

  Scenario: Read the last strip
    Given Custom style follows Links and buttons
    When I inspect the accent strip
    Then an outline star precedes “Pinned message” at the left
    And the rounded strip has no divider lines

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

  Scenario: Inspect the loading crop and continue below it
    Given the loading treatments are visible
    When I compare the light capture with the full section
    Then the fourth row reads Custom color, width, and direction
    And Reusable shimmer without a Marker follows it outside the capture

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
