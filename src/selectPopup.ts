import {nextTick,onBeforeUnmount,onDeactivated,watch,type Ref} from 'vue';

// A manual popover lives in the browser's top layer, outside overflow clipping,
// but remains a DOM child of its control (focus, events and ARIA stay intact).
export function useSelectPopup(root:Ref<HTMLElement|null>,menu:Ref<HTMLElement|null>,open:Ref<boolean>,above:Ref<boolean>,close:()=>void){
 let frame=0;
 function position(){
  const anchor=root.value, popup=menu.value;
  if(!open.value||!anchor||!popup)return;
  const r=anchor.getBoundingClientRect(),margin=8,gap=6;
  if(!r.width||!r.height||r.bottom<=margin||r.top>=innerHeight-margin){close();return;}
  // Close when the anchor scrolls out of a clipping ancestor, not when
  // scrolling the popup's own options.
  for(let p=anchor.parentElement;p&&p!==document.body;p=p.parentElement){
   if(/auto|scroll|hidden|clip/.test(getComputedStyle(p).overflowY)){
    const b=p.getBoundingClientRect();if(r.bottom<=b.top||r.top>=b.bottom){close();return;}
   }
  }
  const below=Math.max(0,innerHeight-margin-r.bottom-gap),over=Math.max(0,r.top-margin-gap);
  const desired=Math.min(288,popup.scrollHeight+2);
  above.value=below<desired&&over>below;
  const limit=Math.min(288,above.value?over:below);
  if(limit<24){close();return;}
  const width=Math.min(r.width,innerWidth-margin*2),left=Math.max(margin,Math.min(r.left,innerWidth-margin-width));
  Object.assign(popup.style,{left:left+'px',width:width+'px',maxHeight:limit+'px',
   top:above.value?'auto':(r.bottom+gap)+'px',bottom:above.value?(innerHeight-r.top+gap)+'px':'auto'});
 }
 function schedule(e?:Event){
  if(e?.target instanceof Node&&menu.value?.contains(e.target))return;
  cancelAnimationFrame(frame);frame=requestAnimationFrame(position);
 }
 function cleanup(){
  cancelAnimationFrame(frame);window.removeEventListener('resize',schedule);document.removeEventListener('scroll',schedule,true);
  const popup=menu.value;if(popup?.matches(':popover-open'))popup.hidePopover();
 }
 watch(open,async visible=>{
  if(!visible){cleanup();return;}
  await nextTick();const popup=menu.value;if(!open.value||!popup)return;
  popup.showPopover();position();
  if(!open.value)return;
  window.addEventListener('resize',schedule);document.addEventListener('scroll',schedule,true);
 },{flush:'post'});
 onDeactivated(close);onBeforeUnmount(cleanup);
}
