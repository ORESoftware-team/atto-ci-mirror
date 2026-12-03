// Serial bounded mailbox host, based on pinned compiler's virtual_hardware_actor_guest.rs ABI.
// All decisions and mutations execute in actual per-actor Wasm instances, not JS.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync, mkdtempSync, rmSync, existsSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
const [compiler, oracle] = process.argv.slice(2);
const ref = spawnSync(oracle,[],{encoding:'utf8',timeout:30000});
assert.ifError(ref.error);
assert.equal(ref.status,0,ref.stderr);
const expected=ref.stdout.trim().split('\n');
assert.equal(expected.length,19);
const dir=mkdtempSync(join(tmpdir(),'payment-actor-'));
const hash=b=>createHash('sha256').update(b).digest('hex');
try {
    const source=readFileSync('src/payment_actor.atto');
    const input=join(dir,'actor.atto'), output=join(dir,'actor.wasm');
    writeFileSync(input,source);
    const result=spawnSync(compiler,[input,'-o',output],{encoding:'utf8',timeout:30000});
    assert.ifError(result.error);
    assert.equal(result.status,0,result.stderr);
    const bytes=readFileSync(output);
    assert.ok(WebAssembly.validate(bytes));
    const module=new WebAssembly.Module(bytes);
    const allowed=new Set(['print_i64','print_newline','actor_spawn','actor_send']);
    for(const imp of WebAssembly.Module.imports(module)) {
        assert.equal(imp.module,'atto');
        assert.ok(allowed.has(imp.name),imp.name);
    }
    const actors=[], actual=[];
    let active=-1, line='', fields=[];
    function host() {
        return {
            print_i64: value=>{ assert.ok(active>=0); line+=String(value); },
            print_newline: ()=>{ assert.ok(active>=0); fields.push(line); line=''; },
            actor_spawn: type=>{
                assert.equal(active,-1);
                assert.ok(actors.length<2);
                const instance=new WebAssembly.Instance(module,{atto:host()});
                instance.exports.actor_init(type);
                const id=actors.length;
                actors.push({type,instance,queue:[]});
                return id;
            },
            actor_send: (id,value)=>{
                assert.equal(active,-1);
                assert.ok(actors[id] && actors[id].queue.length<16);
                actors[id].queue.push(value);
            },
        };
    }
    const main=new WebAssembly.Instance(module,{atto:host()});
    assert.equal(main.exports.main(),0n);
    assert.equal(main.exports.panic_code.value,0);
    assert.equal(actors.length,2);
    assert.notEqual(actors[0].instance,actors[1].instance);
    for(const actor of actors) assert.notEqual(actor.instance,main);
    assert.deepEqual(actors.map(a=>a.queue.length),[10,9]);
    // Interleave FIFO deliveries across independently instantiated actor guests.
    const traces=[[],[]];
    for(let seq=0;seq<10;seq++) {
        for(let id=0;id<2;id++) {
            const a=actors[id];
            if(seq>=a.queue.length) continue;
            active=id; fields=[];
            a.instance.exports.actor_receive(a.type,a.queue[seq],BigInt(seq));
            assert.equal(a.instance.exports.panic_code.value,0);
            assert.equal(line,'');
            assert.equal(fields.length,4);
            traces[id].push(id+' '+fields.join(' '));
        }
    }
    active=-1;
    actual.push(...traces.flat());
    assert.deepEqual(actual,expected);
    console.log(JSON.stringify({scope:'scalar_payment_actor',actors:2,deliveries:actual.length,compared_fields:actual.length*4,source_sha256:hash(source),wasm_sha256:hash(bytes),oracle_sha256:hash(ref.stdout)}));
    const negative=join(dir,'adt-mail.atto'), rejected=join(dir,'adt-mail.wasm');
    writeFileSync(negative,'define actor Sink as receive(ActorMail<Result<int,int>> mail): void { return; } end pub fnc main(): int { return 0; }\n');
    const deny=spawnSync(compiler,[negative,'-o',rejected],{encoding:'utf8',timeout:30000});
    assert.equal(deny.status,1,deny.stderr);
    assert.ok(deny.stderr.includes('E_UNSUPPORTED_TYPE'),deny.stderr);
    assert.ok(!existsSync(rejected));
    console.log('PASS ADT actor mailbox rejected without artifact');
} finally {rmSync(dir,{recursive:true,force:true});}
