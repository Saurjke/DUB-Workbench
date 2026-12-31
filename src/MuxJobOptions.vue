<script setup lang="ts">
import {t as tr} from './i18n';

import {computed,ref,onMounted,onBeforeUnmount,nextTick} from 'vue';
import {Music,Subtitles,X,Info,RefreshCw} from 'lucide-vue-next';
import AppSelect from './AppSelect.vue';
import MuxMultiSelect from './MuxMultiSelect.vue';
import SignedDelay from './SignedDelay.vue';
import {compressions,type SelectOption} from './muxOptions';
export type TrackOptions={language:string;name:string;default:boolean;forced:boolean;commentary:boolean;delay:number;compression:string;position:number};
export type JobGroup={index:number;kind:string;label:string;file:string;options:TrackOptions;override:TrackOptions|null;languages:SelectOption[]};
const props=defineProps<{filename:string;groups:JobGroup[];kind:'audio'|'subtitles';readonly:boolean;positions:SelectOption[];saving:boolean;error:string}>();
const emit=defineEmits<{close:[];save:[{index:number;options:TrackOptions|null}[]]}>();
const drafts=ref(props.groups.map(g=>({index:g.index,options:{...(g.override??g.options)},reset:false}))),idx=ref('0');
const active=computed(()=>props.groups[Number(idx.value)]),draft=computed(()=>drafts.value[Number(idx.value)]);
const dialog=ref<HTMLElement|null>(null);let previous:HTMLElement|null=null;
onMounted(()=>{previous=document.activeElement as HTMLElement;nextTick(()=>dialog.value?.querySelector<HTMLElement>('button')?.focus());});
onBeforeUnmount(()=>previous?.focus());
function key(e:KeyboardEvent){if(e.key==='Escape'&&!e.defaultPrevented&&!props.saving)emit('close');if(e.key!=='Tab')return;const list=[...dialog.value?.querySelectorAll<HTMLElement>('button:not(:disabled),input:not(:disabled),[tabindex="0"]')??[]].filter(el=>el.getClientRects().length);if(e.shiftKey&&document.activeElement===list[0]){e.preventDefault();list.at(-1)?.focus();}else if(!e.shiftKey&&document.activeElement===list.at(-1)){e.preventDefault();list[0]?.focus();}}
function reset(){if(active.value&&draft.value){draft.value.options={...active.value.options};draft.value.reset=true;}}
function save(){if(props.readonly)return;emit('save',drafts.value.flatMap<{index:number;options:TrackOptions|null}>((d,i)=>{const g=props.groups[i]!;const original=g.override??g.options;if(d.reset&&JSON.stringify(d.options)===JSON.stringify(g.options))return [{index:d.index,options:null}];return JSON.stringify(d.options)===JSON.stringify(original)?[]:[{index:d.index,options:{...d.options}}];}));}
</script>
<template>
 <div class="mux-settings-backdrop" @keydown="key"><section ref="dialog" class="panel mux-settings-dialog mux-job-dialog" role="dialog" aria-modal="true" :aria-label="tr('Параметры дорожек задания')">
  <div class="section-head"><div class="mux-modal-icon"><component :is="kind==='audio'?Music:Subtitles" :size="20"/></div><div class="filename"><h2>{{tr("Параметры дорожек задания")}}</h2><small :data-tooltip="tr(filename)">{{tr(filename)}}</small></div><span class="spacer"/><button class="secondary icon-button" :disabled="saving" :aria-label="tr('Закрыть параметры дорожек')" @click="emit('close')"><X :size="18"/></button></div>
  <fieldset class="mux-settings-body mux-fields" :disabled="saving">
   <template v-if="active&&draft">
    <AppSelect :label="tr('Группа дорожек')" v-model="idx" :options="groups.map((g,i)=>({value:String(i),label:g.label}))"/>
    <div class="mux-job-file"><component :is="active.kind==='audio'?Music:Subtitles" :size="22"/><div class="filename"><small>{{tr("Внешний файл")}}</small><strong :data-tooltip="tr(active.file)">{{tr(active.file)}}</strong></div></div>
    <fieldset class="mux-job-edit-fields" :disabled="readonly||saving"><label class="mux-field">{{tr(active.kind==='subtitles'?'Название субтитров':'Название дорожки')}}<input v-model="draft.options.name" :placeholder="tr(active.kind==='subtitles'?'Например, Русские субтитры':'Например, StudioBand')"/></label>
    <div class="mux-option-grid"><MuxMultiSelect custom :label="tr('Язык дорожки')" v-model="draft.options.language" :options="active.languages" :empty-label="tr('Не определён')"/><AppSelect :label="tr('Позиция')" :model-value="String(draft.options.position)" :options="positions" @update:model-value="draft.options.position=Number($event)"/></div>
    <SignedDelay :key="idx" sync compact :model-value="draft.options.delay" @update:model-value="draft.options.delay=$event??0"/>
    <AppSelect v-if="active.kind==='subtitles'" :label="tr('Сжатие')" v-model="draft.options.compression" :options="compressions"/>
    <div class="mux-inline"><label class="option" :data-tooltip='tr("Отмечает дорожку как предпочтительную для автоматического выбора плеером. Можно указать несколько дорожек.")'><input type="checkbox" v-model="draft.options.default"/> {{tr("По умолчанию")}}</label><label class="option" :data-tooltip='tr("Помечает дорожку как принудительную. Для субтитров это может включать показ нужных реплик даже при выключенных обычных субтитрах; поведение зависит от плеера.")'><input type="checkbox" v-model="draft.options.forced"/> {{tr("Форсированный")}}</label><label class="option" :data-tooltip='tr("Указывает, что дорожка содержит комментарии (например, режиссёра). Не изменяет само аудио или субтитры.")'><input type="checkbox" v-model="draft.options.commentary"/> {{tr("Комментарий")}}</label></div>
    </fieldset><div class="mux-dialog-hint"><Info :size="16"/> {{tr(readonly?"Задание завершено. Параметры доступны для просмотра.":"Изменения применяются только к этому заданию; другие файлы очереди не изменятся.")}}</div>
   </template>
   <div v-else class="empty"><Music :size="28"/>{{tr("Нет внешних дорожек")}}</div>
   <div v-if="error" class="alert" role="alert">{{tr(error)}}</div>
  </fieldset>
  <div class="queue-footer"><button class="secondary" :disabled="readonly||!draft||saving" @click="reset"><RefreshCw :size="15"/> {{tr("Сбросить к группе")}}</button><span class="spacer"/><button class="secondary" :disabled="saving" @click="emit('close')">{{tr(readonly?"Закрыть":"Отмена")}}</button><button v-if="!readonly" class="primary" :disabled="saving||!draft" @click="save">{{tr(saving?'Проверка…':'Применить')}}</button></div>
 </section></div>
</template>
