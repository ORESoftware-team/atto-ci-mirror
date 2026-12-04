import assert from 'node:assert/strict';
import {writeFileSync,mkdtempSync,rmSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
const [compiler]=process.argv.slice(2);assert.ok(compiler);
const hash=x=>createHash('sha256').update(x).digest('hex');
const run=(cmd,args,input)=>{const r=spawnSync(cmd,args,{input,encoding:'utf8',timeout:120000,maxBuffer:4*1024*1024});assert.ifError(r.error);assert.equal(r.signal,null);assert.equal(r.status,0,r.stderr+r.stdout);return r.stdout;};
const bv=(x,w)=>'(_ bv'+BigInt.asUintN(w,BigInt(x))+' '+w+')';
const eq=(a,b)=>'(= '+a+' '+b+')',not=x=>'(not '+x+')';
const and=xs=>xs.length?'(and '+xs.join(' ')+')':'true',or=xs=>xs.length?'(or '+xs.join(' ')+')':'false';
const wide=x=>'((_ sign_extend 1) '+x+')';
const args=['a','b','op','same'];
const domain=and(args.slice(2).map(x=>or([eq(x,bv(0,64)),eq(x,bv(1,64))])));
const exact='(ite '+eq('op',bv(0,64))+' (bvadd '+wide('a')+' '+wide('b')+') (bvsub '+wide('a')+' '+wide('b')+'))';
const reference='(ite '+eq('same',bv(0,64))+' '+bv(2,64)+' (ite (= '+exact+' '+wide('((_ extract 63 0) '+exact+')')+') '+bv(0,64)+' '+bv(1,64)+'))';
const valueReference='(ite '+eq(reference,bv(0,64))+' ((_ extract 63 0) '+exact+') '+bv(0,64)+')';
function evaluate(clif,target='status',summary=null){
  const lines=clif.split('\n');const start=lines.indexOf('; linked function '+target);assert.ok(start>=0,'missing status helper');
  const stop=lines.findIndex((l,i)=>i>start&&l.startsWith('; linked function '));
  const body=lines.slice(start+1,stop<0?undefined:stop);
  assert.match(body.join('\n'),/function [^\n]*\(i64, i64, i64, i64\) -> i64, i32\b/);
  const blocks=new Map(),refs=new Map(),sigs=new Map();let block=null,calls=0;
  for(let line of body){
    line=line.split(';')[0].trim();if(!line||line==='}')continue;
    if(line.startsWith('function '))continue;
    let decl;
    if((decl=line.match(/^(sig\d+) = (.+)$/))){assert.ok(!sigs.has(decl[1]));sigs.set(decl[1],decl[2]);continue;}
    if((decl=line.match(/^(fn\d+) = colocated (u0:\d+) (sig\d+)$/))){assert.ok(!refs.has(decl[1]));refs.set(decl[1],{symbol:decl[2],sig:decl[3]});continue;}
    const label=line.match(/^(block\d+)(?:\((.*)\))?:$/);
    if(label){
      const params=label[2]?label[2].split(',').map(p=>{const m=p.trim().match(/^(v\d+): i(8|32|64)$/);assert.ok(m,'unsupported block parameter '+p);return {id:m[1],w:Number(m[2])};}):[];
      block={params,code:[]};assert.ok(!blocks.has(label[1]));blocks.set(label[1],block);
    }else{assert.ok(block,'unknown preamble '+line);block.code.push(line);}
  }
  assert.ok(blocks.size>0&&blocks.size<=256);
  const returns=[];let states=0,steps=0;
  function visit(label,actual,old,path,seen){
    assert.ok(++states<=2048,'path budget');assert.ok(!seen.has(label),'cycle');
    const b=blocks.get(label);assert.ok(b,'unknown block '+label);assert.equal(b.params.length,actual.length);
    const env=new Map(old),next=new Set([...seen,label]);
    for(let i=0;i<actual.length;i++){assert.equal(actual[i].w,b.params[i].w);env.set(b.params[i].id,actual[i]);}
    const get=id=>{const v=env.get(id.trim());assert.ok(v,'undefined SSA '+id);return v;};
    const set=(id,w,t)=>{assert.ok(!env.has(id),'duplicate SSA '+id);env.set(id,{w,t});};
    const truth=v=>not(eq(v.t,bv(0,v.w)));
    const imm=(s,w)=>bv(BigInt(s.replaceAll('_','')),w);
    const pred=(cc,x,y)=>{assert.equal(x.w,y.w);const p={eq:'=',ne:'distinct',slt:'bvslt',sle:'bvsle',sgt:'bvsgt',sge:'bvsge'}[cc];assert.ok(p,'unsupported comparison '+cc);return '('+p+' '+x.t+' '+y.t+')';};
    const edge=target=>{const m=target.trim().match(/^(block\d+)(?:\(([^)]*)\))?$/);assert.ok(m,'unsupported target '+target);return [m[1],m[2]?m[2].split(',').map(get):[]];};
    let term=false;
    for(let i=0;i<b.code.length;i++){
      assert.ok(++steps<=32768,'instruction budget');const l=b.code[i];let m;
      if((m=l.match(/^(v\d+) = iconst\.i(8|32|64) ([-\w_]+)$/))){
        const w=Number(m[2]);set(m[1],w,imm(m[3],w));
      }else if((m=l.match(/^(v\d+) = icmp(?:\.i(?:8|32|64))? (eq|ne|slt|sle|sgt|sge) (v\d+), (v\d+)$/))){
        set(m[1],8,'(ite '+pred(m[2],get(m[3]),get(m[4]))+' '+bv(1,8)+' '+bv(0,8)+')');
      }else if((m=l.match(/^(v\d+) = icmp_imm(?:\.i(?:8|32|64))? (eq|ne|slt|sle|sgt|sge) (v\d+), ([-\w_]+)$/))){
        const x=get(m[3]);set(m[1],8,'(ite '+pred(m[2],x,{w:x.w,t:imm(m[4],x.w)})+' '+bv(1,8)+' '+bv(0,8)+')');
      }else if((m=l.match(/^(v\d+) = uextend\.i(32|64) (v\d+)$/))){
        const x=get(m[3]),w=Number(m[2]);assert.ok(w>x.w);set(m[1],w,'((_ zero_extend '+(w-x.w)+') '+x.t+')');
      }else if((m=l.match(/^(v\d+), (v\d+) = (sadd_overflow|ssub_overflow)(?:\.i64)? (v\d+), (v\d+)$/))){
        const x=get(m[4]),y=get(m[5]);assert.equal(x.w,64);assert.equal(y.w,64);
        const op=m[3]==='sadd_overflow'?'bvadd':'bvsub',t='('+op+' '+x.t+' '+y.t+')';
        const overflow=not(eq('('+op+' '+wide(x.t)+' '+wide(y.t)+')',wide(t)));
        set(m[1],64,t);set(m[2],8,'(ite '+overflow+' '+bv(1,8)+' '+bv(0,8)+')');
      }else if((m=l.match(/^(v\d+), (v\d+) = call (fn\d+)\(([^)]*)\)$/))){
        const callee=refs.get(m[3]);assert.ok(summary&&callee&&callee.symbol==='u0:0','unverified CLIF callee');
        assert.equal(sigs.get(callee.sig),'(i64, i64, i64, i64) -> i64, i32 system_v');
        const actual=m[4].split(',').map(get);
        assert.deepEqual(actual,args.map(t=>({w:64,t})),'callee argument identity required');
        calls++;set(m[1],64,summary.value);set(m[2],32,summary.fault);
      }else if((m=l.match(/^brif (v\d+), (block\d+(?:\([^)]*\))?), (block\d+(?:\([^)]*\))?)$/))){
        assert.equal(i,b.code.length-1);const p=truth(get(m[1]));const [a,aa]=edge(m[2]),[z,zz]=edge(m[3]);visit(a,aa,env,[...path,p],next);visit(z,zz,env,[...path,not(p)],next);term=true;
      }else if((m=l.match(/^jump (block\d+(?:\([^)]*\))?)$/))){
        assert.equal(i,b.code.length-1);const [a,aa]=edge(m[1]);visit(a,aa,env,path,next);term=true;
      }else if((m=l.match(/^return (v\d+), (v\d+)$/))){
        assert.equal(i,b.code.length-1);const v=get(m[1]),fault=get(m[2]);assert.equal(v.w,64);assert.equal(fault.w,32);returns.push({p:and(path),v:v.t,fault:fault.t});term=true;
      }else throw Error('unsupported emitted CLIF: '+l);
      if(term)break;
    }
    assert.ok(term,'missing terminator');
  }
  visit(blocks.keys().next().value,args.map(t=>({w:64,t})),new Map(),[],new Set());
  return {returns,states,steps,calls};
}
function solve(clif,target='status',summary=null,ref=reference){
  const m=evaluate(clif,target,summary);
  const queries=['true',or(m.returns.map(r=>and([r.p,not(eq(r.fault,bv(0,32)))]))),not(or(m.returns.map(r=>r.p))),or(m.returns.map(r=>and([r.p,not(eq(r.v,ref))])))];
  const smt='(set-logic QF_BV)\n'+args.map(x=>'(declare-const '+x+' (_ BitVec 64))').join('\n')+'\n(assert '+domain+')\n'+queries.map(q=>'(push)\n(assert '+q+')\n(check-sat)\n(pop)').join('\n')+'\n';
  const fold=(key,w)=>m.returns.reduceRight((acc,r)=>'(ite '+r.p+' '+r[key]+' '+acc+')',bv(0,w));
  return {states:m.states,steps:m.steps,returnPaths:m.returns.length,calls:m.calls,summary:{value:fold('v',64),fault:fold('fault',32)},results:run('z3',['-in','-T:60'],smt).trim().split(/\s+/),smt_sha256:hash(smt)};
}
const fixture='; linked function status\nfunction u0:0(i64, i64, i64, i64) -> i64, i32 system_v {\nblock0(v0: i64, v1: i64, v2: i64, v3: i64):\n v4 = iconst.i64 0\n v5 = iconst.i32 0\n return v4, v5\n}\n';
assert.deepEqual(solve(fixture).results,['sat','unsat','unsat','sat']);
assert.deepEqual(solve(fixture.replace('iconst.i32 0','iconst.i32 1')).results,['sat','sat','unsat','sat']);
assert.throws(()=>evaluate(fixture.replace('iconst.i64','load.i64')),/unsupported emitted CLIF/);
console.log('CLIF_CONTROLS pass=3');
const source='pub fnc status(int a,int b,int op,int same): int {\n'+
' if same eq 0 { return 2; }\n if op eq 0 {\n'+
'  if b > 0 { if a > 9223372036854775807 - b { return 1; } }\n'+
'  if b < 0 { if a < (-9223372036854775807 - 1) - b { return 1; } }\n'+
' } else {\n  if b > 0 { if a < (-9223372036854775807 - 1) + b { return 1; } }\n'+
'  if b < 0 { if a > 9223372036854775807 + b { return 1; } }\n'+
' }\n return 0;\n}\npub fnc checked_value(int a,int b,int op,int same): int {\n if status(a,b,op,same) eq 0 {\n  if op eq 0 { return a+b; }\n  return a-b;\n }\n return 0;\n}\npub fnc main(): int { return checked_value(1,2,0,1); }\n';
const dir=mkdtempSync(join(tmpdir(),'financial-clif-'));
try{
 const path=join(dir,'status.atto');writeFileSync(path,source);
 const ir=run(compiler,['ir',path]);console.log('CLIF_BEGIN\n'+ir+'\nCLIF_END');
 const expected=['sat','unsat','unsat','unsat'];
 const status=solve(ir);assert.deepEqual(status.results,expected);assert.equal(status.calls,0);
 // Verify the emitted section order as well as the function declaration map:
 // pinned producer declares program-order helper identifiers.
 assert.deepEqual([...ir.matchAll(/^; linked function (\w+)$/gm)].map(m=>m[1]),['status','checked_value','main']);
 const checked=solve(ir,'checked_value',status.summary,valueReference);
 assert.deepEqual(checked.results,expected);assert.ok(checked.calls>0);
 const callFixture=fixture.replace('; linked function status','; linked function checked_value').replace('block0(', ' sig0 = (i64, i64, i64, i64) -> i64, i32 system_v\n fn0 = colocated u0:0 sig0\nblock0(').replace('v4 = iconst.i64 0\n v5 = iconst.i32 0','v4, v5 = call fn0(v0, v1, v2, v3)');
 assert.throws(()=>evaluate(callFixture.replace('fn0(v0, v1','fn0(v1, v0'),'checked_value',status.summary),/callee argument identity required/);
 assert.throws(()=>evaluate(callFixture.replace('colocated u0:0','colocated u0:1'),'checked_value',status.summary),/unverified CLIF callee/);
 assert.deepEqual(solve(fixture,'status',null,valueReference).results,['sat','unsat','unsat','sat']);
 const report=x=>{const {summary,...rest}=x;return rest;};
 console.log(JSON.stringify({source_sha256:hash(source),clif_sha256:hash(ir),status:report(status),checked_value:report(checked),controls:6}));
}finally{rmSync(dir,{recursive:true,force:true});}
