// Shared placement for hover hints: above the pointer, below only when needed.
export function tooltipPosition(x:number,y:number,width:number,height:number,bounds={left:0,top:0,right:innerWidth,bottom:innerHeight}){
 const inset=8,gap=12;
 const minX=bounds.left+inset,maxX=Math.max(minX,bounds.right-width-inset);
 const minY=bounds.top+inset,maxY=Math.max(minY,bounds.bottom-height-inset);
 const above=y-height-gap;
 return {left:Math.max(minX,Math.min(maxX,x-width/2)),top:Math.max(minY,Math.min(maxY,above>=minY?above:y+gap))};
}

// One themed tooltip for every native title, including dynamically mounted rows.
export function installTooltips() {
 const tip=document.createElement('div');tip.className='dub-tooltip';tip.id='dub-tooltip';tip.role='tooltip';tip.setAttribute('popover','manual');tip.hidden=true;document.body.append(tip);
 let target:HTMLElement|null=null,timer:number|undefined;
 let pointer:{x:number;y:number}|null=null;
 const convert=(el:Element)=>{if(el instanceof HTMLElement&&el.hasAttribute('title')){const value=el.getAttribute('title')??'';el.removeAttribute('title');if(value)el.dataset.tooltip=value;else delete el.dataset.tooltip;}};
 const scan=(el:Element)=>{convert(el);el.querySelectorAll('[title]').forEach(convert);};
 scan(document.body);
 new MutationObserver(records=>{for(const r of records){if(r.type==='attributes'){convert(r.target as Element);}else for(const n of r.addedNodes)if(n instanceof Element)scan(n);}if(target&&!target.isConnected)hide();}).observe(document.body,{subtree:true,childList:true,attributes:true,attributeFilter:['title']});
 function hide(){clearTimeout(timer);if(target?.getAttribute('aria-describedby')===tip.id)target.removeAttribute('aria-describedby');target=null;pointer=null;if(typeof tip.hidePopover==='function'&&tip.matches(':popover-open'))tip.hidePopover();tip.hidden=true;}
 function place(){
  if(!target||tip.hidden)return;
  const r=target.getBoundingClientRect(),t=tip.getBoundingClientRect();
  const {left,top}=tooltipPosition(pointer?.x??r.left+r.width/2,pointer?.y??r.top,t.width,t.height);
  tip.style.left=left+'px';tip.style.top=top+'px';
 }
 function renderContent(el:HTMLElement){
  tip.replaceChildren();tip.classList.remove('dub-tooltip-structured');
  if(el.dataset.tooltipSections){
   try{
    const sections:unknown=JSON.parse(el.dataset.tooltipSections);
    if(Array.isArray(sections)&&sections.length&&sections.every(s=>s&&typeof s.heading==='string'&&typeof s.text==='string')){
     tip.classList.add('dub-tooltip-structured');
     for(const section of sections){
      const group=document.createElement('div'),heading=document.createElement('strong'),text=document.createElement('div');
      heading.textContent=section.heading;text.textContent=section.text;group.append(heading,text);tip.append(group);
     }
     return;
    }
   }catch{/* Invalid structured content falls back to the ordinary tooltip. */}
  }
  tip.textContent=el.dataset.tooltip??'';
 }
 function find(el:EventTarget|null){return el instanceof Element?el.closest<HTMLElement>('[data-tooltip]'):null;}
 function activate(el:HTMLElement|null,point:{x:number;y:number}|null){
  if(el===target){pointer=point;place();return;}
  hide();if(!el)return;
  target=el;pointer=point;
  timer=window.setTimeout(()=>{
   if(!target?.isConnected)return;
   renderContent(target);if(!tip.textContent)return;
   tip.hidden=false;if(typeof tip.showPopover==='function')tip.showPopover();
   place();if(!target.hasAttribute('aria-describedby'))target.setAttribute('aria-describedby',tip.id);
  },400);
 }
 function move(e:PointerEvent){if(e.pointerType==='touch')return;activate(find(e.target),{x:e.clientX,y:e.clientY});}
 document.addEventListener('pointerover',move);document.addEventListener('pointermove',move,{passive:true});
 document.addEventListener('focusin',e=>{const el=find(e.target);if(el!==target)activate(el,null);});
 document.addEventListener('pointerout',e=>{if(target&&find(e.relatedTarget)!==target)hide();});
 document.addEventListener('focusout',hide);document.addEventListener('pointerdown',hide);document.addEventListener('pointercancel',hide);document.addEventListener('scroll',hide,true);window.addEventListener('resize',hide);window.addEventListener('blur',hide);document.addEventListener('keydown',e=>{if(e.key==='Escape')hide();});
}
