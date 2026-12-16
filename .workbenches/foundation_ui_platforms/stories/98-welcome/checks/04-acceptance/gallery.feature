Feature: Welcome in the component gallery

  Scenario: Open Introduction
    Given I have the component gallery open
    When I open Introduction
    Then the centered Kit logo and title precede language choices, badges, description and documentation link
    And the introductory example precedes Features
    And the article needs no second open action, reset or zoom control

  Scenario: Scroll to Framework Architecture
    Given Introduction shows Features
    When I scroll to Framework Architecture
    Then the three columns name gpui-component, gpui-base and gpui-shell in order
    And they describe styled components, unstyled behavior and a JavaScript runtime hosted by Rust
    And the table has these rows
      | gpui-component | gpui-base | gpui-shell |
      | Complete, styled components | Unstyled behavior and infrastructure | JavaScript runtime hosted by Rust |
      | Productive defaults with theming | Full control over structure and visual design | Capabilities granted one at a time |
      | Best for building applications | Best for building design systems | Best for plugins and scripted applications |
    And the diagram connects the application to its presentation layers above the base and core
    And the diagram has a pale gray background and the quotation has a two-pixel gray left rule
    And the next comparison pairs desktop and web concepts

  Scenario: Select part of the paragraph
    Given a paragraph is visible
    When I select from “a comprehensive” through “editing capabilities” in the first paragraph
    Then only the chosen text is highlighted and it stays readable across line breaks

  Scenario: Scroll back to the start
    Given the architecture diagram is visible
    When I scroll back to the start
    Then the original logo and links return and Introduction remains selected

  Scenario: Inspect the language and badge destinations
    Given the first paragraph is visible
    When I inspect the language and badge destinations
    Then the links have these labels and destinations in order
      | Link | Destination |
      | English | ./README.md |
      | 简体中文 | ./README.zh-CN.md |
      | Build Status | https://github.com/longbridge/gpui-kit/actions/workflows/ci.yml |
      | Docs | https://docs.rs/gpui-kit/ |
      | Crates.io | https://crates.io/crates/gpui-kit |
      | Documentation | https://gpui-kit.com |

  Scenario: Read the dependency tree
    Given the documentation link is visible
    When I read the dependency tree
    Then gpui-kit sits above gpui-base and gpui-component in that order
    And the three dependency rows share one pale gray background with legible branch lines
    And the note explains that extension hosts add gpui-shell separately

  Scenario: Read the ecosystem comparison
    Given Framework Architecture is visible
    When I read the ecosystem comparison
    Then GPUI corresponds to HTML + Tailwind CSS, gpui-base to Base UI and gpui-component to shadcn's styled component layer

  Scenario: Scroll the selected heading into the middle
    Given I selected “Desktop Gallery (Story)” near the bottom
    When I scroll the selected heading into the middle
    Then only Desktop Gallery (Story) remains selected

  Scenario: Return to Introduction
    Given I return to the gallery after visiting Introduction
    When I return to Introduction
    Then one Introduction article appears without a zoom control

  Scenario: Read Features in order
    Given Introduction is open
    When I scroll through Features
    Then each label has its exact Kit description
    And the entries appear in this order
      | Position | Label |
      | 1 | 75+ Components and Primitives |
      | 2 | Production Ready |
      | 3 | WebAssembly |
      | 4 | Accessibility |
      | 5 | UI Integration Testing |
      | 6 | Native Feel |
      | 7 | 120 FPS |
      | 8 | Data Tables |
      | 9 | Virtual Lists |
      | 10 | Code Editor |
      | 11 | Dock Layout |
      | 12 | Rich Content |
      | 13 | Design Freedom |
      | 14 | JavaScript Extensions |
      | 15 | Cross Platform |

  Scenario: Read the remaining sections in order
    Given Introduction is open
    When I scroll through the remaining sections
    Then the entries appear in this order
      | Position | Label |
      | 1 | Showcase |
      | 2 | Usage |
      | 3 | Skills for AI Coding Agents |
      | 4 | Development |
      | 5 | Compare to others |
      | 6 | Related project: Native Shell |
      | 7 | License |
    And Usage groups GPUI Fast, Basic Example and Icons in order
    And Skills for AI Coding Agents contains Claude Code plugin
    And Development groups Desktop Gallery (Story) and Examples in order

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Introduction | UI components for building fantastic desktop application by using GPUI. |
