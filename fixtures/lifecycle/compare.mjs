import assert from 'node:assert/strict';
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { join } from 'node:path';

const [compiler, work, expected] = process.argv.slice(2);
const reducer = readFileSync(new URL('./reducer.atto', import.meta.url), 'utf8');
const lines = readFileSync(expected, 'utf8').trim().split('\n');
assert.equal(lines.length, 252);
const seen = new Set();
let pairs = 0, histories = 0;
for (const line of lines) {
  const fields = line.split(' ');
  const [kind, ...raw] = fields;
  assert.ok(raw.every(x => /^-?\d+$/.test(x)));
  const args = raw.slice(0, -1);
  const result = BigInt(raw.at(-1));
  assert.ok(args.every(x => Number(x) >= -1 && Number(x) <= 4));
  const key = kind + ':' + args.join(',');
  assert.ok(!seen.has(key));
  seen.add(key);
  let main;
  if (kind === 'pair') {
    assert.equal(args.length, 2);
    pairs++;
    main = 'pub fnc main(): int { return transition(' + args.join(',') + '); }';
  } else {
    assert.equal(kind, 'history');
    assert.equal(args.length, 3);
    histories++;
    main = 'pub fnc main(): int { val int a = apply_transition(0,' + args[0] +
      '); val int b = apply_transition(a,' + args[1] +
      '); val int c = apply_transition(b,' + args[2] +
      '); return a * 100 + b * 10 + c; }';
  }
  const src = join(work, 'case-' + seen.size + '.atto');
  const out = join(work, 'case-' + seen.size + '.wasm');
  writeFileSync(src, reducer + '\n' + main + '\n');
  const run = spawnSync(compiler, [src, '-o', out], { encoding: 'utf8', timeout: 30000 });
  assert.equal(run.status, 0, key + '\n' + run.stderr);
  const bytes = readFileSync(out);
  assert.ok(WebAssembly.validate(bytes));
  const mod = new WebAssembly.Module(bytes);
  assert.deepEqual(WebAssembly.Module.imports(mod), []);
  const guest = new WebAssembly.Instance(mod, {});
  assert.equal(guest.exports.main(), result, key);
  assert.equal(guest.exports.panic_code.value, 0, key);
  const hash = b => createHash('sha256').update(b).digest('hex');
  console.log('PASS ' + key + '=' + result + ' source=' + hash(readFileSync(src)) + ' wasm=' + hash(bytes));
}
assert.equal(pairs, 36);
assert.equal(histories, 216);
const neg = join(work, 'negative.atto');
const output = join(work, 'negative.wasm');
writeFileSync(neg, 'pub fnc main(): int { val int chosen = match true over on true -> { return false; } on false -> { return 7; } end; return chosen; }\n');
const rejection = spawnSync(compiler, [neg, '-o', output], { encoding: 'utf8', timeout: 30000 });
assert.equal(rejection.status, 1, rejection.stderr);
assert.ok(rejection.stderr.includes('E_TYPE'), rejection.stderr);
assert.ok(!existsSync(output));
console.log('PASS transaction reducer pairs=36 histories=216 negative=E_TYPE');
