import assert from 'node:assert/strict';
import {writeFileSync,mkdtempSync,existsSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
const [backend,compiler]=process.argv.slice(2);
assert.ok(['cranelift','net'].includes(backend)&&compiler);
const cases=[
 ['literal','pub fnc main(): int { return 42; }'],
 ['two-functions','pub fnc twice(int a): int { return a+a; } pub fnc main(): int { return twice(21); }'],
 ['comparison-value','pub fnc main(): int { return if 1 eq 1 then 42 else 0 fi; }'],
 ['braced-return','pub fnc main(): int { if true { return 42; } return 0; }'],
 ['braced-else','pub fnc main(): int { if false { return 0; } else { return 42; } }'],
 ['nested-braces','pub fnc main(): int { if true { if true { return 42; } } return 0; }'],
 ['nested-helper','pub fnc check(int a,int b): int { if b > 0 { if a > 1 { return 42; } } return 0; } pub fnc main(): int { return check(2,1); }'],
 ['conditional-return','pub fnc main(): int { return? true then 42 fi; return 0; }'],
 ['unbound-negative','pub fnc main(): int { return missing_symbol; }'],
 ['nonboolean-negative','pub fnc main(): int { if 1 { return 42; } return 0; }'],
 ['stray-fi-negative','pub fnc main(): int { if true { return 42; } fi return 0; }']
];
const dir=mkdtempSync(join(tmpdir(),'money-frontend-probe-'));
const run=(cmd,args)=>{const r=spawnSync(cmd,args,{encoding:'utf8',timeout:60000,maxBuffer:1024*1024});assert.ifError(r.error);assert.equal(r.signal,null);return r;};
let admitted=0,rejected=0,negative=0;
try{
 for(const [id,source] of cases){
  const input=join(dir,id+'.atto'),output=join(dir,id+'.dll');writeFileSync(input,source+'\n');
  const r=backend==='net'?run('dotnet',[compiler,input,output]):run(compiler,['check',input]);
  const digest=createHash('sha256').update(source+'\n').digest('hex');
  if(r.status===0){
   assert.ok(!id.endsWith('-negative'),'invalid source admitted: '+id);
   if(backend==='net')assert.ok(existsSync(output));else assert.equal(r.stdout,'');
   admitted++;console.log(JSON.stringify({backend,id,digest,outcome:'ADMITTED_NOT_EXECUTED'}));
  }else{
   assert.equal(r.status,backend==='net'?2:1);assert.ok(r.stderr.trim());
   if(backend==='net')assert.ok(!existsSync(output));else assert.equal(r.stdout,'');
   rejected++;if(id.endsWith('-negative'))negative++;
   console.log(JSON.stringify({backend,id,digest,outcome:'REJECTED',diagnostic:r.stderr.trim()}));
  }
 }
 assert.equal(admitted+rejected,cases.length);assert.equal(negative,3);
 console.log(JSON.stringify({backend,admitted,rejected,negative,guest_assertions:0}));
}finally{rmSync(dir,{recursive:true,force:true});}
