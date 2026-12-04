import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdirSync,mkdtempSync,rmSync,existsSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
const compiler=resolve(process.argv[2]);
const shard=Number(process.argv[3]);assert.ok(Number.isInteger(shard)&&shard>=0&&shard<9);
const exec=(cmd,args)=>{const r=spawnSync(cmd,args,{encoding:'utf8',timeout:180000,maxBuffer:4*1024*1024});assert.ifError(r.error);assert.equal(r.signal,null);return r;};
let nativeExecutions=0,controls=0;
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
function publishAndRun(work,dll,expected){
    const project=join(work,'Host.csproj'),out=join(work,'native');
    writeFileSync(project,'<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><OutputType>Exe</OutputType><TargetFramework>net8.0</TargetFramework><PublishAot>true</PublishAot><AssemblyName>MoneyGuestHost</AssemblyName><TreatWarningsAsErrors>true</TreatWarningsAsErrors></PropertyGroup><ItemGroup><Reference Include="AttoGuest"><HintPath>AttoGuest.dll</HintPath><Private>true</Private></Reference></ItemGroup></Project>');
    writeFileSync(join(work,'Program.cs'),'System.Console.WriteLine(AttoGenerated.Functions.main().ToString(System.Globalization.CultureInfo.InvariantCulture));');
    const published=run(['publish',project,'-c','Release','-r','linux-x64','--self-contained','true','-o',out]);
    assert.equal(published.status,0,published.stdout+published.stderr);
    assert.match(published.stdout+published.stderr,/Generating native code|ilc/i,'native compilation evidence required');
    const exe=join(out,'MoneyGuestHost'),elf=readFileSync(exe);
    assert.equal(elf.subarray(0,5).toString('hex'),'7f454c4602');
    assert.ok(!existsSync(join(out,'MoneyGuestHost.dll')));
    assert.ok(!existsSync(join(out,'libcoreclr.so')));
    const deps=exec('readelf',['-d',exe]);assert.equal(deps.status,0,deps.stderr);
    assert.doesNotMatch(deps.stdout,/NEEDED.*(?:coreclr|clrjit|hostfxr)/i);
    const guest=exec(exe,[]);assert.equal(guest.status,0,guest.stderr);assert.equal(guest.stdout,expected.toString()+'\n');assert.equal(guest.stderr,'');
    return elf;
}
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
        const index=programs++;digest.update(hash(source));
        if(index%9!==shard)continue;
        const work=join(dir,'case-'+index);mkdirSync(work);
        const input=join(work,'case.atto'),dll=join(work,'AttoGuest.dll');writeFileSync(input,source);
        const source_sha256=hash(source).toString('hex');
        const compiled=run([compiler,'--typed-scalar-v1',input,dll]);
        if(compiled.status!==0){
            assert.equal(compiled.status,2);assert.ok(!existsSync(dll));assert.ok(compiled.stderr.trim());
            rejected++;console.log(JSON.stringify({program:index+1,source_sha256,outcome:'COMPILER_REJECTED',diagnostic:compiled.stderr.trim()}));
        }else{
            const bytes=readFileSync(dll);assert.equal(bytes.subarray(0,2).toString(),'MZ');
            const native=publishAndRun(work,dll,0n);
            accepted++;nativeExecutions++;executedAssertions+=values.slice(chunk,chunk+2).length*4;
            console.log(JSON.stringify({program:index+1,source_sha256,outcome:'NATIVE_AOT_GUEST_PASS',cil_sha256:hash(bytes).toString('hex'),elf_sha256:hash(native).toString('hex')}));
        }
    }
    if(shard===0){
        for(const expected of [lo,hi,4294967297n]){
            const work=join(dir,'observer-'+controls);mkdirSync(work);
            const input=join(work,'case.atto'),dll=join(work,'AttoGuest.dll');
            writeFileSync(input,'pub fnc main(): int { return '+lit(expected)+'; }');
            const r=run([compiler,'--typed-scalar-v1',input,dll]);assert.equal(r.status,0,r.stderr);
            publishAndRun(work,dll,expected);controls++;
        }
        const input=join(dir,'invalid.atto'),dll=join(dir,'invalid.dll');
        writeFileSync(input,'pub fnc main(): int { return missing_symbol; }');
        const bad=run([compiler,'--typed-scalar-v1',input,dll]);assert.equal(bad.status,2);assert.ok(bad.stderr.trim());assert.ok(!existsSync(dll));
    }
    assert.deepEqual(census,[121,41,162]);assert.equal(comparisons,648);assert.equal(programs,90);
    assert.equal(accepted,10);assert.equal(rejected,0);assert.equal(nativeExecutions,10);
    assert.equal(controls,shard===0?3:0);
    console.log(JSON.stringify({shard,inventory:programs,accepted,rejected,nativeExecutions,guest_assertions:executedAssertions,observer:controls,invalid_source:shard===0?1:0,source_sha256:digest.digest('hex')}));
} finally {rmSync(dir,{recursive:true,force:true});}
