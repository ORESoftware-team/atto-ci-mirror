import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdirSync,mkdtempSync,rmSync,existsSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
const compiler=resolve(process.argv[2]);
const run=(args)=>{const r=spawnSync('dotnet',args,{encoding:'utf8',timeout:180000,maxBuffer:4*1024*1024});assert.ifError(r.error);assert.equal(r.signal,null);return r;};
let accepted=0,rejected=0,executedAssertions=0;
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
        const work=join(dir,'case-'+programs);mkdirSync(work);
        const input=join(work,'case.atto'),dll=join(work,'AttoGuest.dll');writeFileSync(input,source);
        const source_sha256=hash(source).toString('hex');digest.update(hash(source));
        const compiled=run([compiler,'--typed-scalar-v1',input,dll]);
        if(compiled.status!==0){
            assert.equal(compiled.status,2);assert.ok(!existsSync(dll));assert.ok(compiled.stderr.trim());
            rejected++;console.log(JSON.stringify({program:programs+1,source_sha256,outcome:'COMPILER_REJECTED',diagnostic:compiled.stderr.trim()}));
        }else{
            const bytes=readFileSync(dll);assert.equal(bytes.subarray(0,2).toString(),'MZ');
            const project=join(work,'Host.csproj');
            writeFileSync(project,'<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><OutputType>Exe</OutputType><TargetFramework>net8.0</TargetFramework></PropertyGroup><ItemGroup><Reference Include="AttoGuest"><HintPath>AttoGuest.dll</HintPath><Private>true</Private></Reference></ItemGroup></Project>');
            writeFileSync(join(work,'Program.cs'),'System.Console.WriteLine(AttoGenerated.Functions.main());');
            const build=run(['build',project,'-c','Release','-o',join(work,'out')]);assert.equal(build.status,0,build.stdout+build.stderr);
            const guest=run([join(work,'out','Host.dll')]);assert.equal(guest.status,0,guest.stderr);assert.equal(guest.stdout,'0\n');assert.equal(guest.stderr,'');
            accepted++;executedAssertions+=values.slice(chunk,chunk+2).length*4;console.log(JSON.stringify({program:programs+1,source_sha256,outcome:'GUEST_PASS',cil_sha256:hash(bytes).toString('hex')}));
        }
        programs++;
    }
    assert.deepEqual(census,[121,41,162]);assert.equal(comparisons,648);assert.equal(programs,90);
    assert.equal(accepted+rejected,90);
    console.log(JSON.stringify({programs,accepted,rejected,guest_assertions:executedAssertions,source_sha256:digest.digest('hex')}));
    assert.equal(rejected,0,'compiler rejections are not parity passes');assert.equal(executedAssertions,648);
} finally {rmSync(dir,{recursive:true,force:true});}
