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

// Short original UI chime; no audio file, external dependency or autoplay.
// Resume the audio context from the user's Start click, not from the timer.
let completionContext:AudioContext|undefined;
export function prepareCompletionSound(){
 try{
  if(typeof AudioContext==='undefined')return;
  completionContext??=new AudioContext();
  if(completionContext.state==='suspended')void completionContext.resume().catch(()=>{});
 }catch{/* Notification delivery must never depend on audio. */}
}
export function notifyFinished(message:string,tone:NoticeTone='success',detail?:string){
 notify(message,tone,detail);
 try{
  const c=completionContext;if(!c||c.state!=='running')return;
  const start=c.currentTime+.015;
  // A soft two-pulse acknowledgement; lower single pulse on failure/stop.
  const pitches=tone==='success'?[740,990]:[370];
  pitches.forEach((frequency,i)=>{
   const at=start+i*.13,osc=c.createOscillator(),gain=c.createGain();
   osc.type='sine';osc.frequency.value=frequency;
   gain.gain.setValueAtTime(0,at);gain.gain.linearRampToValueAtTime(.055,at+.018);
   gain.gain.exponentialRampToValueAtTime(.001,at+.21);
   osc.connect(gain);gain.connect(c.destination);
   osc.onended=()=>{osc.disconnect();gain.disconnect();};
   osc.start(at);osc.stop(at+.23);
  });
 }catch{/* Audio unavailable; visual notification still succeeds. */}
}
