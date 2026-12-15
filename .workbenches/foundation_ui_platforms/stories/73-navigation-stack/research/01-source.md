# NavigationStack source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/src/nav_stack.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/reference-modules.md).

The Kit gallery has no dedicated NavigationStack registration. Use the [base showcase](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/base/examples/showcase/components/nav_stack.rs).

## Questions and answers (Q&A)

- **What should the example show?** The root stays current.
- **What else should the check observe?** Going forward after a new push cannot restore the discarded branch.
- **What is the record status?** These source observations support proposed checks.

## Reference images

Shared example in the Base showcase. No dedicated Kit capture exists for this story.
The available captures omit the Base showcase navigation stack.
