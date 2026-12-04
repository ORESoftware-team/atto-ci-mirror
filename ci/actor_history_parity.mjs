import assert from 'node:assert/strict';
import { readFileSync, writeFileSync, mkdtempSync, rmSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
const [compiler,oracle]=process.argv.slice(2);
const ref=spawnSync(oracle,[],{encoding:'utf8',timeout:30000});
assert.ifError(ref.error);assert.equal(ref.status,0,ref.stderr);
const rows=ref.stdout.trim().split('\n');
assert.equal(rows.length,343);
const seen=new Set();
const whole=readFileSync('src/payment_actor.atto','utf8');
const prefix=whole.slice(0,whole.indexOf('pub fnc main(): int'));
assert.ok(prefix.includes('receive(ActorMail<int> mail)'));
const hash=b=>createHash('sha256').update(b).digest();
const digest=createHash('sha256');
const dir=mkdtempSync(join(tmpdir(),'actor-histories-'));
try{
    for(const row of rows){
        const fields=row.split(' ');
        assert.equal(fields.length,15);
        assert.ok(fields.every(x=>/^-?\d+$/.test(x)));
        const actions=fields.slice(0,3);
        assert.ok(actions.every(x=>Number(x)>=1&&Number(x)<=7));
        const key=actions.join(',');
        assert.ok(!seen.has(key));seen.add(key);
        const expected=fields.slice(3);
        const src=prefix+'pub fnc main(): int { val a = spawn PaymentPilot(); '+actions.map(x=>'a.send('+x+');').join(' ')+' return 0; }\n';
        const input=join(dir,'case.atto'),output=join(dir,'case.wasm');
        rmSync(output,{force:true});writeFileSync(input,src);
        const build=spawnSync(compiler,[input,'-o',output],{encoding:'utf8',timeout:30000});
        assert.ifError(build.error);assert.equal(build.status,0,key+': '+build.stderr);
        const bytes=readFileSync(output);assert.ok(WebAssembly.validate(bytes));
        const module=new WebAssembly.Module(bytes);
        const allowed=new Set(['print_i64','print_newline','actor_spawn','actor_send']);
        for(const imp of WebAssembly.Module.imports(module)){assert.equal(imp.module,'atto');assert.ok(allowed.has(imp.name));}
        let actor=null, typeId=null, active=false, line='';
        const queue=[],actual=[];
        function host(){return {
            print_i64: n=>{assert.ok(active);line+=String(n);},
            print_newline: ()=>{assert.ok(active);actual.push(line);line='';},
            actor_spawn: type=>{assert.equal(actor,null);assert.ok(!active);actor=new WebAssembly.Instance(module,{atto:host()});actor.exports.actor_init(type);typeId=type;return 0;},
            actor_send: (id,v)=>{assert.equal(id,0);assert.ok(actor&&!active&&queue.length<3);queue.push(v);}
        };}
        const main=new WebAssembly.Instance(module,{atto:host()});
        assert.equal(main.exports.main(),0n);assert.equal(main.exports.panic_code.value,0);
        assert.ok(actor&&actor!==main);assert.deepEqual(queue.map(String),actions);
        active=true;
        for(let seq=0;seq<3;seq++){
            actor.exports.actor_receive(typeId,queue[seq],BigInt(seq));
            assert.equal(actor.exports.panic_code.value,0);
            assert.equal(line,'');assert.equal(actual.length,(seq+1)*4);
        }
        active=false;assert.deepEqual(actual,expected,key);
        digest.update(hash(src)).update(hash(bytes));
    }
    assert.equal(seen.size,343);
    console.log(JSON.stringify({scope:'bounded_actor_histories',histories:seen.size,deliveries:1029,fields:4116,source_artifact_sha256:digest.digest('hex'),oracle_sha256:hash(ref.stdout).toString('hex')}));
}finally{rmSync(dir,{recursive:true,force:true});}
