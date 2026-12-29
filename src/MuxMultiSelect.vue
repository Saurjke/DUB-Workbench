<script setup lang="ts">
import {t as tr} from './i18n';

import {computed,nextTick,onMounted,onBeforeUnmount,onDeactivated,ref,useId,watch} from 'vue';
import {useSelectPopup} from './selectPopup';
import {ChevronDown,Check} from 'lucide-vue-next';
type Option={value:string;label:string;group?:string};
const props=withDefaults(defineProps<{modelValue:string;options:Option[];label:string;emptyLabel?:string;disabled?:boolean;custom?:boolean;discard?:boolean}>(),{emptyLabel:'Все поддерживаемые'});
const emit=defineEmits<{'update:modelValue':[string]}>();
const id=useId(),root=ref<HTMLElement|null>(null),open=ref(false),above=ref(false),active=ref(0),customValue=ref('');
const values=computed(()=>props.modelValue.split(/[,\s]+/).filter(Boolean));
const options=computed<Option[]>(()=>[...(props.discard?[{value:"__discard__",label:"Удалить все"}]:[]),...props.options,...values.value.filter(v=>v!=="__discard__"&&!props.options.some(o=>o.value===v)).map(v=>({value:v,label:v}))]);
const textEl=ref<HTMLElement|null>(null),measureEl=ref<HTMLElement|null>(null),overflow=ref(false);
const summary=computed(()=>values.value.length?values.value.map(v=>tr(options.value.find(o=>o.value===v)?.label??v)).join(', '):tr(props.emptyLabel));
function measure(){overflow.value=!!textEl.value&&!!measureEl.value&&measureEl.value.scrollWidth>textEl.value.clientWidth;}
watch(summary,()=>nextTick(measure));
let observer:ResizeObserver|undefined;
onMounted(()=>{observer=new ResizeObserver(measure);if(textEl.value)observer.observe(textEl.value);if(measureEl.value)observer.observe(measureEl.value);});
onBeforeUnmount(()=>observer?.disconnect());
function close(){open.value=false;customValue.value='';}
const menu=ref<HTMLElement|null>(null);
useSelectPopup(root,menu,open,above,close);
function show(){if(props.disabled)return;const r=root.value?.getBoundingClientRect();above.value=!!r&&innerHeight-r.bottom<300&&r.top>innerHeight-r.bottom;open.value=true;active.value=0;}
function choose(i:number){if(i===0){emit('update:modelValue','');return;}const v=options.value[i-1]?.value;if(v){emit('update:modelValue',v==='__discard__'?'__discard__':values.value.includes(v)?values.value.filter(x=>x!==v).join(','): [...values.value.filter(x=>x!=='__discard__'),v].join(','));}}
function addCustom(){const v=customValue.value.trim().toLowerCase();if(/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(v)&&!values.value.includes(v)){emit('update:modelValue',[...values.value,v].join(','));customValue.value='';}}
function key(e:KeyboardEvent){if(e.key==='Escape'||e.key==='Tab'){if(e.key==='Escape'&&open.value)e.preventDefault();if(e.key==='Tab'&&open.value&&props.custom&&!e.shiftKey)return;close();return;}if(['ArrowDown','ArrowUp','Home','End',' ','Enter'].includes(e.key)){e.preventDefault();if(!open.value){show();return;}if(e.key===' '||e.key==='Enter'){choose(active.value);return;}active.value=e.key==='Home'?0:e.key==='End'?options.value.length:(active.value+(e.key==='ArrowDown'?1:-1)+options.value.length+1)%(options.value.length+1);nextTick(()=>{const popup=menu.value,row=popup?.querySelector<HTMLElement>('.highlighted');if(popup&&row){if(row.offsetTop<popup.scrollTop)popup.scrollTop=row.offsetTop;else if(row.offsetTop+row.offsetHeight>popup.scrollTop+popup.clientHeight)popup.scrollTop=row.offsetTop+row.offsetHeight-popup.clientHeight;}});}}
function outside(e:PointerEvent){if(root.value&&!root.value.contains(e.target as Node))close();}
watch(open,visible=>{if(visible)document.addEventListener('pointerdown',outside,true);else document.removeEventListener('pointerdown',outside,true);},{flush:'sync'});onBeforeUnmount(()=>document.removeEventListener('pointerdown',outside,true));onDeactivated(close);
</script>
<template>
 <div class="field select-field">
  <span :id="id+'-label'" class="field-label">{{tr(label)}}</span>
  <div ref="root" class="app-select" :class="{open,above}" @focusout="e=>{if(!root?.contains(e.relatedTarget as Node|null))close()}">
   <button type="button" role="combobox" class="select-trigger" :disabled="disabled" :data-tooltip="tr(summary)" :aria-labelledby="id+'-label'" :aria-expanded="open" :aria-controls="open?id+'-list':undefined" :aria-activedescendant="open?id+'-'+active:undefined" @click="open?close():show()" @keydown="key"><span ref="textEl" class="select-text">{{tr(overflow&&values.length>1?'Выбрано: '+values.length:summary)}}</span><span ref="measureEl" aria-hidden="true" class="multi-measure">{{tr(summary)}}</span><ChevronDown class="select-chevron" :size="17"/></button>
   <ul v-if="open" ref="menu" popover="manual" :id="id+'-list'" role="listbox" aria-multiselectable="true" :aria-labelledby="id+'-label'" class="select-menu">
    <li :id="id+'-0'" role="option" :aria-selected="!values.length" class="select-option" :class="{highlighted:active===0,selected:!values.length}" @pointermove="active=0" @mousedown.prevent @click.stop="choose(0)"><span>{{tr(emptyLabel)}}</span><span class="mux-multi-check" :class="{checked:!values.length}"><Check v-if="!values.length" :size="13"/></span></li>
    <template v-for="(o,i) in options" :key="o.value"><li v-if="o.group&&(i===0||options[i-1]?.group!==o.group)" class="select-group-title" role="presentation">{{tr(o.group)}}</li><li :id="id+'-'+(i+1)" role="option" :aria-selected="values.includes(o.value)" class="select-option" :class="{highlighted:active===i+1,selected:values.includes(o.value)}" @pointermove="active=i+1" @mousedown.prevent @click.stop="choose(i+1)"><span>{{tr(o.label)}}</span><span class="mux-multi-check" :class="{checked:values.includes(o.value)}"><Check v-if="values.includes(o.value)" :size="13"/></span></li></template>
    <li v-if="custom" role="none" class="mux-custom-value"><input v-model="customValue" :aria-label="tr('Свой код или ID')" :placeholder="tr('Свой код или ID')" @keydown.enter.prevent.stop="addCustom" @keydown.esc.prevent.stop="close"/><button type="button" class="secondary" :disabled="!customValue.trim()" @click="addCustom">+</button></li>
   </ul>
  </div>
 </div>
</template>
