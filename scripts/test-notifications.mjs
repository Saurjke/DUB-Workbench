import assert from 'node:assert/strict';
import fs from 'node:fs';
import {shallowRef} from 'vue';
import ts from 'typescript';
const source=fs.readFileSync(new URL('../src/notifications.ts',import.meta.url),'utf8').replace(/^import[^\r\n]*\r?\n/gm,'').replaceAll('export ','');
const compiled=ts.transpileModule(source+'\nreturn {notification,notify,notifyCount,dismissNotification,prepareOperationSound,notifyFinished};',{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;
let seq=0;const timers=new Map();
const {notification,notify,notifyCount,dismissNotification,prepareOperationSound,notifyFinished}=new Function('shallowRef','setTimeout','clearTimeout',compiled)(shallowRef,(cb,ms)=>{timers.set(++seq,{cb,ms});return seq;},id=>timers.delete(id));
assert.equal(notification.value,null);
notifyCount('Files added',4);
assert.equal(notification.value.detail,'4');
assert.equal(notification.value.tone,'success');
const old=timers.get(seq);
notify('Failed','error');
assert.equal(timers.size,1);
assert.equal(timers.get(seq).ms,8000);
old.cb();assert.equal(notification.value.message,'Failed');
timers.get(seq).cb();assert.equal(notification.value,null);
notify('Done');dismissNotification();
assert.equal(notification.value,null);assert.equal(timers.size,0);
const played=[];
let audioContext=null;
globalThis.AudioContext=class{
 constructor(){audioContext=this;}
 state='running';currentTime=1;destination={};
 createOscillator(){return {frequency:{},connect(){},disconnect(){},start(at){played.push({frequency:this.frequency.value,at})},stop(){}}}
 createGain(){return {gain:{setValueAtTime(){},linearRampToValueAtTime(){},exponentialRampToValueAtTime(){}},connect(){},disconnect(){}}}
};
function startTimer(){return [...timers.entries()].find(([,timer])=>timer.ms===3000);}
function fireStart(){const [id,timer]=startTimer();timers.delete(id);timer.cb();}
let running=true;
prepareOperationSound(()=>running);
assert.equal(played.length,0);
assert.ok(startTimer());
running=false;
notifyFinished('Quick','success','1 / 1');
assert.equal(startTimer(),undefined);
assert.deepEqual(played.map(p=>p.frequency),[740,990]);
assert.equal(notification.value.detail,'1 / 1');
notify('Source selected');
assert.equal(played.length,2);

running=true;
audioContext.currentTime=5;
prepareOperationSound(()=>running);
fireStart();
assert.equal(played.at(-1).frequency,560);
assert.equal(startTimer(),undefined);
const cueStart=played.at(-1).at;
assert.equal(played.length,3);
notify('Progress','info');
assert.equal(played.length,3);
running=false;
notifyFinished('Completed','success','24 / 24');
assert.deepEqual(played.slice(2).map(p=>p.frequency),[560,740,990]);
assert.ok(played[3].at>=cueStart+.18+.06);
assert.equal(notification.value.detail,'24 / 24');

running=true;
prepareOperationSound(()=>running);
running=false; // stop or dispose before delayed cue
fireStart();
assert.equal(played.length,5);
notifyFinished('Stopped','warning');
assert.equal(played.at(-1).frequency,370);
assert.equal(played.length,6);
prepareOperationSound(()=>true);
notifyFinished('Failed','error');
assert.equal(startTimer(),undefined);
assert.equal(played.at(-1).frequency,370);
assert.equal(played.length,7);

audioContext.state='suspended';
audioContext.resume=()=>Promise.resolve();
prepareOperationSound(()=>true);
fireStart();
assert.equal(played.length,7);
notifyFinished('Unavailable','success');
assert.equal(notification.value.message,'Unavailable');
assert.equal(played.length,7);
delete globalThis.AudioContext;dismissNotification();
assert.equal(timers.size,0);
console.log('PASS: delayed start only for pending operations, single cue, quick/cancel/error suppression, non-overlapping completion, unavailable audio');
console.log('PASS: shared notifications, counts, replacement, dismissal and error lifetime');
