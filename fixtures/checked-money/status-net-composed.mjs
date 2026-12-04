import assert from 'node:assert/strict';
import {writeFileSync,readFileSync,mkdtempSync,rmSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
const [compiler,reader]=process.argv.slice(2).map(resolvePath=>resolve(resolvePath));assert.ok(compiler&&reader);
const hash=x=>createHash('sha256').update(x).digest('hex');
const run=(cmd,args,input)=>{const r=spawnSync(cmd,args,{input,encoding:'utf8',timeout:120000,maxBuffer:4*1024*1024});assert.ifError(r.error);assert.equal(r.signal,null,cmd+' '+args[0]+' '+r.stderr+' '+r.stdout);assert.equal(r.status,0,r.stderr+r.stdout);return r.stdout;};
const bv=(x,w)=>'(_ bv'+BigInt.asUintN(w,BigInt(x))+' '+w+')';
const eq=(a,b)=>'(= '+a+' '+b+')',not=x=>'(not '+x+')';
const and=xs=>xs.length?'(and '+xs.join(' ')+')':'true',or=xs=>xs.length?'(or '+xs.join(' ')+')':'false';
const wide=x=>'((_ sign_extend 1) '+x+')';
const args=['a','b','op','same'];
const domain=and(args.slice(2).map(x=>or([eq(x,bv(0,64)),eq(x,bv(1,64))])));
const exact='(ite '+eq('op',bv(0,64))+' (bvadd '+wide('a')+' '+wide('b')+') (bvsub '+wide('a')+' '+wide('b')+'))';
const reference='(ite '+eq('same',bv(0,64))+' '+bv(2,64)+' (ite (= '+exact+' '+wide('((_ extract 63 0) '+exact+')')+') '+bv(0,64)+' '+bv(1,64)+'))';
const valueRef='(ite '+eq(reference,bv(0,64))+' ((_ extract 63 0) '+exact+') '+bv(0,64)+')';
function decode(bytes){
 assert.ok(bytes.length>0&&bytes.length<=16384);
 const ins=new Map();let pc=0;
 while(pc<bytes.length){
  const start=pc;let code=bytes[pc++],arg=null;
  if(code===0xfe){assert.ok(pc<bytes.length);code=0xfe00|bytes[pc++];}
  if(code>=0x02&&code<=0x05){arg=code-2;code=0x0e;}
  else if(code===0x0e){assert.ok(pc<bytes.length);arg=bytes[pc++];}
  else if(code===0xfe09){assert.ok(pc+2<=bytes.length);arg=bytes.readUInt16LE(pc);pc+=2;code=0x0e;}
  else if(code>=0x15&&code<=0x1e){arg=BigInt(code-0x16);code=0x20;}
  else if(code===0x1f){assert.ok(pc<bytes.length);arg=BigInt(bytes.readInt8(pc++));code=0x20;}
  else if(code===0x20){assert.ok(pc+4<=bytes.length);arg=BigInt(bytes.readInt32LE(pc));pc+=4;}
  else if(code===0x21){assert.ok(pc+8<=bytes.length);arg=bytes.readBigInt64LE(pc);pc+=8;}
  else if(code===0x28){assert.ok(pc+4<=bytes.length);arg=bytes.readUInt32LE(pc);pc+=4;}
  else if([0x2b,0x2c,0x2d].includes(code)){assert.ok(pc<bytes.length);const off=bytes.readInt8(pc++);arg=pc+off;code+=0x0d;}
  else if([0x38,0x39,0x3a].includes(code)){assert.ok(pc+4<=bytes.length);const off=bytes.readInt32LE(pc);pc+=4;arg=pc+off;}
  else assert.ok([0x00,0x2a,0x6a,0xd6,0xda,0xfe01,0xfe02,0xfe04].includes(code),'unsupported CIL opcode 0x'+code.toString(16));
  // The plain add (0x58) and other wrapping arithmetic remain unsupported.
  if(code===0x6a)throw Error('unsupported CIL opcode conv.i8 (expected explicit i64 constants)');
  ins.set(start,{code,arg,next:pc});
 }
 for(const i of ins.values())if([0x38,0x39,0x3a].includes(i.code))assert.ok(ins.has(i.arg),'branch not on instruction boundary');
 return ins;
}
function evaluate(bytes,maxStack=64,callee=null){
 const ins=decode(bytes),returns=[],faults=[];let steps=0,states=0,calls=0;
 function visit(pc,old,path,seen){
  assert.ok(++states<=4096,'path budget');const stack=[...old],visited=new Set(seen);
  const pop=()=>{assert.ok(stack.length,'stack underflow');return stack.pop();};
  const push=(w,t)=>{stack.push({w,t});assert.ok(stack.length<=maxStack,'stack budget');};
  while(true){
   assert.ok(++steps<=65536,'instruction budget');assert.ok(!visited.has(pc),'cyclic IL unsupported');visited.add(pc);
   const i=ins.get(pc);assert.ok(i,'missing instruction');const {code,arg,next}=i;
   if(code===0x00){}
   else if(code===0x0e){assert.ok(arg<4);push(64,args[arg]);}
   else if(code===0x20)push(32,bv(arg,32));
   else if(code===0x21)push(64,bv(arg,64));
   else if([0xfe01,0xfe02,0xfe04].includes(code)){
    const b=pop(),a=pop();assert.equal(a.w,b.w);
    const op={0xfe01:'=',0xfe02:'bvsgt',0xfe04:'bvslt'}[code];
    push(32,'(ite ('+op+' '+a.t+' '+b.t+') '+bv(1,32)+' '+bv(0,32)+')');
   }else if([0xd6,0xda].includes(code)){
    const b=pop(),a=pop();assert.equal(a.w,64);assert.equal(b.w,64);
    const op=code===0xd6?'bvadd':'bvsub',t='('+op+' '+a.t+' '+b.t+')';
    const ok=eq('('+op+' '+wide(a.t)+' '+wide(b.t)+')',wide(t));
    faults.push(and([...path,not(ok)]));path=[...path,ok];push(64,t);
   }else if(code===0x28){
    assert.ok(callee&&arg===callee.token,'unverified CIL call target');
    const actual=[pop(),pop(),pop(),pop()].reverse();assert.deepEqual(actual,args.map(t=>({w:64,t})),'callee argument identity required');
    calls++;push(64,callee.term);
   }else if(code===0x38){pc=arg;continue;}
   else if(code===0x39||code===0x3a){
    const a=pop();const nz=not(eq(a.t,bv(0,a.w))),cond=code===0x3a?nz:not(nz);
    visit(arg,stack,[...path,cond],visited);visit(next,stack,[...path,not(cond)],visited);return;
   }else if(code===0x2a){
    const a=pop();assert.equal(a.w,64);assert.equal(stack.length,0);returns.push({path:and(path),value:a.t});return;
   }else throw Error('unsupported evaluated opcode');
   pc=next;
  }
 }
 visit(0,[],[],new Set());return {returns,faults,steps,states,calls};
}
function solve(bytes,maxStack,ref=reference,callee=null){
 const m=evaluate(bytes,maxStack,callee);
 const q=['true',or(m.faults),not(or(m.returns.map(r=>r.path))),or(m.returns.map(r=>and([r.path,not(eq(r.value,ref))])))];
 const smt='(set-logic QF_BV)\n'+args.map(x=>'(declare-const '+x+' (_ BitVec 64))').join('\n')+'\n(assert '+domain+')\n'+q.map(x=>'(push)\n(assert '+x+')\n(check-sat)\n(pop)').join('\n')+'\n';
 const term=m.returns.reduceRight((acc,r)=>'(ite '+r.path+' '+r.value+' '+acc+')',bv(0,64));
 return {states:m.states,steps:m.steps,returnPaths:m.returns.length,faultPaths:m.faults.length,calls:m.calls,term,results:run('z3',['-in','-T:60'],smt).trim().split(/\s+/),smt_sha256:hash(smt)};
}
const wrong=Buffer.from('2100000000000000002a','hex');
assert.deepEqual(solve(wrong,2).results,['sat','unsat','unsat','sat']);
const overflow=Buffer.from('21ffffffffffffff7f210100000000000000d62a','hex');
assert.deepEqual(solve(overflow,2).results,['sat','sat','sat','unsat']);
assert.throws(()=>evaluate(Buffer.from('2bff2a','hex')),/branch not on instruction boundary/);
assert.throws(()=>evaluate(Buffer.from('022a58','hex')),/unsupported CIL opcode/);
console.log('CIL_CONTROLS pass=4');
const source='pub fnc status(int a,int b,int op,int same): int {\n'+
' if same eq 0 { return 2; }\n if op eq 0 {\n'+
'  if b > 0 { if a > 9223372036854775807 - b { return 1; } }\n'+
'  if b < 0 { if a < (-9223372036854775807 - 1) - b { return 1; } }\n'+
' } else {\n  if b > 0 { if a < (-9223372036854775807 - 1) + b { return 1; } }\n'+
'  if b < 0 { if a > 9223372036854775807 + b { return 1; } }\n'+
' }\n return 0;\n}\npub fnc checked_value(int a,int b,int op,int same): int {\n if status(a,b,op,same) eq 0 {\n  if op eq 0 { return a+b; }\n  return a-b;\n }\n return 0;\n}\npub fnc main(): int { return checked_value(1,2,0,1); }\n';
const dir=mkdtempSync(join(tmpdir(),'financial-cil-'));
try{
 const src=join(dir,'status.atto'),dll=join(dir,'AttoGuest.dll');writeFileSync(src,source);
 run('dotnet',[compiler,'--typed-scalar-v1',src,dll]);
 const data=JSON.parse(run('dotnet',[reader,dll]));const expected=['sat','unsat','unsat','unsat'];
 const read=m=>{assert.ok(/^(?:[0-9A-F]{2})+$/.test(m.il));assert.equal(m.signature,'00040A0A0A0A0A');assert.equal(m.token>>>24,6);return Buffer.from(m.il,'hex');};
 const sb=read(data.status),cb=read(data.checked_value);
 assert.notEqual(data.status.token,data.checked_value.token);
 console.log('ACTUAL_STATUS_CIL '+data.status.il+'\nACTUAL_VALUE_CIL '+data.checked_value.il);
 const status=solve(sb,data.status.maxStack);assert.deepEqual(status.results,expected);assert.equal(status.calls,0);
 const callee={token:data.status.token,term:status.term};
 const checked=solve(cb,data.checked_value.maxStack,valueRef,callee);assert.deepEqual(checked.results,expected);assert.ok(checked.calls>0);
 const call=Buffer.from([2,3,4,5,0x28,0,0,0,0,0x2a]);call.writeUInt32LE(callee.token,5);
 assert.throws(()=>evaluate(call,4,{...callee,token:callee.token+1}),/unverified CIL call target/);
 const reversed=Buffer.from(call);reversed[0]=3;reversed[1]=2;
 assert.throws(()=>evaluate(reversed,4,callee),/callee argument identity required/);
 assert.deepEqual(solve(wrong,2,valueRef).results,['sat','unsat','unsat','sat']);
 const report=x=>{const {term,...rest}=x;return rest;};
 console.log(JSON.stringify({source_sha256:hash(source),assembly_sha256:hash(readFileSync(dll)),status_il_sha256:hash(sb),value_il_sha256:hash(cb),status:report(status),checked_value:report(checked),controls:7}));
}finally{rmSync(dir,{recursive:true,force:true});}
