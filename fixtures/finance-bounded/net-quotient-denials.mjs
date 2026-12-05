import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {writeFileSync,mkdtempSync,rmSync,existsSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
const compiler=process.argv[2];assert.ok(compiler);
const dir=mkdtempSync(join(tmpdir(),'net-div-'));
const input=join(dir,'case.atto'),output=join(dir,'case.dll');
try{
  for(const [name,body] of [
    ['unguarded','return n/d;'],
    ['zero-path','if d < 0 {return -1;}return n/d;'],
    ['wrong-parameter','if n <= 0 {return -1;}return n/d;'],
    ['intervening-guard','if d <= 0 {return -1;}if n < 0 {return -1;}return n/d;'],
    ['different-divisor','if d <= 0 {return -1;}return n/(d-1);'],
    ['min-overflow','return n/(-1);'],
  ]){
    writeFileSync(input,'pub fnc divide(int n,int d):int{'+body+'}pub fnc main():int{return divide(84,2);}');
    rmSync(output,{force:true});
    const r=spawnSync('dotnet',[compiler,'--typed-scalar-v1',input,output],{encoding:'utf8',timeout:120000});
    assert.ifError(r.error);assert.equal(r.signal,null);assert.equal(r.status,2,name);assert.match(r.stderr,/E_I64_DIVISION_UNVERIFIED/);assert.ok(!existsSync(output),name);
    console.log(JSON.stringify({name,outcome:'EXPECTED_DENIAL'}));
  }
}finally{rmSync(dir,{recursive:true,force:true});}
