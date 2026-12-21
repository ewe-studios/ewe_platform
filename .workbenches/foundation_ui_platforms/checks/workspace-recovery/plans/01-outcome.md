# Workspace recovery plan

[Issue #2807](https://github.com/ewe-studios/ewe_platform/issues/2807) · [Story](../STORY.md) · [Examples](../features/01-outcome.md) · [Archive](../checks/04-acceptance/visuals.md)

## Terms

- A story card opens one example from Stories.
- An overflow menu lists tabs outside the visible strip.
- Local builds the view on the device. In-process Server supplies the view through a server in the test process.
- A registration names one runnable check. Discovery establishes its presence.

## Old and current references

The [retired plan](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/plans/01-outcome.md) uses the Kit tabs example for overflow.
The [former desktop notes](https://github.com/ewe-studios/ewe_platform/blob/9ecf7dddb060431843fab13e3d18698a6cd1af89/.workbenches/foundation_ui_platforms/stories/04-navigate/evidence.md) describe previous runs. Keep historical results separate from current checks.
The [catalog](https://github.com/ewe-studios/ewe_platform/blob/da713fad4f71c3b3a154fe0adc97949f652a2a48/backends/foundation_ui/examples/component_explorer/src/catalog/stories.rs#L178-L191) exposes three stories.
The [workspace](https://github.com/ewe-studios/ewe_platform/blob/da713fad4f71c3b3a154fe0adc97949f652a2a48/backends/foundation_ui/examples/component_explorer/src/workspace.rs#L67-L156) starts with Notes active and zero changes.
The [host layout](https://github.com/ewe-studios/ewe_platform/blob/da713fad4f71c3b3a154fe0adc97949f652a2a48/backends/foundation_ui/examples/component_explorer/src/workspace.rs#L184-L214) sets visible tabs.
The [panel](https://github.com/ewe-studios/ewe_platform/blob/da713fad4f71c3b3a154fe0adc97949f652a2a48/backends/foundation_ui/examples/component_explorer/src/workspace.rs#L241-L286) preserves the Notes field between selections.
The [selection handler](https://github.com/ewe-studios/ewe_platform/blob/da713fad4f71c3b3a154fe0adc97949f652a2a48/backends/foundation_ui/examples/component_explorer/src/workspace.rs#L438-L444) counts a change only when the selected tab changes.

The same document remains active across both layouts.

```mermaid
stateDiagram-v2
    Notes --> Photos: Choose Photos
    Photos --> Notes: Choose Notes
    Notes --> More: Narrow the window
    More --> Notes: Widen the window
```

## Existing desktop checks

The [registration map](../registrations.tsv) lists each trigger and expected result.
It compares published source at da713fad4 with the working copy.
The 7d1465eea test export lists all 22 names.
The [registration host](https://github.com/ewe-studios/ewe_platform/blob/da713fad4f71c3b3a154fe0adc97949f652a2a48/backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/sample_routes/desktop.rs#L51-L60) runs each named trigger in both modes.
The [driver](https://github.com/ewe-studios/ewe_platform/blob/da713fad4f71c3b3a154fe0adc97949f652a2a48/backends/foundation_ui/examples/component_explorer/tests/infra/simulated_sample_routes.rs#L146-L147) defines the resize dimensions.

| Scenario | Group | Per mode | What the desktop checks observe |
| --- | --- | ---: | --- |
| 1 | [WORKSPACE_RETURN](https://github.com/ewe-studios/ewe_platform/blob/da713fad4f71c3b3a154fe0adc97949f652a2a48/backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/sample_routes/spec.rs#L712-L727) | 3 | Photos hides the field. Notes restores the text, focus and two changes. Back focuses the original story. |
| 2 | [WORKSPACE_OVERFLOW](https://github.com/ewe-studios/ewe_platform/blob/da713fad4f71c3b3a154fe0adc97949f652a2a48/backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/sample_routes/spec.rs#L728-L741) | 2 | Notes appears. The menu closes. The count reaches two. Back focuses the original story. |
| 3 | [WORKSPACE_NARROW](https://github.com/ewe-studios/ewe_platform/blob/da713fad4f71c3b3a154fe0adc97949f652a2a48/backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/sample_routes/spec.rs#L742-L751) | 2 | Notes starts selected. Its panel appears. Back focuses the original story. |
| 3 | [WORKSPACE_WIDTH](https://github.com/ewe-studios/ewe_platform/blob/da713fad4f71c3b3a154fe0adc97949f652a2a48/backends/foundation_ui/examples/component_explorer/tests/acceptance/workflows/sample_routes/spec.rs#L823-L842) | 4 | Focus moves to More at 640 × 760. Selecting Notes again keeps zero changes. Notes accepts focus at 1320 × 900. |

Related checks include the [native resize sequence](https://github.com/ewe-studios/ewe_platform/blob/da713fad4f71c3b3a154fe0adc97949f652a2a48/backends/foundation_ui/examples/component_explorer/tests/integration/panels/sample_routes_simulated_desktop.rs#L452), [browser examples](https://github.com/ewe-studios/ewe_platform/blob/da713fad4f71c3b3a154fe0adc97949f652a2a48/backends/foundation_ui/examples/component_explorer/tests/acceptance/workspace.rs#L23-L95) and [integration checks](https://github.com/ewe-studios/ewe_platform/blob/da713fad4f71c3b3a154fe0adc97949f652a2a48/backends/foundation_ui/examples/component_explorer/tests/integration/workspace.rs#L10).
The 22 registrations exclude these related checks.

## Proof still needed

- Count visible Notes entries and verify document identity. The selection counter alone cannot establish uniqueness.
- Check the selected state in the narrow menu before selecting Notes again.
- Distinguish explicit focus after widening from automatic focus restoration.
- Capture the edited draft, Photos, the open menu, the restored document and keyboard focus.
- Repeat the historical host matrix with current builds. Check screen reader output and tab semantics.
- Preserve registered names. Keep setup, selectors, input, scrolling and observation inside one driver.
- Use only named Given, When and Then calls in scenarios. Compare independent expectations in the step layer.
- Prove each missing check fails before changing product code. Verify both modes against the agreed examples.

## Decision for review

Choose a separate workflow location for Workspace. Keep story 04 intact.
Confirm which current views replace the old navigation images before approval.
This proposal makes no product change.
