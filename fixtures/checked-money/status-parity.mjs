import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdtempSync,rmSync,existsSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
const [attoc,jsRoot]=process.argv.slice(2);
assert.ok(attoc&&jsRoot);
const {compileAttoScalarV1}=await import(pathToFileURL(resolve(jsRoot,'src/atto-scalar-v1.mjs')).href);
const lo=-(1n<<63n),hi=(1n<<63n)-1n;
const values=[lo,lo+1n,-1000000n,-1n,0n,1n,1000000n,hi-1n,hi];
const lit=n=>n===lo?'(-9223372036854775807 - 1)':'('+n+')';
const prefix=`pub fnc status(int a,int b,int op,int same): int {
    if same eq 0 { return 2; }
    if op eq 0 {
        if b > 0 { if a > 9223372036854775807 - b { return 1; } }
        if b < 0 { if a < (-9223372036854775807 - 1) - b { return 1; } }
    } else {
        if b > 0 { if a < (-9223372036854775807 - 1) + b { return 1; } }
        if b < 0 { if a > 9223372036854775807 + b { return 1; } }
    }
    return 0;
}
pub fnc checked_value(int a,int b,int op,int same): int {
    if status(a,b,op,same) eq 0 {
        if op eq 0 { return a + b; }
        return a - b;
    }
    return 0;
}
`;
const dir=mkdtempSync(join(tmpdir(),'checked-money-status-'));
const census=[0,0,0],digest=createHash('sha256');
let comparisons=0,programs=0;
const hash=x=>createHash('sha256').update(x).digest();
try {
    for(const op of [0,1]) for(const a of values){
        let main='pub fnc main(): int {\n';
        for(const b of values) for(const same of [0,1]){
            const exact=op===0?a+b:a-b;
            const status=same===0?2:exact<lo||exact>hi?1:0;
            const value=status===0?exact:0n;
            census[status]++;
            const args=[lit(a),lit(b),op,same].join(',');
            main+='if (status('+args+') eq '+status+') eq false { return 1; }\n';
            main+='if (checked_value('+args+') eq '+lit(value)+') eq false { return 2; }\n';
            comparisons+=2;
        }
        const source=prefix+main+'return 0;\n}\n';
        const input=join(dir,'case.atto'),output=join(dir,'case.wasm');
        rmSync(output,{force:true});writeFileSync(input,source);
        const r=spawnSync(attoc,[input,'-o',output],{encoding:'utf8',timeout:60000,maxBuffer:1024*1024});
        assert.ifError(r.error);assert.equal(r.status,0,r.stderr);assert.ok(existsSync(output));
        const bytes=readFileSync(output);
        assert.ok(WebAssembly.validate(bytes));const m=new WebAssembly.Module(bytes);
        assert.deepEqual(WebAssembly.Module.imports(m),[]);
        const guest=new WebAssembly.Instance(m,{});
        assert.equal(guest.exports.panic_code.value,0);
        assert.equal(guest.exports.main(),0n);
        assert.equal(guest.exports.panic_code.value,0);
        const esm=compileAttoScalarV1(source);
        const j=await import('data:text/javascript;charset=utf-8,'+encodeURIComponent(esm));
        assert.equal(j.main(),0n);
        digest.update(hash(source)).update(hash(bytes)).update(hash(esm));
        programs++;
    }
    assert.deepEqual(census,[121,41,162]);assert.equal(comparisons,648);assert.equal(programs,18);
    console.log(JSON.stringify({programs_per_backend:programs,cases_per_backend:324,assertions_per_backend:comparisons,accepted:census[0],overflow:census[1],currency_mismatch:census[2],source_wasm_esm_sha256:digest.digest('hex')}));
} finally {rmSync(dir,{recursive:true,force:true});}
