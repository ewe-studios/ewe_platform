# Desktop Slider drag and range check

Use the assigned worktree and its configured Cargo cache.

```sh
cargo test --locked --offline --profile uat -p foundation_ui --test ui_base slider_gesture
cargo test --locked --offline --profile uat -p foundation_ui_native \
  --features desktop-headless-tests --test integration desktop_settings_forms_tests
```

The drag policy previews position changes and commits one distinct value on release.
Cancel and repeated release leave the committed value unchanged.
The keyboard policy checks arrows, Home and End at and inside the bounds.
For a range from 0 to 10 with a step of 3, decreasing 10 reaches 9.
The range frame exposes two named endpoints and separate actions. Neither endpoint can pass the other.

The desktop renderer measures one track, then chooses the closer enabled thumb.
The simulated desktop drag previews a logarithmic value and sends one named action on release.
The simulated accessibility tree exposes the name, current value, and limits of each thumb.
Physical input and operating system assistive technology remain unverified.
[Slider follow-up issue #2359](https://github.com/ewe-studios/ewe_platform/issues/2359)
