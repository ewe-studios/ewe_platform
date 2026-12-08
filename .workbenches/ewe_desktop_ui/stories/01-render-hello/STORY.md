---
status: approved
approved: true
approved-by: user
approval-quote: "ok, approving research and stories, lets commit nad sign, then lets write the tests for the executable specification"
session-id: 01a20c97-a390-7911-819a-b54cd6877fce
approval-time: 2026-12-08T15:13:08.595Z
content-sha256: 6863e089336aaae6cb6ade273e573f39518256b816b67e56a90043c0ba6af79d
---

# Render hello

## Context

I am writing an application. I want to use one view in a desktop window, in a browser, and on iOS.

## Product goal

[Share user interfaces across platforms](../../GOAL.md#what-we-want).

## Owner's outcome

I write the view once and see `hello` on all three targets.

## Start

I have an application with one shared view that contains the text `hello`.

## Examples

### Open the same view on each target

I write a view that says `hello`. I open my application on desktop and see `hello` in its window. I then open the same view in a browser and on iOS. I see `hello` each time.

#### Write my view

1. I write one view that says `hello`.

#### Open my application

2. I open the desktop application and see `hello` in its window.
3. I open the same view in a browser and see `hello`.
4. I open the same view on iOS and see `hello`.

## Behaviours

- My desktop application opens a native window and shows `hello`.
- My browser and iOS applications show `hello` from the same view.

## Entities and aggregates

My shared view contains the text I want to show. Each application displays that view on its own screen.

## End

I see `hello` on all three targets.

## Features

- [Display shared text](features/01-display-shared-text.md)

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | Framework tests | after-feature | Exercise the shared view through the public renderer interfaces. |
| 02 | Consumer demonstration | after-story | Open the same view in a native desktop window, in a browser, and on iOS. |

## Authority and boundaries

The framework crates own the renderer tests. A separate consumer example shows how I open the shared view.
