# ColorPicker native comparison

The Mac tests open the gallery in local and signed in-process server modes.
The Metal renderer draws the mounted view on a private surface at 1141 × 1399 points.
It saves 2282 × 2798 pixels for each run.
The capture resets transient pointer and scroll state.

Both modes produce identical bytes.
The Secure Hash Algorithm 256 (SHA-256) digest is `e311087a9bf95b157ad6fea2e460d7880b7d7c06d83358de54b600e131064c8f`.
The files are `local.png` and `signed.png`.

Compare the [light ColorPicker reference](../../../../../design/explorer-review/reference/light/17-colorpicker.jpg) in the story.
The size selector, accent panel, sample, result strip and two fields align visually.
The Explorer header, sidebar, navigation links and footer differ.
This comparison covers the initial page only.
