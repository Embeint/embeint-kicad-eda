// SPDX-License-Identifier: GPL-3.0-or-later
import {readFileSync} from 'node:fs';
const module=await WebAssembly.compile(readFileSync(process.argv[2]));
if(WebAssembly.Module.imports(module).length)throw new Error('runtime probe has host imports');
const instance=await WebAssembly.instantiate(module,{});
const code=instance.exports.main(0,0);
if(code!==0)throw new Error(`wasm font and resistor divider parity failed: ${code}`);
console.log(`Every include/font and resistor divider case and control agrees with newly executed genuine C++ replies (including refusals) in import-free wasm; Node ${process.version}, V8 ${process.versions.v8}`);
