import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdtempSync,rmSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
const [compiler]=process.argv.slice(2);assert.ok(compiler);
const run=(cmd,args)=>{const r=spawnSync(cmd,args,{encoding:'utf8',timeout:60000,maxBuffer:4*1024*1024});assert.ifError(r.error);assert.equal(r.signal,null);return r;};
const ok=(cmd,args)=>{const r=run(cmd,args);assert.equal(r.status,0,r.stderr);return r;};
let accepted=0,rejected=0,assertions=0,observer=0;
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
    for(const op of [0,1]) for(const a of values) for(let chunk=0;chunk<values.length;chunk+=2){
        let main='pub fnc main(): int {\n';
        for(const b of values.slice(chunk,chunk+2)) for(const same of [0,1]){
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

        const input=join(dir,'case.atto');writeFileSync(input,source);
        const compiled=run(compiler,['emit-call-asm','x86_64',input]);
        digest.update(hash(source));programs++;
        if(compiled.status!==0){
            assert.equal(compiled.status,1);assert.equal(compiled.stdout,'');assert.ok(compiled.stderr.trim());
            rejected++;console.log(JSON.stringify({program:programs,outcome:'COMPILER_REJECTED',source_sha256:hash(source).toString('hex'),diagnostic:compiled.stderr.trim()}));
            continue;
        }
        assert.equal(compiled.stderr,'');assert.ok(compiled.stdout.length);
        assert.equal(ok(compiler,['emit-call-asm','x86_64',input]).stdout,compiled.stdout);
        const elf=linkRun(compiled.stdout,0n);accepted++;assertions+=values.slice(chunk,chunk+2).length*4;
        console.log(JSON.stringify({program:programs,outcome:'NATIVE_GUEST_PASS',source_sha256:hash(source).toString('hex'),asm_sha256:hash(compiled.stdout).toString('hex'),elf_sha256:hash(elf).toString('hex')}));
    }
    for(const expected of [lo,hi,4294967297n]){
        const input=join(dir,'observer.atto');writeFileSync(input,'pub fnc main(): int { return '+lit(expected)+'; }');
        const compiled=ok(compiler,['emit-call-asm','x86_64',input]);linkRun(compiled.stdout,expected);observer++;
    }
    const bad=join(dir,'bad.atto');writeFileSync(bad,'pub fnc main(): int { return missing_symbol; }');
    const denied=run(compiler,['emit-call-asm','x86_64',bad]);assert.equal(denied.status,1);assert.equal(denied.stdout,'');assert.ok(denied.stderr.trim());
    assert.deepEqual(census,[121,41,162]);assert.equal(comparisons,648);assert.equal(programs,90);assert.equal(accepted+rejected,90);assert.equal(observer,3);
    console.log(JSON.stringify({programs,accepted,rejected,guest_assertions:assertions,observer,invalid_source:1,source_sha256:digest.digest('hex')}));
    assert.equal(rejected,0,'compiler admission gaps are not parity passes');assert.equal(assertions,648);
}finally{rmSync(dir,{recursive:true,force:true});}
function linkRun(assembly,expected){
    const asm=join(dir,'case.s'),driver=join(dir,'driver.cpp'),exe=join(dir,'guest');writeFileSync(asm,assembly);
    writeFileSync(driver,'#include <cstdint>\n#include <iostream>\nextern "C" std::int64_t oresforge_entry();\nint main(){std::cout << oresforge_entry() << "\\n";}\n');
    ok('c++',['-std=c++20','-Wall','-Wextra','-Werror','-x','assembler',asm,'-x','c++',driver,'-o',exe]);
    const elf=readFileSync(exe);assert.equal(elf.subarray(0,5).toString('hex'),'7f454c4602');
    const r=ok(exe,[]);assert.equal(r.stdout,expected.toString()+'\n');assert.equal(r.stderr,'');return elf;
}
