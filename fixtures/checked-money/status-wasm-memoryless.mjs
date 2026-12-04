import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdtempSync,rmSync,existsSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
const [compiler]=process.argv.slice(2);assert.ok(compiler);
const header=[0,97,115,109,1,0,0,0];
// Independent structural admission for this closed, integer-only corpus.
// Engine validation checks section order/types; the whitelist also excludes
// unexported memory, tables, imports, start functions, and data sections.
function inspect(bytes){
    assert.ok(WebAssembly.validate(bytes),'invalid Wasm');
    assert.deepEqual([...bytes.subarray(0,8)],header);
    let p=8;const seen=new Set();
    while(p<bytes.length){
        const id=bytes[p++];assert.ok([0,1,3,6,7,10].includes(id),'forbidden section '+id);
        if(id!==0){assert.ok(!seen.has(id),'duplicate section');seen.add(id);}
        let length=0,byte=0;
        for(let i=0;i<5;i++){
            assert.ok(p<bytes.length,'truncated section size');byte=bytes[p++];
            assert.ok(i!==4||byte<=15,'section length overflow');
            length+=(byte&127)*2**(7*i);
            if(!(byte&128))break;
        }
        assert.ok(!(byte&128)&&length<=bytes.length-p,'invalid extent');p+=length;
    }
    const mod=new WebAssembly.Module(bytes);
    assert.deepEqual(WebAssembly.Module.imports(mod),[]);
    assert.ok(!WebAssembly.Module.exports(mod).some(e=>e.kind==='memory'||e.kind==='table'));
    return mod;
}
let controls=0;
const deniedSections=[[5,3,1,0,1],[4,4,1,0x70,0,1],[2,8,1,1,120,1,121,2,0,1]];
for(const section of deniedSections){
    const bytes=Uint8Array.from([...header,...section]);
    assert.ok(WebAssembly.validate(bytes),'negative structural control must be valid Wasm');
    assert.throws(()=>inspect(bytes),/forbidden section/);controls++;
}
assert.throws(()=>inspect(Uint8Array.from([...header,5,128])),/invalid Wasm/);controls++;
function compile(input,output,source){
    rmSync(output,{force:true});writeFileSync(input,source);
    const r=spawnSync(compiler,[input,'-o',output],{encoding:'utf8',timeout:60000});
    assert.ifError(r.error);assert.equal(r.signal,null);assert.equal(r.status,0,r.stderr);assert.ok(existsSync(output));return readFileSync(output);
}
let modules=0,replays=0,observer=0;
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
        const bytes=compile(input,output,source);
        const repeat=compile(input,output,source);assert.deepEqual(repeat,bytes);
        const mod=inspect(bytes);modules++;
        for(let n=0;n<3;n++){
            const guest=new WebAssembly.Instance(mod,{});
            assert.equal(guest.exports.main(),0n);
            assert.equal(guest.exports.panic_code.value,0);replays++;
        }
        console.log(JSON.stringify({program:programs+1,outcome:'MEMORYLESS_GUEST_PASS',source_sha256:hash(source).toString('hex'),wasm_sha256:hash(bytes).toString('hex')}));
        programs++;
    }
    for(const expected of [lo,hi,4294967297n]){
        const bytes=compile(join(dir,'control.atto'),join(dir,'control.wasm'),'pub fnc main(): int { return '+lit(expected)+'; }');
        const g=new WebAssembly.Instance(inspect(bytes),{});
        assert.equal(g.exports.main(),expected);assert.equal(g.exports.panic_code.value,0);observer++;
    }
    assert.deepEqual(census,[121,41,162]);assert.equal(comparisons,648);assert.equal(programs,18);
    assert.equal(modules,18);assert.equal(replays,54);assert.equal(observer,3);assert.equal(controls,4);
    console.log(JSON.stringify({programs,modules,replays,guest_assertions_per_replay:comparisons,assertion_executions:comparisons*3,structural_negative_controls:controls,observer,source_sha256:digest.digest('hex')}));
} finally {rmSync(dir,{recursive:true,force:true});}
