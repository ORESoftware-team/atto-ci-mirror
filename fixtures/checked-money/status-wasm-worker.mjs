import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdtempSync,rmSync,existsSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
const [tool,host]=process.argv.slice(2);
assert.ok(tool&&host);
const cli=resolve(host,'scripts/run-guest.mjs');
const run=(cmd,args)=>{const r=spawnSync(cmd,args,{encoding:'utf8',timeout:60000,maxBuffer:4*1024*1024});assert.ifError(r.error);assert.equal(r.signal,null);return r;};
const compile=(input,output,source)=>{rmSync(output,{force:true});writeFileSync(input,source);const r=run(tool,[input,'-o',output]);assert.equal(r.status,0,r.stderr);assert.ok(existsSync(output));return readFileSync(output);};
const execute=(output,sha)=>run(process.execPath,[cli,'--wasm='+output,'--sha256='+sha,'--timeout-ms=10000']);
const verify=(output,sha,expected)=>{const r=execute(output,sha);assert.equal(r.status,0,r.stderr);assert.equal(r.stderr,'');const result=JSON.parse(r.stdout);assert.equal(result.value,expected.toString());assert.equal(result.resultType,'i64');assert.equal(result.admission.sha256,sha);assert.equal(result.admission.profile,'core-wasm.i64-v1');assert.equal(result.admission.imports,0);assert.equal(result.admission.hostCapabilities,0);};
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

        const input=join(dir,'case.atto'),output=join(dir,'case.wasm');
        const bytes=compile(input,output,source);assert.ok(WebAssembly.validate(bytes));
        const module=new WebAssembly.Module(bytes);assert.deepEqual(WebAssembly.Module.imports(module),[]);
        const instance=new WebAssembly.Instance(module,{});assert.equal(instance.exports.main(),0n);assert.equal(instance.exports.panic_code.value,0);
        const sha=hash(bytes).toString('hex');
        verify(output,sha,0n);
        console.log(JSON.stringify({program:programs+1,outcome:'WORKER_GUEST_PASS',source_sha256:hash(source).toString('hex'),wasm_sha256:sha}));
        programs++;
    }
    let observer=0;
    const input=join(dir,'control.atto'),output=join(dir,'control.wasm');
    for(const value of [lo,hi,4294967297n]){
        const bytes=compile(input,output,'pub fnc main(): int { return '+lit(value)+'; }');
        verify(output,hash(bytes).toString('hex'),value);observer++;
    }
    const denied=execute(output,'0'.repeat(64));assert.equal(denied.status,1);assert.equal(denied.stdout,'');assert.ok(denied.stderr.trim());
    rmSync(output,{force:true});writeFileSync(input,'pub fnc main(): int { return missing_symbol; }');
    const bad=run(tool,[input,'-o',output]);assert.notEqual(bad.status,0);assert.ok(!existsSync(output));assert.ok(bad.stderr.trim());
    assert.deepEqual(census,[121,41,162]);assert.equal(comparisons,648);assert.equal(programs,18);assert.equal(observer,3);
    console.log(JSON.stringify({programs,guest_assertions:comparisons,observer,digest_denial:1,invalid_source:1,source_sha256:digest.digest('hex')}));
} finally {rmSync(dir,{recursive:true,force:true});}
