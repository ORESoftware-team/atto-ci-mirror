import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdtempSync,rmSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';

const [compiler,oracle,compilerRoot]=process.argv.slice(2);
assert.ok(compiler&&oracle&&compilerRoot);
const ref=spawnSync(oracle,['--actor-turns'],{encoding:'utf8',timeout:30000,maxBuffer:16*1024*1024});
assert.ifError(ref.error);assert.equal(ref.status,0,ref.stderr);
const rows=ref.stdout.trim().split('\n');
assert.equal(rows.length,14780);
const groups=new Map();
const keys=new Set();
for(const row of rows){
  const parts=row.split(' | ');
  assert.equal(parts.length,2);
  const [witness,kind,a,c,l,s,r,revision,...actions]=parts[0].split(' ');
  const lines=parts[1].split(' ');
  assert.ok([witness,kind,a,c,l,s,r,revision,...actions,...lines].every(v=>/^\d+$/.test(v)));
  assert.ok([5,10,15,25].includes(actions.length));
  assert.equal(lines.length,actions.length/5*8);
  const k=Number(kind),other=k===5?1:k+1;
  assert.ok(k>=1&&k<=5);
  const vocabulary=[
    [1,0,0,k,3],[1,0,0,k,4],[1,0,1,other,3],
    [2,0,0,k,0],[3,0,0,k,3],[4,0,0,k,3],
    [3,0,0,other,3],[1,0,0,other,3],[3,0,1,other,3],
    [1,1,0,k,3],[1,2,0,k,3],[1,3,0,k,3],
    [5,0,0,k,0],[1,0,0,k,11]
  ].map(a=>a.join(','));
  const codes=[];
  for(let i=0;i<actions.length;i+=5){
    const code=vocabulary.indexOf(actions.slice(i,i+5).join(','))+1;
    assert.ok(code>0);codes.push(code);
  }
  // Independently check expanded oracle observations agree with the old
  // packed result (all outcomes and the final state), not guest source.
  let packed=0n;
  for(let i=0;i<lines.length;i+=8)packed=packed*16n+BigInt(lines[i]);
  for(const field of lines.slice(-7))packed=packed*16n+BigInt(field);
  assert.equal(packed,BigInt(witness));
  const seed=[kind,a,c,l,s,r,revision].join(',');
  const key=seed+':'+codes.join(',');
  assert.ok(!keys.has(key));keys.add(key);
  if(!groups.has(seed))groups.set(seed,[]);
  groups.get(seed).push({codes,lines});
}
assert.equal(groups.size,5);
const helpers=['amount_reducer','effect_reducer','multi_effect_reducer'].map(n=>readFileSync('src/'+n+'.atto','utf8')).join('\n');
const names=[...helpers.matchAll(/^fnc (\w+)\(/gm)].map(m=>m[1]);
assert.equal(names.length,11);assert.equal(new Set(names).size,11);
const methods=helpers.replace(new RegExp('\\b('+names.join('|')+')\\(','g'),'self.$1(').replace(/^fnc self\./gm,'');
assert.ok(!/^fnc /m.test(methods));
const template=readFileSync('src/multi_payment_actor.atto','utf8');
assert.equal(template.split('// INSERT_MULTI_METHODS').length,2);
const upstream=readFileSync(join(compilerRoot,'tests/conformance.mjs'),'utf8');
const start=upstream.indexOf('const ALLOWED_IMPORTS = ');
const end=upstream.indexOf('\nfunction header(',start);
assert.ok(start>=0&&end>start);
const modulePath=join(compilerRoot,'tests/holdings-multi-actor-runtime.generated.mjs');
const imports="import assert from 'node:assert/strict';\nimport { formatJavaDouble } from './java-double.mjs';\nimport {createStateRuntime} from './browser/state-runtime.mjs';\nimport {BROWSER_MAX_ACTORS,BROWSER_MAX_MAILBOX} from './actor-trace-refinement.mjs';\nconst decoder=new TextDecoder('utf-8',{fatal:true});\n";
writeFileSync(modulePath,imports+upstream.slice(start,end),{flag:'wx'});
const dir=mkdtempSync(join(tmpdir(),'multi-payment-actor-'));
const digest=createHash('sha256');
let actors=0,deliveries=0,modules=0;
try{
  const {runGuest}=await import(pathToFileURL(modulePath).href);
  const {verify_actor_trace}=await import(pathToFileURL(join(compilerRoot,'tests/actor-trace-refinement.mjs')).href);
  for(const [seed,cases] of groups){
    assert.equal(cases.length,2956);
    const [kind,a,c,l,s,r,revision]=seed.split(',');
    const fields={PRIMARY_KIND:kind,SECONDARY_KIND:Number(kind)===5?1:Number(kind)+1,SEED_AUTHORIZED:a,SEED_CAPTURED:c,SEED_RELEASED:l,SEED_SETTLED:s,SEED_REFUNDED:r,SEED_REVISION:revision};
    let source=template.replace('// INSERT_MULTI_METHODS',methods);
    for(const [key,value] of Object.entries(fields))source=source.replaceAll(key,String(value));
    assert.ok(!/SEED_|PRIMARY_KIND|SECONDARY_KIND/.test(source));
    // Pack up to 16 actual actor instances per compiled module, matching
    // the existing reference host's admission cap, to reduce compile cost.
    for(let offset=0;offset<cases.length;offset+=16){
      const batch=cases.slice(offset,offset+16);
      let program=source+'\npub fnc main(): int {\n';
      for(let i=0;i<batch.length;i++)program+='    val actor_'+i+' = spawn MultiPayment();\n';
      for(let step=0;step<5;step++)for(let i=0;i<batch.length;i++){
        if(step<batch[i].codes.length)program+='    actor_'+i+'.send('+batch[i].codes[step]+');\n';
      }
      program+='    return 0;\n}\n';
      const input=join(dir,'case.atto'),output=join(dir,'case.wasm');
      rmSync(output,{force:true});writeFileSync(input,program);
      const built=spawnSync(compiler,[input,'-o',output],{encoding:'utf8',timeout:30000});
      assert.ifError(built.error);assert.equal(built.status,0,seed+' offset '+offset+': '+built.stderr);
      const bytes=readFileSync(output),trace=[];
      const actual=runGuest(bytes,{onActorTrace:e=>trace.push(e)});
      assert.equal(actual.ok,true,seed+' offset '+offset+': '+actual.error);
      assert.equal(actual.value,0n);assert.equal(actual.actors,batch.length);
      const expected=batch.flatMap(c=>c.lines).join('\n')+'\n';
      assert.equal(actual.stdout,expected,seed+' offset '+offset);
      const total=batch.reduce((n,c)=>n+c.codes.length,0);
      assert.deepEqual(verify_actor_trace(trace),{actor_count:batch.length,admitted:total,completed:total});
      actors+=batch.length;deliveries+=total;modules++;
      digest.update(createHash('sha256').update(program).digest());digest.update(createHash('sha256').update(bytes).digest());
    }
    console.log('MULTI_ACTOR_SEED_PASS '+kind+' '+cases.length);
  }
  assert.equal(actors,14780);assert.equal(deliveries,43240);assert.equal(modules,925);
  console.log(JSON.stringify({scope:'multi_kind_actor_fifo_reference_host',modules,actors,deliveries,guest_source_and_artifact_digest:digest.digest('hex'),oracle_sha256:createHash('sha256').update(ref.stdout).digest('hex')}));
}finally{rmSync(dir,{recursive:true,force:true});rmSync(modulePath,{force:true});}
