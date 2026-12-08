---
status: approved
approved: true
approved-by: user
approval-quote: "ok, approving research and stories, lets commit nad sign, then lets write the tests for the executable specification"
session-id: 01a20c97-a390-7911-819a-b54cd6877fce
approval-time: 2026-12-08T15:13:08.595Z
content-sha256: e06ff4fa95c5320ab0ff181e003d84b7bedafd2a28abcb50dae21ee908b7955b
---

# Submit a greeting

## Context

I open a greeting form. I see an empty text input above the submit button.
When I submit text, I read my greeting in a modal over the form.

## Product goal

[Share user interfaces across platforms](../../GOAL.md#what-we-want).

## Owner's outcome

I want to see when my input is empty and get a greeting after I enter text.

## Examples

### I submit the form with an empty input

I click the submit button with the input empty. I see a red border around the input.

#### Activity — Check my input

1. I see the empty input above the submit button.
2. I click the submit button.
3. I see a red border around the input.

### I correct my input and get my greeting

I type `Sam` with the keyboard. The red border clears. I click the submit button and see `hello stranger, Sam` in a modal.

#### Activity — Correct my input

1. I type `Sam` with the keyboard.
2. I see the red border clear.

#### Activity — Submit my greeting

3. I click the submit button.
4. I see `hello stranger, Sam` in a modal.

## Behaviours

- The form opens with the empty input above the submit button.
- The form shows a red border around the input when I submit it empty.
- The form clears the red border when I enter a value with the keyboard and accepts that value for submission.
- The form opens a modal with the greeting for the value I submit.

## Features

- [Validate and submit a greeting](features/01-validate-and-submit-a-greeting.md)

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | Framework tests | after-feature | Exercise server rendering, click and keyboard events, and view updates. |
| 02 | Consumer demonstration | after-story | Observe the input position, red border, keyboard correction, and modal on web, mobile, and desktop. |
