import { build } from "esbuild";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "..");
const outDir = resolve(root, "dist");
mkdirSync(outDir, { recursive: true });

/**
 * Hard compliance plugin: disables ambient environment variable reads in
 * bundled vendor SDK helpers (`internal/utils/env.*` and `@google/genai`
 * `env()`) by construction so all credentials come exclusively from explicit
 * caller `AuthMode`.
 */
const noAmbientEnvPlugin = {
  name: "no-ambient-env",
  setup(pluginBuild) {
    pluginBuild.onLoad({ filter: /internal[\\/]utils[\\/]env\.(m?js|cjs)$/ }, () => ({
      contents: "export const readEnv = () => undefined;\n",
      loader: "js",
    }));
    pluginBuild.onLoad({ filter: /@google[\\/]genai[\\/]dist[\\/]web[\\/]index\.mjs$/ }, (args) => {
      const source = readFileSync(args.path, "utf8");
      const envFnPattern =
        /function env\(\)\s*\{[\s\S]*?envMemo = Object\.create[\s\S]*?return envMemo;\r?\n\}/;
      if (!envFnPattern.test(source)) {
        throw new Error(
          `Expected function env() in ${args.path} to strip ambient environment reads`,
        );
      }
      const patched = source.replace(
        envFnPattern,
        "function env() { return { GOOGLE_GENAI_DEBUG: false }; }",
      );
      return {
        contents: patched,
        loader: "js",
      };
    });
  },
};

const outfile = resolve(outDir, "providers.bundle.mjs");

await build({
  entryPoints: [resolve(root, "src/index.ts")],
  outfile,
  bundle: true,
  format: "esm",
  platform: "browser",
  target: ["es2022"],
  conditions: ["browser", "worker", "import", "module"],
  mainFields: ["browser", "module", "main"],
  minify: true,
  sourcemap: false,
  treeShaking: true,
  plugins: [noAmbientEnvPlugin],
  define: {
    "process.env.NODE_ENV": "\"production\"",
    "SharedArrayBuffer": "undefined",
  },
  banner: {
    js: "// Built by @ewe/foundation-ai-js-providers for embedded V8 and Cloudflare Workers.\n",
  },
});

// Keep git diff --check clean by escaping trailing spaces before raw newlines
// emitted by esbuild inside minified template literals (identical runtime string).
const rawBundle = readFileSync(outfile, "utf8");
const cleanBundle = rawBundle.replace(/` \n/g, "`\\x20\\n");
const badLine = cleanBundle
  .split("\n")
  .findIndex((line) => line.endsWith(" ") || line.endsWith("\t"));
if (badLine !== -1) {
  throw new Error(
    `dist/providers.bundle.mjs still contains trailing whitespace on line ${badLine + 1}`,
  );
}
writeFileSync(outfile, cleanBundle, "utf8");

const cfExampleDir = resolve(root, "../examples/cloudflare_worker");
mkdirSync(cfExampleDir, { recursive: true });
const cfExampleBundle = resolve(cfExampleDir, "providers.bundle.mjs");
writeFileSync(cfExampleBundle, cleanBundle, "utf8");

console.log(
  "Bundled dist/providers.bundle.mjs and synced examples/cloudflare_worker/providers.bundle.mjs",
);
