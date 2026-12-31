// Patch wasm-bindgen generated JS to remove __wbindgen_start() if needed.
const fs = require('fs');
const path = require('path');

const jsPath = fs.existsSync(path.join(__dirname, 'pkg', 'cf_private_secrets_worker.js'))
  ? path.join(__dirname, 'pkg', 'cf_private_secrets_worker.js')
  : path.join(__dirname, 'build', 'pkg', 'cf_private_secrets_worker.js');

if (!fs.existsSync(jsPath)) {
  console.error('wasm-bindgen JS not found at:', jsPath);
  process.exit(1);
}

let content = fs.readFileSync(jsPath, 'utf8');
content = content.replace(/\nwasm\.__wbindgen_start\(\);\n/, '\n');
fs.writeFileSync(jsPath, content);
console.log('patched:', jsPath, '— removed __wbindgen_start() call');
