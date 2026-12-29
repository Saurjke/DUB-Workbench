<script setup lang="ts">
import {t as tr} from './i18n';

import {computed,nextTick,onMounted,onBeforeUnmount,onDeactivated,ref,useId,watch} from 'vue';
import {useSelectPopup} from './selectPopup';
import {Check,ChevronDown} from 'lucide-vue-next';
type Option={value:string;label:string};
const props=defineProps<{modelValue:string;options:Option[];label:string;disabled?:boolean;editable?:boolean}>();
const emit=defineEmits<{'update:modelValue':[string]}>();
const id=useId(), root=ref<HTMLElement|null>(null), trigger=ref<HTMLElement|null>(null);
const open=ref(false), active=ref(-1), above=ref(false);
const selected=computed(()=>props.options.findIndex(o=>o.value===props.modelValue));
const text=computed(()=>props.options[selected.value]?.label??props.modelValue);
function close(){open.value=false;active.value=-1;}
const menu=ref<HTMLElement|null>(null);
useSelectPopup(root,menu,open,above,close);
function show(){
 if(props.disabled||!props.options.length)return;
 const rect=root.value?.getBoundingClientRect();
 above.value=!!rect&&window.innerHeight-rect.bottom<Math.min(288,props.options.length*39+12)&&rect.top>window.innerHeight-rect.bottom;
 open.value=true;active.value=selected.value>=0?selected.value:0;reveal();
}
function reveal(){nextTick(()=>{const menu=root.value?.querySelector<HTMLElement>('.select-menu'),row=menu?.querySelector<HTMLElement>('.highlighted');if(menu&&row){if(row.offsetTop<menu.scrollTop)menu.scrollTop=row.offsetTop;else if(row.offsetTop+row.offsetHeight>menu.scrollTop+menu.clientHeight)menu.scrollTop=row.offsetTop+row.offsetHeight-menu.clientHeight;}});}
function toggle(){if(open.value)close();else show();}
function choose(index:number){const option=props.options[index];if(option&&!props.disabled){emit('update:modelValue',option.value);close();trigger.value?.focus();}}
function keyboard(event:KeyboardEvent){
 if(props.disabled)return;
 switch(event.key){
  case 'Escape':if(open.value){event.preventDefault();close();}return;
  case 'Tab':close();return;
  case 'ArrowDown':case 'ArrowUp':
   event.preventDefault();if(!props.options.length){close();return;}if(!open.value){show();return;}
   active.value=(active.value+(event.key==='ArrowDown'?1:-1)+props.options.length)%props.options.length;reveal();return;
  case 'Home':case 'End':if(open.value){event.preventDefault();active.value=event.key==='Home'?0:props.options.length-1;reveal();}return;
  case 'Enter':if(open.value){event.preventDefault();choose(active.value);}else if(!props.editable){event.preventDefault();show();}return;
  case ' ':if(!props.editable){event.preventDefault();if(open.value)choose(active.value);else show();}return;
  default:if(!props.editable&&event.key.length===1&&!event.ctrlKey&&!event.altKey){const found=props.options.findIndex(o=>tr(o.label).toLowerCase().startsWith(event.key.toLowerCase()));if(found>=0){event.preventDefault();if(!open.value)show();active.value=found;reveal();}} 
 }
}
function outside(e:PointerEvent){if(root.value&&!root.value.contains(e.target as Node))close();}
function blur(e:FocusEvent){if(!root.value?.contains(e.relatedTarget as Node|null))close();}
function typed(e:Event){emit('update:modelValue',(e.target as HTMLInputElement).value);close();}
watch(()=>props.disabled,v=>{if(v)close()});
watch(open,visible=>{if(visible)document.addEventListener('pointerdown',outside,true);else document.removeEventListener('pointerdown',outside,true);},{flush:'sync'});
onBeforeUnmount(()=>document.removeEventListener('pointerdown',outside,true));
onDeactivated(close);
</script>
<template>
 <div class="field select-field">
  <span class="field-label" :id="id+'-label'">{{tr(label)}}</span>
  <div ref="root" class="app-select" :class="{open,above}" @focusout="blur">
   <div v-if="editable" class="select-trigger editable-select" :class="{disabled}">
    <input ref="trigger" :placeholder="tr(label)" :value="modelValue" :disabled="disabled" role="combobox" :aria-labelledby="id+'-label'" :aria-controls="open?id+'-list':undefined" :aria-expanded="open" :aria-activedescendant="open?id+'-'+active:undefined" @input="typed" @keydown="keyboard"/>
    <button type="button" class="select-arrow" :disabled="disabled" :aria-label="tr('Выбрать '+label)" aria-haspopup="listbox" :aria-expanded="open" @click="toggle();trigger?.focus()" @keydown="keyboard"><ChevronDown :size="17"/></button>
   </div>
   <button v-else ref="trigger" type="button" class="select-trigger" role="combobox" :disabled="disabled" :aria-labelledby="id+'-label'" :aria-controls="open?id+'-list':undefined" :aria-expanded="open" :aria-activedescendant="open?id+'-'+active:undefined" @click="toggle" @keydown="keyboard"><span class="select-text">{{tr(text)}}</span><ChevronDown class="select-chevron" :size="17"/></button>
   <ul v-if="open" ref="menu" popover="manual" :id="id+'-list'" role="listbox" :aria-labelledby="id+'-label'" class="select-menu">
    <li v-for="(option,i) in options" :id="id+'-'+i" :key="option.value" role="option" :aria-selected="option.value===modelValue" class="select-option" :class="{highlighted:i===active,selected:option.value===modelValue}" @pointermove="active=i" @mousedown.prevent @click.stop="choose(i)"><span>{{tr(option.label)}}</span><Check v-if="option.value===modelValue" :size="16"/></li>
   </ul>
  </div>
 </div>
</template>
