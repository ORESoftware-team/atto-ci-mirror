import assert from 'node:assert/strict';
import {readFileSync, writeFileSync, mkdtempSync, rmSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';

const [compiler, oracle] = process.argv.slice(2);
assert.ok(compiler && oracle);
const ref = spawnSync(oracle, [], {encoding:'utf8', timeout:30000});
assert.ifError(ref.error);
assert.equal(ref.status, 0, ref.stderr);
const rows = ref.stdout.trim().split('\n').map(line => line.split(' '));
assert.equal(rows.length, 384);
assert.equal(new Set(rows.map(row => row.slice(1).join(' '))).size, rows.length);
const source = readFileSync('src/amount_reducer.atto','utf8') + '\n' +
    readFileSync('src/history_reducer.atto','utf8');
const dir = mkdtempSync(join(tmpdir(),'payment-history-'));
const digest = createHash('sha256');
const names = ['a','c','l','s','r'];
let steps = 0;
try {
    for (const [index, row] of rows.entries()) {
        assert.ok(row.every(v => /^-?\d+$/.test(v)));
        assert.ok(row.length >= 5 && row.length <= 13 && row.length % 2 === 1);
        const [expected, ...commands] = row;
        let program = source + '\npub fnc main(): int {\n';
        for (const name of names) program += '    const '+name+'0 = 0;\n';
        program += '    const witness0 = 0;\n';
        let step = 0;
        for (let i=0; i<commands.length; i+=2) {
            const kind = Number(commands[i]), amount = Number(commands[i+1]);
            assert.ok(Number.isInteger(kind) && kind>=1 && kind<=5);
            assert.ok(Number.isInteger(amount) && amount>=0 && amount<=11);
            const next = step+1;
            const args = [kind, ...names.map(name=>name+step), amount];
            program += '    const d'+next+' = decide_amount('+args.join(', ')+');\n';
            for (const [field,name] of names.entries()) {
                program += '    const '+name+next+' = next_amount('+[kind,field+1,name+step,'d'+next].join(', ')+');\n';
            }
            program += '    const witness'+next+' = witness'+step+' * 32 + d'+next+' + 1;\n';
            step = next;
        }
        let result = 'witness'+step;
        for (const name of names) result = '('+result+' * 32 + '+name+step+')';
        program += '    return '+result+';\n}\n';
        const input = join(dir,'history.atto'), output = join(dir,'history.wasm');
        rmSync(output,{force:true});
        writeFileSync(input,program);
        const built = spawnSync(compiler,[input,'-o',output],{encoding:'utf8',timeout:30000});
        assert.ifError(built.error);
        assert.equal(built.status,0,'history '+index+': '+built.stderr);
        const bytes = readFileSync(output);
        assert.ok(WebAssembly.validate(bytes));
        const mod = new WebAssembly.Module(bytes);
        assert.deepEqual(WebAssembly.Module.imports(mod),[]);
        const guest = new WebAssembly.Instance(mod,{});
        assert.equal(guest.exports.main(),BigInt(expected),'history '+index+': '+commands.join(' '));
        assert.equal(guest.exports.panic_code.value,0);
        digest.update(createHash('sha256').update(program).digest());
        digest.update(createHash('sha256').update(bytes).digest());
        steps += step;
    }
    assert.equal(steps,1664);
    console.log(JSON.stringify({scope:'bounded_sequential_confirmed_histories',histories:rows.length,transitions:steps,guest_source_and_artifact_digest:digest.digest('hex'),oracle_sha256:createHash('sha256').update(ref.stdout).digest('hex')}));
} finally {
    rmSync(dir,{recursive:true,force:true});
}
