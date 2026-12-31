<script setup lang="ts">
import {notify,notifyCount,notifyFinished,prepareCompletionSound} from './notifications';
import {t as tr} from './i18n';

import {computed, onBeforeUnmount, reactive, ref, watch} from 'vue';
import {invoke} from '@tauri-apps/api/core';
import {listen, type UnlistenFn} from '@tauri-apps/api/event';
import {openRemembered} from './dialogPaths';
import {syncFolderKey,readSyncFolder,rememberSyncFolder,type SyncSide} from './syncDialogPaths';
import {Activity, AudioLines, FileAudio, X, Trash2, ChevronRight, Square, AlertCircle, LoaderCircle} from 'lucide-vue-next';
import AudioSyncBatch from './AudioSyncBatch.vue';
import {changeWithMotion,cancelTabMotion} from './tabMotion';
import {ListMusic,Link2,ListChecks} from 'lucide-vue-next';
import AppSelect from './AppSelect.vue';
import OperationHelp from './OperationHelp.vue';

type Stream={index:number;label:string};
type Input={path:string;stream:string;streams:Stream[];loading:boolean;error:string;revision:number;preferred:string;lastPath:string};
import type {Report,SyncSettings} from './audioSyncTypes';
import {subtitleDelay,type SubtitleTransfer} from './subtitleMatching';
import AudioSyncResult from './AudioSyncResult.vue';
const props=defineProps<{settings:SyncSettings;ready:boolean}>();
const emit=defineEmits<{busy:[boolean];transfer:[number|(number|null)[]];subtitle:[SubtitleTransfer];chapter:[SubtitleTransfer]}>();
const makeInput=(side:SyncSide):Input=>({path:'',stream:'',streams:[],loading:false,error:'',revision:0,preferred:'',lastPath:readSyncFolder('simple',side)});
const inputs=reactive({reference:makeInput('reference'),target:makeInput('target')});
const items=[{key:'reference' as const,label:'Оригинал',placeholder:'Путь к эталонной дорожке или видео'},{key:'target' as const,label:'Сравниваемая дорожка',placeholder:'Путь к озвучке или видео'}];
const busy=ref(false),stopping=ref(false),error=ref(''),stage=ref(''),percent=ref(0),result=ref<Report|null>(null);
const timers:Partial<Record<keyof typeof inputs,ReturnType<typeof setTimeout>>>={};
let unlisten:UnlistenFn|undefined,disposed=false;
const canAnalyze=computed(()=>props.ready&&!busy.value&&items.every(({key})=>{
 const i=inputs[key];return !!i.path.trim()&&!i.loading&&!i.error&&i.streams.some(s=>String(s.index)===i.stream);
}));
const mode=ref<'simple'|'batch'>('simple'),batchMounted=ref(false),batchBusy=ref(false),batchPane=ref<InstanceType<typeof AudioSyncBatch>|null>(null);
function selectMode(value:'simple'|'batch'){if(busy.value||batchBusy.value)return;if(mode.value===value){cancelTabMotion();return;}changeWithMotion(()=>{mode.value=value;if(value==='batch')batchMounted.value=true;});}
function onBatchBusy(value:boolean){batchBusy.value=value;emit('busy',value);}
const canAcceptDrop=computed(()=>!busy.value&&!batchBusy.value&&(mode.value==='simple'||!!batchPane.value?.canAcceptDrop));
function invalidate(){result.value=null;error.value='';}
async function inspect(key:keyof typeof inputs,revision:number){
 const item=inputs[key];
 try{
  const tracks=await invoke<Stream[]>('audio_sync_streams',{path:item.path.trim(),settings:props.settings});
  if(item.revision!==revision||disposed)return;
  if(tracks.length)item.lastPath=rememberSyncFolder('simple',key,item.path.trim());
  item.streams=tracks;item.stream=tracks.some(t=>String(t.index)===item.preferred)?item.preferred:String(tracks[0]?.index??'');item.preferred='';
  if(!tracks.length){item.error='Аудиодорожки не найдены.';notify(item.error,'warning');}else notify(key==='reference'?'Оригинал загружен':'Сравниваемая дорожка загружена');
 }catch(e){if(item.revision===revision&&!disposed){item.error=String(e);notify(item.error,'error');}}
 finally{if(item.revision===revision&&!disposed)item.loading=false;}
}
for(const {key} of items){
 watch(()=>[inputs[key].path,props.settings.tools.ffmpeg],()=>{
  const item=inputs[key];clearTimeout(timers[key]);const revision=++item.revision;
  item.streams=[];item.stream='';item.preferred='';item.error='';invalidate();item.loading=!!item.path.trim();
  if(item.loading)timers[key]=setTimeout(()=>void inspect(key,revision),280);
 },{flush:'sync'});
 watch(()=>inputs[key].stream,invalidate,{flush:'sync'});
}
async function choose(key:keyof typeof inputs){
 if(busy.value)return;
 try{const p=await openRemembered(syncFolderKey('simple',key),{multiple:false,filters:[{name:'Аудио и видео',extensions:['wav','flac','ac3','eac3','dts','dtshd','aac','m4a','mka','mp3','ogg','opus','wma','alac','aiff','mkv','mp4','m2ts','ts','mov','avi','webm']},{name:'Все файлы',extensions:['*']}]});
 if(typeof p==='string'&&!busy.value){inputs[key].lastPath=rememberSyncFolder('simple',key,p);inputs[key].path=p;}}
 catch(e){error.value=String(e);}
}
function setSources(paths:string[]){
 if(mode.value==='batch'){batchPane.value?.setSources(paths);return;}
 if(busy.value)return;
 if(paths.length===2){inputs.reference.path=paths[0]!;inputs.target.path=paths[1]!;}
 else if(paths.length===1){const key=inputs.reference.path?'target':'reference';inputs[key].path=paths[0]!;}
 else{error.value='Перетащите один или два файла.';}
}
const canClear=computed(()=>!busy.value&&(!!inputs.reference.path||!!inputs.target.path||!!result.value||!!error.value));
function clearAll(){
 if(busy.value)return;
 inputs.reference.path='';inputs.target.path='';invalidate();stage.value='';percent.value=0;notify('Список очищен');
}
async function analyze(){
 if(!canAnalyze.value)return;
 prepareCompletionSound();busy.value=true;emit('busy',true);stopping.value=false;notify('Анализ запущен','info');invalidate();percent.value=0;stage.value='Подготовка';
 const request={reference:inputs.reference.path.trim(),referenceStream:Number(inputs.reference.stream),target:inputs.target.path.trim(),targetStream:Number(inputs.target.stream),settings:props.settings};
 try{
  unlisten=await listen<{percent:number;stage:string}>('audio-sync-progress',e=>{if(busy.value&&!stopping.value&&!disposed){percent.value=e.payload.percent;stage.value=e.payload.stage;}});
  if(stopping.value||disposed){stage.value='Отменено';return;}
  const report=await invoke<Report>('audio_sync_analyze',request);
  if(!stopping.value&&!disposed)result.value=report;
  else stage.value='Отменено';
 }catch(e){if(!stopping.value)error.value=String(e);else stage.value='Отменено';}
 finally{const stopped=stopping.value;unlisten?.();unlisten=undefined;busy.value=false;stopping.value=false;emit('busy',false);if(!disposed)notifyFinished(stopped?'Анализ остановлен':result.value?'Анализ завершён':'Анализ завершён с ошибкой',stopped?'warning':result.value?'success':'error');}
}
async function stop(){
 if(!busy.value||stopping.value)return;
 stopping.value=true;stage.value='Отмена анализа…';
 try{await invoke('cancel_tasks');if(busy.value)notify('Запрошена остановка','info');}catch(e){error.value=String(e);stopping.value=false;}
}
onBeforeUnmount(()=>{disposed=true;for(const t of Object.values(timers))clearTimeout(t);unlisten?.();});
defineExpose({canAcceptDrop,setSources});
</script>

<template>
 <div class="heading"><h1 class="heading-icon tool-heading"><Activity :size="26"/> Audio Sync</h1><p>{{tr("Сравнение звуковых дорожек и автоматическое определение задержки.")}}</p></div>
 <div class="sync-navigation"><div class="sync-mode-tabs" role="tablist" :aria-label="tr('Режим Audio Sync')"><button role="tab" :aria-selected="mode==='simple'" :class="mode==='simple'?'primary':'secondary'" :disabled="busy||batchBusy" @click="selectMode('simple')"><Activity :size="17"/> {{tr("Простое сравнение")}}</button><button role="tab" :aria-selected="mode==='batch'" :class="mode==='batch'?'primary':'secondary'" :disabled="busy||batchBusy" @click="selectMode('batch')"><ListMusic :size="17"/> {{tr("Пакетное сравнение")}}</button></div><div class="sync-segments" v-if="mode==='batch'" role="tablist" :aria-label="tr('Пакетное сравнение')"><button role="tab" :aria-selected="batchPane?.tab==='matching'" :disabled="batchBusy||!batchPane" @click="batchPane?.selectTab('matching')"><Link2 :size="17"/> {{tr("Сопоставление")}}</button><button role="tab" :aria-selected="batchPane?.tab==='verify'"  :disabled="batchBusy||!batchPane||batchPane.anyLoading" @click="batchPane?.selectTab('verify')"><ListChecks :size="17"/> {{tr("Проверка")}}</button></div></div>
 <div v-show="mode==='simple'" class="sync-tab-content">
 <section class="panel source sync-source">
  <div class="sync-input-layout">
   <div v-for="{key,label,placeholder} in items" :key="key" class="sync-input">
    <label :for="'sync-'+key">{{tr(label)}}</label>
    <div class="source-row">
     <input :id="'sync-'+key" v-model="inputs[key].path" :placeholder="tr(placeholder)" :disabled="busy" :data-tooltip="inputs[key].path" :data-tooltip-sections="inputs[key].path?JSON.stringify([{heading:tr(label),text:inputs[key].path}]):undefined"/>
     <button class="secondary sync-square" :disabled="busy" :aria-label="tr('Выбрать '+label)" :data-tooltip="tr('Выбрать файл')" @click="choose(key)"><FileAudio :size="19"/></button>
     <button class="secondary sync-square" :disabled="busy||!inputs[key].path" :aria-label="tr('Очистить '+label)" :data-tooltip="tr('Очистить')" @click="inputs[key].path=''"><X :size="18"/></button>
    </div>
    <div v-if="inputs[key].loading" class="sync-meta muted"><LoaderCircle class="sync-spin" :size="15"/> {{tr("Чтение аудиодорожек…")}}</div>
    <div v-else-if="inputs[key].error" class="sync-meta sync-error" role="alert" :title="tr(inputs[key].error)"><AlertCircle :size="16"/> <span>{{tr(inputs[key].error)}}</span></div>
    <AppSelect v-else-if="inputs[key].streams.length" v-model="inputs[key].stream" :disabled="busy" :label="tr('Аудиодорожка — '+label)" :options="inputs[key].streams.map(s=>({value:String(s.index),label:s.label}))"/>
   </div>

  </div>
  <div class="sync-actions">
   <div class="form-informer form-informer-inline"><AudioLines :size="16"/> <span>{{tr("Анализ без изменения исходных файлов")}}</span></div>
   <button v-if="busy" class="secondary" :disabled="stopping" @click="stop"><Square :size="16"/> {{tr(stopping?'Отмена…':'Отменить')}}</button>
   <button class="secondary icon-button" :aria-label="tr('Очистить всё')" :data-tooltip="tr('Очистить всё')" :disabled="!canClear" @click="clearAll"><Trash2 :size="17"/></button>
   <button class="sync-analyze queue-run" :class="[busy||canAnalyze?'primary':'secondary',{'sync-analyzing':busy}]" :data-processing="busy?'true':undefined" :disabled="!canAnalyze" @click="analyze"><component :is="busy?LoaderCircle:ChevronRight" :class="{'sync-spin':busy}" :size="18"/> {{tr(busy?'Анализ…':'Анализ')}}</button>
  </div>
  <div v-if="busy" class="sync-progress" role="status"><div><span>{{tr(stage)}}</span><span>{{tr(percent)}}%</span></div><div class="sync-progress-track" role="progressbar" :aria-valuenow="percent" aria-valuemin="0" aria-valuemax="100"><span :style="{width:percent+'%'}"/></div></div>
 </section>
 <div v-if="error" class="alert error" role="alert"><AlertCircle :size="18"/><span>{{tr(error)}}</span><button class="ghost" @click="error=''">{{tr("Закрыть")}}</button></div>
 <AudioSyncResult v-if="result" :report="result" :settings="settings" :target-path="inputs.target.path" :target-stream="Number(inputs.target.stream)" :target-stream-count="inputs.target.streams.length" @transfer="emit('transfer',$event)" @subtitle="emit('subtitle',{mode:'simple',items:[subtitleDelay(inputs.target.path,inputs.reference.path,result)]})" @chapter="emit('chapter',{mode:'simple',items:[subtitleDelay(inputs.target.path,inputs.reference.path,result)]})"/>
 <section v-else-if="!busy" class="panel sync-empty"><Activity :size="32"/><strong>{{tr("Нет результатов анализа")}}</strong><span>{{tr("Выберите две дорожки и нажмите «Анализ».")}}</span></section>
 <OperationHelp :description="tr('Сопоставление звуковых событий в разных версиях релиза. Результат зависит от наличия общего звука в обеих дорожках.')" :steps="['Выберите оригинал и сравниваемую дорожку в любом поддерживаемом FFmpeg формате.','Для контейнера выберите нужную аудиодорожку.','Запустите анализ. Плюс означает добавить задержку к сравниваемой дорожке, минус — убрать.','При расхождении скорости сначала корректируйте скорость, затем Delay. При непостоянном сдвиге проверьте монтаж.']"/>
 </div>
 <AudioSyncBatch v-if="batchMounted" v-show="mode==='batch'" ref="batchPane" :settings="settings" :ready="ready" @busy="onBatchBusy" @transfer="emit('transfer',$event)" @subtitle="emit('subtitle',$event)" @chapter="emit('chapter',$event)"/>
</template>
<style scoped>
.sync-source{gap:16px}.sync-input-layout{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px;align-items:start}.sync-input{display:grid;gap:7px;min-width:0}.sync-square{width:42px;height:42px;min-width:42px;padding:0}.sync-input .source-row input{min-width:0;width:100%;height:42px}.sync-meta{min-width:0;display:flex;align-items:center;gap:7px;font-size:12px}.sync-meta svg{flex-shrink:0}.sync-error{color:var(--dub-c-e7a5c1)}.sync-error span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.sync-actions{display:flex;align-items:center;justify-content:flex-end;gap:10px}.sync-actions>.form-informer{flex:1;margin-right:auto}.sync-progress{display:grid;gap:8px}.sync-progress>div:first-child{display:flex;justify-content:space-between;font-size:12px;color:var(--muted)}.sync-progress-track{height:8px;border-radius:20px;background:var(--surface);overflow:hidden}.sync-progress-track span{display:block;height:100%;border-radius:20px;background:var(--accent);transition:width .5s ease}.sync-spin{animation:sync-spin .9s linear infinite}@keyframes sync-spin{to{transform:rotate(360deg)}}.sync-empty{min-height:180px;display:grid;justify-items:center;align-content:center;gap:9px;color:var(--muted);text-align:center}.sync-empty strong{color:var(--dub-c-e5e8ea)}.sync-empty span{font-size:13px}@media(max-width:1050px){.sync-input-layout{gap:7px}.sync-square{width:42px;min-width:42px}.sync-result-body{padding:16px}.sync-metrics{gap:8px}.sync-metrics>div{padding:10px}}@media(prefers-reduced-motion:reduce){.sync-spin{animation:none}.sync-progress-track span{transition:none}}


.sync-actions button{height:42px}
.sync-input :deep(.select-trigger){height:42px;min-height:42px}
.sync-analyze.sync-analyzing:disabled{opacity:1;background:var(--accent);cursor:wait;filter:none}
</style>
