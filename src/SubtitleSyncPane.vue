<script setup lang="ts">
import {notify,notifyCount,notifyFinished,prepareOperationSound} from './notifications';
import {computed,ref,watch} from 'vue';
import {invoke} from '@tauri-apps/api/core';
import {Captions,Bookmark,File,Files,FolderOpen,RefreshCw,Trash2,ChevronRight,ListChecks,X,Search,Square,Info} from 'lucide-vue-next';
import {t as tr} from './i18n';
import {dialogKey,openRemembered} from './dialogPaths';
import {fileName,episodeIdentity} from './syncMatching';
import {matchSubtitle,type SubtitleDelay,type SubtitleTransfer} from './subtitleMatching';
import SignedDelay from './SignedDelay.vue';
import {changeWithMotion} from './tabMotion';
type Result={output:string;events:number;clipped:number;removed:number};
type Row={path:string;delay:number|null;match:number;quality:SubtitleDelay['quality']|'manual';selected:boolean;state:'waiting'|'queued'|'running'|'done'|'error'|'cancelled';result?:Result;error?:string};
const props=withDefaults(defineProps<{incoming:SubtitleTransfer|null;kind?:'subtitle'|'chapter'}>(),{kind:'subtitle'});
const chapter=computed(()=>props.kind==='chapter');
const extensions=computed(()=>chapter.value?['xml']:['ass','ssa','srt']);
const title=computed(()=>chapter.value?'Chapter Sync':'Subtitle Sync');
const emit=defineEmits<{busy:[boolean]}>();
const simpleImport=ref<SubtitleDelay|null>(null);
const mode=ref<'simple'|'batch'>('simple'),source=ref({simple:'',batch:''}),simpleDelay=ref<number|null>(0),batchDelay=ref<number|null>(0),items=ref<SubtitleDelay[]>([]),rows=ref<Row[]>([]),simpleRow=ref<Row|null>(null),loading=ref(false),running=ref(false),error=ref(''),stopping=ref(false),search=ref('');
const busy=computed(()=>loading.value||running.value);
watch(busy,v=>emit('busy',v),{flush:'sync'});
const currentRows=computed(()=>mode.value==='simple'?(simpleRow.value?[simpleRow.value]:[]):rows.value);
const filtered=computed(()=>currentRows.value.filter(r=>fileName(r.path).toLowerCase().includes(search.value.toLowerCase())));
const valid=(r:Row)=>r.delay!==null&&Number.isSafeInteger(r.delay)&&Math.abs(r.delay)<=3600000;
const selected=computed(()=>currentRows.value.filter(r=>r.selected&&valid(r)&&r.state!=='done'));
const selectedVisible=computed(()=>filtered.value.filter(r=>valid(r)&&r.state!=='done'));
const allChecked=computed(()=>selectedVisible.value.length>0&&selectedVisible.value.every(r=>r.selected));
const done=computed(()=>currentRows.value.filter(r=>r.state==='done').length);
const key=()=>dialogKey(props.kind+'-'+mode.value);
function row(path:string):Row{
 const m=mode.value==='batch'?matchSubtitle(path,items.value):undefined;
 const delay=mode.value==='simple'?simpleDelay.value:items.value.length?m?.delay??null:batchDelay.value;
 return {path,delay,match:m?items.value.indexOf(m):-1,quality:mode.value==='simple'?simpleImport.value?.quality??'manual':!items.value.length?'manual':m?.quality??'unavailable',selected:delay!==null&&(mode.value==='simple'?simpleImport.value?.quality!=='preliminary':!items.value.length||m?.quality==='confirmed'),state:'waiting'};
}
function rematch(){rows.value=rows.value.map(r=>row(r.path));}
watch(()=>props.incoming,v=>{
 if(!v)return;mode.value=v.mode;search.value='';error.value='';
 if(v.mode==='simple'){simpleRow.value=null;source.value.simple='';simpleDelay.value=v.items[0]?.delay??null;simpleImport.value=v.items[0]??null;}
 else{items.value=v.items;rematch();}
},{immediate:true,deep:false});
function setSimpleDelay(v:number|null){simpleImport.value=null;simpleDelay.value=v;if(simpleRow.value&&!running.value){simpleRow.value.quality='manual';simpleRow.value.delay=v;simpleRow.value.selected=v!==null;simpleRow.value.state='waiting';simpleRow.value.result=undefined;simpleRow.value.error=undefined;}}
async function load(paths:string[],replace:boolean){
 if(busy.value||!paths.length)return;
 loading.value=true;error.value='';
 try{
  const found:string[]=[];
  for(const path of paths)found.push(...await invoke<string[]>('mux_list',{path,kind:chapter.value?'chapters':'subtitles',filter:extensions.value.join(',')}));
  const usable=[...new Set(found)].filter(p=>!/-new\.[^.]+$/i.test(p)&&extensions.value.includes(p.split('.').pop()?.toLowerCase()??''));
  if(!usable.length)throw Error(tr(chapter.value?'Нет подходящих файлов глав XML.':'Нет подходящих файлов ASS, SSA или SRT.'));
  if(mode.value==='simple'){if(usable.length!==1)throw Error(tr(chapter.value?'Выберите один файл глав.':'Выберите один файл субтитров.'));simpleRow.value=row(usable[0]!);}
  else{const previous=replace?[]:rows.value;rows.value=[...previous,...usable.filter(p=>!previous.some(r=>r.path===p)).map(row)];}
  source.value[mode.value]=paths.join(' ; ');notifyCount(chapter.value?'Файлов глав загружено':'Файлов субтитров загружено',usable.length);
 }catch(e){error.value=String(e);}finally{loading.value=false;}
}
async function choose(directory:boolean){
 try{const p=await openRemembered(key(),{directory,multiple:false,filters:directory?undefined:[{name:chapter.value?'Matroska XML':'ASS / SSA / SRT',extensions:extensions.value}]});
 if(p)await load(Array.isArray(p)?p:[p],directory||mode.value==='simple');}
 catch(e){error.value=String(e);}
}
function clear(){source.value[mode.value]='';if(mode.value==='simple')simpleRow.value=null;else rows.value=[];error.value='';notify('Список очищен');}
function clearQueue(){if(busy.value)return;if(mode.value==='simple')simpleRow.value=null;else rows.value=[];search.value='';error.value='';notify('Очередь очищена');}
function setMode(v:'simple'|'batch'){if(!busy.value&&mode.value!==v)changeWithMotion(()=>{mode.value=v;search.value='';error.value='';});}
function editDelay(r:Row,v:string){r.delay=v.trim()===''?null:Number(v);r.quality='manual';r.selected=valid(r);r.state='waiting';r.result=undefined;r.error=undefined;}
function applyAll(){for(const r of rows.value)editDelay(r,batchDelay.value===null?'':String(batchDelay.value));notifyCount('Задержка применена к файлам',rows.value.length);}
function toggleSelection(){const next=!allChecked.value;for(const r of selectedVisible.value)r.selected=next;}
async function run(){
 if(busy.value||!selected.value.length)return;
 const queue=[...selected.value];
 prepareOperationSound(()=>running.value&&!stopping.value);running.value=true;stopping.value=false;error.value='';notify('Обработка запущена','info',String(queue.length));
 for(const r of queue)r.state='queued';
 try{for(const r of queue){
   if(stopping.value)break;
   r.state='running';r.error=undefined;r.result=undefined;
   try{r.result=await invoke<Result>(chapter.value?'chapter_sync_shift':'subtitle_sync_shift',{path:r.path,delay:r.delay});r.state='done';r.selected=false;}
   catch(e){r.error=String(e);r.state='error';}
 }}finally{for(const r of queue)if(r.state==='queued')r.state='cancelled';const completed=queue.filter(r=>r.state==='done').length,failed=queue.some(r=>r.state==='error'),stopped=stopping.value;running.value=false;stopping.value=false;notifyFinished(failed?'Обработка завершена с ошибками':stopped?'Обработка остановлена':'Обработка завершена',failed?'error':stopped?'warning':'success',completed+' / '+queue.length);}
}
function remove(r:Row){if(mode.value==='simple')simpleRow.value=null;else rows.value=rows.value.filter(x=>x!==r);notify('Файл удалён из очереди');}
function episode(p:string){const x=episodeIdentity(p);return x?x.season===null?String(x.episode):'S'+x.season+'E'+x.episode:'—';}
function status(r:Row){return r.state==='done'?'Готово':r.state==='running'?'Обработка':r.state==='error'?'Ошибка':r.state==='queued'?'Ожидание':r.state==='cancelled'?'Отменено':!valid(r)?'Ожидает параметров':'—';}
function statusClass(r:Row){return r.state==='error'?'failed':r.state==='queued'?'pending':r.state;}
function sourceAudio(r:Row){return mode.value==='simple'?simpleImport.value?.target??'':items.value[r.match]?.target??'';}
function sourceTooltip(r:Row){return [{heading:tr('Исходный'),text:r.path},...(r.result?[{heading:tr('Результат'),text:r.result.output}]:[])];}
function delayTooltip(r:Row){return r.quality==='preliminary'?tr('Предварительную задержку нужно проверить перед применением.'):!valid(r)?tr('Нет задержки'):r.quality==='confirmed'?tr('Постоянный сдвиг'):'';}
watch(error,value=>{if(value)notify(value,'error');});
function setSources(paths:string[]){void load(paths,mode.value==='simple');}
defineExpose({canAcceptDrop:computed(()=>!busy.value),setSources});
</script>
<template>
 <div class="heading"><h1 class="heading-icon tool-heading"><component :is="chapter?Bookmark:Captions" :size="26"/> {{title}}</h1><p>{{tr(chapter?'Исправление тайминга глав по задержке Audio Sync или вручную.':'Исправление тайминга субтитров по задержке Audio Sync или вручную.')}}</p></div>
 <div class="sync-navigation"><div class="sync-mode-tabs" role="tablist"><button role="tab" :aria-selected="mode==='simple'" :class="mode==='simple'?'primary':'secondary'" :disabled="busy" @click="setMode('simple')"><File :size="17"/> {{tr('Простое исправление')}}</button><button role="tab" :aria-selected="mode==='batch'" :class="mode==='batch'?'primary':'secondary'" :disabled="busy" @click="setMode('batch')"><ListChecks :size="17"/> {{tr('Пакетное исправление')}}</button></div></div>
 <section class="panel source">
  <div class="field"><label :for="kind+'-source'">{{tr(chapter?'Источник глав':'Источник субтитров')}}</label>
  <div class="source-row"><input :id="kind+'-source'" v-model="source[mode]" :disabled="busy" :placeholder="tr(mode==='batch'?'Путь к папке':'Путь к файлу')" @keydown.enter.prevent="load(source[mode].split(' ; ').filter(Boolean),true)"/><button v-if="mode==='batch'" class="secondary" :disabled="busy" @click="choose(true)"><FolderOpen :size="17"/> {{tr('Папка')}}</button><button v-else class="secondary" :disabled="busy" @click="choose(false)"><Files :size="17"/> {{tr('Файл')}}</button><button class="secondary icon-button" :disabled="busy||!source[mode]" :data-tooltip="tr('Сформировать очередь')" @click="load(source[mode].split(' ; ').filter(Boolean),true)"><RefreshCw :size="17" :class="{spinning:loading}"/></button><button class="secondary icon-button" :disabled="busy||!source[mode]&&!currentRows.length" :data-tooltip="tr('Очистить')" @click="clear"><Trash2 :size="17"/></button></div></div>
  <template v-if="mode==='simple'"><fieldset class="subtitle-delay" :disabled="busy"><SignedDelay :model-value="simpleDelay" compact @update:model-value="setSimpleDelay"/></fieldset><div v-if="simpleImport" class="form-informer">{{tr('Передано из Audio Sync:')}} {{fileName(simpleImport.target)}} · {{tr(simpleImport.quality==='preliminary'?'Предварительный':'Постоянный сдвиг')}}<template v-if="simpleImport.quality==='preliminary'"> · {{tr('Подтвердите выбор файла в очереди.')}}</template></div></template>
  <template v-else>
   <div v-if="items.length" class="form-informer form-informer-success">{{tr('Передано из Audio Sync:')}} {{items.length}} · {{tr('Постоянный сдвиг:')}} {{items.filter(i=>i.quality==='confirmed').length}} · {{tr('Предварительный:')}} {{items.filter(i=>i.quality==='preliminary').length}} · {{tr('Нет задержки:')}} {{items.filter(i=>i.delay===null).length}}</div>
   <fieldset class="subtitle-delay" :disabled="busy"><SignedDelay v-model="batchDelay" compact/><button class="secondary" :disabled="busy||!rows.length||batchDelay===null" @click="applyAll">{{tr('Применить ко всем')}}</button><button v-if="items.length" class="secondary" :disabled="busy||!rows.length" @click="rematch();notify('Сопоставление обновлено')"><RefreshCw :size="16"/> {{tr('Автосопоставление')}}</button><button v-if="items.length" class="secondary icon-button" :disabled="busy" :data-tooltip="tr('Очистить данные Audio Sync')" @click="items=[];rematch();notify('Данные Audio Sync очищены')"><Trash2 :size="16"/></button></fieldset>
   <div class="form-informer">{{tr('Сопоставление по имени или однозначному номеру серии. Предварительные задержки нужно отметить вручную; при изменении скорости или непостоянном сдвиге задайте задержку самостоятельно только после проверки.')}}</div>
  </template>
  <div class="form-informer">{{tr(chapter?'Положительный сдвиг переносит главы позже, отрицательный — раньше. Исходные XML сохраняются; результат с суффиксом -new записывается в папку на один уровень выше папки исходного файла.':'Положительный сдвиг переносит реплики позже, отрицательный — раньше. ASS/SSA округляются до 10 мс, SRT — до 1 мс. Исходные файлы сохраняются; результат с суффиксом -new записывается в папку на один уровень выше папки исходного файла.')}}</div>
 </section>
 <div v-if="error" class="alert error" role="alert">{{error}}</div>
 <div v-if="!busy&&currentRows.some(r=>!valid(r))" class="form-informer form-informer-neutral form-informer-inline" role="status"><Info :size="17"/><span>{{tr('Укажите задержку для файлов, которые хотите обработать. Файлы без задержки остаются в очереди.')}}</span></div>
 <section class="panel queue subtitle-queue">
  <div class="section-head processing-queue-head"><div class="section-heading-stack"><h2>{{tr('Очередь обработки')}}</h2><span class="muted subtitle-queue-count">{{selected.length}} / {{currentRows.length}} · {{done}} {{tr('Готово')}}</span></div><span class="spacer"/>
   <label v-if="mode==='batch'" class="search"><Search :size="16"/><input v-model="search" :placeholder="tr('Поиск по файлам')" :aria-label="tr('Поиск по файлам')"/></label>
   <button class="secondary icon-button queue-clear" :disabled="busy||!currentRows.length" :aria-label="tr('Очистить')" :data-tooltip="tr('Очистить')" @click="clearQueue"><Trash2 :size="17"/></button>
   <button v-if="running" class="secondary queue-start queue-stop" @click="stopping=true;notify('Запрошена остановка','info')" :disabled="stopping"><Square :size="15"/> {{tr(stopping?'Остановка…':'Остановить')}}</button>
   <button class="queue-start queue-run" :class="running||(!busy&&selected.length)?'primary':'secondary'" :data-processing="running?'true':undefined" :disabled="busy||!selected.length" @click="run"><RefreshCw v-if="running" :size="17" class="spinning"/><ChevronRight v-else :size="18"/> {{tr(running?'Обработка…':'Запустить обработку')}}</button>
  </div>
  <div class="table-wrap subtitle-table-wrap"><table class="subtitle-table processing-queue-table"><thead><tr>
   <th class="check"><input type="checkbox" :checked="allChecked" :disabled="busy||!selectedVisible.length" :aria-label="tr('Выбрать все')" @change="toggleSelection"/></th>
   <th class="subtitle-source-col">{{tr('Источник / результат')}}</th><th v-if="mode==='batch'" class="subtitle-episode-col">{{tr('Серия')}}</th><th class="subtitle-delay-col">Delay (ms)</th><th class="subtitle-status-col">{{tr('Статус')}}</th><th class="action-col"><span class="sr-only">{{tr('Удалить из очереди')}}</span></th>
  </tr></thead><tbody>
   <tr v-for="r in filtered" :key="r.path">
    <td class="check"><input type="checkbox" v-model="r.selected" :disabled="busy||!valid(r)||r.state==='done'" :aria-label="tr('Выбрать '+fileName(r.path))"/></td>
    <td class="filename" :data-tooltip="r.path" :data-tooltip-sections="JSON.stringify(sourceTooltip(r))"><strong>{{fileName(r.path)}}</strong><small v-if="sourceAudio(r)">{{fileName(sourceAudio(r))}}</small><small v-else-if="!r.result">{{r.path}}</small><small v-if="r.result">{{fileName(r.result.output)}}</small></td>
    <td v-if="mode==='batch'" class="subtitle-episode-col">{{episode(r.path)}}</td>
    <td><input v-if="mode==='batch'" class="subtitle-delay-input" :class="{'subtitle-preliminary':r.quality==='preliminary'}" type="number" step="1" min="-3600000" max="3600000" :value="r.delay??''" placeholder="—" :disabled="busy" :data-tooltip="delayTooltip(r)" :aria-label="tr('Задержка')+' '+fileName(r.path)" @change="editDelay(r,($event.target as HTMLInputElement).value)"/><span v-else class="delay" :class="{negative:(r.delay??0)<0}" :data-tooltip="delayTooltip(r)">{{r.delay??'—'}}</span></td>
    <td class="queue-state"><span class="status processing-status" :class="statusClass(r)" :data-tooltip="r.error?tr(r.error):''">{{tr(status(r))}}</span><small v-if="r.error" class="subtitle-detail muted" :data-tooltip="tr(r.error)">{{tr(r.error)}}</small><small v-if="r.result" class="muted subtitle-detail">{{r.result.events}} {{tr(chapter?'глав':'строк')}} · {{r.result.clipped}} {{tr(chapter?'меток на нуле':'обрезано')}}<template v-if="!chapter"> · {{r.result.removed}} {{tr('удалено')}}</template></small></td>
    <td class="action-col"><button class="ghost remove-row" :disabled="busy" :aria-label="tr('Удалить из очереди')+' '+fileName(r.path)" :data-tooltip="tr('Удалить из очереди')" @click="remove(r)"><X :size="17"/></button></td>
   </tr></tbody></table>
   <div v-if="!filtered.length" class="empty"><FolderOpen :size="32"/><strong>{{tr(search?'Ничего не найдено':'Нет заданий для обработки')}}</strong></div>
  </div>
 </section>
 <div class="form-informer">{{tr(chapter?'Matroska XML: сдвигаются все ChapterTimeStart и ChapterTimeEnd, включая вложенные главы. Отрицательные метки ограничиваются нулём (несколько глав могут начинаться в 0). Названия, UID и структура сохраняются. Существующий файл -new не перезаписывается. Используйте UTF-8.':'ASS/SSA: сохраняются стили, эффекты и текст. Реплики, полностью ушедшие до начала, удаляются; пересекающие начало обрезаются до 0. Существующий файл -new не перезаписывается. UTF-16 необходимо предварительно сохранить как UTF-8.')}}</div>
</template>
<style scoped>
.subtitle-delay{border:0;padding:0;min-width:0;display:flex;align-items:end;gap:var(--space-column);margin:0;flex-wrap:wrap}
.subtitle-delay :deep(.signed-delay){flex:1;min-width:260px}
.subtitle-delay>button{height:var(--control-height);min-height:var(--control-height)}
.subtitle-queue{padding:0;overflow:hidden;width:100%;min-width:0}
.subtitle-table-wrap{overflow-x:auto;width:100%}
.subtitle-table{width:100%;min-width:560px;table-layout:fixed;border-collapse:collapse}
.subtitle-table th.subtitle-source-col{width:auto}
.subtitle-table th.subtitle-episode-col{width:104px}
.subtitle-table .subtitle-episode-col{padding-left:16px}
.subtitle-queue .subtitle-table th.action-col,.subtitle-queue .subtitle-table td.action-col{width:60px;padding:6px 14px}
.subtitle-table th.subtitle-delay-col{width:152px}
.subtitle-table th.subtitle-status-col{width:22%}
.subtitle-table td{vertical-align:middle}
.subtitle-table .filename,.subtitle-table .queue-state{min-width:0;overflow:hidden}
.subtitle-detail{display:block;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;line-height:1.5;margin-top:3px}
.subtitle-delay-input{width:100%;min-width:0}
.subtitle-table .subtitle-preliminary{color:var(--dub-c-e9ba83)}
.subtitle-queue-count{white-space:nowrap}
</style>
