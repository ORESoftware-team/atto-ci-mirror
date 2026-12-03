import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdtempSync,rmSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
const [compiler,oracle]=process.argv.slice(2);
assert.ok(compiler&&oracle);
const ref=spawnSync(oracle,[],{encoding:'utf8',timeout:30000,maxBuffer:8*1024*1024});
assert.ifError(ref.error);assert.equal(ref.status,0,ref.stderr);
const rows=ref.stdout.trim().split('\n').map(line=>line.split(' '));
assert.equal(rows.length,14780);
assert.equal(new Set(rows.map(row=>row.slice(1).join(' '))).size,rows.length);
const source=['amount_reducer','effect_reducer','multi_effect_reducer'].map(n=>readFileSync('src/'+n+'.atto','utf8')).join('\n');
const dir=mkdtempSync(join(tmpdir(),'multi-effect-'));
const digest=createHash('sha256');
let steps=0;
try{
  for(const [index,row] of rows.entries()){
    assert.ok(row.every(v=>/^\d+$/.test(v)));
    const [expected,kind,a,c,l,s,r,revision,...actions]=row;
    assert.ok([5,10,15,25].includes(actions.length));
    let program=source+'\npub fnc main(): int {\n';
    for(const [name,value] of Object.entries({a,c,l,s,r,v:revision,e:1,u:0,z:0,x:0,y:0,k:0,j:0,w:0}))program+='    const '+name+'0 = '+value+';\n';
    const fields=['a','c','l','s','r'];
    const n=actions.length/5;
    for(let i=0;i<n;i++){
      const q=i+1,[op,mode,slot,k,amount]=actions.slice(i*5,i*5+5).map(Number);
      assert.ok(op>=1&&op<=5&&mode>=0&&mode<=3&&[0,1].includes(slot)&&k>=1&&k<=5&&amount<=11);
      const selected=slot===0?'u':'z',other=slot===0?'z':'u',priorKind=slot===0?'k':'j',priorAmount=slot===0?'x':'y';
      const line=(name,expr)=>{program+='    const '+name+q+' = '+expr+';\n';};
      const call=(name,args)=>name+'('+args.join(', ')+')';
      line('m',call('decide_amount',[k,...fields.map(f=>f+i),amount]));
      line('d',call('multi_decision',[op,mode,k,amount,selected+i,priorKind+i,priorAmount+i,other+i,'m'+q,'a'+i]));
      line('u',call('next_slot',[op,slot===0,'u'+i,'d'+q]));
      line('z',call('next_slot',[op,slot===1,'z'+i,'d'+q]));
      for(const [name,value,sel] of [['x',amount,slot===0],['y',amount,slot===1],['k',k,slot===0],['j',k,slot===1]])line(name,call('next_intent_amount',[sel,name+i,value,'d'+q]));
      for(const [idx,f] of fields.entries())line(f,call('multi_next_amount',[op,selected+i,'d'+q,k,idx+1,f+i,'m'+q]));
      line('v',call('next_revision',['u'+i,'z'+i,'u'+q,'z'+q,'v'+i]));
      line('e',call('next_epoch',[op,'e'+i]));
      line('w','w'+i+' * 16 + d'+q);
    }
    let result='w'+n;
    for(const f of [...fields,'v','e'])result='('+result+' * 16 + '+f+n+')';
    program+='    return '+result+';\n}\n';
    const input=join(dir,'case.atto'),output=join(dir,'case.wasm');
    rmSync(output,{force:true});writeFileSync(input,program);
    const built=spawnSync(compiler,[input,'-o',output],{encoding:'utf8',timeout:30000});
    assert.ifError(built.error);assert.equal(built.status,0,'case '+index+': '+built.stderr);
    const bytes=readFileSync(output);assert.ok(WebAssembly.validate(bytes));
    const mod=new WebAssembly.Module(bytes);assert.deepEqual(WebAssembly.Module.imports(mod),[]);
    const guest=new WebAssembly.Instance(mod,{});
    assert.equal(guest.exports.main(),BigInt(expected),'case '+index+': '+row.slice(1).join(' '));
    assert.equal(guest.exports.panic_code.value,0);
    digest.update(createHash('sha256').update(program).digest());digest.update(createHash('sha256').update(bytes).digest());steps+=n;
  }
  assert.equal(steps,43240);
  console.log(JSON.stringify({scope:'bounded_multi_kind_effect_histories',histories:rows.length,transitions:steps,guest_source_and_artifact_digest:digest.digest('hex'),oracle_sha256:createHash('sha256').update(ref.stdout).digest('hex')}));
}finally{rmSync(dir,{recursive:true,force:true});}
