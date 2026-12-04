import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdtempSync,rmSync,existsSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
const [profile,tool]=process.argv.slice(2);
assert.ok(['wasm','js-program','js-scalar'].includes(profile)&&tool);
const js=profile==='wasm'?null:await import(pathToFileURL(resolve(tool,'src/program-v2.mjs')).href);
let scalarDenials=0;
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
        digest.update(hash(source));
        if(profile==='wasm'){
            const input=join(dir,'case.atto'),output=join(dir,'case.wasm');
            rmSync(output,{force:true});writeFileSync(input,source);
            const r=spawnSync(tool,[input,'-o',output],{encoding:'utf8',timeout:60000,maxBuffer:1024*1024});
            assert.ifError(r.error);assert.equal(r.signal,null);assert.equal(r.status,0,r.stderr);
            assert.ok(existsSync(output));const bytes=readFileSync(output);
            assert.ok(WebAssembly.validate(bytes));const m=new WebAssembly.Module(bytes);
            assert.deepEqual(WebAssembly.Module.imports(m),[]);
            const g=new WebAssembly.Instance(m,{});
            assert.equal(g.exports.panic_code.value,0);assert.equal(g.exports.main(),0n);
            assert.equal(g.exports.panic_code.value,0);digest.update(hash(bytes));
        }else{
            // Scalar denial is a separate observed profile outcome, not a guest pass.
            if(profile==='js-scalar'){
                assert.throws(()=>js.compileAttoScalarV1(source),/scalar-v1 expression not yet supported: if/);
                scalarDenials++;
            }else{
                const esm=js.compileProgramV2(source);
                const g=await import('data:text/javascript;charset=utf-8,'+encodeURIComponent(esm));
                assert.equal(g.main(),0n);digest.update(hash(esm));
            }
        }
        console.log(JSON.stringify({profile,program:programs+1,outcome:profile==='js-scalar'?'EXPECTED_PROFILE_DENIAL':'GUEST_PASS',source_sha256:hash(source).toString('hex')}));
        programs++;
    }
    assert.deepEqual(census,[121,41,162]);assert.equal(comparisons,648);assert.equal(programs,18);
    assert.equal(scalarDenials,profile==='js-scalar'?18:0);
    console.log(JSON.stringify({profile,programs,fixture_cases:324,guest_assertions:profile==='js-scalar'?0:comparisons,scalarDenials,expected_census:census,source_artifact_sha256:digest.digest('hex')}));
} finally {rmSync(dir,{recursive:true,force:true});}
