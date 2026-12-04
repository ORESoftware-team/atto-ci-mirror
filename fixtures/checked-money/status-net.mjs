import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdtempSync,rmSync,existsSync,mkdirSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
const [root]=process.argv.slice(2);assert.ok(root);
const compiler=join(root,'compiler/Ores.Net.Compiler');
const host=join(root,'host/Ores.Net.NativeHost/Ores.Net.NativeHost.csproj');
const run=(args)=>{const r=spawnSync('dotnet',args,{cwd:root,encoding:'utf8',timeout:180000,maxBuffer:4*1024*1024});assert.ifError(r.error);assert.equal(r.signal,null);return r;};
const ok=(args)=>{const r=run(args);assert.equal(r.status,0,r.stdout+'\n'+r.stderr);return r;};
const cli=(...args)=>run(['run','--project',compiler,'-c','Release','--no-build','--',...args]);
let passed=0,rejected=0;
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
        const work=join(dir,'case-'+(programs+1));mkdirSync(work);
        const input=join(work,'case.atto'),dll=join(work,'OresGenerated.dll'),app=join(work,'app');
        writeFileSync(input,source);
        const source_sha256=hash(source).toString('hex');digest.update(hash(source));
        const checked=cli('check',input);
        const compiled=cli('compile',input,'--out',dll);
        if(checked.status!==0||compiled.status!==0){
            assert.equal(checked.status,1);assert.equal(compiled.status,1);
            assert.ok(!existsSync(dll));assert.ok(compiled.stderr.trim());
            rejected++;console.log(JSON.stringify({program:programs+1,source_sha256,outcome:'COMPILER_REJECTED',diagnostic:compiled.stderr.trim()}));
        }else{
            assert.ok(existsSync(dll));const cil_sha256=hash(readFileSync(dll)).toString('hex');
            ok(['build',host,'-c','Release','--no-incremental','-o',app,'-p:PublishAot=false','-p:SelfContained=false','-p:PublishTrimmed=false','-p:GeneratedAssembly='+dll]);
            assert.equal(hash(readFileSync(dll)).toString('hex'),cil_sha256);
            const guest=ok([join(app,'oreslang-app.dll')]);assert.equal(guest.stdout,'0\n');assert.equal(guest.stderr,'');
            passed++;console.log(JSON.stringify({program:programs+1,source_sha256,cil_sha256,outcome:'GUEST_PASS'}));
        }
        programs++;
    }
    assert.deepEqual(census,[121,41,162]);assert.equal(comparisons,648);assert.equal(programs,18);assert.equal(passed+rejected,18);
    console.log(JSON.stringify({programs,passed,rejected,guest_assertions:passed*36,source_sha256:digest.digest('hex')}));
    assert.equal(rejected,0,'unsupported guests are not parity passes');
    // The full-width value is observed from emitted guest code, not host arithmetic.
    for(const code of [1,2]){
        const work=join(dir,'observer-'+code);mkdirSync(work);const input=join(work,'negative.atto'),dll=join(work,'OresGenerated.dll'),app=join(work,'app');
        writeFileSync(input,'pub fnc main(): int { return '+code+'; }\n');
        const compiled=cli('compile',input,'--out',dll);assert.equal(compiled.status,0,compiled.stderr);
        ok(['build',host,'-c','Release','--no-incremental','-o',app,'-p:PublishAot=false','-p:SelfContained=false','-p:PublishTrimmed=false','-p:GeneratedAssembly='+dll]);
        const guest=ok([join(app,'oreslang-app.dll')]);assert.equal(guest.stdout,code+'\n');assert.equal(guest.stderr,'');
    }
    console.log('OBSERVER_NEGATIVE_PASS count=2');
} finally {rmSync(dir,{recursive:true,force:true});}
