<script setup lang="ts">
import {computed,ref,onMounted,onBeforeUnmount,nextTick} from 'vue';
import {Music,Subtitles,X,Info,RefreshCw} from 'lucide-vue-next';
import AppSelect from './AppSelect.vue';
import MuxMultiSelect from './MuxMultiSelect.vue';
import SignedDelay from './SignedDelay.vue';
import {compressions,type SelectOption} from './muxOptions';
export type TrackOptions={language:string;name:string;default:boolean;forced:boolean;commentary:boolean;delay:number;compression:string;position:number};
export type JobGroup={index:number;kind:string;label:string;file:string;options:TrackOptions;override:TrackOptions|null;languages:SelectOption[]};
const props=defineProps<{filename:string;groups:JobGroup[];positions:SelectOption[];saving:boolean;error:string}>();
const emit=defineEmits<{close:[];save:[{index:number;options:TrackOptions|null}[]]}>();
const drafts=ref(props.groups.map(g=>({index:g.index,options:{...(g.override??g.options)},reset:false}))),idx=ref('0');
const active=computed(()=>props.groups[Number(idx.value)]),draft=computed(()=>drafts.value[Number(idx.value)]);
const dialog=ref<HTMLElement|null>(null);let previous:HTMLElement|null=null;
onMounted(()=>{previous=document.activeElement as HTMLElement;nextTick(()=>dialog.value?.querySelector<HTMLElement>('button')?.focus());});
onBeforeUnmount(()=>previous?.focus());
function key(e:KeyboardEvent){if(e.key==='Escape'&&!e.defaultPrevented&&!props.saving)emit('close');if(e.key!=='Tab')return;const list=[...dialog.value?.querySelectorAll<HTMLElement>('button:not(:disabled),input:not(:disabled),[tabindex="0"]')??[]].filter(el=>el.getClientRects().length);if(e.shiftKey&&document.activeElement===list[0]){e.preventDefault();list.at(-1)?.focus();}else if(!e.shiftKey&&document.activeElement===list.at(-1)){e.preventDefault();list[0]?.focus();}}
function reset(){if(active.value&&draft.value){draft.value.options={...active.value.options};draft.value.reset=true;}}
function save(){emit('save',drafts.value.flatMap<{index:number;options:TrackOptions|null}>((d,i)=>{const g=props.groups[i]!;const original=g.override??g.options;if(d.reset&&JSON.stringify(d.options)===JSON.stringify(g.options))return [{index:d.index,options:null}];return JSON.stringify(d.options)===JSON.stringify(original)?[]:[{index:d.index,options:{...d.options}}];}));}
</script>
<template>
 <div class="mux-settings-backdrop" @keydown="key"><section ref="dialog" class="panel mux-settings-dialog mux-job-dialog" role="dialog" aria-modal="true" aria-label="Параметры дорожек задания">
  <div class="section-head"><div class="mux-modal-icon"><Music :size="20"/></div><div class="filename"><h2>Параметры дорожек задания</h2><small :data-tooltip="filename">{{filename}}</small></div><span class="spacer"/><button class="secondary icon-button" :disabled="saving" aria-label="Закрыть параметры дорожек" @click="emit('close')"><X :size="18"/></button></div>
  <fieldset class="mux-settings-body mux-fields" :disabled="saving">
   <template v-if="active&&draft">
    <AppSelect label="Группа дорожек" v-model="idx" :options="groups.map((g,i)=>({value:String(i),label:g.label}))"/>
    <div class="mux-job-file"><component :is="active.kind==='audio'?Music:Subtitles" :size="22"/><div class="filename"><small>Внешний файл</small><strong :data-tooltip="active.file">{{active.file}}</strong></div></div>
    <label class="mux-field">{{active.kind==='subtitles'?'Название субтитров':'Название дорожки'}}<input v-model="draft.options.name" :placeholder="active.kind==='subtitles'?'Например, Русские субтитры':'Например, StudioBand'"/></label>
    <div class="mux-option-grid"><MuxMultiSelect custom label="Язык дорожки" v-model="draft.options.language" :options="active.languages" empty-label="Не определён"/><AppSelect label="Позиция" :model-value="String(draft.options.position)" :options="positions" @update:model-value="draft.options.position=Number($event)"/></div>
    <SignedDelay :key="idx" sync compact :model-value="draft.options.delay" @update:model-value="draft.options.delay=$event??0"/>
    <AppSelect v-if="active.kind==='subtitles'" label="Сжатие" v-model="draft.options.compression" :options="compressions"/>
    <div class="mux-inline"><label class="option"><input type="checkbox" v-model="draft.options.default"/> Default</label><label class="option"><input type="checkbox" v-model="draft.options.forced"/> Forced</label><label class="option"><input type="checkbox" v-model="draft.options.commentary"/> Commentary</label></div>
    <div class="mux-dialog-hint"><Info :size="16"/> Изменения применяются только к этому заданию; другие файлы очереди не изменятся.</div>
   </template>
   <div v-else class="empty"><Music :size="28"/>Нет внешних дорожек</div>
   <div v-if="error" class="alert" role="alert">{{error}}</div>
  </fieldset>
  <div class="queue-footer"><button class="secondary" :disabled="!draft||saving" @click="reset"><RefreshCw :size="15"/> Сбросить к группе</button><span class="spacer"/><button class="secondary" :disabled="saving" @click="emit('close')">Отмена</button><button class="primary" :disabled="saving||!draft" @click="save">{{saving?'Проверка…':'Применить'}}</button></div>
 </section></div>
</template>
