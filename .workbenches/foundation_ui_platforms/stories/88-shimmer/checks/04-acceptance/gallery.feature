Feature: Shimmer in the component gallery

  Scenario: Open Shimmer
    Given I have the component gallery open
    When I open Shimmer
    Then Thinking… and Searching the current project… stay readable as a highlight crosses each label
    And the Color examples use automatic, primary and success highlights

  Scenario: Observe four seconds
    Given the three duration examples start together
    When I observe four seconds
    Then the quick sweep completes four cycles, the default completes two and the relaxed sweep completes one

  Scenario: Compare the bands
    Given the spread examples are aligned
    When I compare the bands
    Then 0.12 is narrower than 0.30 and 0.60 is widest
    And the fixed band stays 48 pixels wide as the label grows

  Scenario: Watch both labels
    Given the direction examples are visible
    When I watch both labels
    Then Forward travels left to right and Reverse travels right to left without moving the text

  Scenario: Choose Replay
    Given the single sweep has stopped
    When I choose Replay
    Then one sweep runs and stops again while repeating examples continue

  Scenario: Narrow the window
    Given the status examples are visible
    When I narrow the window
    Then the long message wraps without clipping or shifting the compact and prominent labels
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
    When I compare the shared shimmer samples
    Then Analyzing source files… and Preparing a response… share the same sweep treatment

  Scenario: Choose Replay beside Play once
    Given Play once has stopped
    When I choose Replay beside Play once
    Then only that sample starts a new single sweep
