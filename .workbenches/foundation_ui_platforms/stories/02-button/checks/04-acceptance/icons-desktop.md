# Button icons on the Mac

The [Kit image](../../../../design/explorer-review/reference/light/10-button.jpg) shows the first four icon buttons at horizontal positions 307, 421, 520 and 643.
The frame measures 854 by 66 pixels. The reference window measures 1141 by 1399 pixels.
The reference check uses the operating system fonts. The fixed-width test font wraps the row and increases its height to 100 pixels.

The old four-point gap moves Confirm to 319. The reference check rejects that position.
Five checks reject the hidden gallery card. The driver selects the Actions category and clicks the visible Button card.
The step review checks 77 Then methods for calls that change the view.

The simulated Mac desktop passes all 275 registrations on the restored source.
They include eight base checks, seven integration checks, 70 desktop variants, ten gallery checks, two transport checks, 46 interactions and 132 icon checks.
Strict Clippy and formatting pass. Linux and Windows font measurements remain open.

Run the Button checks from the repository root.

```sh
cargo test --locked --offline --profile uat -p component_explorer --features desktop-headless-acceptance --test desktop_headless -- button:: button_variants_integration:: simulated_button_variants::icon_transport
```
