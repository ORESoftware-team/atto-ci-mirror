import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {spawnSync} from 'node:child_process';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
const [root]=process.argv.slice(2);assert.ok(root);
const {compileProgramV2}=await import(pathToFileURL(resolve(root,'src/program-v2.mjs')).href);
const hash=x=>createHash('sha256').update(x).digest('hex');
const lo='(- 9223372036854775808)',hi='9223372036854775807';
const and=xs=>xs.length?'(and '+xs.join(' ')+')':'true',or=xs=>xs.length?'(or '+xs.join(' ')+')':'false',not=x=>'(not '+x+')',eq=(a,b)=>'(= '+a+' '+b+')';
const range=t=>and(['(<= '+lo+' '+t+')','(<= '+t+' '+hi+')']);
const runtime=[
'// experimental Oreslang program-v2, provisional signed-64 integer model',
'const _arithmeticBrand=new WeakSet();',
'function _arith(code,message){const e=new RangeError(message);Object.defineProperties(e,{name:{value:code==="integer_overflow"?"ArithmeticOverflowError":"DivisionByZeroError"},code:{value:code,enumerable:true},abiCode:{value:code==="integer_overflow"?65537:65538,enumerable:true}});_arithmeticBrand.add(e);return Object.freeze(e);}',
'function _check(v){if(typeof v!=="bigint")throw new TypeError("Oreslang signed i64 BigInt required");if(v<-(1n<<63n)||v>(1n<<63n)-1n)throw _arith("integer_overflow","ORES_I64_OVERFLOW: checked signed 64-bit overflow");return v;}',
'function _rem(a,b){_check(a);_check(b);if(b===0n)throw _arith("division_by_zero","ORES_I64_DIVISION_BY_ZERO: checked signed 64-bit remainder by zero");return _check(a%b);}'
];
function parseExpr(s){
 const tokens=[];const lex=/\s*(\d+n|_p\d+|_f\d+|_check|true|false|===|!==|==|!=|<=|>=|[()+\-<>?:!,])/y;let p=0;
 while(p<s.length){lex.lastIndex=p;const m=lex.exec(s);assert.ok(m,'unsupported emitted JS token at '+s.slice(p,p+40));tokens.push(m[1]);p=lex.lastIndex;assert.ok(tokens.length<=16384);}
 let i=0,depth=0;const eat=x=>{assert.equal(tokens[i++],x);};
 function atom(){
  assert.ok(++depth<=128);const t=tokens[i++];let n;
  if(t==='('){n=expr(0);eat(')');}
  else if(t==='-'||t==='!')n={kind:'unary',op:t,a:atom()};
  else if(/^\d+n$/.test(t??''))n={kind:'int',v:t.slice(0,-1)};
  else if(t==='true'||t==='false')n={kind:'bool',v:t};
  else if(/^_p\d+$/.test(t??''))n={kind:'param',v:Number(t.slice(2))};
  else if(t==='_check'||/^_f\d+$/.test(t??'')){
   eat('(');const args=[];if(tokens[i]!==')'){do{args.push(expr(0));if(tokens[i]!==',')break;i++;}while(true);}eat(')');n={kind:'call',name:t,args};
  }else throw Error('unsupported emitted JS atom '+t);
  depth--;return n;
 }
 const precedence={'?':1,'==':2,'!=':2,'===':2,'!==':2,'<':3,'>':3,'<=':3,'>=':3,'+':4,'-':4};
 function expr(min){
  let a=atom();
  while((precedence[tokens[i]]??-1)>=min){const op=tokens[i++],p=precedence[op];
   if(op==='?'){const y=expr(0);eat(':');a={kind:'if',a,y,n:expr(p)};}
   else a={kind:'binary',op,a,b:expr(p+1)};
  }return a;
 }
 const result=expr(0);assert.equal(i,tokens.length,'trailing tokens');return result;
}
function parseArtifact(esm){
 const lines=esm.trimEnd().split('\n');assert.deepEqual(lines.splice(0,runtime.length),runtime,'unmodeled runtime prelude');
 const funcs=new Map(),dispatch=new Map(),exports=new Map();
 while(lines.length){
  let m;const line=lines.shift();
  if((m=line.match(/^function (_f\d+)\(([^)]*)\)\{$/))){
   assert.ok(!funcs.has(m[1]));const params=m[2]?m[2].split(','):[];assert.deepEqual(params,params.map((_,i)=>'_p'+i));
   for(const p of params)assert.equal(lines.shift(),'_check('+p+');');
   const ret=lines.shift();assert.ok(ret.startsWith('return _check(')&&ret.endsWith(');'),'unexpected method body');
   const tree=parseExpr(ret.slice(7,-1));assert.equal(lines.shift(),'}');funcs.set(m[1],{params,tree});
  }else if((m=line.match(/^function (_dispatch\d+)\(\.\.\._args\)\{switch\(_args\.length\)\{$/))){
   assert.ok(!dispatch.has(m[1]));const arm=lines.shift().match(/^case (\d+):return (_f\d+)\(\.\.\._args\);$/);assert.ok(arm);
   assert.equal(lines.shift(),'default:throw new TypeError("Oreslang overload arity mismatch");}}');dispatch.set(m[1],{arity:Number(arm[1]),target:arm[2]});
  }else if((m=line.match(/^export \{ (_dispatch\d+) as "(status|checked_value|main)" \};$/))){
   assert.ok(!exports.has(m[2]));exports.set(m[2],m[1]);
  }else throw Error('unsupported emitted JS declaration '+line);
 }
 assert.equal(funcs.size,3);assert.equal(dispatch.size,3);assert.equal(exports.size,3);
 const targets={};for(const [name,d] of exports){const a=dispatch.get(d);assert.ok(a&&funcs.has(a.target));assert.equal(a.arity,funcs.get(a.target).params.length);assert.equal(a.arity,name==='main'?0:4);targets[name]=a.target;}
 assert.equal(new Set(Object.values(targets)).size,3);return {funcs,targets};
}
function evaluate(program,target,params){
 let steps=0,calls=0;const int=(t,bad='false')=>({type:'int',t,bad}),bool=(t,bad='false')=>({type:'bool',t,bad});
 function invoke(name,args,active){
  assert.ok(!active.includes(name)&&active.length<8,'recursive call');const fn=program.funcs.get(name);assert.ok(fn&&fn.params.length===args.length);
  assert.ok(args.every(x=>x.type==='int'));const ret=visit(fn.tree,args,[...active,name]);assert.equal(ret.type,'int');
  return int(ret.t,or([...args.map(x=>x.bad),...args.map(x=>not(range(x.t))),ret.bad]));
 }
 function visit(n,env,active){
  assert.ok(++steps<=100000,'symbolic budget');
  if(n.kind==='int')return int(n.v);
  if(n.kind==='bool')return bool(n.v);
  if(n.kind==='param'){assert.ok(env[n.v]);return env[n.v];}
  if(n.kind==='unary'){const a=visit(n.a,env,active);assert.equal(a.type,n.op==='-'?'int':'bool');return n.op==='-'?int('(- '+a.t+')',a.bad):bool(not(a.t),a.bad);}
  if(n.kind==='call'){
   const args=n.args.map(a=>visit(a,env,active));
   if(n.name==='_check'){assert.equal(args.length,1);const a=args[0];assert.equal(a.type,'int');return int(a.t,or([a.bad,not(range(a.t))]));}
   calls++;return invoke(n.name,args,active);
  }
  if(n.kind==='if'){
   const a=visit(n.a,env,active),y=visit(n.y,env,active),z=visit(n.n,env,active);assert.equal(a.type,'bool');assert.equal(y.type,z.type);
   return {type:y.type,t:'(ite '+a.t+' '+y.t+' '+z.t+')',bad:or([a.bad,'(ite '+a.t+' '+y.bad+' '+z.bad+')'])};
  }
  assert.equal(n.kind,'binary');const a=visit(n.a,env,active),b=visit(n.b,env,active);assert.equal(a.type,b.type);
  const bad=or([a.bad,b.bad]);if(['+','-'].includes(n.op)){assert.equal(a.type,'int');return int('('+n.op+' '+a.t+' '+b.t+')',bad);}
  if(['<','>','<=','>='].includes(n.op))assert.equal(a.type,'int');
  const op={'==':'=','===':'=','!=':'distinct','!==':'distinct','<':'<','>':'>','<=':'<=','>=':'>='}[n.op];assert.ok(op);
  return bool('('+op+' '+a.t+' '+b.t+')',bad);
 }
 return {...invoke(target,params.map(t=>int(t)),[]),steps,calls};
}
const names=['a','b','op','same'],domain=and([...names.map(range),...names.slice(2).map(n=>or([eq(n,'0'),eq(n,'1')]))]);
const exact='(ite (= op 0) (+ a b) (- a b))',statusRef='(ite (= same 0) 2 (ite '+range(exact)+' 0 1))',valueRef='(ite (= '+statusRef+' 0) '+exact+' 0)';
function solve(p,name,ref){
 const m=evaluate(p,p.targets[name],names);
 const qs=['true',m.bad,and([not(m.bad),not(eq(m.t,ref))]),and([not(m.bad),not(range(m.t))])];
 const smt='(set-logic QF_LIA)\n'+names.map(n=>'(declare-const '+n+' Int)').join('\n')+'\n(assert '+domain+')\n'+qs.map(q=>'(push)\n(assert '+q+')\n(check-sat)\n(pop)').join('\n')+'\n';
 const r=spawnSync('z3',['-in','-T:60'],{input:smt,encoding:'utf8',timeout:90000});assert.ifError(r.error);assert.equal(r.status,0,r.stderr);
 return {steps:m.steps,calls:m.calls,results:r.stdout.trim().split(/\s+/),smt_sha256:hash(smt)};
}
const source='pub fnc status(int a,int b,int op,int same): int {\n'+
' if same eq 0 { return 2; }\n if op eq 0 {\n'+
'  if b > 0 { if a > 9223372036854775807 - b { return 1; } }\n'+
'  if b < 0 { if a < (-9223372036854775807 - 1) - b { return 1; } }\n'+
' } else {\n  if b > 0 { if a < (-9223372036854775807 - 1) + b { return 1; } }\n'+
'  if b < 0 { if a > 9223372036854775807 + b { return 1; } }\n'+
' }\n return 0;\n}\npub fnc checked_value(int a,int b,int op,int same): int {\n if status(a,b,op,same) eq 0 {\n  if op eq 0 { return a+b; }\n  return a-b;\n }\n return 0;\n}\npub fnc main(): int { return checked_value(1,2,0,1); }\n';
const esm=compileProgramV2(source);assert.equal(compileProgramV2(source),esm);console.log('EMITTED_JS_BEGIN\n'+esm+'EMITTED_JS_END');
const p=parseArtifact(esm),expected=['sat','unsat','unsat','unsat'];
const status=solve(p,'status',statusRef),value=solve(p,'checked_value',valueRef);assert.deepEqual(status.results,expected);assert.deepEqual(value.results,expected);assert.ok(value.calls>0);
const mutate=expr=>{const funcs=new Map(p.funcs);const k=p.targets.checked_value;funcs.set(k,{...funcs.get(k),tree:parseExpr(expr)});return {...p,funcs};};
assert.equal(solve(mutate('_check(0n)'),'checked_value',valueRef).results[2],'sat');
assert.equal(solve(mutate('_check(_p0+_p1)'),'checked_value',valueRef).results[1],'sat');
assert.throws(()=>parseArtifact(esm.replace('return v;}','return 0n;}')),/unmodeled runtime prelude/);
assert.throws(()=>parseExpr('unknown(1n)'),/unsupported emitted JS/);
const g=await import('data:text/javascript;charset=utf-8,'+encodeURIComponent(esm));assert.equal(g.main(),3n);
for(const a of [-(1n<<63n),-1n,0n,1n,(1n<<63n)-1n])for(const b of [-(1n<<63n),-1n,0n,1n,(1n<<63n)-1n])for(const op of [0n,1n])for(const same of [0n,1n]){
 const e=op===0n?a+b:a-b,st=same===0n?2n:e<-(1n<<63n)||e>(1n<<63n)-1n?1n:0n;
 assert.equal(g.status(a,b,op,same),st);assert.equal(g.checked_value(a,b,op,same),st===0n?e:0n);
}
console.log(JSON.stringify({source_sha256:hash(source),esm_sha256:hash(esm),status,checked_value:value,controls:4,engine_assertions:200}));
