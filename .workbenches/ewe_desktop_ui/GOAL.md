# Desktop user interface experiences

## North star

Applications use `ewe_ui` and `foundation_ui_native` for desktop user interface (UI) experiences.
Desktop applications use Zed’s Rust user interface framework (GPUI) directly.
Applications share rendering across desktop, web, and mobile.
They can select platform-specific experiences where needed.

## Status

The owner and coordinator will agree on the remaining stories and their outcomes after they discuss the desktop platform and feature matrix.

## Confirmed first story outcome

The first story opens the shared Todo view on desktop.
The application author can select a desktop-specific presentation for that view.
The application author chooses the layout.
The `ui_todo` example validates the shared view on web, iOS, Android, and desktop.
