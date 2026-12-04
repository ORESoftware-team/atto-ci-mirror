import assert from 'node:assert/strict';
import {writeFileSync,mkdtempSync,rmSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
const [cp]=process.argv.slice(2);assert.ok(cp);
const run=(args)=>{const r=spawnSync('java',['--enable-native-access=ALL-UNNAMED','--sun-misc-unsafe-memory-access=allow','-cp',cp,'dev.oreslang.launcher.OresMain','--strict-atto-standalone',...args],{encoding:'utf8',timeout:120000,maxBuffer:1024*1024});assert.ifError(r.error);assert.equal(r.signal,null);return r;};
const ok=(args)=>{const r=run(args);assert.equal(r.status,0,r.stderr);assert.equal(r.stdout,'');return r;};
const lo=-(1n<<63n),hi=(1n<<63n)-1n;
const values=[lo,lo+1n,-1000000n,-1n,0n,1n,1000000n,hi-1n,hi];
const lit=n=>n===lo?'(-9223372036854775807 - 1)':'('+n+')';
const prefix=`pub fnc status(int a,int b,int op,int same): int {
    if same eq 0 { return 2; }
    if op eq 0 {
        if b > 0 { if a > 9223372036854775807 - b { return 1; } }
        if b < 0 { if a < (-9223372036854775807 - 1) - b { return 1; } }
    } else {
        if b > 0 { if a < (-9223372036854775807 - 1) + b { return 1; } }
        if b < 0 { if a > 9223372036854775807 + b { return 1; } }
    }
    return 0;
}
pub fnc checked_value(int a,int b,int op,int same): int {
    if status(a,b,op,same) eq 0 {
        if op eq 0 { return a + b; }
        return a - b;
    }
    return 0;
}
`;
const dir=mkdtempSync(join(tmpdir(),'checked-money-status-'));
const census=[0,0,0],digest=createHash('sha256');
let comparisons=0,programs=0;
const hash=x=>createHash('sha256').update(x).digest();
try {
    for(const op of [0,1]) for(const a of values){
        let main='pub fnc main(): int {\n';
        for(const b of values) for(const same of [0,1]){
            const exact=op===0?a+b:a-b;
            const status=same===0?2:exact<lo||exact>hi?1:0;
            const value=status===0?exact:0n;
            census[status]++;
            const args=[lit(a),lit(b),op,same].join(',');
            main+='if (status('+args+') eq '+status+') eq false { return 1; }\n';
            main+='if (checked_value('+args+') eq '+lit(value)+') eq false { return 2; }\n';
            comparisons+=2;
        }
        const source=prefix+main+'return 0;\n}\n';
        const input=join(dir,'case.atto');writeFileSync(input,source);
        ok(['--check',input]);ok([input]);
        digest.update(hash(source));console.log(JSON.stringify({program:programs+1,source_sha256:hash(source).toString('hex'),outcome:'GUEST_PASS'}));
        programs++;
    }
    for(const code of [1,2]){
        const input=join(dir,'negative.atto');writeFileSync(input,'pub fnc main(): int { return '+code+'; }\n');
        const r=run([input]);assert.equal(r.status,code,r.stderr);
    }
    assert.deepEqual(census,[121,41,162]);assert.equal(comparisons,648);assert.equal(programs,18);
    console.log(JSON.stringify({programs,cases:324,assertions:comparisons,observer_negative:2,expected_census:census,source_sha256:digest.digest('hex')}));
} finally {rmSync(dir,{recursive:true,force:true});}
