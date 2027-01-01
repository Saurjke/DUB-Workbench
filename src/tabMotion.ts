// Navigation is immediate. Revision tokens still invalidate stale async loads.
import {nextTick} from 'vue';
export type MotionMode='on'|'system'|'off';
export function motionMode():MotionMode {
 const value=localStorage.getItem('dub-tab-motion');
 return value==='off'||value==='system'?value:'on';
}
let revision=0;
export function cancelTabMotion(){return ++revision;}
export function isCurrentNavigation(token:number){return token===revision;}
export function changeWithMotion(change:()=>void,target=document.querySelector<HTMLElement>('.shell>main'),pageEntry=false){
 const token=cancelTabMotion();
 change();
 if(pageEntry&&target?.matches('.shell>main'))void nextTick().then(()=>{
  if(isCurrentNavigation(token)&&target.isConnected)target.scrollTo({top:0});
 });
}
