import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdtempSync,rmSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {createHash} from 'node:crypto';
const [compiler,oracle,compilerRoot]=process.argv.slice(2);
assert.ok(compiler&&oracle&&compilerRoot);
const helpers=readFileSync('src/effect_reducer.atto','utf8');
assert.equal([...helpers.matchAll(/^fnc /gm)].length,8);
const methods=helpers.replace(/\b(pending_state|recorded_outcome)\(/g,'self.$1(')
  .replace(/^fnc self\./gm,'').replace(/^fnc /gm,'');
const template=readFileSync('src/capture_payment_actor.atto','utf8');
assert.equal(template.split('// INSERT_EFFECT_METHODS').length,2);
const source=template.replace('// INSERT_EFFECT_METHODS',methods);
const upstream=readFileSync(join(compilerRoot,'tests/conformance.mjs'),'utf8');
const start=upstream.indexOf('const ALLOWED_IMPORTS = ');
const end=upstream.indexOf('\nfunction header(',start);
assert.ok(start>=0&&end>start);
const modulePath=join(compilerRoot,'tests/holdings-sustained-runtime.generated.mjs');
const imports="import assert from 'node:assert/strict';\nimport { formatJavaDouble } from './java-double.mjs';\nimport {createStateRuntime} from './browser/state-runtime.mjs';\nimport {BROWSER_MAX_ACTORS,BROWSER_MAX_MAILBOX} from './actor-trace-refinement.mjs';\nconst decoder=new TextDecoder('utf-8',{fatal:true});\n";
writeFileSync(modulePath,imports+upstream.slice(start,end),{flag:'wx'});
const dir=mkdtempSync(join(tmpdir(),'capture-sustained-'));
const digest=createHash('sha256');
let actors=0,deliveries=0,positives=0,negatives=0;
try{
  const {runGuest}=await import(pathToFileURL(modulePath).href);
  const {verify_actor_trace,BROWSER_MAX_ACTORS,BROWSER_MAX_MAILBOX}=await import(pathToFileURL(join(compilerRoot,'tests/actor-trace-refinement.mjs')).href);
  assert.equal(BROWSER_MAX_ACTORS,16);assert.equal(BROWSER_MAX_MAILBOX,10000);
  const cases=[
    {name:'empty',actors:1,cycles:0},
    {name:'actor_capacity_empty',actors:16,cycles:0},
    {name:'sustained',actors:2,cycles:100},
    {name:'actor_capacity_active',actors:16,cycles:1},
    {name:'mailbox_capacity',actors:1,cycles:1250},
    {name:'actor_over_capacity',actors:17,cycles:0,error:'too many actors'},
    {name:'mailbox_over_capacity',actors:1,cycles:1250,extra:true,error:'mailbox full'}
  ];
  for(const c of cases){
    let program=source+'\npub fnc main(): int {\n';
    for(let i=0;i<c.actors;i++)program+='    val actor_'+i+' = spawn CapturePayment();\n';
    if(c.cycles){
      program+='    let int cycle = 0;\n    while cycle < '+c.cycles+' do\n';
      for(let i=0;i<c.actors;i++)for(const code of [1,5,5,3,9,13,10,0])program+='        actor_'+i+'.send('+code+');\n';
      program+='        cycle = cycle + 1;\n    done\n';
    }
    if(c.extra)program+='    actor_0.send(1);\n';
    program+='    return 0;\n}\n';
    const input=join(dir,'case.atto'),output=join(dir,'case.wasm');
    rmSync(output,{force:true});writeFileSync(input,program);
    const built=spawnSync(compiler,[input,'-o',output],{encoding:'utf8',timeout:30000});
    assert.ifError(built.error);assert.equal(built.status,0,c.name+': '+built.stderr);
    const bytes=readFileSync(output);const trace=[];
    const actual=runGuest(bytes,{onActorTrace:e=>trace.push(e)});
    if(c.error){
      assert.equal(actual.ok,false,c.name);
      assert.ok(actual.error.includes(c.error),c.name+': '+actual.error);
      assert.equal(actual.stdout,'');
      assert.equal(trace.filter(e=>e.kind==='receive_start').length,0);
      assert.equal(trace.filter(e=>e.kind==='receive_complete').length,0);
      assert.equal(trace.filter(e=>e.kind==='actor_spawn').length,Math.min(c.actors,16));
      assert.equal(trace.filter(e=>e.kind==='send_accept').length,c.extra?10000:0);
      negatives++;
    }else{
      const expected=spawnSync(oracle,[String(c.actors),String(c.cycles)],{encoding:'utf8',timeout:30000,maxBuffer:8*1024*1024});
      assert.ifError(expected.error);assert.equal(expected.status,0,expected.stderr);
      assert.equal(actual.ok,true,c.name+': '+actual.error);
      assert.equal(actual.value,0n);assert.equal(actual.actors,c.actors);
      assert.equal(actual.stdout,expected.stdout,c.name);
      const verified=verify_actor_trace(trace);
      assert.deepEqual(verified,{actor_count:c.actors,admitted:c.actors*c.cycles*8,completed:c.actors*c.cycles*8});
      actors+=verified.actor_count;deliveries+=verified.completed;positives++;
      digest.update(createHash('sha256').update(expected.stdout).digest());
    }
    digest.update(createHash('sha256').update(program).digest());
    digest.update(createHash('sha256').update(bytes).digest());
    console.log('SUSTAINED_CASE_PASS '+c.name);
  }
  assert.equal(actors,36);assert.equal(deliveries,11728);assert.equal(positives,5);assert.equal(negatives,2);
  console.log(JSON.stringify({scope:'payment_actor_sustained_reference_host',positive_modules:positives,host_limit_rejections:negatives,completed_actors:actors,completed_deliveries:deliveries,aggregate_sha256:digest.digest('hex')}));
}finally{rmSync(dir,{recursive:true,force:true});rmSync(modulePath,{force:true});}
