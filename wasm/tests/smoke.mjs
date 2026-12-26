// Runs the built module as a Worker would: node smoke.mjs <module.wasm> <pack>
// The pack is built from addresses.txt.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const [, , wasmPath, packPath] = process.argv;
const module = new WebAssembly.Module(readFileSync(wasmPath));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'the module needs no imports');
const wasm = new WebAssembly.Instance(module).exports;

const put = (bytes) => {
  const p = wasm.alloc(bytes.length);
  new Uint8Array(wasm.memory.buffer, p, bytes.length).set(bytes);
  return p;
};
const result = (len) => new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, wasm.result_ptr(), len));
const load = (bytes) => result(wasm.load(put(bytes), bytes.length));
const search = (text) => {
  const bytes = new TextEncoder().encode(text);
  const p = put(bytes);
  const len = wasm.search(p, bytes.length);
  wasm.free(p, bytes.length);
  return len ? JSON.parse(result(len)) : null;
};

assert.equal(search('4 High St, Windsor'), null, 'nothing is found before a pack is loaded');
const pack = readFileSync(packPath);
assert.match(load(pack.subarray(0, 50)), /invalid pack/);
assert.match(load(pack.subarray(0, pack.length - 1)), /invalid pack/);
assert.equal(load(pack), '');

const { found } = search('4 High St, Windsor VIC 3181');
assert.equal(found[0].precision, 'house');
assert.equal(found[0].label, '4 High Street, Windsor VIC 3181');
assert.equal(found[0].lat, -37.855);
assert.equal(found[0].place_confirmed, true);
assert.equal(found[0].source, 'smoke test');
assert.deepEqual(search('PO Box 12, Windsor'), { declined: 'postal_address' });
assert.deepEqual(search('12 Macquarie St, Sydney'), { declined: 'not_found' });
assert.equal(JSON.parse(result(wasm.search(0, 0))).declined, 'unreadable');
console.log('wasm smoke test passed');
