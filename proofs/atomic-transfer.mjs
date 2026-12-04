import assert from 'node:assert/strict';
let cases=0,accepted=0,rejected=0,reverse=0;
const witnesses=[0,0,0,0];
const max=15;
function step(d,c,a,same,distinct,mut=-1){
 const ok=(same||mut===0)&&(distinct||mut===1)&&a>0&&a<=d&&(a<=max-c||mut===2);
 return ok?[true,d-a,mut===3?c:c+a]:[false,d,c];
}
for(let d=0;d<=max;d++)for(let c=0;c<=max;c++)for(let a=-1;a<=max+1;a++)for(const same of [false,true])for(const distinct of [false,true]){
 const x=step(d,c,a,same,distinct);
 const oracle=same&&distinct&&a>0&&d-a>=0&&c+a<=max;
 assert.deepEqual(x,oracle?[true,d-a,c+a]:[false,d,c]);cases++;
 assert.equal(x[1]+x[2],d+c);assert.ok(x[1]>=0&&x[1]<=max&&x[2]>=0&&x[2]<=max);
 if(x[0]){accepted++;assert.deepEqual(step(x[2],x[1],a,true,true),[true,c,d]);reverse++;}
 else rejected++;
 for(let m=0;m<4;m++)if(JSON.stringify(step(d,c,a,same,distinct,m))!==JSON.stringify(x))witnesses[m]++;
}
assert.equal(cases,18432);assert.ok(witnesses.every(x=>x>0));
console.log(JSON.stringify({cases,accepted,rejected,reverse,witnesses}));
