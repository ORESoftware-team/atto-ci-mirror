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
// Explicit synthetic-corpus packaging experiment, not native compiler output.
// No code, type, function or global bytes are changed. Do not use on
// arbitrary external modules; both original and packaged artifacts are validated.
const header=Buffer.from([0,97,115,109,1,0,0,0]);
const leb=n=>{assert.ok(Number.isSafeInteger(n)&&n>=0&&n<=0xffffffff);const out=[];do{let b=n%128;n=Math.floor(n/128);out.push(b|(n?128:0));}while(n);return Buffer.from(out);};
function readLeb(bytes,p,end){
    let n=0;
    for(let i=0;i<5;i++){
        assert.ok(p<end,'truncated LEB');const b=bytes[p++];
        assert.ok(i!==4||b<=15,'oversized LEB');n+=(b&127)*2**(7*i);
        if(!(b&128))return [n,p];
    }
    throw Error('invalid LEB');
}
function sections(bytes){
    assert.ok(bytes.length<=1048576&&bytes.length>=8);
    assert.deepEqual(bytes.subarray(0,8),header);
    assert.ok(WebAssembly.validate(bytes),'invalid Wasm');
    let p=8;const out=[];
    while(p<bytes.length){
        const start=p,id=bytes[p++];const [len,q]=readLeb(bytes,p,bytes.length);p=q;
        assert.ok(len<=bytes.length-p,'section extent');
        out.push({id,payload:bytes.subarray(p,p+len),raw:bytes.subarray(start,p+len)});p+=len;
    }
    return out;
}
const section=(id,payload)=>Buffer.concat([Buffer.from([id]),leb(payload.length),payload]);
const memory=section(5,Buffer.from([1,1,1,1])); // one private page, min=max=1
const memoryExport=Buffer.from([6,109,101,109,111,114,121,2,0]);
function packageScalar(bytes){
    const sourceSections=sections(bytes);
    assert.ok(sourceSections.every(s=>[0,1,3,6,7,10].includes(s.id)),'unsupported input section');
    const mod=new WebAssembly.Module(bytes);
    assert.deepEqual(WebAssembly.Module.imports(mod),[]);
    const exports=WebAssembly.Module.exports(mod);
    assert.deepEqual(exports.map(e=>e.name+':'+e.kind).sort(),['main:function','panic_code:global']);
    const output=[header];let inserted=false,extended=false;
    for(const s of sourceSections){
        if(!inserted&&s.id!==0&&s.id>5){output.push(memory);inserted=true;}
        if(s.id===7){
            assert.ok(!extended);const [n,p]=readLeb(s.payload,0,s.payload.length);assert.equal(n,2);
            output.push(section(7,Buffer.concat([leb(n+1),s.payload.subarray(p),memoryExport])));extended=true;
        }else output.push(s.raw);
    }
    assert.ok(inserted&&extended);const packed=Buffer.concat(output);const packedSections=sections(packed);
    assert.equal(packedSections.filter(s=>s.id===5).length,1);
    assert.deepEqual(packedSections.find(s=>s.id===5).raw,memory);
    // Verify reversibility and exact preservation of every original section.
    const reversed=[header];
    for(const s of packedSections){
        if(s.id===5)continue;
        if(s.id===7){
            const [n,p]=readLeb(s.payload,0,s.payload.length);assert.equal(n,3);
            assert.deepEqual(s.payload.subarray(-memoryExport.length),memoryExport);
            reversed.push(section(7,Buffer.concat([leb(n-1),s.payload.subarray(p,-memoryExport.length)])));
        }else reversed.push(s.raw);
    }
    assert.deepEqual(Buffer.concat(reversed),bytes,'source artifact changed beyond declared packaging');
    const finalModule=new WebAssembly.Module(packed);assert.deepEqual(WebAssembly.Module.imports(finalModule),[]);
    assert.deepEqual(WebAssembly.Module.exports(finalModule).map(e=>e.name+':'+e.kind).sort(),['main:function','memory:memory','panic_code:global']);
    const instance=new WebAssembly.Instance(finalModule,{});assert.equal(instance.exports.memory.buffer.byteLength,65536);
    assert.throws(()=>instance.exports.memory.grow(1),RangeError);
    return packed;
}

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
let comparisons=0,programs=0,originalDenied=0,repeatDenied=0;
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
        const originalSha=hash(bytes).toString('hex');
        if(programs===0){
            const denial=execute(output,originalSha);
            assert.equal(denial.status,1);assert.equal(denial.stdout,'');
            assert.match(denial.stderr,/requires exactly one privately defined, bounded linear memory/);originalDenied++;
        }
        const packed=packageScalar(bytes);
        assert.throws(()=>packageScalar(packed),/unsupported input section/);repeatDenied++;
        const packagedModule=new WebAssembly.Module(packed);
        const packagedInstance=new WebAssembly.Instance(packagedModule,{});
        assert.equal(packagedInstance.exports.main(),0n);assert.equal(packagedInstance.exports.panic_code.value,0);
        writeFileSync(output,packed);
        const sha=hash(packed).toString('hex');
        verify(output,sha,0n);
        console.log(JSON.stringify({program:programs+1,outcome:'EXPLICIT_PACKAGED_WORKER_PASS',source_sha256:hash(source).toString('hex'),original_wasm_sha256:originalSha,packaged_wasm_sha256:sha}));
        programs++;
    }
    let observer=0;
    const input=join(dir,'control.atto'),output=join(dir,'control.wasm');
    for(const value of [lo,hi,4294967297n]){
        const bytes=compile(input,output,'pub fnc main(): int { return '+lit(value)+'; }');
        const packed=packageScalar(bytes);writeFileSync(output,packed);
        verify(output,hash(packed).toString('hex'),value);observer++;
    }
    const denied=execute(output,'0'.repeat(64));assert.equal(denied.status,1);assert.equal(denied.stdout,'');assert.ok(denied.stderr.trim());
    rmSync(output,{force:true});writeFileSync(input,'pub fnc main(): int { return missing_symbol; }');
    const bad=run(tool,[input,'-o',output]);assert.notEqual(bad.status,0);assert.ok(!existsSync(output));assert.ok(bad.stderr.trim());
    assert.deepEqual(census,[121,41,162]);assert.equal(comparisons,648);assert.equal(programs,18);assert.equal(observer,3);assert.equal(originalDenied,1);assert.equal(repeatDenied,18);
    console.log(JSON.stringify({programs,guest_assertions:comparisons,observer,original_memoryless_denial:originalDenied,repeat_packaging_denial:repeatDenied,digest_denial:1,invalid_source:1,source_sha256:digest.digest('hex')}));
} finally {rmSync(dir,{recursive:true,force:true});}
