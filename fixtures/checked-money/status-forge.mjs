import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdtempSync,rmSync,existsSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
const [compiler,include]=process.argv.slice(2);assert.ok(compiler&&include);
let accepted=0,rejected=0;
const run=(cmd,args)=>{const r=spawnSync(cmd,args,{encoding:'utf8',timeout:60000,maxBuffer:1024*1024});assert.ifError(r.error);assert.equal(r.signal,null);return r;};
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
        const input=join(dir,'case.atto'),cpp=join(dir,'case.cpp'),elf=join(dir,'case');
        rmSync(cpp,{force:true});rmSync(elf,{force:true});writeFileSync(input,source);
        const result=run(compiler,[input,'-o',cpp]);
        const source_sha256=hash(source).toString('hex');digest.update(hash(source));
        if(result.status!==0){
            assert.equal(result.status,2);assert.ok(!existsSync(cpp));assert.ok(result.stderr.trim());
            rejected++;console.log(JSON.stringify({program:programs+1,source_sha256,outcome:'COMPILER_REJECTED',diagnostic:result.stderr.trim()}));
        }else{
            assert.ok(existsSync(cpp));
            const built=run('c++',['-std=c++20','-O2','-I',include,cpp,'-o',elf]);assert.equal(built.status,0,built.stderr);
            const guest=run(elf,[]);assert.equal(guest.status,0,guest.stderr);assert.equal(guest.stdout,'0\n');
            accepted++;console.log(JSON.stringify({program:programs+1,source_sha256,outcome:'GUEST_PASS',elf_sha256:hash(readFileSync(elf)).toString('hex')}));
        }
        programs++;
    }
    assert.deepEqual(census,[121,41,162]);assert.equal(comparisons,648);assert.equal(programs,18);
    assert.equal(accepted+rejected,18);
    console.log(JSON.stringify({programs,accepted,rejected,guest_assertions:accepted*36,source_sha256:digest.digest('hex')}));
    assert.equal(rejected,0,'unsupported guests are not parity passes');
} finally {rmSync(dir,{recursive:true,force:true});}
