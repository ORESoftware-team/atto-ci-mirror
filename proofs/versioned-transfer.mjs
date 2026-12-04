import assert from 'node:assert/strict';
const max=3;
const schedules=['AABB','ABAB','ABBA','BAAB','BABA','BBAA'];
const eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
function feasible(b,op){
 const [from,amount,same]=op,to=1-from;
 return same&&amount>0&&b[from]>=amount&&b[to]+amount<=max;
}
function next(b,op){
 const [from,amount]=op,to=1-from,n=[...b];
 n[from]-=amount;n[to]+=amount;return n;
}
function execute(initial,ops,schedule,mutant=0){
 let balances=[...initial],version=0,commits=[],snapshots=[null,null],oracle=[...initial],oracleVersion=0,failed=false,stale=0,invalid=0;
 for(const event of schedule){
  const i=event==='A'?0:1,op=ops[i];
  if(snapshots[i]===null){snapshots[i]={b:[...balances],v:version};continue;}
  const snap=snapshots[i],fresh=snap.v===version;
  const admit=(fresh||mutant===1)&&feasible(snap.b,op);
  const expected=snap.v===oracleVersion&&feasible(oracle,op);
  if(admit!==expected)failed=true;
  if(admit){
   balances=next(snap.b,op);
   if(mutant===2)balances[1-op[0]]=snap.b[1-op[0]];
   version++;commits.push(i);
  }else if(!fresh)stale++;else invalid++;
  if(expected){oracle=next(oracle,op);oracleVersion++;}
  if(!eq(balances,oracle)||version!==oracleVersion||balances[0]+balances[1]!==initial[0]+initial[1]||balances.some(x=>x<0||x>max))failed=true;
 }
 return {failed,commits:commits.length,stale,invalid};
}
let histories=0,commits=0,stale=0,invalid=0;
const mutantWitnesses=[0,0];
for(let d=0;d<=max;d++)for(let c=0;c<=max;c++)
 for(let a=0;a<=max+1;a++)for(let b=0;b<=max+1;b++)
 for(const da of [0,1])for(const db of [0,1])
 for(const ca of [false,true])for(const cb of [false,true])
 for(const schedule of schedules){
  const initial=[d,c],ops=[[da,a,ca],[db,b,cb]];
  const r=execute(initial,ops,schedule);assert.equal(r.failed,false);
  histories++;commits+=r.commits;stale+=r.stale;invalid+=r.invalid;
  for(const m of [1,2])if(execute(initial,ops,schedule,m).failed)mutantWitnesses[m-1]++;
 }
assert.equal(histories,38400);assert.equal(commits+stale+invalid,2*histories);
assert.ok(mutantWitnesses.every(n=>n>0));
console.log(JSON.stringify({histories,commitAttempts:2*histories,commits,stale,invalid,mutantWitnesses}));
