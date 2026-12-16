Feature: Editor in the component gallery

  Background:
    Given I repeat the example in Local and signed Server modes

  Scenario: Open Editor
    Given I have the component gallery open
    When I open Editor
    Then Code is selected beside Decorations and Completions with Options on the right
    And the numbered source begins with the Kit imports and defines ProjectOverview
    And line 10 sets progress to 72 and line 38 contains the original schedule message
    And keywords, numbers and strings use distinct readable treatments
    And the active underline sits below Code and Options aligns with the right edge of the editor
    And the editor fills the remaining height below the toolbar

  Scenario: Replace 72 with 84 on line 10
    Given the editable Code document has only 72 selected on line 10
    When I replace 72 with 84 on line 10
    Then the edit changes only the progress value and the caret follows 84

  Scenario: Undo the text edit
    Given the edited source uses a larger font
    When I undo the text edit
    Then the complete original source returns with 72 and the larger font remains

  Scenario: Insert x in the document
    Given the original source has returned with the caret just before 72
    When I insert x in the document
    Then the value becomes x72 and the rest of the line stays unchanged

  Scenario: Fold the function
    Given the new function spans lines 9 through 11
    And the caret follows new before the opening parenthesis
    And the pointer rests in the gutter beside the current line 9
    When I press the downward chevron beside line 9
    Then line 10 disappears and the visible numbers run 9, 11, 12 and 13
    And the closing brace stays visible on line 11
    And the right chevron replaces the downward chevron without changing the source

  Scenario: Expand the function
    Given the new function is folded at line 9
    And the caret follows new before the opening parenthesis
    When I click the right chevron beside line 9
    Then line 10 returns with its original indentation and progress value 72 followed by the closing brace on line 11

  Scenario: Edit after expanding the constructor
    Given the expanded line 9 has the caret between new and the opening parenthesis
    When I type x
    Then only new() changes to newx()

  Scenario: Undo the constructor edit
    Given my last edit changes new() to newx()
    When I press Command+Z on Mac
    Then the constructor reads new() again and the original source returns

  Scenario: Choose Decorations
    Given the code contains an unsaved edit
    When I choose Decorations
    Then the document starts with Decoration styles
    And Color, Italic and Underline have distinct treatments
    And Fill highlights a range and Frame outlines another
    And Added and Removed have different line marks and Bookmark has only a gutter icon

  Scenario: Return to Code
    Given I changed 72 to 84 in Code before selecting Decorations
    When I return to Code
    Then the prior edit from 72 to 84 remains and the decoration sample does not replace it

  Scenario: Read the editor choices
    Given Options is open
    When I read the editor choices
    Then Readonly starts clear and the font choices include Menlo, Consolas and Monaco
    And font sizes include 11, 13, 16 and 20
    And completion matching offers Prefix, Contains and Characters

  Scenario: Try to type in Code
    Given Readonly is checked
    When I try to type in Code
    Then the full source stays unchanged and the text remains selectable

  Scenario: Choose size 20
    Given the full project example is at size 11
    When I choose size 20
    Then the text grows and all 64 lines retain every character

  Scenario: Type fl
    Given Completions uses Prefix
    When I type fl
    Then flag appears with fl highlighted and profile is absent

  Scenario: Type log
    Given Completions uses Contains
    When I type log
    Then dialog_log and catalog appear with their matching letters highlighted

  Scenario: Type fl in Characters mode
    Given Completions uses Characters
    When I type fl in Characters mode
    Then flag, profile, file_loader and fallback match in order with the matching letters highlighted

  Scenario: Accept the suggestion
    Given a completion is highlighted
    When I accept the suggestion
    Then the chosen word replaces the query once and the suggestions close

  Scenario: Read the full project example
    Given Code uses the default font in a 1141 by 1399 window
    When I read the full project example
    Then line 2 continues with only “v_flex};” without an extra line number
    And lines 45 to 47 pair Open tasks with 24, Completed with 86% and Contributors with 12
    And Release progress follows and the source ends on line 64

  Scenario: Read Code at the wider size
    Given the gallery window measures 1600 by 1200 with the default font
    When I open Editor
    Then the first two imports each fit on one row
    And the Code frame starts at x 271 and y 200

  Scenario: Append the comment // ready
    Given line 10 contains progress 72
    When I append the comment // ready
    Then the comment has a different color from 72 and the fn keyword on line 9

  Scenario: Redo the edit
    Given the edit from 72 to 84 has been undone
    When I redo the edit
    Then only the progress value returns to 84

  Scenario: Copy the selection
    Given the word ProjectOverview is selected
    When I copy the selection
    Then pasting in an empty field gives ProjectOverview without the line number

  Scenario: Indent the line with Tab
    Given the caret sits after eight spaces immediately before Self on line 10
    When I indent the line with Tab
    Then the text starts after twelve spaces

  Scenario: Press Shift and Tab
    Given the caret sits after twelve spaces immediately before Self on line 10
    When I press Shift and Tab
    Then the indentation returns to eight spaces without changing the text

  Scenario: Find Open tasks
    Given Code is active
    When I find Open tasks
    Then the match highlights only those words on line 45

  Scenario: Replace it with Remaining tasks
    Given Code is editable and Open tasks is the selected search result
    When I replace it with Remaining tasks
    Then only the label changes and its value stays 24

  Scenario: Press Escape in Find
    Given Find is open
    When I press Escape in Find
    Then the search closes and the source keeps its last edit

  Scenario: Open Options
    Given the font settings are unchanged
    When I open Options
    Then Readonly is clear above Font family, Font size and Completion highlight in that order
    And Theme default, the theme monospace size (13 in the light example) and Prefix are the only checked values

  Scenario: Select Theme default
    Given a named font is active
    When I select Theme default
    Then the original font returns and the active text and selection survive

  Scenario: Compare the first four lines
    Given Decorations is open
    When I compare the first four lines
    Then Decoration styles is bold with danger-colored letters on a pale warning background
    And Color is bold, green and italic, Italic uses italic information text and Underline has a two-pixel wavy warning line

  Scenario: Compare Fill and Frame
    Given the decoration document is visible
    When I compare Fill and Frame
    Then only “marks a tracked range.” has a fill and only “outlines a tracked range.” has a frame

  Scenario: Compare their icons
    Given the last three decoration rows are visible
    When I compare their icons
    Then Added has a green background with a plus and Removed a red background with a minus
    And Bookmark shows a cyan filled star in the light theme without a row tint
    And rows 10, 11 and 12 use Plus, Minus and StarFill in success, danger and information colors
    And the first two row tints use 12 percent opacity

  Scenario: Insert one line before Added
    Given the decoration example is editable
    When I insert one line before Added
    Then the added, removed and bookmark marks follow their original text down one row

  Scenario: Delete the Added: prefix
    Given an Added line is marked
    When I delete the Added: prefix
    Then the plus and the corresponding line tint disappear

  Scenario: Move the Added prefix away from the line start
    Given Added: starts line 10 in Decorations
    When I insert a space before Added:
    Then the plus and line tint disappear from line 10
    And Removed and Bookmark keep their marks

  Scenario: Open Completions
    Given the completion tab has no draft
    When I open Completions
    Then the empty field sits below “Type fl or log to compare highlights.”

  Scenario: Type FL
    Given Contains is selected
    When I type FL
    Then only flag appears with its first two letters highlighted

  Scenario: Type LOG
    Given Contains is selected
    When I type LOG
    Then dialog_log highlights its first log and catalog highlights its last three letters

  Scenario: Enter fl
    Given Characters is selected
    When I enter fl
    Then file_loader highlights its first f and the first l separately
    And the rows read flag, profile, file_loader and fallback in that order

  Scenario: Press Escape in completions
    Given the suggestion list is open for fl
    When I press Escape in completions
    Then the list closes and fl remains in the field

  Scenario: Press Enter in completions
    Given flag is selected for fl
    When I press Enter in completions
    Then the field reads flag with the caret after g

  Scenario: Click catalog
    Given Contains shows dialog_log above catalog for log
    When I click catalog
    Then catalog replaces the query once and the caret follows its final g

  Scenario: Change the matching mode to Characters
    Given the list for fl uses Prefix and stays open while I choose a mode
    When I change the matching mode to Characters
    Then the suggestions expand from flag to flag, profile, file_loader and fallback without changing fl

  Scenario: Change matching with a dismissed list
    Given Prefix has a closed list and line 1 contains fl
    When I choose Characters
    Then line 1 still reads fl and no list opens

  Scenario Outline: Match <query> with <mode>
    Given the completion field is empty in <mode> mode
    When I enter <query>
    Then the complete suggestion list in order is <matches>

    Examples:
      | mode | query | matches |
      | Prefix | FL | flag |
      | Prefix | log | empty |
      | Contains | fl | flag |
      | Contains | log | dialog_log, catalog |
      | Characters | fl | flag, profile, file_loader, fallback |
      | Characters | LOG | dialog_log, catalog |
      | Prefix | zzz | empty |
      | Contains | zzz | empty |
      | Characters | zzz | empty |

  Scenario Outline: Set editor size to <size>
    Given the full project source is open at the default size
    When I choose <size> in Font size
    Then only <size> is checked and the source uses that size
    And the complete text remains unchanged

    Examples:
      | size |
      | 11 |
      | 13 |
      | 16 |
      | 20 |

  Scenario: Read the entire Code document
    Given Code is open without edits
    When I read the entire Code document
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

  Scenario: Read every decoration example
    Given Decorations is open without edits
    When I read every decoration example
    Then the complete text matches these lines including indentation
      """
      Decoration styles
      Color highlights important text.
      Italic adds emphasis.
      Underline marks review text.

      Fill: marks a tracked range.

      Frame: outlines a tracked range.

      Added: a line background and a gutter icon.
      Removed: asked again on every frame.
      Bookmark: a gutter icon alone.
      """

  Scenario: Compare the margin and scrollbar marks
    Given Decorations is visible
    When I compare the margin and scrollbar marks
    Then Italic has a modification mark, Underline an addition mark and Fill a deletion mark at its start
    And the left lane of the right scrollbar repeats the three marks at 60 percent opacity

  Scenario: Paste 84 into Code
    Given the source is editable and 72 is selected
    When I paste 84 into Code
    Then only line 10 changes from 72 to 84 and the caret follows 84

  Scenario: Turn Readonly off
    Given Readonly is enabled
    When I turn Readonly off
    Then the option clears and Code accepts text again

  Scenario: Inspect the matched spans
    Given Contains shows dialog_log followed by catalog for log
    When I inspect the matched spans
    Then only the first log in dialog_log and the final log in catalog have emphasis

  Scenario: Read the highlighted positions counting from one
    Given Characters shows results for fl
    When I read the highlighted positions counting from one
    Then flag emphasizes 1 and 2, profile 4 and 6, file_loader 1 and 3, fallback 1 and 3

  Scenario: Press Down in suggestions
    Given dialog_log is highlighted for log in Contains
    When I press Down in suggestions
    Then catalog becomes highlighted while the field still reads log

  Scenario: Press Up in suggestions
    Given catalog is highlighted for log in Contains
    When I press Up in suggestions
    Then dialog_log becomes highlighted while the field still reads log

  Scenario: Press Right Arrow in Code
    Given the caret precedes the 7 on line 10
    When I press Right Arrow in Code
    Then the caret sits between 7 and 2 without changing either character

  Scenario: Select an identifier with the pointer
    Given Code has no selection
    When I double-click ProjectOverview on line 4
    Then only ProjectOverview has a selection highlight

  Scenario: Select digits by dragging
    Given line 10 shows progress: 72.
    When I drag from before 7 to just after 2
    Then only 72 has a selection highlight

  Scenario: Extend the selection by one character
    Given I select 7 from left to right on line 10 with the caret before 2
    When I press Shift+Right
    Then the selection contains only 72

  Scenario: Switch back to Code
    Given 72 is selected in Code and I have switched through Decorations and Completions
    When I switch back to Code
    Then the selection still covers only 72 and the editor retains the same source

  Scenario Outline: Use <family> for Code
    Given Code shows the original document with 72 selected and <family> is available on this machine
    When I choose <family> under Font family
    Then <family> is the only checked family and the text uses that font
    And the complete source and selection stay unchanged

    Examples:
      | family |
      | Menlo |
      | Consolas |
      | Monaco |

  Scenario Outline: Block changes in <tab>
    Given Readonly is enabled with <text> selected in <tab>
    When I type 9
    Then <text> stays intact and I can still select the text

    Examples:
      | tab | text |
      | Code | 72 |
      | Decorations | Color |
      | Completions | fl |

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Editor | Code editor with theme-aware syntax highlighting and folding. |

  Scenario: Extend the query to flzzz
    Given flag appears for fl
    When I extend the query to flzzz
    Then the suggestion menu disappears without replacing flzzz

  Scenario: Press Enter without a highlighted suggestion
    Given the query flzzz has no match
    When I press Enter without a highlighted suggestion
    Then no completion replaces flzzz

  Scenario: Undo a completion without losing the query
    Given I accept flag for fl with Return in Completions
    When I press Command+Z on Mac
    Then the line reads fl
    And the suggestion list stays closed

  Scenario: Open Options above the completion document
    Given Completions shows fl at the default settings in a 1600 by 1200 window
    When I choose Options
    Then the menu opens directly below the button with their right edges aligned
    And Theme default, 13px and Prefix have check marks
    And Readonly has no check mark
    And the instruction and fl stay in place
