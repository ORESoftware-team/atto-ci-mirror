import assert from 'node:assert/strict';
import {readFileSync, writeFileSync, mkdtempSync, rmSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';

const [compiler, oracle] = process.argv.slice(2);
assert.ok(compiler && oracle);
const ref = spawnSync(oracle, [], {encoding:'utf8', timeout:30000});
assert.ifError(ref.error);
assert.equal(ref.status,0,ref.stderr);
const rows = ref.stdout.trim().split('\n').map(line=>line.split(' '));
assert.equal(rows.length,2744);
assert.equal(new Set(rows.map(row=>row.slice(1).join(' '))).size,rows.length);
const source = readFileSync('src/effect_reducer.atto','utf8');
const dir = mkdtempSync(join(tmpdir(),'payment-effect-'));
const digest = createHash('sha256');
try {
    for (const [index,row] of rows.entries()) {
        assert.equal(row.length,13);
        assert.ok(row.every(v=>/^\d+$/.test(v)));
        const [expected,...actions] = row;
        let program = source + '\npub fnc main(): int {\n';
        for (const [name,value] of Object.entries({a:0,b:0,x:0,y:0,c:0,r:2,e:1,w:0})) program += '    const '+name+'0 = '+value+';\n';
        for(let i=0;i<3;i++){
            const j=i+1, [op,mode,slot,amount]=actions.slice(i*4,i*4+4).map(Number);
            assert.ok(op>=1 && op<=5 && mode>=0 && mode<=3 && (slot===0 || slot===1) && amount>=0 && amount<=11);
            const selected=slot===0?'a':'b', other=slot===0?'b':'a', prior=slot===0?'x':'y';
            const line=(name,expr)=>{program+='    const '+name+j+' = '+expr+';\n';};
            line('d','effect_decision('+[op,mode,amount,selected+i,prior+i,other+i,'c'+i].join(', ')+')');
            line('a','next_slot('+[op,slot===0,'a'+i,'d'+j].join(', ')+')');
            line('b','next_slot('+[op,slot===1,'b'+i,'d'+j].join(', ')+')');
            line('x','next_intent_amount('+[slot===0,'x'+i,amount,'d'+j].join(', ')+')');
            line('y','next_intent_amount('+[slot===1,'y'+i,amount,'d'+j].join(', ')+')');
            line('c','next_capture('+[op,selected+i,amount,'c'+i,'d'+j].join(', ')+')');
            line('r','next_revision('+['a'+i,'b'+i,'a'+j,'b'+j,'r'+i].join(', ')+')');
            line('e','next_epoch('+[op,'e'+i].join(', ')+')');
            line('w','(((w'+i+' * 16 + d'+j+') * 16 + c'+j+') * 16 + r'+j+') * 16 + e'+j);
        }
        program+='    return w3;\n}\n';
        const input=join(dir,'effect.atto'), output=join(dir,'effect.wasm');
        rmSync(output,{force:true});
        writeFileSync(input,program);
        const built=spawnSync(compiler,[input,'-o',output],{encoding:'utf8',timeout:30000});
        assert.ifError(built.error);
        assert.equal(built.status,0,'history '+index+': '+built.stderr);
        const bytes=readFileSync(output);
        assert.ok(WebAssembly.validate(bytes));
        const mod=new WebAssembly.Module(bytes);
        assert.deepEqual(WebAssembly.Module.imports(mod),[]);
        const guest=new WebAssembly.Instance(mod,{});
        assert.equal(guest.exports.main(),BigInt(expected),'history '+index+': '+actions.join(' '));
        assert.equal(guest.exports.panic_code.value,0);
        digest.update(createHash('sha256').update(program).digest());
        digest.update(createHash('sha256').update(bytes).digest());
    }
    console.log(JSON.stringify({scope:'bounded_capture_effect_histories',histories:rows.length,transitions:rows.length*3,guest_source_and_artifact_digest:digest.digest('hex'),oracle_sha256:createHash('sha256').update(ref.stdout).digest('hex')}));
} finally {rmSync(dir,{recursive:true,force:true});}
