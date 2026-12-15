# Desktop Radio findings

## 15 December 2026

The [shared run](progress.md) checks two independent choices. Each group needs one keyboard entry point.
The four new Explorer checks fail before implementation in `reference-followup-radio-badge-datatable-priority.log`.
Tab reaches Reset because the original panel has no Billing cycle group.
The original panel also lacks the Medium choice and the desktop test cannot read the disabled flag.

## A description needs a valid place in the view

All five checks fail in `reference-followup-radio-green-linked.log`.
The desktop rejects the complete view when a Radio contains a named Text element.
[Issue 2481](https://github.com/ewe-studios/ewe_platform/issues/2481) tracks this failure.
The [desktop validator](../../../../backends/foundation_ui_native/src/desktop/view.rs#L779) now accepts one text description during frame construction.
Other controls keep their child rules. The desktop renderer exposes the description and draws it under the label.

## An initial choice must work again

Five of six checks pass in `reference-followup-radio-view-linked.log`.
After Monthly and Lifetime, the pointer cannot select Yearly again.
[Issue 2483](https://github.com/ewe-studios/ewe_platform/issues/2483) tracks this failure.
A binding connects a control to its action. The original checked option has no binding.
A [property update](../../../../backends/foundation_ui_runtime/src/view/lower.rs#L495-L501) changes the checked flag without adding the missing binding.
[Radio with property updates](../../../../backends/foundation_ui/src/components/choices.rs#L69) keeps each enabled binding.
The [desktop host](../../../../backends/foundation_ui_native/src/desktop/view.rs#L1235) ignores taps while the option is checked or disabled.
The final run confirms that both Yearly and Standard work again.
