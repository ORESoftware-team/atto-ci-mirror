import assert from 'node:assert/strict';
import {writeFileSync,readFileSync,mkdtempSync,rmSync,mkdirSync,existsSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {pathToFileURL} from 'node:url';

const [profile,tool]=process.argv.slice(2);
assert.ok(['llvm','wasm','js-program','java','forge','cranelift','net-nativeaot'].includes(profile)&&tool);
const js=profile==='js-program'?await import(pathToFileURL(resolve(tool,'src/program-v2.mjs')).href):null;
const sha=x=>createHash('sha256').update(x).digest('hex');
const dir=mkdtempSync(join(tmpdir(),'atto-liquidity-'));
const run=(cmd,args,expected=0)=>{
  const r=spawnSync(cmd,args,{encoding:'utf8',timeout:120000,maxBuffer:4*1024*1024});
  assert.ifError(r.error);assert.equal(r.signal,null,cmd);assert.equal(r.status,expected,cmd+': '+r.stdout+r.stderr);return r;
};
const prefix=`pub fnc deposit(int reserve,int shares,int supply): int {
    if supply <= 0 { return -1; }
    return (reserve * shares + supply - 1) / supply;
}
pub fnc redeem(int reserve,int shares,int supply): int {
    if supply <= 0 { return -1; }
    return (reserve * shares) / supply;
}
pub fnc cents(int numerator): int {
    return numerator / 3650000;
}
pub fnc residual(int numerator): int {
    return numerator - cents(numerator) * 3650000;
}
pub fnc carry_cents(int first,int second): int {
    return cents(first) + cents(second + residual(first));
}
pub fnc carry_residual(int first,int second): int {
    return residual(second + residual(first));
}
pub fnc surplus(int backing,int supply,int amount): int {
    return (backing + amount) - (supply + amount);
}
`;
// Bounded signed-i64 intermediates only, not a U256 guest claim.
// All reference computations use independent host BigInt.
const groups=[];
const add=(fn,args,value,code)=>groups.push({fn,args:args.map(BigInt),value:BigInt(value),code});
for(const [x,m,s] of [
  [1n,1n,2n],[5n,3n,2n],[1000n,100n,1000n],[1001n,2n,3n],
  [999999n,123n,1000n],[9007199254740993n,1n,7n],
  [9223372036854775700n,1n,10n],[5n,3n,0n],
]){
  const product=x*m;
  // Independent ceil via quotient and remainder, not the guest's add-before-divide.
  add('deposit',[x,m,s],s===0n?-1n:product/s+BigInt(product%s!==0n),1);
  add('redeem',[x,m,s],s===0n?-1n:product/s,2);
}
for(const [a,b] of [
  [0n,0n],[2000000n,2000000n],[3650000n,1n],[3649999n,1n],
  [7299999n,3650001n],[1n,3649998n],[9007199254740993n,12345n],
  [9223372036850000000n,1234n],
]){
  const exact=a+b;
  add('carry_cents',[a,b],exact/3650000n,3);
  add('carry_residual',[a,b],exact%3650000n,4);
}
for(const [b,s,a] of [
  [0n,0n,1n],[100n,99n,25n],[1234n,1000n,999n],
  [9007199254740993n,9007199254740991n,5n],
  [9223372036854775700n,9223372036854775600n,10n],
]){
  add('surplus',[b,s,a],b-s,5);
}
assert.equal(groups.length,37);
const lit=n=>'('+n+')';
const sourceFor=(rows,mutant=false)=>prefix+'pub fnc main(): int {\n'+rows.map((row,i)=>{
  const expected=row.value+(mutant&&i===0?1n:0n);
  return 'if ('+row.fn+'('+row.args.map(lit).join(',')+') eq '+lit(expected)+') eq false { return '+row.code+'; }';
}).join('\n')+'\nreturn 0;\n}\n';
const manifest=[];let actualExecutions=0;
async function execute(source,expected,label){
  const input=join(dir,'case.atto');writeFileSync(input,source);
  const sourceHash=sha(source);
  if(profile==='llvm'){
    const ir=join(dir,'case.ll');rmSync(ir,{force:true});
    run(tool,[input,'-o',ir,'--emit-llvm']);const bytes=readFileSync(ir);
    for(const optimization of ['-O0','-O2']){
      const bin=join(dir,'case');rmSync(bin,{force:true});
      run('clang',['-x','ir',optimization,ir,'-o',bin]);
      const artifact=readFileSync(bin);assert.equal(artifact.subarray(0,5).toString('hex'),'7f454c4602');
      const r=run(bin,[],expected);assert.equal(r.stdout,'');assert.equal(r.stderr,'');
      manifest.push({label,optimization,source_sha256:sourceHash,ir_sha256:sha(bytes),artifact_sha256:sha(artifact),expected});
      actualExecutions++;
    }
  }else if(profile==='forge'){
    const asm=join(dir,'case.s'),driver=join(dir,'driver.cpp'),exe=join(dir,'guest');
    const compiled=run(tool,['emit-call-asm','x86_64',input]);assert.equal(compiled.stderr,'');
    writeFileSync(asm,compiled.stdout);
    writeFileSync(driver,'#include <cstdint>\n#include <iostream>\nextern "C" std::int64_t oresforge_entry();\nint main(){std::cout << oresforge_entry() << "\\n";}\n');
    run('c++',['-std=c++20','-Wall','-Wextra','-Werror','-x','assembler',asm,'-x','c++',driver,'-o',exe]);
    const artifact=readFileSync(exe);assert.equal(artifact.subarray(0,5).toString('hex'),'7f454c4602');
    const r=run(exe,[]);assert.equal(r.stdout,String(expected)+'\n');assert.equal(r.stderr,'');
    manifest.push({label,source_sha256:sourceHash,asm_sha256:sha(compiled.stdout),artifact_sha256:sha(artifact),expected});actualExecutions++;
  }else if(profile==='cranelift'){
    const obj=join(dir,'case.o'),driver=join(dir,'driver.c'),exe=join(dir,'guest');
    const compiled=spawnSync(tool,['emit-object',input],{timeout:120000,maxBuffer:4*1024*1024});
    assert.ifError(compiled.error);assert.equal(compiled.signal,null);assert.equal(compiled.status,0,compiled.stderr.toString());assert.equal(compiled.stderr.length,0);
    const bytes=compiled.stdout;assert.equal(bytes.subarray(0,5).toString('hex'),'7f454c4602');writeFileSync(obj,bytes);
    writeFileSync(driver,'#include <stdint.h>\nextern int32_t oreslang_scalar_entry(int64_t,int64_t,int64_t,int64_t,int64_t*);\nint main(void){int64_t value=-99;int32_t status=oreslang_scalar_entry(0,0,0,0,&value);return status!=0 || value!='+expected+';}\n');
    for(const optimization of ['-O0','-O2']){
      run('cc',['-std=c11','-Wall','-Wextra','-Werror',optimization,driver,obj,'-o',exe]);
      const artifact=readFileSync(exe);assert.equal(artifact.subarray(0,5).toString('hex'),'7f454c4602');
      const r=run(exe,[]);assert.equal(r.stdout,'');assert.equal(r.stderr,'');
      manifest.push({label,optimization,source_sha256:sourceHash,object_sha256:sha(bytes),artifact_sha256:sha(artifact),expected});actualExecutions++;
    }
  }else if(profile==='net-nativeaot'){
    const work=join(dir,label);mkdirSync(work);
    const dll=join(work,'AttoGuest.dll'),project=join(work,'Host.csproj'),out=join(work,'native');
    run('dotnet',[resolve(tool),'--typed-scalar-v1',input,dll]);
    const bytes=readFileSync(dll);assert.equal(bytes.subarray(0,2).toString(),'MZ');
    writeFileSync(project,'<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><OutputType>Exe</OutputType><TargetFramework>net8.0</TargetFramework><PublishAot>true</PublishAot><AssemblyName>MoneyGuestHost</AssemblyName><TreatWarningsAsErrors>true</TreatWarningsAsErrors></PropertyGroup><ItemGroup><Reference Include="AttoGuest"><HintPath>AttoGuest.dll</HintPath><Private>true</Private></Reference></ItemGroup></Project>');
    writeFileSync(join(work,'Program.cs'),'System.Console.WriteLine(AttoGenerated.Functions.main().ToString(System.Globalization.CultureInfo.InvariantCulture));');
    const published=run('dotnet',['publish',project,'-c','Release','-r','linux-x64','--self-contained','true','-o',out]);
    assert.match(published.stdout+published.stderr,/Generating native code|ilc/i);
    const exe=join(out,'MoneyGuestHost'),artifact=readFileSync(exe);
    assert.equal(artifact.subarray(0,5).toString('hex'),'7f454c4602');
    assert.ok(!existsSync(join(out,'MoneyGuestHost.dll')));assert.ok(!existsSync(join(out,'libcoreclr.so')));
    assert.doesNotMatch(run('readelf',['-d',exe]).stdout,/NEEDED.*(?:coreclr|clrjit|hostfxr)/i);
    const r=run(exe,[]);assert.equal(r.stdout,String(expected)+'\n');assert.equal(r.stderr,'');
    manifest.push({label,source_sha256:sourceHash,cil_sha256:sha(bytes),artifact_sha256:sha(artifact),expected});actualExecutions++;
  }else if(profile==='wasm'){
    const output=join(dir,'case.wasm');rmSync(output,{force:true});
    run(tool,[input,'-o',output]);const artifact=readFileSync(output);
    assert.ok(WebAssembly.validate(artifact));const m=new WebAssembly.Module(artifact);
    assert.deepEqual(WebAssembly.Module.imports(m),[]);
    const g=new WebAssembly.Instance(m,{});
    assert.equal(g.exports.panic_code.value,0);assert.equal(g.exports.main(),BigInt(expected));
    assert.equal(g.exports.panic_code.value,0);
    manifest.push({label,source_sha256:sourceHash,artifact_sha256:sha(artifact),expected});actualExecutions++;
  }else if(profile==='js-program'){
    const esm=js.compileProgramV2(source);
    const g=await import('data:text/javascript;charset=utf-8,'+encodeURIComponent(esm));
    assert.equal(g.main(),BigInt(expected));
    manifest.push({label,source_sha256:sourceHash,artifact_sha256:sha(esm),expected});actualExecutions++;
  }else{
    const common=['--enable-native-access=ALL-UNNAMED','--sun-misc-unsafe-memory-access=allow','-cp',tool,'dev.oreslang.launcher.OresMain','--strict-atto-standalone'];
    run('java',[...common,'--check',input]);const r=run('java',[...common,input],expected);assert.equal(r.stdout,'');
    manifest.push({label,source_sha256:sourceHash,expected});actualExecutions++;
  }
}
try{
  // Small common shards avoid silently changing guest semantics to fit a parser.
  for(let i=0;i<groups.length;i+=6)await execute(sourceFor(groups.slice(i,i+6)),0,'positive-'+i);
  // Independent mutation per helper family; same emitted code path and observer.
  for(const code of [1,2,3,4,5]){
    const row=groups.find(x=>x.code===code);
    await execute(sourceFor([row],true),code,'mutated-'+code);
  }
  assert.equal(actualExecutions,['llvm','cranelift'].includes(profile)?24:12);
  console.log(JSON.stringify({profile,source_cases:groups.length,positive_programs:7,mutation_programs:5,actualExecutions,manifest}));
}finally{rmSync(dir,{recursive:true,force:true});}
