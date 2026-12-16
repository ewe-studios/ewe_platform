Feature: Attachment in the component gallery

  Scenario: Open Attachment
    Given I have the component gallery open
    When I open Attachment
    Then Composer shows media previews and files side by side
    And Q3 statement.pdf shows PDF and 1.2 MB
    And the long spreadsheet name stays inside its card and exposes the size error

  Scenario: Retry photo.png
    Given the failed photo reports a network error
    When I retry photo.png
    Then “Retrying photo.png…” appears and the failed image still offers retry

  Scenario: Retry Q3 statement.pdf
    Given the failed statement shows Upload failed
    When I retry Q3 statement.pdf
    Then “Retrying Q3 statement.pdf…” appears and the failed document still offers retry

  Scenario: Inspect its error
    Given the image exceeds 20 MB
    When I inspect its error
    Then the guidance says to remove it to send and offers no retry for the size limit

  Scenario: Read Lifecycle
    Given Composer is visible
    When I read Lifecycle
    Then meeting-notes.pdf is ready to upload and design-assets.zip is uploading
    And transcript.pdf shows Processing document and published-report.pdf shows Uploaded with 1.8 MB
    And the four centered wrappers have 12-pixel gaps at the reference scale

  Scenario: Choose Open
    Given the preview card shows sdk-preview.svg and 1280 × 720
    When I choose Open
    Then the only feedback reads Opened sdk-preview.svg

  Scenario: Read Sizes
    Given the preview is visible
    When I read Sizes
    Then large.pdf shows 3.1 MB, medium.pdf shows 2.4 MB, small.csv shows 840 KB and xsmall.txt shows 4 KB
    And cards, icons and text shrink together from Large to XSmall

  Scenario: Scroll to Custom style
    Given Sizes is visible
    When I scroll to Custom style
    Then the file symbol and custom-theme.json use the primary color
    And “JSON · 16 KB” appears below the filename
    And the media preview retains its image below the full-width chip

  Scenario: Read the complete scrolling row
    Given Composer is visible
    When I read the complete scrolling row
    Then four image tiles precede four file chips with these states
      | Position | Item | State |
      | 1 | Image | Complete |
      | 2 | Image | 62% |
      | 3 | Image | Network error with retry |
      | 4 | Image | Over 20 MB without retry |
      | 5 | Q3 statement.pdf | PDF · 1.2 MB |
      | 6 | Q3 statement.pdf | Uploading at 62% |
      | 7 | Q3 statement.pdf | Upload failed with retry |
      | 8 | accessibility-review-and-keyboard-navigation-findings.xlsx | Exceeds 20 MB limit without retry |

  Scenario: Hover over the third image
    Given the third image is visible
    When I hover over the third image
    Then a retry arrow accompanies “Network error · Click to retry” and a separate close cross appears

  Scenario: Hover over the fourth image
    Given the fourth image is visible
    When I hover over the fourth image
    Then “Image exceeds 20 MB limit · Remove to send” appears without a retry arrow

  Scenario: Hover over the spreadsheet
    Given the spreadsheet is visible
    When I hover over the spreadsheet
    Then “Max file size is 20 MB · Remove to send” appears without a retry arrow

  Scenario: Click Remove on that image
    Given the completed image shows a close cross
    When I click Remove on that image
    Then all eight samples remain in order and no retry notification appears

  Scenario: Compare progress indicators
    Given the four lifecycle samples are visible
    When I compare progress indicators
    Then the archive and transcript show spinners without percentages, transcript.pdf shimmers and published-report.pdf has a circled check

  Scenario: Read the preview metadata
    Given Preview card is visible
    When I read the preview metadata
    Then the image sits above sdk-preview.svg and “SVG · 1280 × 720”
    And only Open sits over the upper trailing corner

  Scenario: Click the preview outside Open
    Given Preview card is visible
    When I click the preview outside Open
    Then only “Opening sdk-preview.svg…” appears

  Scenario: Inspect the custom media overlay
    Given Custom style is visible
    When I inspect the custom media overlay
    Then a play symbol sits over the image below the custom file example

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Composer | Image tiles and file chips in a scrolling row, with the built-in remove, retry, progress and tooltip controls. Hover a card for its remove control. |
      | Lifecycle | The states the composer row does not show: pending, an upload without a known percentage, processing with a custom shimmer, and a completed file. |
      | Preview card | A vertical card puts the preview above the metadata; actions sit over its upper trailing corner and stay clickable above the whole-card click. |
      | Sizes | One geometry scale per named size: card, media box and type move together. |
      | Custom style | Every public part takes style refinements, and an overlay is painted above the preview and any status scrim. |

  Scenario: Hover over the failed Q3 statement.pdf
    Given the failed document is visible
    When I hover over the failed Q3 statement.pdf
    Then the tooltip reads Network error · Click to retry

  Scenario: Read the metadata beneath each filename
    Given the four sizes are visible
    When I read the metadata beneath each filename
    Then the text reads as follows
      | File | Metadata |
      | large.pdf | Large · PDF · 3.1 MB |
      | medium.pdf | Medium · PDF · 2.4 MB |
      | small.csv | Small · CSV · 840 KB |
      | xsmall.txt | XSmall · TXT · 4 KB |

  Scenario: Read the Attachment page description
    Given the gallery example is open in English
    When I read the description below Attachment
    Then it reads “Composable file and media attachments with lifecycle states and actions.”

  Scenario Outline: Reveal Remove on the <card>
    Given the <card> is visible with Remove hidden
    When I hover over the <card>
    Then a centered close cross appears in the upper trailing Remove button

    Examples:
      | card |
      | completed Composer image |
      | uploading Composer image |
      | failed Composer image |
      | oversized Composer image |
      | completed statement |
      | uploading statement |
      | failed statement |
      | oversized spreadsheet |
      | meeting-notes.pdf |
      | design-assets.zip |
      | large.pdf |
      | medium.pdf |
      | small.csv |
      | xsmall.txt |

  Scenario Outline: Leave the <card>
    Given the pointer rests on the <card>
    And its Remove button shows a centered close cross
    When I move the pointer to the page title
    Then the Remove button and its cross disappear

    Examples:
      | card |
      | completed Composer image |
      | uploading Composer image |
      | failed Composer image |
      | oversized Composer image |
      | completed statement |
      | uploading statement |
      | failed statement |
      | oversized spreadsheet |
      | meeting-notes.pdf |
      | design-assets.zip |
      | large.pdf |
      | medium.pdf |
      | small.csv |
      | xsmall.txt |

  Scenario Outline: Inspect the <card> without removal
    Given the <card> is visible with Remove hidden
    When I hover over the <card>
    Then no Remove button or close cross appears

    Examples:
      | card |
      | transcript.pdf |
      | published-report.pdf |
      | sdk-preview.svg |
      | custom-theme.json |
      | custom play tile |

  Scenario: Compare the upload rings
    Given Composer shows two uploads at 62 percent
    When I compare their media
    Then each upload has a centered 20-pixel ring at 62 percent
    And only the uploading file has a bottom progress bar
    And no other Composer card has a ring
