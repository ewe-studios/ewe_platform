# NavigationStack — Story plan

The owner approves this plan on 15 December 2026.

## Test plan

1. Set up this case. The Kit base showcase has returned to its root page.
2. Invoke Back.
3. Verify the result. The root stays current.
4. Set up the second case. The base showcase has a page in forward history.
5. Invoke Forward.
6. Verify the result. The same pushed page becomes current again.
7. Going forward after a new push cannot restore the discarded branch.

## Implementation plan

Open the example by its name. Use its visible controls and record each result.
Record the scenario evidence against [the feature](../features/03-story.md).
