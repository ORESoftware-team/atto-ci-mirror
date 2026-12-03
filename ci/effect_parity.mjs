import assert from 'node:assert/strict';
import { readFileSync, writeFileSync, mkdtempSync, rmSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const [compiler, oracle] = process.argv.slice(2);
const ref = spawnSync(oracle, [], {encoding:'utf8',timeout:30000});
assert.ifError(ref.error);
assert.equal(ref.status,0,ref.stderr);
const rows = ref.stdout.trim().split('\n');
assert.equal(rows.length,480);
const source = readFileSync('src/effect_admission.atto','utf8');
const dir = mkdtempSync(join(tmpdir(),'payment-effect-'));
const seen = new Set();
const counts = new Map();
const digest = createHash('sha256');
try {
    for (const row of rows) {
        const fields = row.split(' ');
        assert.equal(fields.length,6);
        assert.ok(fields.every(v => /^-?\d+$/.test(v)));
        const args = fields.slice(0,5);
        const expected = BigInt(fields[5]);
        const key = args.join(',');
        assert.ok(!seen.has(key));
        seen.add(key);
        const input = join(dir,'case.atto');
        const output = join(dir,'case.wasm');
        rmSync(output,{force:true});
        const program = source + '\npub fnc main(): int { return observe_effect(' + key + '); }\n';
        writeFileSync(input,program);
        const result = spawnSync(compiler,[input,'-o',output],{encoding:'utf8',timeout:30000});
        assert.ifError(result.error);
        assert.equal(result.status,0,key+': '+result.stderr);
        const bytes = readFileSync(output);
        assert.ok(WebAssembly.validate(bytes));
        const module = new WebAssembly.Module(bytes);
        assert.deepEqual(WebAssembly.Module.imports(module),[]);
        const guest = new WebAssembly.Instance(module,{});
        assert.equal(guest.exports.main(),expected,key);
        assert.equal(guest.exports.panic_code.value,0,key);
        counts.set(String(expected),(counts.get(String(expected))??0)+1);
        digest.update(createHash('sha256').update(program).digest());
        digest.update(createHash('sha256').update(bytes).digest());
    }
    assert.equal(seen.size,480);
    for(const code of [1,2,3,4,5,-1,-2,-3,-4,-5,-6,-7]) assert.ok(counts.has(String(code)),String(code));
    console.log(JSON.stringify({scope:'bounded_effect_admission',cases:seen.size,outcomes:Object.fromEntries(counts),guest_source_and_artifact_digest:digest.digest('hex'),oracle_sha256:createHash('sha256').update(ref.stdout).digest('hex')}));
} finally {
    rmSync(dir,{recursive:true,force:true});
}
