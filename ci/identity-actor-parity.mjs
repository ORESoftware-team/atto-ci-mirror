import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdtempSync,rmSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';
const [compiler,oracle,compilerRoot]=process.argv.slice(2);
assert.ok(compiler&&oracle&&compilerRoot);
const ref=spawnSync(oracle,[],{encoding:'utf8',timeout:30000,maxBuffer:8*1024*1024});
assert.ifError(ref.error);assert.equal(ref.status,0,ref.stderr);
const rows=ref.stdout.trim().split('\n');
assert.equal(rows.length,32);
assert.equal(new Set(rows.map(r=>r.split(' | ')[0])).size,32);
const helpers=['amount_reducer','effect_reducer','multi_effect_reducer'].map(n=>readFileSync('src/'+n+'.atto','utf8')).join('\n');
const names=[...helpers.matchAll(/^fnc (\w+)\(/gm)].map(m=>m[1]);
assert.equal(names.length,11);
const methods=helpers.replace(new RegExp('\\b('+names.join('|')+')\\(','g'),'self.$1(').replace(/^fnc self\./gm,'');
const template=readFileSync('src/identity_payment_actor.atto','utf8');
const slots=Array.from({length:8},(_,i)=>i+1);
function makeActor(actions) {
    const fields=slots.flatMap(i=>['id','status','kind','amount'].map(f=>'    let int '+f+'_'+i+' = 0;')).join('\n');
    const vocabulary=[];
    const keys=['operation','context_mode','identity','request_kind','request_amount'];
    for(const [field,name] of keys.entries()){
        vocabulary.push('    '+name+'(int code): int {');
        for(const [index,a] of actions.entries())vocabulary.push('        if code eq '+(index+1)+' then return '+a[field]+'; fi');
        vocabulary.push('        return 0;\n    }');
    }
    const lookup=slots.map(i=>'        if self.id_'+i+' eq identity then slot = '+i+'; fi').join('\n');
    const free=slots.map(i=>'            if slot eq 0 && self.id_'+i+' eq 0 then slot = '+i+'; fi').join('\n');
    const read=slots.map(i=>'        if slot eq '+i+' then\n            selected = self.status_'+i+';\n            prior_kind = self.kind_'+i+';\n            prior_amount = self.amount_'+i+';\n        fi').join('\n');
    const pending=slots.map(i=>'        if self.pending_state(self.status_'+i+') && slot != '+i+' then other = 1; fi').join('\n');
    const writes=slots.map(i=>[
      '        val new_status_'+i+' = self.next_slot(op, slot eq '+i+', self.status_'+i+', decision);',
      '        if new_status_'+i+' != self.status_'+i+' then changed = true; fi',
      '        self.status_'+i+' = new_status_'+i+';',
      '        if decision eq 1 && slot eq '+i+' then',
      '            self.id_'+i+' = identity;',
      '            self.kind_'+i+' = kind;',
      '            self.amount_'+i+' = amount;',
      '        fi'
    ].join('\n')).join('\n');
    const substitutions={'// FIELDS':fields,'// METHODS':methods,'// VOCABULARY':vocabulary.join('\n'),'// LOOKUP':lookup,'// FREE':free,'// READ':read,'// PENDING':pending,'// WRITE':writes};
    let source=template;
    for(const [marker,value] of Object.entries(substitutions)){
      assert.equal(source.split(marker).length,2,marker);
      source=source.replace(marker,value);
    }
    return source;
}
const upstream=readFileSync(join(compilerRoot,'tests/conformance.mjs'),'utf8');
const start=upstream.indexOf('const ALLOWED_IMPORTS = ');
const end=upstream.indexOf('\nfunction header(',start);
assert.ok(start>=0&&end>start);
const modulePath=join(compilerRoot,'tests/holdings-identity-runtime.generated.mjs');
const imports="import assert from 'node:assert/strict';\nimport { formatJavaDouble } from './java-double.mjs';\nimport {createStateRuntime} from './browser/state-runtime.mjs';\nimport {BROWSER_MAX_ACTORS,BROWSER_MAX_MAILBOX} from './actor-trace-refinement.mjs';\nconst decoder=new TextDecoder('utf-8',{fatal:true});\n";
writeFileSync(modulePath,imports+upstream.slice(start,end),{flag:'wx'});
const dir=mkdtempSync(join(tmpdir(),'identity-payment-actor-'));
const digest=createHash('sha256');
let deliveries=0,actors=0,capacity=0,invalid=0;
try{
  const {runGuest}=await import(pathToFileURL(modulePath).href);
  const {verify_actor_trace}=await import(pathToFileURL(join(compilerRoot,'tests/actor-trace-refinement.mjs')).href);
  for(const [index,row] of rows.entries()){
    const [input,output]=row.split(' | ');
    const [length,...args]=input.split(' ').map(Number);
    assert.equal(args.length,length*5);
    const expected=output.split(' ');
    assert.equal(expected.length,length*8);
    assert.ok(expected.every(s=>/^\d+$/.test(s)));
    const actions=[],codes=[],unique=new Map();
    for(let i=0;i<args.length;i+=5){
      const action=args.slice(i,i+5);
      assert.ok(action.every(Number.isSafeInteger));
      const key=action.join(',');
      if(!unique.has(key)){actions.push(action);unique.set(key,actions.length);}
      codes.push(unique.get(key));
    }
    let program=makeActor(actions)+'\npub fnc main(): int {\n    val payment_actor = spawn IdentityPayment();\n';
    for(const code of codes)program+='    payment_actor.send('+code+');\n';
    program+='    return 0;\n}\n';
    const inputPath=join(dir,'case.atto'),outputPath=join(dir,'case.wasm');
    rmSync(outputPath,{force:true});writeFileSync(inputPath,program);
    const built=spawnSync(compiler,[inputPath,'-o',outputPath],{encoding:'utf8',timeout:30000});
    assert.ifError(built.error);assert.equal(built.status,0,'case '+index+': '+built.stderr);
    const bytes=readFileSync(outputPath),trace=[];
    const actual=runGuest(bytes,{onActorTrace:e=>trace.push(e)});
    assert.equal(actual.ok,true,'case '+index+': '+actual.error);
    assert.equal(actual.value,0n);assert.equal(actual.stdout,expected.join('\n')+'\n','case '+index);
    assert.deepEqual(verify_actor_trace(trace),{actor_count:1,admitted:length,completed:length});
    for(let i=0;i<expected.length;i+=8){if(expected[i]==='15')capacity++;if(expected[i]==='16')invalid++;}
    actors++;deliveries+=length;
    digest.update(createHash('sha256').update(program).digest());digest.update(createHash('sha256').update(bytes).digest());
  }
  assert.equal(actors,32);assert.equal(capacity,64);assert.equal(invalid,288);
  assert.equal(deliveries,32*139);
  console.log(JSON.stringify({scope:'bounded_eight_identity_actor',actors,deliveries,capacity_rejections:capacity,invalid_identity_rejections:invalid,guest_source_and_artifact_digest:digest.digest('hex'),oracle_sha256:createHash('sha256').update(ref.stdout).digest('hex')}));
}finally{rmSync(dir,{recursive:true,force:true});rmSync(modulePath,{force:true});}
