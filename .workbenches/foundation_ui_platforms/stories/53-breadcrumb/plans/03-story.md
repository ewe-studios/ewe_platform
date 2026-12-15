# Breadcrumb — Story plan

Status: proposed.

## Test plan

1. Set up this case. The Interactive example shows Home, Documents, Projects and Current.
2. Activate Documents.
3. Verify the result. The example displays “Selected: Documents”.
4. Set up the second case. The Default trail reads Home, Documents and Projects.
5. Activate its plain Documents crumb.
6. Verify the result. No selected-message appears and Projects stays current.
7. Activating a segment without a callback leaves the selection unchanged.

## Implementation plan

Open the example by its name. Use its visible controls and record each result.
Record the scenario evidence against [the feature](../features/03-story.md).

- [Reference image 08-breadcrumb](../../../design/explorer-review/reference/light/08-breadcrumb.jpg)
