# Foundation Inspect

Read the requested interface facts from a live document.
Run a direct check over the captured facts or load the Rust core explicitly.

```js
import { BrowserFacts, CheckRunner, SkippedHeadingCheck } from "@ewe-studios/foundation-inspect";

const snapshot = new BrowserFacts(document).capture({ facts: ["headings"] });
const result = new CheckRunner([new SkippedHeadingCheck()]).run("skipped-heading", snapshot);
```

Import `@ewe-studios/foundation-inspect/wasm` only when using the compiled core.
Pass the runtime from the Foundation `WasmLoader` to `WasmCheckCore`.

The heading rule and browser evidence collection adapt [Impeccable](https://github.com/pbakaus/impeccable), copyright Paul Bakaus, Apache-2.0.
