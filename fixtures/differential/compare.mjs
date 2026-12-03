import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
const [work, oracle] = process.argv.slice(2);
const lines = readFileSync(oracle, 'utf8').trim().split('\n');
assert.equal(lines.length, 4);
const seen = new Set();
for (const line of lines) {
  const match = /^(debit|credit|conservation|signed_delta) (-?\d+)$/.exec(line);
  assert.ok(match, 'invalid reference output');
  const [, name, expected] = match;
  assert.ok(!seen.has(name));
  seen.add(name);
  const bytes = readFileSync(join(work, name + '.wasm'));
  assert.ok(WebAssembly.validate(bytes));
  const module = new WebAssembly.Module(bytes);
  assert.deepEqual(WebAssembly.Module.imports(module), []);
  const guest = new WebAssembly.Instance(module, {});
  assert.equal(guest.exports.main(), BigInt(expected));
  assert.equal(guest.exports.panic_code.value, 0);
  console.log('PASS Rust/Atto scalar ' + name + '=' + expected);
}
assert.equal(seen.size, 4);
