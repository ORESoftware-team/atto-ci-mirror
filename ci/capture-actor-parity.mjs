import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdtempSync,rmSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';

const [compiler,oracle,compilerRoot,mode]=process.argv.slice(2);
assert.ok(mode===undefined||mode==='--boundary');
const boundary=mode==='--boundary';
assert.ok(compiler&&oracle&&compilerRoot);
const ref=spawnSync(oracle,[],{encoding:'utf8',timeout:30000,maxBuffer:8*1024*1024});
assert.ifError(ref.error);assert.equal(ref.status,0,ref.stderr);
const rows=ref.stdout.trim().split('\n').map(l=>l.split(' '));
assert.equal(rows.length,2744);
assert.equal(new Set(rows.map(r=>r.slice(1).join(' '))).size,rows.length);
const actions=[
 '1 0 0 3','1 0 0 4','1 0 1 3','2 0 0 0','3 0 0 3','4 0 0 3',
 '3 0 0 4','2 0 1 0','3 0 1 3','1 1 0 3','1 2 0 3','1 3 0 3',
 '5 0 0 0','1 0 0 11'
];
const helpers=readFileSync('src/effect_reducer.atto','utf8');
assert.equal([...helpers.matchAll(/^fnc /gm)].length,8);
const methods=helpers.replace(/\b(pending_state|recorded_outcome)\(/g,'self.$1(')
  .replace(/^fnc self\./gm,'').replace(/^fnc /gm,'');
const template=readFileSync('src/capture_payment_actor.atto','utf8');
assert.equal(template.split('// INSERT_EFFECT_METHODS').length,2);
const source=template.replace('// INSERT_EFFECT_METHODS',methods);
// Reuse the pinned upstream runGuest implementation exactly. The full
// conformance module also initializes a compiler and runs unrelated suites;
// extract its contiguous guest runtime section, keeping upstream imports.
const upstream=readFileSync(join(compilerRoot,'tests/conformance.mjs'),'utf8');
const start=upstream.indexOf('const ALLOWED_IMPORTS = ');
const end=upstream.indexOf('\nfunction header(',start);
assert.ok(start>=0&&end>start);
const runtime=upstream.slice(start,end);
assert.ok(runtime.includes('export function runGuest('));
const modulePath=join(compilerRoot,'tests/holdings-guest-runtime.generated.mjs');
const imports="import assert from 'node:assert/strict';\nimport { formatJavaDouble } from './java-double.mjs';\nimport {createStateRuntime} from './browser/state-runtime.mjs';\nimport {BROWSER_MAX_ACTORS,BROWSER_MAX_MAILBOX} from './actor-trace-refinement.mjs';\nconst decoder=new TextDecoder('utf-8',{fatal:true});\n";
writeFileSync(modulePath,imports+runtime,{flag:'wx'});
const dir=mkdtempSync(join(tmpdir(),'capture-actor-'));
const digest=createHash('sha256');
let deliveries=0,actors=0,modules=0;
try{
  const {runGuest}=await import(pathToFileURL(modulePath).href);
  const {verify_actor_trace}=await import(pathToFileURL(join(compilerRoot,'tests/actor-trace-refinement.mjs')).href);
  const decode=row=>{
    assert.equal(row.length,13);assert.ok(row.every(v=>/^\d+$/.test(v)));
    const codes=[];
    for(let i=1;i<13;i+=4){
      const code=actions.indexOf(row.slice(i,i+4).join(' '))+1;
      assert.ok(code>0);codes.push(code);
    }
    const witness=BigInt(row[0]);
    return {codes,lines:[32n,16n,0n].flatMap(n=>[12n,8n,4n,0n].map(d=>((witness>>(n+d))&15n).toString()))};
  };
  const cases=[];
  if(boundary){
    const indexed=new Map(rows.map(row=>{const d=decode(row);return [d.codes.join(','),d];}));
    const selected=[[1,5,5],[1,4,5],[1,6,1],[3,9,9],[1,13,5],[1,3,5],[1,7,5],[14,1,5]];
    for(const codes of selected){
      const valid=indexed.get(codes.join(','));
      assert.ok(valid);
      for(const bad of [-2147483647,-1,0,15,2147483647]){
        for(let position=0;position<=3;position++){
          const withInvalid={codes:[...valid.codes],lines:[...valid.lines]};
          withInvalid.codes.splice(position,0,bad);
          withInvalid.lines.splice(position*4,0,'-1');
          cases.push([valid,withInvalid]);
        }
      }
    }
    assert.equal(cases.length,160);
  }else{
    for(let i=0;i<rows.length/2;i++)cases.push([decode(rows[i]),decode(rows[rows.length-1-i])]);
  }
  for(const [i,[a,b]] of cases.entries()){
    let program=source+'\npub fnc main(): int {\n    val first = spawn CapturePayment();\n    val second = spawn CapturePayment();\n';
    for(let j=0;j<Math.max(a.codes.length,b.codes.length);j++){
      if(j<a.codes.length)program+='    first.send('+a.codes[j]+');\n';
      if(j<b.codes.length)program+='    second.send('+b.codes[j]+');\n';
    }
    program+='    return 0;\n}\n';
    const input=join(dir,'actor.atto'),output=join(dir,'actor.wasm');
    rmSync(output,{force:true});writeFileSync(input,program);
    const built=spawnSync(compiler,[input,'-o',output],{encoding:'utf8',timeout:30000});
    assert.ifError(built.error);assert.equal(built.status,0,'pair '+i+': '+built.stderr);
    const bytes=readFileSync(output);
    const trace=[];
    const actual=runGuest(bytes,{onActorTrace:event=>trace.push(event)});
    assert.equal(actual.ok,true,'pair '+i+': '+JSON.stringify(actual.error??''));
    assert.equal(actual.value,0n);assert.equal(actual.actors,2);
    assert.equal(actual.stdout,[...a.lines,...b.lines].join('\n')+'\n','pair '+i);
    const verified=verify_actor_trace(trace);
    const total=a.codes.length+b.codes.length;
    assert.deepEqual(verified,{actor_count:2,admitted:total,completed:total});
    if(boundary){
      // Mutate only a copy of the observed trace, never the execution host.
      const missing=structuredClone(trace);
      const complete=missing.findIndex(e=>e.kind==='receive_complete');
      assert.ok(complete>=0);missing.splice(complete,1);
      assert.throws(()=>verify_actor_trace(missing));
      const wrong=structuredClone(trace);
      const delivery=wrong.find(e=>e.kind==='receive_start');
      assert.ok(delivery);delivery.generation++;
      assert.throws(()=>verify_actor_trace(wrong));
    }
    actors+=verified.actor_count;deliveries+=verified.completed;modules++;
    digest.update(createHash('sha256').update(program).digest());
    digest.update(createHash('sha256').update(bytes).digest());
  }
  assert.equal(actors,boundary?320:2744);assert.equal(deliveries,boundary?1120:8232);assert.equal(modules,boundary?160:1372);
  console.log(JSON.stringify({scope:boundary?'capture_actor_invalid_mail_boundaries':'capture_actor_fifo_reference_host',modules,actors,deliveries,invalid_messages:boundary?160:0,trace_negative_controls:boundary?320:0,guest_source_and_artifact_digest:digest.digest('hex'),oracle_sha256:createHash('sha256').update(ref.stdout).digest('hex')}));
}finally{rmSync(dir,{recursive:true,force:true});rmSync(modulePath,{force:true});}
