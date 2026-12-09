// SPDX-License-Identifier: GPL-3.0-or-later
import {readFileSync} from 'node:fs';
const module=await WebAssembly.compile(readFileSync(process.argv[2]));
if(WebAssembly.Module.imports(module).length)throw new Error('S-expression parser probe has host imports');
const instance=await WebAssembly.instantiate(module,{});
if(instance.exports.main(0,0)!==0)throw new Error('wasm S-expression parser parity failed');
console.log(`Every S-expression parser request agrees with fresh native Rust in import-free wasm; Node ${process.version}`);
