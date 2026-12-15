# Desktop Rating findings

The [reference story](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/rating_story.rs#L34-L103) starts with three stars.
The primary control changes the parent value.
The green control receives that value but has no parent change callback.
The locked example has two green stars.
All three examples use five choices and a shared size.

The [control](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/component/src/rating.rs#L127-L221) subtracts one from the clicked position when that star is filled.
Choosing the third filled star therefore leaves two stars.
The existing Explorer regression also needs a separate locked example with three stars.

The native observer must report the selected radio separately from the painted stars.
A visible disabled label cannot establish whether assistive technology receives the disabled state.
The desktop application uses the same observer model for the macOS process and the Rust driver.
The Linux process observer and Linux in-process inspector use separate implementations.

The first Swift check mixed two deployment targets.
The shared runner uses `arm64-apple-macosx14.0` for both the observer and its model module.
Both files now pass the type check.
The observer reads the native radio role and enabled flag.
The size selector needs a single-choice group so the driver can read one selected size.
The driver waits for the change count after an active click and sends the click only once.
