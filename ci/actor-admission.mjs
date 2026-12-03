import assert from 'node:assert/strict';
import {readdirSync,readFileSync,existsSync,mkdtempSync,rmSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {createHash} from 'node:crypto';
const [compiler]=process.argv.slice(2);
assert.ok(compiler);
const root='tests/actor-admission';
const files=readdirSync(root).filter(n=>n.endsWith('.atto')).sort();
assert.equal(files.length,7);
const work=mkdtempSync(join(tmpdir(),'payment-admission-'));
let rejected=0,controls=0;
const digest=createHash('sha256');
try{
  for(const name of files){
    const path=join(root,name),out=join(work,'guest.wasm');
    const source=readFileSync(path,'utf8');
    rmSync(out,{force:true});
    const built=spawnSync(compiler,[path,'-o',out],{encoding:'utf8',timeout:30000});
    assert.ifError(built.error);assert.equal(built.signal,null);
    if(name.endsWith('.reject.atto')){
      const expected=source.match(/^\/\/ expect-error: (E_[A-Z_]+)$/m)?.[1];
      assert.ok(expected);
      assert.equal(built.status,1,name+': '+built.stderr);
      const diagnostics=built.stderr.trim().split('\n').map(line=>line.match(/^(.*): (\d+):(\d+): (E_[A-Z_]+): /)).filter(Boolean);
      assert.equal(diagnostics.length,1,name+': '+built.stderr);
      assert.equal(diagnostics[0][1],path,name);
      assert.equal(diagnostics[0][4],expected,name);
      assert.equal(existsSync(out),false,name+': rejected source emitted artifact');
      console.log('REJECTED_NO_ARTIFACT '+name+' '+expected);
      rejected++;
    }else{
      assert.equal(built.status,0,built.stderr);
      const bytes=readFileSync(out);assert.ok(WebAssembly.validate(bytes));
      const module=new WebAssembly.Module(bytes);
      const exports=WebAssembly.Module.exports(module).map(e=>e.name);
      assert.ok(exports.includes('actor_init')&&exports.includes('actor_receive'));
      const imports=WebAssembly.Module.imports(module).map(e=>e.name);
      assert.ok(imports.includes('actor_spawn')&&imports.includes('actor_send'));
      console.log('ACTOR_ARTIFACT_CONTROL '+name);
      controls++;
    }
    digest.update(source);
  }
  assert.equal(rejected,6);assert.equal(controls,1);
  console.log(JSON.stringify({scope:'actor_compiler_admission',rejected,artifact_controls:controls,guest_executions:0,source_sha256:digest.digest('hex')}));
}finally{rmSync(work,{recursive:true,force:true});}
