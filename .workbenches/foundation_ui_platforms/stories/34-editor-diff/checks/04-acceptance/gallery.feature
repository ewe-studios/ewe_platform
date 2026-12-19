Feature: EditorDiff in the component gallery

  Background:
    Given I use Local or signed Server mode at a width of 640 or 1320 pixels

  Scenario: Open Editor Diff
    Given I have the component gallery open
    When I open Editor Diff
    Then Original · editor_preview.rs and Modified · editor_preview.rs appear above two equally wide panes
    And line numbers face the center and the Rust text uses matching syntax colors
    And unchanged rows align without red or green change markers

  Scenario: Compare line 10
    Given the first source lines are visible
    When I compare line 10
    Then the original progress value is 72 and the modified value is 84
    And a red minus and green plus identify those two rows

  Scenario: Compare line 38
    Given the two sources are aligned
    When I compare line 38
    Then the original says Everything is moving on schedule.
    And the replacement reads exactly
      | One milestone needs attention before the release can go ahead, and two reviews are still waiting on it. |

  Scenario: Compare lines 44 and 51
    Given both revisions are visible
    When I compare lines 44 and 51
    Then each original gap_3() becomes gap_4() on the right
    And the intervening rows retain their original numbers and text

  Scenario: Scroll Original down 200 pixels
    Given both panes are unfolded at the top with Find closed and at least 200 pixels of vertical travel
    When I scroll Original down 200 pixels
    Then Modified follows by the same distance and both headings stay fixed

  Scenario: Scroll Modified back to the top
    Given both panes are away from the start
    When I scroll Modified back to the top
    Then Original returns to the same first line and both revisions retain their values

  Scenario: Scroll the left pane vertically
    Given the right pane has a horizontal offset
    When I scroll the left pane vertically
    Then the right pane follows vertically and keeps its own horizontal position

  Scenario: Choose gutters on the left
    Given the line numbers face the center
    When I choose gutters on the left
    Then Original moves its numbers, signs and fold controls to the left
    And its vertical scrollbar moves to the right
    And Modified keeps its gutter on the left and line 10 stays aligned

  Scenario: Choose center-facing gutters
    Given both gutters are on the left
    When I choose center-facing gutters
    Then the left number column moves to the right of Original and the other stays left of Modified

  Scenario: Choose Icons before line numbers
    Given Facing center is checked and Icons before line numbers is clear
    When I choose Icons before line numbers
    Then Original shows source, minus and number in that order
    And Modified shows number, plus and source in that order

  Scenario: Type in Original
    Given line 10 is visible
    When I type in Original
    Then the original still shows 72 and the modified version still shows 84
    And neither source changes

  Scenario: Type in Modified
    Given line 10 is visible
    When I type in Modified
    Then the modified version still shows 84 and the original still shows 72
    And neither source changes

  Scenario: Read Options
    Given the comparison is open
    When I read Options
    Then Gutter layout lists Both on left followed by Facing center with only Facing center checked
    And Icons before line numbers follows a separator and starts clear

  Scenario: Read all change markers
    Given the panes face the center
    When I read all change markers
    Then only lines 10, 38, 44 and 51 have marks
    And Original has red tints and minus signs while Modified has green tints and plus signs on those rows
    And the Minus and Plus drawings use image assets without text substitutes
    And each tint spans one row without a separate background behind the changed words

  Scenario: Choose Both on left
    Given the gutters face the center
    When I choose Both on left
    Then the original scrollbar moves from the left edge to the right
    And both source texts keep their independent horizontal positions

  Scenario: Enable Icons before line numbers
    Given both gutters are on the left
    When I enable Icons before line numbers
    Then each changed row shows its number, then the symbol, then its own source

  Scenario: Scroll Modified horizontally to the end of line 38
    Given both panes have long lines
    When I scroll Modified horizontally to the end of line 38
    Then the sentence ends with “still waiting on it.” before the closing quotation mark, parentheses and comma
    And the numbers stay fixed and Original does not move horizontally

  Scenario: Scroll Original horizontally
    Given Modified shows the right edge
    When I scroll Original horizontally
    Then Modified keeps its previous horizontal position

  Scenario: Scroll Modified to the bottom
    Given both panes are unfolded with Find closed and enough space to show more than six rows
    When I scroll Modified to the bottom
    Then the final closing braces on line 64 remain level
    And blank space follows both braces without another change marker

  Scenario: Copy from Original
    Given Original has the text “progress: 72.” selected
    When I copy from Original
    Then the clipboard reads “progress: 72.” without its number or minus sign

  Scenario: Copy from Modified
    Given Modified has the text “progress: 84.” selected
    When I copy from Modified
    Then the clipboard reads “progress: 84.” without its number or plus sign

  Scenario: Fold the function on line 9 in Original
    Given the new function is expanded in both panes
    When I fold the function on line 9 in Original
    Then Original hides the function body while Modified still shows progress 84

  Scenario: Fold the function on line 9 in Modified
    Given the new function is expanded in both panes
    When I fold the function on line 9 in Modified
    Then Modified hides the function body while Original still shows progress 72

  Scenario Outline: Reject <operation> in <pane>
    Given the progress number on line 10 in <pane> is selected and the clipboard contains 91
    When I <operation> the selected number
    Then both complete documents still match their opening text
    And Original shows 72 and Modified shows 84 with the same four changed lines

    Examples:
      | pane | operation |
      | Original | paste over |
      | Original | cut |
      | Original | delete |
      | Modified | paste over |
      | Modified | cut |
      | Modified | delete |

  Scenario: Read the entire Modified document
    Given both panes are open
    When I read the entire Modified document
    Then the complete text matches these lines including indentation
      """
      use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};
      use gpui_kit::component::{ActiveTheme, Icon, IconName, StyledExt, h_flex, progress::Progress, v_flex};

      pub struct ProjectOverview {
          progress: f32,
      }

      impl ProjectOverview {
          pub fn new() -> Self {
              Self { progress: 84. }
          }

          fn metric(&self, label: &'static str, value: &'static str) -> impl IntoElement {
              v_flex()
                  .gap_1()
                  .p_4()
                  .rounded(cx.theme().radius_lg)
                  .border_1()
                  .child(div().text_sm().child(label))
                  .child(div().text_2xl().font_semibold().child(value))
          }
      }

      impl Render for ProjectOverview {
          fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
              v_flex()
                  .size_full()
                  .gap_5()
                  .p_6()
                  .child(
                      h_flex()
                          .items_center()
                          .justify_between()
                          .child(
                              v_flex()
                                  .gap_1()
                                  .child(div().text_2xl().font_semibold().child("Project overview"))
                                  .child(div().text_sm().child("One milestone needs attention before the release can go ahead, and two reviews are still waiting on it.")),
                          )
                          .child(Icon::new(IconName::ChartNoAxesCombined)),
                  )
                  .child(
                      h_flex()
                          .gap_4()
                          .child(self.metric("Open tasks", "24"))
                          .child(self.metric("Completed", "86%"))
                          .child(self.metric("Contributors", "12")),
                  )
                  .child(
                      v_flex()
                          .gap_4()
                          .p_4()
                          .rounded(cx.theme().radius_lg)
                          .bg(cx.theme().muted)
                          .child(
                              h_flex()
                                  .justify_between()
                                  .child("Release progress")
                                  .child(format!("{}%", self.progress)),
                          )
                          .child(Progress::new("release").value(self.progress)),
                  )
          }
      }
      """

  Scenario: Read the entire Original document
    Given both panes are open
    When I read the entire Original document
    Then the complete text matches these lines including indentation
      """
      use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};
      use gpui_kit::component::{ActiveTheme, Icon, IconName, StyledExt, h_flex, progress::Progress, v_flex};

      pub struct ProjectOverview {
          progress: f32,
      }

      impl ProjectOverview {
          pub fn new() -> Self {
              Self { progress: 72. }
          }

          fn metric(&self, label: &'static str, value: &'static str) -> impl IntoElement {
              v_flex()
                  .gap_1()
                  .p_4()
                  .rounded(cx.theme().radius_lg)
                  .border_1()
                  .child(div().text_sm().child(label))
                  .child(div().text_2xl().font_semibold().child(value))
          }
      }

      impl Render for ProjectOverview {
          fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
              v_flex()
                  .size_full()
                  .gap_5()
                  .p_6()
                  .child(
                      h_flex()
                          .items_center()
                          .justify_between()
                          .child(
                              v_flex()
                                  .gap_1()
                                  .child(div().text_2xl().font_semibold().child("Project overview"))
                                  .child(div().text_sm().child("Everything is moving on schedule.")),
                          )
                          .child(Icon::new(IconName::ChartNoAxesCombined)),
                  )
                  .child(
                      h_flex()
                          .gap_3()
                          .child(self.metric("Open tasks", "24"))
                          .child(self.metric("Completed", "86%"))
                          .child(self.metric("Contributors", "12")),
                  )
                  .child(
                      v_flex()
                          .gap_3()
                          .p_4()
                          .rounded(cx.theme().radius_lg)
                          .bg(cx.theme().muted)
                          .child(
                              h_flex()
                                  .justify_between()
                                  .child("Release progress")
                                  .child(format!("{}%", self.progress)),
                          )
                          .child(Progress::new("release").value(self.progress)),
                  )
          }
      }
      """

  Scenario: Disable the icons option with Facing center
    Given Icons before line numbers is enabled with Facing center
    When I disable the icons option with Facing center
    Then Original reads source, number, minus and Modified reads plus, number, source

  Scenario: Disable the icons option with Both on left
    Given Icons before line numbers is enabled with Both on left
    When I disable the icons option with Both on left
    Then each changed row shows its symbol, number and source in that order

  Scenario: Scroll across the modified schedule sentence
    Given both panes are narrow
    When I scroll across the modified schedule sentence
    Then line 38 stays on one row and its heading and gutter stay fixed
    And the full sentence ends with “waiting on it.”

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Compare two source versions with ordinary or center-facing gutters. |

  Scenario: Drag the Original scrollbar thumb toward the bottom
    Given both panes are unfolded at the top with Find closed
    When I drag the Original scrollbar thumb toward the bottom
    Then the same line remains level across both panes before I release the thumb

  Scenario: Drag the Modified scrollbar thumb to the top
    Given both panes are unfolded near the bottom with Find closed
    When I drag the Modified scrollbar thumb to the top
    Then both panes show line 1 before release and the headings remain fixed

  Scenario: Open an empty Find row in Original
    Given both Find rows are closed
    And Original has focus without a selection or a previous query
    And both panes show line 1
    When I open Find
    Then only Original shows a Find row below its heading
    And the counter reads 0/0 and both navigation arrows are unavailable
    And the row has case and whole word controls without a Replace button
    And the first line moves down only in Original

  Scenario Outline: Find the selected text in <pane>
    Given both Find rows are closed
    And I select “<text>” on line 10 of <pane>
    When I open Find
    Then the query in <pane> contains “<text>” with its text selected
    And the counter reads 1/1
    And the other pane has no Find row

    Examples:
      | pane     | text          |
      | Original | progress: 72. |
      | Modified | progress: 84. |

  Scenario Outline: Search <pane> for “<query>” without changing the other revision
    Given only <pane> has Find open with an empty query
    When I enter “<query>” in Find
    Then the counter reads <count>
    And the other pane has no highlighted match

    Examples:
      | pane     | query     | count |
      | Original | schedule  | 1/1   |
      | Modified | schedule  | 0/0   |
      | Original | milestone | 0/0   |
      | Modified | milestone | 1/1   |

  Scenario: Reveal the end of the schedule sentence
    Given Original shows 1/1 for “schedule” outside the visible width
    And both panes have room to scroll down to line 38
    When I press Return in Find
    Then Original reveals “schedule” on line 38
    And both panes move by the same vertical distance
    And Modified keeps its horizontal position

  Scenario: Return focus to Original after Find
    Given Original shows “schedule” on line 38 with Find open
    And the full end of the schedule sentence is visible
    And Modified has no Find row and both panes are unfolded
    When I press Escape
    Then Find closes and Original regains focus
    And the two rows on line 38 align again
    And the end of the schedule sentence remains visible

  Scenario: Match case in Original
    Given Original shows eight matches for “progress” with both filters off
    When I enable case-sensitive matching
    Then six matches remain and neither capitalized “Progress” matches

  Scenario: Find whole words in Modified
    Given Modified shows four matches for “project” with both filters off
    When I enable Whole Word
    Then only “Project” in “Project overview” matches on line 37

  Scenario Outline: Move between repeated matches in <pane> with <key>
    Given Find in <pane> highlights “<query>” on line <start>
    When I press <key> in Find
    Then the active match moves to line <end>
    And the counter reads <count>

    Examples:
      | pane     | query | start | key          | end | count |
      | Original | gap_3 | 44    | Return       | 51  | 2/2   |
      | Original | gap_3 | 51    | Shift+Return | 44  | 1/2   |
      | Modified | gap_4 | 44    | Return       | 51  | 2/2   |
      | Modified | gap_4 | 51    | Shift+Return | 44  | 1/2   |

  Scenario: Reject replacement in Modified
    Given Modified has focus with “84” selected on line 10
    When I press the Replace shortcut
    Then Find opens with “84” selected and the counter reads 1/1
    And no replacement field appears
    And Modified still shows 84 and Original still shows 72
