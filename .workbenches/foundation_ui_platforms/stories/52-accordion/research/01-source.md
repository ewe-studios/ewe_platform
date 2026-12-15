# Accordion source evidence

## Question

Which source defines this behavior, and where can a user observe it?

## Evidence

- [Kit source](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/accordion.rs), pinned to revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
- [Explorer coverage](../../../checks/explorer-coverage/04-navigation.md#accordion).

The gallery registers [AccordionStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L68). See the [render entry](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/accordion_story.rs#L141).

## Questions and answers (Q&A)

- **What should the example show?** Only the animation answer remains visible.
- **What else should the check observe?** Keep the disabled section closed when I activate it.
- **What is the record status?** These source observations support proposed checks.

- [02-accordion](../../../design/explorer-review/reference/light/02-accordion.jpg)
- [Accordion](../../../design/explorer-review/foundation/1320x1000-light/components/Accordion.png)
