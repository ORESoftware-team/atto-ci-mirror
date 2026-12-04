import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdtempSync,rmSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
const [compiler,opt]=process.argv.slice(2);assert.ok(compiler&&opt);
const hash=x=>createHash('sha256').update(x).digest('hex');
const run=(cmd,args,input)=>{const r=spawnSync(cmd,args,{input,encoding:'utf8',timeout:120000,maxBuffer:8*1024*1024});assert.ifError(r.error);assert.equal(r.signal,null);assert.equal(r.status,0,r.stdout+r.stderr);return r.stdout;};
const name=String.raw`[%][\w.$-]+`;
const bv=(x,w=64)=>'(_ bv'+BigInt.asUintN(w,BigInt(x))+' '+w+')';
const and=xs=>xs.length?'(and '+xs.join(' ')+')':'true';
const or=xs=>xs.length?'(or '+xs.join(' ')+')':'false';
const neg=x=>'(not '+x+')';
const eq=(a,b)=>'(= '+a+' '+b+')';
const wide=x=>'((_ sign_extend 1) '+x+')';
const cmp=(p,a,b)=>p==='eq'?eq(a,b):p==='ne'?neg(eq(a,b)):'(bv'+p+' '+a+' '+b+')';
const args=['a','b','op','same'];
const declarations=args.map(n=>'(declare-const '+n+' (_ BitVec 64))').join('\n');
const domain=and(['op','same'].map(n=>or([eq(n,bv(0)),eq(n,bv(1))])));
const exact='(ite '+eq('op',bv(0))+' (bvadd '+wide('a')+' '+wide('b')+') (bvsub '+wide('a')+' '+wide('b')+'))';
const ref='(ite '+eq('same',bv(0))+' '+bv(2)+' (ite (= '+exact+' ((_ sign_extend 1) ((_ extract 63 0) '+exact+'))) '+bv(0)+' '+bv(1)+'))';
const valueRef='(ite '+eq(ref,bv(0))+' ((_ extract 63 0) '+exact+') '+bv(0)+')';
function evaluate(ir,target=null,callee=null){
  // Only one i64 function with exactly four i64 arguments may match.
  const candidates=[];
  for(const m of ir.matchAll(/^define\b([^\n]*)\{\s*\n([\s\S]*?)^\}/gm)){
    const sig=m[1].match(/\bi64\s+@([\w.$-]+)\(([^)]*)\)/);
    if(!sig)continue;
    if(target!==null&&sig[1]!==target)continue;
    const params=sig[2].split(',').map(p=>p.trim());
    if(params.length!==4||params.some(p=>!new RegExp('^i64 '+name+'$').test(p)||!new RegExp(name+'$').test(p)))continue;
    candidates.push({symbol:sig[1],params:params.map(p=>p.match(new RegExp(name+'$'))[0]),body:m[2]});
  }
  assert.equal(candidates.length,1,'ambiguous or absent four-i64 helper');
  const fn=candidates[0],blocks=new Map();let cur=null;let calls=0;
  for(let line of fn.body.split('\n')){
    line=line.split(';')[0].trim();if(!line)continue;
    const label=line.match(/^([\w.$-]+):$/);
    if(label){cur=label[1];assert.ok(!blocks.has(cur));blocks.set(cur,[]);}
    else{if(cur===null){cur='__implicit_entry';blocks.set(cur,[]);}blocks.get(cur).push(line);}
  }
  assert.ok(blocks.size>0&&blocks.size<=128);
  const returns=[],traps=[],poisonSinks=[];let states=0,steps=0,flagged=0;
  const input=new Map(fn.params.map((p,i)=>[p,{type:'i64',term:args[i]}]));
  function value(env,token,type){
    token=token.trim();
    if(token.startsWith('%')){const v=env.get(token);assert.ok(v&&v.type===type,'unknown or mistyped '+token+' '+type);return v.term;}
    if(type==='i1'){assert.ok(['true','false','0','1'].includes(token));return ['true','1'].includes(token)?'true':'false';}
    assert.ok(type==='i64'&&/^-?\d+$/.test(token),'unsupported constant '+token);return bv(token);
  }
  function poison(env,token){token=token.trim();return token.startsWith('%')?(env.get(token)?.poison||'false'):'false';}
  function visit(label,prior,environment,path,seen){
    assert.ok(++states<=512,'path budget');assert.ok(!seen.has(label),'cyclic CFG unsupported');
    const body=blocks.get(label);assert.ok(body,'unknown block '+label);
    const env=new Map(environment),next=new Set([...seen,label]);let terminated=false;
    // PHI operands are read from the incoming environment, simultaneously.
    let index=0;
    for(;index<body.length;index++){
      const m=body[index].match(/^(%[\w.$-]+) = phi (i64|i1) (.+)$/);
      if(!m)break;
      const incoming=[...m[3].matchAll(/\[\s*([^,\]]+),\s*%([\w.$-]+)\s*\]/g)].filter(x=>x[2]===prior);
      assert.equal(incoming.length,1,'phi predecessor mismatch');
      env.set(m[1],{type:m[2],term:value(environment,incoming[0][1],m[2]),poison:poison(environment,incoming[0][1])});
    }
    for(;index<body.length;index++){
      assert.ok(++steps<=8192,'instruction budget');const line=body[index];let m;
      const set=(id,type,term,p='false')=>{assert.ok(!env.has(id),'duplicate SSA binding');env.set(id,{type,term,poison:p});};
      if((m=line.match(/^(%[\w.$-]+) = icmp (eq|ne|slt|sle|sgt|sge|ult|ule|ugt|uge) (i64|i1) ([^,]+), (.+)$/))){
        assert.ok(m[3]==='i64'||['eq','ne'].includes(m[2]));
        set(m[1],'i1',cmp(m[2],value(env,m[4],m[3]),value(env,m[5],m[3])),or([poison(env,m[4]),poison(env,m[5])]));
      }else if((m=line.match(/^(%[\w.$-]+) = (add|sub|or) (nsw|disjoint) i64 ([^,]+), (.+)$/))){
        const [id,op,flag,a,b]=m.slice(1);assert.ok((flag==='nsw'&&['add','sub'].includes(op))||(flag==='disjoint'&&op==='or'));
        const x=value(env,a,'i64'),y=value(env,b,'i64'),term='(bv'+op+' '+x+' '+y+')';
        const violated=flag==='nsw'?neg(eq('(bv'+op+' '+wide(x)+' '+wide(y)+')',wide(term))):neg(eq('(bvand '+x+' '+y+')',bv(0)));
        flagged++;set(id,'i64',term,or([poison(env,a),poison(env,b),violated]));
      }else if((m=line.match(/^(%[\w.$-]+) = (add|sub|and|or|xor) (i64|i1) ([^,]+), (.+)$/))){
        const [id,op,type,a,b]=m.slice(1);assert.ok(type==='i64'||['and','or','xor'].includes(op));
        set(id,type,'('+(type==='i64'?'bv':'')+op+' '+value(env,a,type)+' '+value(env,b,type)+')',or([poison(env,a),poison(env,b)]));
      }else if((m=line.match(/^(%[\w.$-]+) = (?:tail )?call \{\s*i64,\s*i1\s*\} @llvm\.(sadd|ssub)\.with\.overflow\.i64\(i64 ([^,]+), i64 ([^)]+)\)(?: #\d+)?$/))){
        const a=value(env,m[3],'i64'),b=value(env,m[4],'i64'),op=m[2]==='sadd'?'bvadd':'bvsub',res='('+op+' '+a+' '+b+')';
        set(m[1],'pair',[res,neg(eq('('+op+' '+wide(a)+' '+wide(b)+')',wide(res)))],or([poison(env,m[3]),poison(env,m[4])]));
      }else if((m=line.match(/^(%[\w.$-]+) = extractvalue \{\s*i64,\s*i1\s*\} (%[\w.$-]+), ([01])$/))){
        const pair=env.get(m[2]);assert.equal(pair?.type,'pair');set(m[1],m[3]==='0'?'i64':'i1',pair.term[Number(m[3])],pair.poison);
      }else if((m=line.match(/^(%[\w.$-]+) = call i64 @([\w.$-]+)\(([^)]*)\)$/))){
        assert.ok(callee&&m[2]===callee.symbol,'unverified callee');
        const actual=m[3].split(',').map(x=>x.trim().match(/^i64 (.+)$/));
        assert.equal(actual.length,4);
        assert.deepEqual(actual.map(x=>{assert.ok(x);return value(env,x[1],'i64');}),args,'callee argument identity required');
        const p=or(actual.map(x=>poison(env,x[1])));poisonSinks.push(and([...path,p]));path=[...path,neg(p)];calls++;set(m[1],'i64',callee.term);
      }else if((m=line.match(/^(%[\w.$-]+) = zext i1 (.+) to i64$/))){
        set(m[1],'i64','(ite '+value(env,m[2],'i1')+' '+bv(1)+' '+bv(0)+')',poison(env,m[2]));
      }else if((m=line.match(/^(%[\w.$-]+) = select i1 ([^,]+), (i64|i1) ([^,]+), (i64|i1) (.+)$/))){
        assert.equal(m[3],m[5]);const cond=value(env,m[2],'i1');set(m[1],m[3],'(ite '+cond+' '+value(env,m[4],m[3])+' '+value(env,m[6],m[3])+')',or([poison(env,m[2]),'(ite '+cond+' '+poison(env,m[4])+' '+poison(env,m[6])+')']));
      }else if((m=line.match(/^br i1 ([^,]+), label %([\w.$-]+), label %([\w.$-]+)$/))){
        assert.equal(index,body.length-1);const cond=value(env,m[1],'i1'),p=poison(env,m[1]);poisonSinks.push(and([...path,p]));path=[...path,neg(p)];
        visit(m[2],label,env,[...path,cond],next);visit(m[3],label,env,[...path,neg(cond)],next);terminated=true;
      }else if((m=line.match(/^br label %([\w.$-]+)$/))){
        assert.equal(index,body.length-1);visit(m[1],label,env,path,next);terminated=true;
      }else if((m=line.match(/^ret i64 (.+)$/))){
        assert.equal(index,body.length-1);const p=poison(env,m[1]);poisonSinks.push(and([...path,p]));returns.push({path:and([...path,neg(p)]),term:value(env,m[1],'i64')});terminated=true;
      }else if(/^(?:tail )?call void @llvm\.trap\(\)(?: #\d+)?$/.test(line)){
        assert.equal(body[index+1],'unreachable','trap must terminate');assert.equal(index+1,body.length-1);traps.push(and(path));terminated=true;
      }else if(line==='unreachable'){
        assert.equal(index,body.length-1);traps.push(and(path));terminated=true;
      }else throw Error('unsupported emitted instruction: '+line);
      if(terminated)break;
    }
    assert.ok(terminated,'missing terminator '+label);
  }
  visit(blocks.keys().next().value,null,input,[],new Set());
  return {symbol:fn.symbol,returns,traps,poisonSinks,states,steps,calls,flagged};
}
function solve(ir,target=null,callee=null,reference=ref){
  const m=evaluate(ir,target,callee);
  const obligations=['true',or(m.traps),or(m.poisonSinks),neg(or(m.returns.map(r=>r.path))),or(m.returns.map(r=>and([r.path,neg(eq(r.term,reference))])))];
  const smt='(set-logic QF_BV)\n'+declarations+'\n(assert '+domain+')\n'+obligations.map(x=>'(push)\n(assert '+x+')\n(check-sat)\n(pop)').join('\n')+'\n';
  const results=run('z3',['-in','-T:60'],smt).trim().split(/\s+/);
  const term=m.returns.reduceRight((acc,r)=>'(ite '+r.path+' '+r.term+' '+acc+')',bv(0));
  return {symbol:m.symbol,states:m.states,steps:m.steps,returnPaths:m.returns.length,trapPaths:m.traps.length,calls:m.calls,flagged:m.flagged,results,term,smt_sha256:hash(smt)};
}
const dir=mkdtempSync(join(tmpdir(),'checked-money-llvm-translation-'));
try{
  // Controls bind to the same interpreter and solver, not a second oracle.
  const wrong='define i64 @bad(i64 %a, i64 %b, i64 %op, i64 %same) {\nentry:\n ret i64 0\n}\n';
  assert.deepEqual(solve(wrong).results,['sat','unsat','unsat','unsat','sat']);
  const noReturn='define i64 @bad(i64 %a, i64 %b, i64 %op, i64 %same) {\nentry:\n unreachable\n}\n';
  assert.deepEqual(solve(noReturn).results,['sat','sat','unsat','sat','unsat']);
  assert.throws(()=>evaluate(wrong.replace('ret i64 0','%x = add nuw i64 %a, %b\n ret i64 %x')),/unsupported emitted instruction/);
  console.log('TRANSLATION_CONTROLS pass=3');
  const input=join(dir,'status.atto'),raw=join(dir,'status.ll'),norm=join(dir,'status.norm.ll');
  const source='pub fnc status(int a,int b,int op,int same): int {\n'+
  '    if same eq 0 { return 2; }\n'+
  '    if op eq 0 {\n'+
  '        if b > 0 { if a > 9223372036854775807 - b { return 1; } }\n'+
  '        if b < 0 { if a < (-9223372036854775807 - 1) - b { return 1; } }\n'+
  '    } else {\n'+
  '        if b > 0 { if a < (-9223372036854775807 - 1) + b { return 1; } }\n'+
  '        if b < 0 { if a > 9223372036854775807 + b { return 1; } }\n'+
  '    }\n    return 0;\n}\n'+
  'pub fnc checked_value(int a,int b,int op,int same): int {\n'+
  '    if status(a,b,op,same) eq 0 {\n'+
  '        if op eq 0 { return a + b; }\n'+
  '        return a - b;\n'+
  '    }\n    return 0;\n}\n'+
  'pub fnc main(): int { return checked_value(1,2,0,1); }\n';
  writeFileSync(input,source);run(compiler,[input,'-o',raw,'--emit-llvm']);
  run(opt,['-S','-passes=mem2reg,verify',raw,'-o',norm]);
  const ir=readFileSync(norm,'utf8');console.log('NORMALIZED_SYNTHETIC_IR_BEGIN\n'+ir+'\nNORMALIZED_SYNTHETIC_IR_END');
  const expected=['sat','unsat','unsat','unsat','unsat'];
  const status=solve(ir,'atto_func_0');
  assert.deepEqual(status.results,expected);assert.equal(status.calls,0);
  // Summary is derived from the proven actual callee CFG; not a substituted reference.
  const callee={symbol:status.symbol,term:status.term};
  const checked=solve(ir,'atto_func_1',callee,valueRef);
  assert.deepEqual(checked.results,expected);assert.ok(checked.calls>0);
  // Require the checker to find a value defect and deny unsupported call substitutions.
  const badValue='define i64 @bad(i64 %a, i64 %b, i64 %op, i64 %same) {\nentry:\n ret i64 0\n}\n';
  assert.deepEqual(solve(badValue,'bad',null,valueRef).results,['sat','unsat','unsat','unsat','sat']);
  const badCall=badValue.replace('ret i64 0','%r = call i64 @atto_func_0(i64 %b, i64 %a, i64 %op, i64 %same)\n ret i64 %r');
  assert.throws(()=>evaluate(badCall,'bad',callee),/callee argument identity required/);
  const foreignCall=badCall.replace('@atto_func_0','@unverified');
  assert.throws(()=>evaluate(foreignCall,'bad',callee),/unverified callee/);
  // The same solver must distinguish exposed poison from unselected poison.
  const poisonIR=wrong.replace('ret i64 0','%x = add nsw i64 9223372036854775807, 1\n ret i64 %x');
  const disjointIR=wrong.replace('ret i64 0','%x = or disjoint i64 1, 1\n ret i64 %x');
  const maskedIR=poisonIR.replace('ret i64 %x','%y = select i1 false, i64 %x, i64 0\n ret i64 %y');
  const branchIR=poisonIR.replace('ret i64 %x','%p = icmp eq i64 %x, 0\n br i1 %p, label %yes, label %no\nyes:\n ret i64 0\nno:\n ret i64 0');
  const zero=bv(0);
  assert.deepEqual(solve(poisonIR,null,null,zero).results,['sat','unsat','sat','sat','unsat']);
  assert.deepEqual(solve(disjointIR,null,null,zero).results,['sat','unsat','sat','sat','unsat']);
  assert.deepEqual(solve(maskedIR,null,null,zero).results,['sat','unsat','unsat','unsat','unsat']);
  assert.deepEqual(solve(branchIR,null,null,zero).results,['sat','unsat','sat','sat','unsat']);
  console.log('POISON_CONTROLS pass=4');
  // Prevent whole-module constant folding/dead-function deletion: only
  // externalize the two exact helper definitions in this synthetic module.
  // This is explicitly a retention variant, not the unmodified executable.
  let retained=0;
  const retainedIr=ir.replace(/^define internal i64 @(atto_func_[01])\(/gm,(_,name)=>{retained++;return 'define i64 @'+name+'(';});
  assert.equal(retained,2);
  assert.equal(retainedIr.replace(/^define i64 @(atto_func_[01])\(/gm,(_,name)=>'define internal i64 @'+name+'('),ir);
  const keep=join(dir,'retained.ll'),optimized=join(dir,'optimized.ll');
  writeFileSync(keep,retainedIr);
  run(opt,['-passes=verify','-disable-output',keep]);
  run(opt,['-S','-passes=default<O2>,verify',keep,'-o',optimized]);
  const o2=readFileSync(optimized,'utf8');
  console.log('O2_SYNTHETIC_IR_BEGIN\n'+o2+'\nO2_SYNTHETIC_IR_END');
  // Permit only explicitly modeled IR; no stripping flags or replacing
  // unsupported operations. An optimizer-induced unsupported operation fails.
  const os=solve(o2,'atto_func_0');
  assert.deepEqual(os.results,expected);assert.equal(os.calls,0);
  const ov=solve(o2,'atto_func_1',{symbol:os.symbol,term:os.term},valueRef);
  assert.deepEqual(ov.results,expected);
  const summarize=x=>{const {term,...rest}=x;return rest;};
  console.log(JSON.stringify({pipeline:'default<O2>,verify',retention_variant:true,normalized_sha256:hash(ir),retained_sha256:hash(retainedIr),optimized_sha256:hash(o2),status:summarize(os),checked_value:summarize(ov)}));
  const report=x=>{const {term,...rest}=x;return rest;};
  console.log(JSON.stringify({source_sha256:hash(source),emitted_ir_sha256:hash(readFileSync(raw)),normalized_ir_sha256:hash(ir),status:report(status),checked_value:report(checked),controls:10}));
}finally{rmSync(dir,{recursive:true,force:true});}
