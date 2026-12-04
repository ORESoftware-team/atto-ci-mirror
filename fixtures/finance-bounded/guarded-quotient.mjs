import assert from 'node:assert/strict';
import {writeFileSync,readFileSync,mkdtempSync,rmSync,existsSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
const [profile,compiler]=process.argv.slice(2);
assert.ok(['llvm','wasm'].includes(profile)&&compiler);
const dir=mkdtempSync(join(tmpdir(),'guard-quotient-'));
const input=join(dir,'case.atto'),out=join(dir,profile==='llvm'?'case.ll':'case.wasm');
const sha=x=>createHash('sha256').update(x).digest('hex');
const exec=(cmd,args)=>{const r=spawnSync(cmd,args,{encoding:'utf8',timeout:120000,maxBuffer:4*1024*1024});assert.ifError(r.error);assert.equal(r.signal,null);return r;};
const compile=source=>{rmSync(out,{force:true});writeFileSync(input,source);return exec(compiler,[input,'-o',out,...(profile==='llvm'?['--emit-llvm']:[])]);};
const lit=n=>n===-(1n<<63n)?'(-9223372036854775807-1)':'('+n+')';
const valid='fnc divide(int n,int d):int{if d <= 0 {return -1;}return n/d;}\n';
const values=[-(1n<<63n),-7n,-1n,0n,1n,7n,9007199254740993n,(1n<<63n)-1n];
let checks=0,executions=0,denials=0;
try{
  for(const d of [-1n,0n,1n,2n,3n,(1n<<63n)-1n]){
    const source=valid+'pub fnc main():int{\n'+values.map(n=>{
      const q=d<=0n?-1n:n/d;
      return 'if (divide('+lit(n)+','+lit(d)+') eq '+lit(q)+') eq false {return 1;}';
    }).join('\n')+'\nreturn 0;}\n';
    const r=compile(source);assert.equal(r.status,0,r.stderr);assert.ok(existsSync(out));const bytes=readFileSync(out);
    if(profile==='llvm'){
      for(const opt of ['-O0','-O2']){
        const bin=join(dir,'case');rmSync(bin,{force:true});
        const link=exec('clang',['-x','ir',opt,out,'-o',bin]);assert.equal(link.status,0,link.stderr);
        const run=exec(bin,[]);assert.equal(run.status,0,run.stderr);assert.equal(run.stdout,'');
        executions++;
      }
    }else{
      assert.ok(WebAssembly.validate(bytes));const m=new WebAssembly.Module(bytes);
      assert.deepEqual(WebAssembly.Module.imports(m),[]);
      const g=new WebAssembly.Instance(m,{});assert.equal(g.exports.main(),0n);assert.equal(g.exports.panic_code.value,0);executions++;
    }
    checks+=values.length;console.log(JSON.stringify({kind:'positive',divisor:d.toString(),source_sha256:sha(source),artifact_sha256:sha(bytes)}));
  }
  for(const [name,body] of [
    ['unguarded','return n/d;'],
    ['zero-path','if d < 0 {return -1;}return n/d;'],
    ['wrong-slot','if n <= 0 {return -1;}return n/d;'],
    ['nonterminal','if d <= 0 {const int z = 0;}return n/d;'],
    ['intervening-statement','if d <= 0 {return -1;}const int z = 1;return n/d;'],
    ['changed-expression','if d <= 0 {return -1;}return n/(d-1);'],
  ]){
    const source='fnc divide(int n,int d):int{'+body+'}pub fnc main():int{return divide(84,2);}';
    const r=compile(source);assert.notEqual(r.status,0,name);assert.match(r.stderr,/E_UNSUPPORTED: checked integer division requires/);assert.ok(!existsSync(out),name);denials++;
    console.log(JSON.stringify({kind:'expected-denial',name,source_sha256:sha(source)}));
  }
  assert.equal(checks,48);assert.equal(denials,6);assert.equal(executions,profile==='llvm'?12:6);
  console.log(JSON.stringify({profile,guarded_quotient_checks:checks,executions,denials}));
}finally{rmSync(dir,{recursive:true,force:true});}
