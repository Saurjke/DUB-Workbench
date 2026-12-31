import assert from 'node:assert/strict';
import fs from 'node:fs';
import {shallowRef} from 'vue';
import ts from 'typescript';
const source=fs.readFileSync(new URL('../src/notifications.ts',import.meta.url),'utf8').replace(/^import.*\n/gm,'').replaceAll('export ','');
const compiled=ts.transpileModule(source+'\nreturn {notification,notify,notifyCount,dismissNotification,prepareCompletionSound,notifyFinished};',{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;
let seq=0;const timers=new Map();
const {notification,notify,notifyCount,dismissNotification,prepareCompletionSound,notifyFinished}=new Function('shallowRef','setTimeout','clearTimeout',compiled)(shallowRef,(cb,ms)=>{timers.set(++seq,{cb,ms});return seq;},id=>timers.delete(id));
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
let played=0;
globalThis.AudioContext=class{
 state='running';currentTime=1;destination={};
 createOscillator(){return {frequency:{},connect(){},disconnect(){},start(){played++},stop(){}}}
 createGain(){return {gain:{setValueAtTime(){},linearRampToValueAtTime(){},exponentialRampToValueAtTime(){}},connect(){},disconnect(){}}}
};
prepareCompletionSound();notifyFinished('Completed','success','24 / 24');assert.equal(played,2);
assert.equal(notification.value.detail,'24 / 24');
notifyFinished('Failed','error');assert.equal(played,3);
delete globalThis.AudioContext;dismissNotification();
console.log('PASS: completion tone dispatched once for successful or failed operation');
console.log('PASS: shared notifications, counts, replacement, dismissal and error lifetime');
