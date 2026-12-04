import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdtempSync,rmSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
const [compiler]=process.argv.slice(2);assert.ok(compiler);
const hash=x=>createHash('sha256').update(x).digest('hex');
const run=(cmd,args,input)=>{const r=spawnSync(cmd,args,{input,encoding:'utf8',timeout:120000,maxBuffer:4*1024*1024});assert.ifError(r.error);assert.equal(r.signal,null,r.stderr);assert.equal(r.status,0,r.stderr+r.stdout);return r.stdout;};
const bv=(x,w)=>'(_ bv'+BigInt.asUintN(w,BigInt(x))+' '+w+')';
const eq=(a,b)=>'(= '+a+' '+b+')',not=x=>'(not '+x+')';
const and=xs=>xs.length?'(and '+xs.join(' ')+')':'true',or=xs=>xs.length?'(or '+xs.join(' ')+')':'false';
const wide=x=>'((_ sign_extend 1) '+x+')';
const val=(w,t)=>({w,t}),constant=(w,n)=>val(w,bv(n,w));
const width=b=>{assert.ok(b===0x7f||b===0x7e,'unsupported value type');return b===0x7f?32:64;};
function reader(bytes){
 let p=0;const byte=()=>{assert.ok(p<bytes.length,'truncated bytes');return bytes[p++];};
 const take=n=>{assert.ok(Number.isSafeInteger(n)&&n>=0&&n<=bytes.length-p,'invalid extent');const b=bytes.subarray(p,p+n);p+=n;return b;};
 const leb=(bits,signed)=>{let n=0n,shift=0n;for(let i=0;i<Math.ceil(bits/7);i++){const b=byte();n|=BigInt(b&127)<<shift;shift+=7n;if(!(b&128)){if(signed&&(b&64))n-=1n<<shift;assert.equal(signed?BigInt.asIntN(bits,n):BigInt.asUintN(bits,n),n,'LEB overflow');return n;}}throw Error('unterminated LEB');};
 const u=()=>Number(leb(32,false)),vec=f=>{const n=u();assert.ok(n<=4096);return Array.from({length:n},f);};
 return {byte,take,u,s:w=>leb(w,true),vec,done:()=>p===bytes.length};
}
function moduleOf(bytes){
 assert.ok(bytes.length<=1048576&&WebAssembly.validate(bytes),'invalid module');
 const r=reader(bytes);assert.deepEqual([...r.take(8)],[0,97,115,109,1,0,0,0]);
 const sections=new Map();
 while(!r.done()){const id=r.byte(),b=r.take(r.u());assert.ok([0,1,3,6,7,10].includes(id),'unsupported section');if(id){assert.ok(!sections.has(id));sections.set(id,b);}}
 const read=(id,f)=>{assert.ok(sections.has(id));const q=reader(sections.get(id)),v=f(q);assert.ok(q.done(),'trailing section data');return v;};
 const types=read(1,q=>q.vec(()=>{assert.equal(q.byte(),0x60);return {params:q.vec(()=>width(q.byte())),results:q.vec(()=>width(q.byte()))};}));
 const indices=read(3,q=>q.vec(()=>q.u()));
 const bodies=read(10,q=>q.vec(()=>q.take(q.u())));assert.equal(indices.length,bodies.length);
 assert.deepEqual([...sections.get(6)],[1,0x7f,1,0x41,0,0x0b],'unexpected global ABI');
 const exports=read(7,q=>q.vec(()=>({name:q.take(q.u()).toString('utf8'),kind:q.byte(),idx:q.u()})));
 assert.equal(exports.length,2);assert.ok(exports.some(e=>e.name==='panic_code'&&e.kind===3&&e.idx===0));
 const main=exports.find(e=>e.name==='main'&&e.kind===0);assert.ok(main);
 const sig=i=>{assert.ok(Number.isInteger(i)&&i>=0&&i<indices.length);const t=types[indices[i]];assert.ok(t);return t;};
 assert.deepEqual(sig(main.idx),{params:[],results:[64]});
 return {bodies,sig,main:main.idx};
}
function decode(body){
 const r=reader(body);const locals=r.vec(()=>{const n=r.u(),w=width(r.byte());assert.ok(n<=64);return Array(n).fill(w);}).flat();assert.ok(locals.length<=128);
 let count=0;
 function seq(depth=0){
  assert.ok(depth<=32);const out=[];
  while(true){
   assert.ok(++count<=4096);const op=r.byte();
   if(op===0x0b||op===5)return {out,end:op};
   if(op===4){
    const t=r.byte();assert.ok([0x40,0x7f,0x7e].includes(t),'unsupported if type');
    const yes=seq(depth+1);let no=[];
    if(yes.end===5){const n=seq(depth+1);assert.equal(n.end,0x0b);no=n.out;}
    out.push({op,t,yes:yes.out,no});continue;
   }
   let arg=null;
   if([0x10,0x20,0x21,0x22,0x24].includes(op))arg=r.u();
   else if(op===0x41||op===0x42)arg=r.s(op===0x41?32:64);
   else assert.ok([0,1,0x0f,0x45,0x46,0x47,0x50,0x51,0x52,0x53,0x55,0x57,0x59,0x71,0x72,0x7c,0x7d,0x83,0x84,0x85].includes(op),'unsupported opcode 0x'+op.toString(16));
   out.push({op,arg});
  }
 }
 const bodySeq=seq();assert.equal(bodySeq.end,0x0b);assert.ok(r.done());return {locals,code:bodySeq.out};
}
function evaluate(mod,target,params){
 const cache=new Map();let steps=0,states=0,calls=0;
 const decoded=i=>{if(!cache.has(i))cache.set(i,decode(mod.bodies[i]));return cache.get(i);};
 const clone=s=>({...s,stack:[...s.stack],locals:[...s.locals],path:[...s.path]});
 function invoke(idx,actual,base,active){
  assert.ok(!active.includes(idx)&&active.length<12,'recursive call');const sig=mod.sig(idx),f=decoded(idx);
  assert.deepEqual(actual.map(x=>x.w),sig.params);assert.deepEqual(sig.results,[64]);
  const stack=[],locals=[...actual,...f.locals.map(w=>constant(w,0))];
  function sequence(code,initial){
   let current=[initial];
   for(const ins of code){
    const next=[];
    for(const original of current){
     if(original.kind!=='run'){next.push(original);continue;}
     assert.ok(++steps<=200000&&++states<=200000,'symbolic budget');
     const s=clone(original),{op,arg}=ins;
     const pop=w=>{const a=s.stack.pop();assert.ok(a,'stack underflow');if(w)assert.equal(a.w,w);return a;};
     const push=x=>{s.stack.push(x);assert.ok(s.stack.length<=128);};
     if(op===0){s.kind='trap';}
     else if(op===1){}
     else if(op===0x0f){s.result=pop(64);s.kind='return';}
     else if(op===0x20){assert.ok(s.locals[arg]);push(s.locals[arg]);}
     else if(op===0x21||op===0x22){assert.ok(s.locals[arg]);const x=pop(s.locals[arg].w);s.locals[arg]=x;if(op===0x22)push(x);}
     else if(op===0x24){assert.equal(arg,0);s.panic=pop(32);}
     else if(op===0x41||op===0x42)push(constant(op===0x41?32:64,arg));
     else if(op===0x45||op===0x50){const a=pop(op===0x45?32:64);push(val(32,'(ite '+eq(a.t,bv(0,a.w))+' '+bv(1,32)+' '+bv(0,32)+')'));}
     else if([0x46,0x47,0x51,0x52,0x53,0x55,0x57,0x59].includes(op)){
      const w=op<=0x47?32:64,b=pop(w),a=pop(w),cmp={70:'=',71:'distinct',81:'=',82:'distinct',83:'bvslt',85:'bvsgt',87:'bvsle',89:'bvsge'}[op];
      push(val(32,'(ite ('+cmp+' '+a.t+' '+b.t+') '+bv(1,32)+' '+bv(0,32)+')'));
     }else if([0x71,0x72,0x7c,0x7d,0x83,0x84,0x85].includes(op)){
      const w=op===0x71||op===0x72?32:64,b=pop(w),a=pop(w),fn={113:'bvand',114:'bvor',124:'bvadd',125:'bvsub',131:'bvand',132:'bvor',133:'bvxor'}[op];
      push(val(w,'('+fn+' '+a.t+' '+b.t+')'));
     }else if(op===4){
      const cond=not(eq(pop(32).t,bv(0,32))),height=s.stack.length;
      for(const [branch,p] of [[ins.yes,cond],[ins.no,not(cond)]]){
       const b=clone(s);b.path.push(p);
       for(const x of sequence(branch,b)){if(x.kind==='run'){assert.equal(x.stack.length,height+(ins.t===0x40?0:1));if(ins.t!==0x40)assert.equal(x.stack.at(-1).w,width(ins.t));}next.push(x);}
      }continue;
     }else if(op===0x10){
      calls++;const callee=mod.sig(arg);assert.deepEqual(callee.results,[64]);const args=callee.params.map((_,i)=>pop(callee.params[callee.params.length-1-i])).reverse();
      for(const ret of invoke(arg,args,s,[...active,idx])){
       const x=clone(s);x.path=ret.path;x.panic=ret.panic;
       if(ret.kind==='trap')x.kind='trap';else x.stack.push(ret.result);
       next.push(x);
      }continue;
     }else throw Error('unmodeled instruction');
     next.push(s);
    }
    current=next;assert.ok(current.length<=8192,'path count');
   }
   return current;
  }
  const outcomes=sequence(f.code,{kind:'run',stack,locals,path:[...base.path],panic:base.panic});
  for(const s of outcomes)if(s.kind==='run'){assert.equal(s.stack.length,1);s.result=s.stack[0];assert.equal(s.result.w,64);s.kind='return';}
  return outcomes;
 }
 const paths=invoke(target,params,{path:[],panic:constant(32,0)},[]);
 return {paths,steps,states,calls};
}
const args=['a','b','op','same'];
const domain=and(args.slice(2).map(x=>or([eq(x,bv(0,64)),eq(x,bv(1,64))])));
const exact='(ite '+eq('op',bv(0,64))+' (bvadd '+wide('a')+' '+wide('b')+') (bvsub '+wide('a')+' '+wide('b')+'))';
const reference='(ite '+eq('same',bv(0,64))+' '+bv(2,64)+' (ite (= '+exact+' '+wide('((_ extract 63 0) '+exact+')')+') '+bv(0,64)+' '+bv(1,64)+'))';
const valueRef='(ite '+eq(reference,bv(0,64))+' ((_ extract 63 0) '+exact+') '+bv(0,64)+')';
function solve(mod,idx,names,assumption,ref,overflow=null){
 const m=evaluate(mod,idx,names.map(t=>val(64,t)));
 const rets=m.paths.filter(x=>x.kind==='return'),traps=m.paths.filter(x=>x.kind==='trap');
 const trap=or(traps.map(x=>and(x.path)));
 const qs=['true',overflow===null?trap:not(eq(trap,overflow)),not(or(m.paths.map(x=>and(x.path)))),or(rets.map(x=>and([...x.path,not(eq(x.result.t,ref))]))),or(m.paths.map(x=>and([...x.path,not(eq(x.panic.t,bv(x.kind==='trap'?1:0,32)))])))];
 const smt='(set-logic QF_BV)\n'+names.map(x=>'(declare-const '+x+' (_ BitVec 64))').join('\n')+'\n(assert '+assumption+')\n'+qs.map(q=>'(push)\n(assert '+q+')\n(check-sat)\n(pop)').join('\n')+'\n';
 return {idx,steps:m.steps,states:m.states,calls:m.calls,returnPaths:rets.length,trapPaths:traps.length,results:run('z3',['-in','-T:60'],smt).trim().split(/\s+/),smt_sha256:hash(smt)};
}
const source='pub fnc status(int a,int b,int op,int same): int {\n'+
' if same eq 0 { return 2; }\n if op eq 0 {\n'+
'  if b > 0 { if a > 9223372036854775807 - b { return 1; } }\n'+
'  if b < 0 { if a < (-9223372036854775807 - 1) - b { return 1; } }\n'+
' } else {\n  if b > 0 { if a < (-9223372036854775807 - 1) + b { return 1; } }\n'+
'  if b < 0 { if a > 9223372036854775807 + b { return 1; } }\n'+
' }\n return 0;\n}\npub fnc checked_value(int a,int b,int op,int same): int {\n if status(a,b,op,same) eq 0 {\n  if op eq 0 { return a+b; }\n  return a-b;\n }\n return 0;\n}\npub fnc main(): int { return checked_value(1,2,0,1); }\n';
const expected=['sat','unsat','unsat','unsat','unsat'];
const fake={bodies:[Buffer.from([0,0x42,0,0x0b])],sig:()=>({params:[64,64,64,64],results:[64]})};
assert.deepEqual(solve(fake,0,args,domain,reference).results,['sat','unsat','unsat','sat','unsat']);
const trapFake={...fake,bodies:[Buffer.from([0,0x41,2,0x24,0,0,0x0b])]};
assert.deepEqual(solve(trapFake,0,args,domain,reference).results,['sat','sat','unsat','unsat','sat']);
assert.throws(()=>decode(Buffer.from([0,0x28,0x0b])),/unsupported opcode/);
console.log('WASM_SYMBOLIC_CONTROLS pass=3');
const dir=mkdtempSync(join(tmpdir(),'financial-wasm-symbolic-'));
try{
 const input=join(dir,'status.atto'),output=join(dir,'status.wasm');writeFileSync(input,source);run(compiler,[input,'-o',output]);
 const bytes=readFileSync(output),mod=moduleOf(bytes);
 const targets=mod.bodies.map((_,i)=>i).filter(i=>JSON.stringify(mod.sig(i))===JSON.stringify({params:[64,64,64,64],results:[64]}));assert.equal(targets.length,2);
 const main=decode(mod.bodies[mod.main]);const mainCalls=main.code.filter(x=>x.op===0x10).map(x=>x.arg);
 assert.equal(mainCalls.length,1);assert.ok(targets.includes(mainCalls[0]));
 const checkedIndex=mainCalls[0],statusIndex=targets.find(i=>i!==checkedIndex);
 const directCalls=code=>code.flatMap(x=>x.op===0x10?[x.arg]:x.op===4?[...directCalls(x.yes),...directCalls(x.no)]:[]);
 assert.ok(directCalls(decode(mod.bodies[checkedIndex]).code).includes(statusIndex),'missing actual status call');
 const arithmetic=[];
 for(const [idx,op] of [[0,'bvadd'],[1,'bvsub']]){
  assert.deepEqual(mod.sig(idx),{params:[64,64],results:[64]});
  const result='('+op+' a b)',overflow=not(eq('('+op+' '+wide('a')+' '+wide('b')+')',wide(result)));
  const proof=solve(mod,idx,['a','b'],'true',result,overflow);assert.deepEqual(proof.results,expected);arithmetic.push(proof);
 }
 const status=solve(mod,statusIndex,args,domain,reference);assert.deepEqual(status.results,expected);assert.ok(status.calls>0);
 const checked=solve(mod,checkedIndex,args,domain,valueRef);assert.deepEqual(checked.results,expected);assert.ok(checked.calls>status.calls);
 // Mutate the synthetic interpreter input, not the compiler artifact or host policy.
 // Replacing a helper with constant zero must be detected as an incorrect value.
 const mutated={...mod,bodies:[...mod.bodies]};mutated.bodies[checkedIndex]=Buffer.from([0,0x42,0,0x0b]);
 assert.equal(solve(mutated,checkedIndex,args,domain,valueRef).results[3],'sat');
 // Wrong argument order in an actual direct call must cause semantic mismatch.
 // A separate valid-instruction synthetic body calls status with a/b exchanged.
 const order={...mod,bodies:[...mod.bodies]};assert.ok(statusIndex<128);
 order.bodies[checkedIndex]=Buffer.from([0,0x20,1,0x20,0,0x20,2,0x20,3,0x10,statusIndex,0x0b]);
 assert.equal(solve(order,checkedIndex,args,domain,reference).results[3],'sat');
 assert.throws(()=>evaluate({...mod,bodies:mod.bodies.map((b,i)=>i===checkedIndex?Buffer.from([0,0x20,0,0x20,1,0x20,2,0x20,3,0x10,checkedIndex,0x0b]):b)},checkedIndex,args.map(t=>val(64,t))),/recursive call/);
 console.log(JSON.stringify({source_sha256:hash(source),wasm_sha256:hash(bytes),status_body_sha256:hash(mod.bodies[statusIndex]),value_body_sha256:hash(mod.bodies[checkedIndex]),arithmetic,status,checked_value:checked,controls:6}));
}finally{rmSync(dir,{recursive:true,force:true});}
