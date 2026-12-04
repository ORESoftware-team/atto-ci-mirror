import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdtempSync,rmSync,existsSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
const [compiler]=process.argv.slice(2);
assert.ok(compiler);
let executions=0;
const ok=(cmd,args)=>{
    const r=spawnSync(cmd,args,{encoding:'utf8',timeout:60000,maxBuffer:1024*1024});
    assert.ifError(r.error);assert.equal(r.signal,null,cmd);assert.equal(r.status,0,cmd+': '+r.stderr);return r;
};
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
        const input=join(dir,'case.atto'),ir=join(dir,'case.ll');
        rmSync(ir,{force:true});writeFileSync(input,source);
        ok(compiler,[input,'-o',ir,'--emit-llvm']);assert.ok(existsSync(ir));
        const irText=readFileSync(ir,'utf8');
        const wrapper=/^define i32 @main\(\) \{\nentry:\n  %answer = call i64 @(atto_func_\d+)\(\)\n  %code = trunc i64 %answer to i32\n  ret i32 %code\n\}/gm;
        const matches=[...irText.matchAll(wrapper)];assert.equal(matches.length,1);
        const symbol=matches[0][1],driver=join(dir,'observe.c');
        writeFileSync(driver,'#include <stdint.h>\n#include <inttypes.h>\n#include <stdio.h>\nextern int64_t '+symbol+'(void);\nint main(void){printf("%" PRId64 "\\n",'+symbol+'());return 0;}\n');
        digest.update(hash(source)).update(hash(irText));
        for(const opt of ['-O0','-O2']){
            const obj=join(dir,'case.o'),binary=join(dir,'case');
            rmSync(obj,{force:true});rmSync(binary,{force:true});
            ok('clang',['-x','ir',opt,'-c',ir,'-o',obj]);
            ok('objcopy',['--redefine-sym','main=atto_unused_main',obj]);
            ok('clang',[opt,driver,obj,'-o',binary]);
            const elf=readFileSync(binary);
            assert.equal(elf.subarray(0,5).toString('hex'),'7f454c4602');
            const r=ok(binary,[]);
            assert.equal(r.stderr,'');assert.equal(r.stdout,'0\n',opt);
            digest.update(hash(elf));executions++;
        }
        programs++;
    }
    assert.deepEqual(census,[121,41,162]);assert.equal(comparisons,648);assert.equal(programs,18);
    assert.equal(executions,36);
    console.log(JSON.stringify({programs,optimization_modes:2,executions,cases_per_mode:324,assertions_per_mode:comparisons,accepted:census[0],overflow:census[1],currency_mismatch:census[2],source_ir_elf_sha256:digest.digest('hex')}));
} finally {rmSync(dir,{recursive:true,force:true});}
