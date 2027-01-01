import {shallowRef} from 'vue';
export type NoticeTone='success'|'info'|'warning'|'error';
export type Notice={id:number;message:string;tone:NoticeTone;detail?:string};
export const notification=shallowRef<Notice|null>(null);
let timer:ReturnType<typeof setTimeout>|undefined,sequence=0;
export function dismissNotification(){
 clearTimeout(timer);notification.value=null;
}
export function notify(message:string,tone:NoticeTone='success',detail?:string){
 clearTimeout(timer);
 const id=++sequence;
 notification.value={id,message,tone,detail};
 timer=setTimeout(()=>{if(notification.value?.id===id)dismissNotification();},tone==='error'?8000:5000);
}
export function notifyCount(message:string,count:number){
 notify(message,'success',String(count));
}

// Short UI cues share one context, resumed by the user's Start click.
// Quick queues only produce the existing completion cue.
let completionContext:AudioContext|undefined;
let startTimer:ReturnType<typeof setTimeout>|undefined,startToneEnd=0;
const START_SOUND_DELAY_MS=3000;
function cancelStartSound(){
 clearTimeout(startTimer);startTimer=undefined;
}
function playPulse(c:AudioContext,frequency:number,at:number,volume:number,duration:number){
 const osc=c.createOscillator(),gain=c.createGain();
 osc.type='sine';osc.frequency.value=frequency;
 gain.gain.setValueAtTime(0,at);gain.gain.linearRampToValueAtTime(volume,at+.018);
 gain.gain.exponentialRampToValueAtTime(.001,at+duration-.02);
 osc.connect(gain);gain.connect(c.destination);
 osc.onended=()=>{osc.disconnect();gain.disconnect();};
 osc.start(at);osc.stop(at+duration);
}
export function prepareOperationSound(stillRunning:()=>boolean){
 cancelStartSound();
 try{
  if(typeof AudioContext==='undefined')return;
  completionContext??=new AudioContext();
  if(completionContext.state==='suspended')void completionContext.resume().catch(()=>{});
  startTimer=setTimeout(()=>{
   startTimer=undefined;
   try{
    const c=completionContext;
    if(!stillRunning()||!c||c.state!=='running')return;
    const at=c.currentTime+.015;
    // A single, softer mid-frequency pulse; distinct from success and error.
    startToneEnd=at+.18;
    playPulse(c,560,at,.045,.18);
   }catch{/* Audio unavailable; processing continues. */}
  },START_SOUND_DELAY_MS);
 }catch{/* Notification delivery must never depend on audio. */}
}
export function notifyFinished(message:string,tone:NoticeTone='success',detail?:string){
 cancelStartSound();
 notify(message,tone,detail);
 try{
  const c=completionContext;if(!c||c.state!=='running')return;
  // A queue may finish just after the start pulse. Keep the two cues separate.
  const start=Math.max(c.currentTime+.015,startToneEnd+.06);
  const pitches=tone==='success'?[740,990]:[370];
  pitches.forEach((frequency,i)=>playPulse(c,frequency,start+i*.13,.055,.23));
 }catch{/* Audio unavailable; visual notification still succeeds. */}
}
