// Install the inspection tools only when the tools bundle loads.
import { BrowserFacts } from "./inspection/browser-facts.js";
import { CheckRunner } from "./inspection/runner.js";
import { SkippedHeadingCheck } from "./inspection/skipped-heading.js";

globalThis.FoundationUiInspection = Object.freeze({ BrowserFacts, CheckRunner, SkippedHeadingCheck });
