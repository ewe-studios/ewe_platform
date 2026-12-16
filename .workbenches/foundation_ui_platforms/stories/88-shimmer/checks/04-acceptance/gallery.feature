Feature: Shimmer in the component gallery

  Background:
    Given I run each example in Local and signed Server modes in English

  Scenario: Open Shimmer
    Given I have the component gallery open
    And Reduce Motion is off
    When I open Shimmer
    Then Thinking… and Searching the current project… stay readable as a highlight crosses each label
    And the Color examples use automatic, primary and success highlights
    And in Default Light only Success highlight has a moving green band
    And Primary highlight has a dark neutral band and Automatic theme-aware highlight has a pale neutral band

  Scenario: Observe four seconds
    Given the three duration examples start together
    And Reduce Motion is off
    When I observe four seconds
    Then the quick sweep completes four cycles, the default completes two and the relaxed sweep completes one

  Scenario: Compare the bands
    Given the spread examples are aligned
    And Reduce Motion is off
    When I compare the bands
    Then 0.12 is narrower than 0.30 and 0.60 is widest
    And the fixed highlight extends 48 pixels on each side of its center as the label grows

  Scenario: Watch both labels
    Given the direction examples are visible
    And Reduce Motion is off
    When I watch both labels
    Then Forward travels left to right and Reverse travels right to left without moving the text

  Scenario: Choose Replay
    Given the single sweep has stopped
    And Reduce Motion is off
    When I choose Replay
    Then one sweep runs and stops again while repeating examples continue

  Scenario: Narrow the window
    Given the status examples are visible
    When I narrow the window
    Then the long message wraps without clipping or changing the heights of the compact and prominent labels
    And Generating an answer… and meeting-transcript.pdf retain their own effects and Extracting key discussion points stays legible

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Reusable, theme-aware text loading effects with composable timing and appearance. |
      | Default | A readable, theme-aware highlight crosses the existing text. |
      | Color | Highlight colors come from semantic theme roles. |
      | Duration | Each duration controls one complete sweep. |
      | Spread | Spread is a relative or absolute highlight half-width. |
      | Direction | Reverse changes movement without replacing text or layout. |
      | Play once | A stable explicit identity controls one-shot playback and replay. |
      | Reusable style | One ShimmerStyle can be shared by independent status labels. |
      | Typography and wrapping | Text inherits typography, color, and the surrounding layout. |
      | Marker | Marker applies the same reusable style to its text content. |
      | Attachment | An uploading or processing title can share its loading style. |

  Scenario: Compare the shared shimmer samples
    Given Reusable style is visible
    And Reduce Motion is off
    When I compare the shared shimmer samples
    Then Analyzing source files… and Preparing a response… share a primary sweep every three seconds
    And each half-width equals 42 percent of its label width

  Scenario: Distinguish the loading title from its description
    Given Reduce Motion is off
    And Marker and Attachment are visible
    When I observe one three-second sweep
    Then “Generating an answer…” shows the moving highlight at the left without a spinner
    And the centered tile highlights “meeting-transcript.pdf”
    And “Extracting key discussion points” stays still below the title

  Scenario: Choose Replay below the single label
    Given Play once has stopped
    And Reduce Motion is off
    When I choose Replay below the single label
    Then only that sample starts a new single sweep
    And the repeating labels keep their current phase

  Scenario: Read the labels in each group
    Given the Shimmer page is open in English
    When I read the labels in display order
    Then the examples show these labels
      | Group | Labels in order |
      | Default | Thinking…, Searching the current project… |
      | Color | Automatic theme-aware highlight, Primary highlight, Success highlight |
      | Duration | Quick sweep · 1 second, Default sweep · 2 seconds, Relaxed sweep · 4 seconds |
      | Spread | Narrow highlight · 0.12, Default highlight · 0.30, Wide highlight · 0.60, Fixed highlight · 48px |
      | Direction | Forward · left to right, Reverse · right to left |
      | Play once | A single sweep completes and then stops, Replay |
      | Reusable style | Analyzing source files…, Preparing a response… |
      | Typography and wrapping | Compact supporting status, Prominent status, Long loading messages remain readable as the surrounding region becomes narrower. |
      | Marker | Generating an answer… |
      | Attachment | meeting-transcript.pdf, Extracting key discussion points |
    And no extra row, icon or action appears

  Scenario: Inspect Typography and wrapping
    Given the width forces the long message to wrap
    When I read Typography and wrapping
    Then Compact supporting status uses smaller muted text and Prominent status uses larger semibold text
    And the message reads “Long loading messages remain readable as the surrounding region becomes narrower.”

  Scenario: Read the loading text with reduced motion
    Given Reduce Motion is on
    And the Shimmer page is open
    When I choose Replay
    Then Thinking… and Searching the current project… stay readable without a moving highlight
    And all labels stay still and keep their text
