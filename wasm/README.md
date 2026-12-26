# woopwoop-wasm

Searches a [WoopWoop](https://github.com/Nosdesk/woopwoop) address pack from WebAssembly. The module is about 280 KB and has no imports, so a Cloudflare Worker can load it directly.

```sh
cargo build -p woopwoop-wasm --target wasm32-unknown-unknown --profile wasm
```

The whole pack sits in memory, and a Worker has 128 MB, so build a small one with `build-gnaf --states`. Victoria's is about 50 MB, going by the addresses in a pack of all Australia. Read it straight into the module's memory in large blocks, as an `ArrayBuffer` of the whole pack would hold it twice, and the default small chunks took several times the CPU in Cloudflare's local runtime:

```js
const object = await env.PACKS.get('vic.pack');
const size = object.size;
const p = wasm.alloc(size);
const reader = object.body.getReader({ mode: 'byob' });
let block = new ArrayBuffer(1024 * 1024);
let at = 0;
for (;;) {
  const { value, done } = await reader.readAtLeast(block.byteLength, new Uint8Array(block));
  if (value?.length) {
    if (at + value.length > size) throw new Error('pack is larger than expected');
    new Uint8Array(wasm.memory.buffer, p + at, value.length).set(value);
    at += value.length;
  }
  if (done) break;
  block = value.buffer;
}
if (at !== size) throw new Error('pack is incomplete');
const error = wasm.load(p, size); // 0, or the length of a message at result_ptr()
```

`load` takes the buffer over, so don't free it. To search, copy the address in as UTF-8 with `alloc`, call `search(p, length)`, and `free` it. The JSON is at `result_ptr()`, with the length `search` returned:

```json
{"found":[{"lat":-37.855,"lon":144.993,"precision":"house","label":"4 High Street, Windsor VIC 3181","locality":"Windsor","postcode":"3181","region":"VIC","place_confirmed":true,"source":"G-NAF August 2026"}]}
{"declined":"not_found"}
```

`precision` is `house`, `street` or `locality`. `declined` is `not_found`, `unreadable` or `postal_address`. If the read fails or a call ever traps, throw the instance away and make a new one, so a retry doesn't hold two packs. Do the same to change packs, as `load` keeps the old one until the new one is ready.
