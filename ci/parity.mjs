// CI-only harness: expected values come from real pinned Rust payment code.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync, existsSync, mkdtempSync, rmSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const [compiler, oracle] = process.argv.slice(2);
assert.ok(compiler && oracle);
const ref = spawnSync(oracle, [], {encoding:'utf8', timeout:30000});
assert.ifError(ref.error);
assert.equal(ref.status, 0, ref.stderr);
const rows = ref.stdout.trim().split('\n').map(line => line.split(' '));
assert.equal(rows.length, 270);
assert.equal(new Set(rows.map(r => r.slice(0,7).join(' '))).size, 270);
const source = readFileSync('src/amount_reducer.atto','utf8');
const dir = mkdtempSync(join(tmpdir(),'payment-parity-'));
let accepted = 0, rejected = 0;
const digest = createHash('sha256');
try {
    for (const [index, row] of rows.entries()) {
        assert.equal(row.length, 8);
        assert.ok(row.every(v => /^-?\d+$/.test(v)));
        const [kind, a, c, l, s, r, n, expected] = row;
        const input = join(dir, 'case.atto');
        const output = join(dir, 'case.wasm');
        rmSync(output, {force:true});
        const program = source + '\npub fnc main(): int { return decide_amount(' + [kind,a,c,l,s,r,n].join(', ') + '); }\n';
        writeFileSync(input, program);
        const result = spawnSync(compiler,[input,'-o',output],{encoding:'utf8',timeout:30000});
        assert.ifError(result.error);
        assert.equal(result.status,0,'case '+index+': '+result.stderr);
        assert.ok(existsSync(output));
        const bytes = readFileSync(output);
        assert.ok(WebAssembly.validate(bytes));
        const module = new WebAssembly.Module(bytes);
        assert.deepEqual(WebAssembly.Module.imports(module),[]);
        const guest = new WebAssembly.Instance(module,{});
        const value = guest.exports.main();
        assert.equal(value,BigInt(expected),'case '+index+': '+row.join(' '));
        assert.equal(guest.exports.panic_code.value,0);
        if (value === -1n) rejected++; else accepted++;
        digest.update(createHash('sha256').update(program).digest());
        digest.update(createHash('sha256').update(bytes).digest());
    }
    assert.ok(accepted > 0 && rejected > 0);
    console.log(JSON.stringify({scope:'bounded_amount_decision',cases:rows.length,accepted,rejected,guest_source_and_artifact_digest:digest.digest('hex'),oracle_sha256:createHash('sha256').update(ref.stdout).digest('hex')}));
} finally {
    rmSync(dir,{recursive:true,force:true});
}
