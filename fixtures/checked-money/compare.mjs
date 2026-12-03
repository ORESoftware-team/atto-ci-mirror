import assert from 'node:assert/strict';
import { readFileSync, writeFileSync, mkdtempSync, rmSync, existsSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const [attoc, jsRoot, oracle] = process.argv.slice(2);
const {compileAttoScalarV1} = await import(pathToFileURL(resolve(jsRoot,'src/atto-scalar-v1.mjs')).href);
const ref=spawnSync(oracle,[],{encoding:'utf8',timeout:30000});
assert.ifError(ref.error);
assert.equal(ref.status,0,ref.stderr);
const rows=ref.stdout.trim().split('\n');
const values=[-(1n<<63n),-1000000n,-250n,-1n,0n,1n,250n,1000000n,(1n<<63n)-1n];
const valid=new Map();
let excluded=0;
for(const a of values) for(const b of values) for(const op of [0,1,2]){
    const n=op===0?a+b:op===1?a-b:a*b;
    if(n<values[0]||n>values.at(-1)){excluded++;continue;}
    valid.set([op,a,b].join(' '),n);
}
assert.equal(rows.length,valid.size);
assert.equal(valid.size+excluded,243);
const literal = n => n==='-9223372036854775808'?'(-9223372036854775807 - 1)':'('+n+')';
const digest=createHash('sha256');
const hash=b=>createHash('sha256').update(b).digest();
const dir=mkdtempSync(join(tmpdir(),'money-parity-'));
try{
    for(const row of rows){
        const [op,a,b,want,...extra]=row.split(' ');
        assert.equal(extra.length,0);
        assert.ok(valid.has([op,a,b].join(' ')));
        const expected=BigInt(want);
        assert.equal(expected,valid.get([op,a,b].join(' ')));
        valid.delete([op,a,b].join(' '));
        const source='pub fnc main(): int { return '+literal(a)+[' + ',' - ',' * '][Number(op)]+literal(b)+'; }\n';
        const input=join(dir,'case.atto'),out=join(dir,'case.wasm');
        rmSync(out,{force:true});writeFileSync(input,source);
        const r=spawnSync(attoc,[input,'-o',out],{encoding:'utf8',timeout:30000});
        assert.ifError(r.error);assert.equal(r.status,0,row+': '+r.stderr);
        const bytes=readFileSync(out);
        assert.ok(WebAssembly.validate(bytes));
        const mod=new WebAssembly.Module(bytes);
        assert.deepEqual(WebAssembly.Module.imports(mod),[]);
        const g=new WebAssembly.Instance(mod,{});
        assert.equal(g.exports.main(),expected,row);
        assert.equal(g.exports.panic_code.value,0,row);
        const esm=compileAttoScalarV1(source);
        const j=await import('data:text/javascript;charset=utf-8,'+encodeURIComponent(esm));
        assert.equal(j.main(),expected,row);
        digest.update(hash(source)).update(hash(bytes)).update(hash(esm));
    }
    assert.equal(valid.size,0);
    const negative='pub fnc main(): int { return unknown_minor_units; }\n';
    const input=join(dir,'negative.atto'),output=join(dir,'negative.wasm');
    writeFileSync(input,negative);
    const r=spawnSync(attoc,[input,'-o',output],{encoding:'utf8',timeout:30000});
    assert.ifError(r.error);assert.equal(r.status,1,r.stderr);
    assert.ok(r.stderr.includes('E_UNBOUND'),r.stderr);
    assert.ok(!existsSync(output));
    assert.throws(()=>compileAttoScalarV1(negative));
    console.log(JSON.stringify({scope:'checked_i64_money_rs_wasm_js',accepted:rows.length,excluded_overflow:excluded,compiler_negative:2,aggregate_source_wasm_esm_sha256:digest.digest('hex'),oracle_sha256:hash(ref.stdout).toString('hex')}));
}finally{rmSync(dir,{recursive:true,force:true});}
