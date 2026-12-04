import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdtempSync,rmSync,existsSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
const [compiler,optTool,clangTool]=process.argv.slice(2);
assert.ok(compiler&&optTool&&clangTool);
let verified=0, optimized=0, negative=0;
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
        // Full-width comparisons run INSIDE the guest. Its only returns are
        // 0 (pass), 1 (status mismatch), 2 (value mismatch). Preserve emitted
        // IR and invoke its actual process entry; no internal-symbol linking.
        digest.update(hash(source)).update(hash(irText));
        ok(optTool,['-passes=verify','-disable-output',ir]);verified++;
        const optimizedIr=join(dir,'case-opt.ll');rmSync(optimizedIr,{force:true});
        ok(optTool,['-passes=default<O2>,verify','-S',ir,'-o',optimizedIr]);
        ok(optTool,['-passes=verify','-disable-output',optimizedIr]);verified++;
        const optExe=join(dir,'opt-case');rmSync(optExe,{force:true});
        ok(clangTool,['-x','ir','-O0',optimizedIr,'-o',optExe]);
        const optElf=readFileSync(optExe);
        assert.equal(optElf.subarray(0,5).toString('hex'),'7f454c4602');
        const optRun=ok(optExe,[]);assert.equal(optRun.stdout,'');assert.equal(optRun.stderr,'');
        optimized++;
        console.log(JSON.stringify({program:programs+1,outcome:'VERIFIED_OPT_IR_GUEST_PASS',source_sha256:hash(source).toString('hex'),ir_sha256:hash(irText).toString('hex'),optimized_ir_sha256:hash(readFileSync(optimizedIr)).toString('hex'),elf_sha256:hash(optElf).toString('hex')}));

        for(const opt of ['-O0','-O2']){
            const binary=join(dir,'case');
            rmSync(binary,{force:true});
            ok(clangTool,['-x','ir',opt,ir,'-o',binary]);
            const elf=readFileSync(binary);
            assert.equal(elf.subarray(0,5).toString('hex'),'7f454c4602');
            const r=ok(binary,[]);
            assert.equal(r.stderr,'');assert.equal(r.stdout,'',opt);
            digest.update(hash(elf));executions++;
            console.log(JSON.stringify({program:programs+1,opt,source_sha256:hash(source).toString('hex'),ir_sha256:hash(irText).toString('hex'),elf_sha256:hash(elf).toString('hex'),outcome:'GUEST_PASS'}));
        }
        programs++;
    }
    // Independently prove the process observer distinguishes both failure codes.
    for(const code of [1,2]){
        const input=join(dir,'negative.atto'),ir=join(dir,'negative.ll'),binary=join(dir,'negative');
        writeFileSync(input,'pub fnc main(): int { return '+code+'; }\n');
        rmSync(ir,{force:true});ok(compiler,[input,'-o',ir,'--emit-llvm']);
        for(const opt of ['-O0','-O2']){
            rmSync(binary,{force:true});ok(clangTool,['-x','ir',opt,ir,'-o',binary]);
            const r=spawnSync(binary,[],{encoding:'utf8',timeout:60000});
            assert.ifError(r.error);assert.equal(r.signal,null);assert.equal(r.status,code);
            assert.equal(r.stdout,'');assert.equal(r.stderr,'');
        }
    }
    // Invalid IR controls are verifier-specific; not Atto compiler exploits.
    const invalid=[
      {name:'dominance',diagnostic:/does not dominate/i,ir:'define i64 @f(i1 %c) {\nentry:\n br i1 %c, label %left, label %right\nleft:\n %v = add i64 1, 2\n br label %exit\nright:\n br label %exit\nexit:\n ret i64 %v\n}\n'},
      {name:'phi-predecessor',diagnostic:/PHI node entries do not match predecessors|PHINode should have one entry for each predecessor/i,ir:'define i64 @f(i1 %c) {\nentry:\n br i1 %c, label %left, label %right\nleft:\n br label %exit\nright:\n br label %exit\nexit:\n %p = phi i64 [ 1, %left ]\n ret i64 %p\n}\n'}
    ];
    for(const control of invalid){
      const path=join(dir,control.name+'.ll');writeFileSync(path,control.ir);
      const r=spawnSync(optTool,['-passes=verify','-disable-output',path],{encoding:'utf8',timeout:60000});
      assert.ifError(r.error);assert.notEqual(r.status,0);assert.match(r.stderr,control.diagnostic);
      negative++;console.log(JSON.stringify({control:control.name,outcome:'EXPECTED_INVALID_IR_DENIAL'}));
    }
    assert.equal(verified,36);assert.equal(optimized,18);assert.equal(negative,2);
    console.log(JSON.stringify({verified_modules:verified,optimized_executions:optimized,optimized_guest_assertions:648,structural_negative_controls:negative}));
    assert.deepEqual(census,[121,41,162]);assert.equal(comparisons,648);assert.equal(programs,18);
    assert.equal(executions,36);
    console.log(JSON.stringify({programs,optimization_modes:2,executions,observer_negative:4,cases_per_mode:324,assertions_per_mode:comparisons,accepted:census[0],overflow:census[1],currency_mismatch:census[2],source_ir_elf_sha256:digest.digest('hex')}));
} finally {rmSync(dir,{recursive:true,force:true});}
