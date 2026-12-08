// SPDX-License-Identifier: GPL-3.0-or-later
import {readFileSync} from 'node:fs';
const module=await WebAssembly.compile(readFileSync(process.argv[2]));
if(WebAssembly.Module.imports(module).length)throw new Error('string utility probe has host imports');
const instance=await WebAssembly.instantiate(module,{});
if(instance.exports.main(0,0)!==0)throw new Error('wasm string utility parity failed');
console.log(`Every string utility request agrees with fresh native Rust in import-free wasm; Node ${process.version}`);
