// One themed tooltip for every native title, including dynamically mounted rows.
export function installTooltips() {
 const tip=document.createElement('div');tip.className='dub-tooltip';tip.id='dub-tooltip';tip.role='tooltip';tip.hidden=true;document.body.append(tip);
 let target:HTMLElement|null=null,timer:number|undefined;
 const convert=(el:Element)=>{if(el instanceof HTMLElement&&el.hasAttribute('title')){const value=el.getAttribute('title')??'';el.removeAttribute('title');if(value)el.dataset.tooltip=value;else delete el.dataset.tooltip;}};
 const scan=(el:Element)=>{convert(el);el.querySelectorAll('[title]').forEach(convert);};
 scan(document.body);
 new MutationObserver(records=>{for(const r of records){if(r.type==='attributes'){convert(r.target as Element);}else for(const n of r.addedNodes)if(n instanceof Element)scan(n);}if(target&&!target.isConnected)hide();}).observe(document.body,{subtree:true,childList:true,attributes:true,attributeFilter:['title']});
 function hide(){clearTimeout(timer);if(target?.getAttribute('aria-describedby')===tip.id)target.removeAttribute('aria-describedby');target=null;tip.hidden=true;}
 function show(e:Event){const el=(e.target as Element|null)?.closest<HTMLElement>('[data-tooltip]');if(!el||el===target)return;hide();target=el;timer=window.setTimeout(()=>{if(!target?.isConnected)return;tip.textContent=target.dataset.tooltip??'';if(!tip.textContent)return;tip.hidden=false;const r=target.getBoundingClientRect(),t=tip.getBoundingClientRect();const left=Math.max(8,Math.min(innerWidth-t.width-8,r.left+(r.width-t.width)/2));const top=r.top-t.height-8>=8?r.top-t.height-8:Math.min(innerHeight-t.height-8,r.bottom+8);tip.style.left=left+'px';tip.style.top=top+'px';if(!target.hasAttribute('aria-describedby'))target.setAttribute('aria-describedby',tip.id);},400);}
 document.addEventListener('pointerover',show);document.addEventListener('focusin',show);
 document.addEventListener('pointerout',e=>{if(target&&!(e.relatedTarget instanceof Node&&target.contains(e.relatedTarget)))hide();});
 document.addEventListener('focusout',hide);document.addEventListener('pointerdown',hide);document.addEventListener('scroll',hide,true);window.addEventListener('resize',hide);document.addEventListener('keydown',e=>{if(e.key==='Escape')hide();});
}
