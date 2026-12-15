# Share a sample file

The owner approves this design and its implementation on 14 December 2026. It extends the [dialog feature](../features/01-outcome.md).
See the [desktop and phone designs](../../../design/component-explorer.md#share-a-file).

The Dialog component uses a sample file and one sample recipient. The existing interruption cases keep their drafts.
Use the public dialog, access menu, note field and button controls on each host.

The diagram shows the two ways to finish the example.

```mermaid
flowchart LR
    A[Share a file] --> B[Review file and access]
    B --> C[Cancel or dismiss]
    B --> D[Confirm sample]
    D --> E[Announce local result]
    C --> F[Restore focus]
    E --> F
```

1. Show a centered dialog on desktop and a sheet on phones.
2. Show the sample file, recipient, access menu, optional note and local demonstration notice.
3. Keep the actions reachable when the keyboard opens. Allow the content to scroll.
4. Keep focus inside the dialog. Give the close button an accessible name.
5. Restore focus and preserve the underlying draft. Keep all changes in local example state.

```gherkin
Feature: Review sample access
  Scenario: Dismiss a change
    Given I open Share a file
    When I change access and cancel
    Then the sample keeps its original access
    And focus returns to Share a file

  Scenario: Confirm a change
    Given I select Can edit and type a note
    When I select Share
    Then the example shows the new access
    And I hear one confirmation
    And the application sends no file or message
```

Check each dismissal method, keyboard navigation and touch. Capture light and dark screens on each host.
Check that large text and the phone keyboard leave all actions reachable.
