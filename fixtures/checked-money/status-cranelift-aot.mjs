import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdtempSync,rmSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
const [compiler]=process.argv.slice(2);assert.ok(compiler);
const run=(cmd,args)=>{const r=spawnSync(cmd,args,{timeout:60000,maxBuffer:4*1024*1024});assert.ifError(r.error);assert.equal(r.signal,null);return r;};
const ok=(cmd,args)=>{const r=run(cmd,args);assert.equal(r.status,0,r.stderr.toString());return r;};
let executions=0,assertions=0,maxTokens=0;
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
        const tokens=main.match(/[A-Za-z_][A-Za-z_0-9]*|[0-9]+|[(){}\[\]:,;+\-*/=!|^&<>]/g).length;
        assert.ok(tokens<=512);maxTokens=Math.max(maxTokens,tokens);
        const input=join(dir,'case.atto'),obj=join(dir,'case.o'),driver=join(dir,'driver.c'),exe=join(dir,'guest');writeFileSync(input,source);
        const compiled=ok(compiler,['emit-object',input]);assert.equal(compiled.stderr.length,0);
        const bytes=compiled.stdout;assert.equal(bytes.subarray(0,5).toString('hex'),'7f454c4602');writeFileSync(obj,bytes);
        writeFileSync(driver,'#include <stdint.h>\nextern int32_t oreslang_scalar_entry(int64_t,int64_t,int64_t,int64_t,int64_t*);\nint main(void){int64_t value=-99;int32_t status=oreslang_scalar_entry(0,0,0,0,&value);return status!=0?3:value!=0?4:0;}\n');
        for(const opt of ['-O0','-O2']){
          ok('cc',['-std=c11','-Wall','-Wextra','-Werror',opt,driver,obj,'-o',exe]);
          const elf=readFileSync(exe);assert.equal(elf.subarray(0,5).toString('hex'),'7f454c4602');
          const guest=ok(exe,[]);assert.equal(guest.stdout.length+guest.stderr.length,0);
          executions++;assertions+=values.slice(chunk,chunk+2).length*4;
          console.log(JSON.stringify({program:programs+1,opt,outcome:'NATIVE_GUEST_PASS',source_sha256:hash(source).toString('hex'),object_sha256:hash(bytes).toString('hex'),elf_sha256:hash(elf).toString('hex')}));
        }
        digest.update(hash(source));programs++;
    }
    // Distinguish status/result and verify checked error does not write the result.
    const controls=[
      ['pub fnc f(int n): int { return n; } pub fnc main(): int { return f(1); }',0,1],
      ['pub fnc f(int n): int { return n; } pub fnc main(): int { return f(2); }',0,2],
      ['pub fnc f(int n): int { return n+1; } pub fnc main(): int { return f(9223372036854775807); }',1,-99]
    ];
    let observer=0;
    for(const [source,status,value] of controls){
      const input=join(dir,'control.atto'),obj=join(dir,'control.o'),driver=join(dir,'control.c'),exe=join(dir,'control');writeFileSync(input,source);
      const r=ok(compiler,['emit-object',input]);writeFileSync(obj,r.stdout);
      writeFileSync(driver,'#include <stdint.h>\nextern int32_t oreslang_scalar_entry(int64_t,int64_t,int64_t,int64_t,int64_t*);\nint main(void){int64_t value=-99;int32_t status=oreslang_scalar_entry(0,0,0,0,&value);return status!='+status+' || value!='+value+';}\n');
      for(const opt of ['-O0','-O2']){ok('cc',[opt,driver,obj,'-o',exe]);ok(exe,[]);observer++;}
    }
    const bad=join(dir,'invalid.atto');writeFileSync(bad,'pub fnc f(int n): int { return missing_symbol; } pub fnc main(): int { return f(1); }');
    const rejected=run(compiler,['emit-object',bad]);assert.equal(rejected.status,1);assert.equal(rejected.stdout.length,0);assert.ok(rejected.stderr.length);
    assert.deepEqual(census,[121,41,162]);assert.equal(comparisons,648);assert.equal(programs,90);assert.equal(executions,180);assert.equal(assertions,1296);assert.equal(observer,6);
    console.log(JSON.stringify({programs,executions,assertions,maxTokens,observer,invalid:1,source_sha256:digest.digest('hex')}));
}finally{rmSync(dir,{recursive:true,force:true});}
