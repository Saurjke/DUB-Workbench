// Navigation is synchronous. Animation is decoration, never a prerequisite for
// changing state. In particular, never use document.startViewTransition:
// Chromium's document-wide capture can swallow pointer hits even when the
// pseudo-element has pointer-events:none.
import {nextTick} from 'vue';
export type MotionMode='on'|'system'|'off';
export function motionMode():MotionMode {
 const value=localStorage.getItem('dub-tab-motion');
 return value==='off'||value==='system'?value:'on';
}

let revision=0;
const active=new Set<Animation>();

// All navigation surfaces share this revision, including lazy module loading.
// A later action from any surface supersedes a pending import/navigation.
export function cancelTabMotion(){
 ++revision;
 for(const animation of active)animation.cancel();
 active.clear();
 return revision;
}
export function isCurrentNavigation(token:number){return token===revision;}

function panels(target:HTMLElement):HTMLElement[]{
 if(target.matches('.mux-settings-dialog')){
  return [...target.querySelectorAll<HTMLElement>('.mux-settings-body > .mux-settings-group,.mux-settings-body > .mux-field')];
 }
 const content=target.querySelector<HTMLElement>('.content');
 if(!content)return [];
 return [...content.querySelectorAll<HTMLElement>(
  ':scope > .panel,:scope > .stats,:scope > .operation-help,:scope > .home-section,:scope > .mux-fields > .panel,:scope > .sync-tab-content > .panel,:scope > .sync-tab-content > .operation-help,:scope > .sync-tab-content > .sync-tab-content > .panel'
 )];
}

export function changeWithMotion(change:()=>void,target=document.querySelector<HTMLElement>('.shell>main')){
 const token=cancelTabMotion();
 // Commit immediately, including when motion is disabled or fails.
 change();
 const mode=motionMode();
 if(!target||mode==='off'||(mode==='system'&&matchMedia('(prefers-reduced-motion: reduce)').matches))return;
 void nextTick().then(()=>{
  if(!isCurrentNavigation(token)||!target.isConnected)return;
  // Only animate content, never sidebar, tab bars, overlays, or their hitboxes.
  // No transform, snapshot, layout animation, or blocking pointer layer.
  for(const panel of panels(target)){
   const rect=panel.getBoundingClientRect();
   if(!rect.width||!rect.height||rect.bottom<=0||rect.top>=innerHeight)continue;
   try{
    const animation=panel.animate([{opacity:.78},{opacity:1}],{duration:260,easing:'cubic-bezier(.2,.65,.25,1)'});
    active.add(animation);
    // An interaction inside a fading panel removes its temporary
    // opacity stacking context before a dropdown or dialog can open.
    const interrupt=()=>animation.cancel();
    const release=()=>{
     active.delete(animation);
     panel.removeEventListener('pointerdown',interrupt,true);
     panel.removeEventListener('focusin',interrupt,true);
    };
    panel.addEventListener('pointerdown',interrupt,{capture:true,once:true});
    panel.addEventListener('focusin',interrupt,{capture:true,once:true});
    void animation.finished.then(release,release);
   }catch{/* Unsupported WAAPI: navigation has already completed. */}
  }
 });
}
