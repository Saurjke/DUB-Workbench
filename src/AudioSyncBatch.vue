<script setup lang="ts">
import {notify,notifyCount,notifyFinished,prepareOperationSound} from './notifications';
import {t as tr} from './i18n';

import {computed,reactive,ref,onBeforeUnmount,onDeactivated,nextTick} from 'vue';
import {invoke} from '@tauri-apps/api/core';
import {listen,type UnlistenFn} from '@tauri-apps/api/event';
import {openRemembered} from './dialogPaths';
import {syncFolderKey,readSyncFolder,rememberSyncFolder} from './syncDialogPaths';
import {ArrowDown,ArrowUp,ChevronsUp,ChevronsDown,Eye,Copy,FolderPlus,Info,FileAudio,FolderOpen,ListChecks,LoaderCircle,RefreshCw,ChevronRight,Square,Trash2,X,Captions,Bookmark} from 'lucide-vue-next';
import {subtitleDelay,type SubtitleTransfer} from './subtitleMatching';
import AudioSyncResult from './AudioSyncResult.vue';
import {reportDelay,confirmedReport,type AnalysisMethod,type Report,type SyncSettings} from './audioSyncTypes';
import AppSelect from './AppSelect.vue';
import AudioSyncMethod from './AudioSyncMethod.vue';
import OperationHelp from './OperationHelp.vue';
import {changeWithMotion,cancelTabMotion} from './tabMotion';
import {fileName,proposeMatches,episodeIdentity} from './syncMatching';
type Side='reference'|'target';
type Stream={index:number;label:string};
type Entry={path:string;stream:string;streams:Stream[];loading:boolean;error:string};
type Job={id:string;reference:string;target:string;referenceStream:number;targetStream:number;targetStreamCount:number;selected:boolean;state:'waiting'|'running'|'done'|'error'|'cancelled';percent:number;stage:string;error:string;report:Report|null};
const props=defineProps<{settings:SyncSettings;ready:boolean}>();
const emit=defineEmits<{busy:[boolean];transfer:[number|(number|null)[]];subtitle:[SubtitleTransfer];chapter:[SubtitleTransfer]}>();
const sides=[{key:'reference' as const,label:'Оригиналы'},{key:'target' as const,label:'Сравниваемые дорожки'}];
const entries=reactive<Record<Side,Entry[]>>({reference:[],target:[]});
const sources=reactive({reference:'',target:''}),lastPaths=reactive({reference:readSyncFolder('batch','reference'),target:readSyncFolder('batch','target')});
const loading=reactive({reference:false,target:false});
const slots=reactive<Record<Side,(string|null)[]>>({reference:[],target:[]});
const selectedSlot=ref<{side:Side;index:number}|null>(null),manualLayout=ref(false);
const tab=ref<'matching'|'verify'>('matching'),jobs=ref<Job[]>([]),busy=ref(false),stopping=ref(false),error=ref(''),copied=ref(false);
let disposed=false,unlisten:UnlistenFn|undefined,copyTimer:ReturnType<typeof setTimeout>|undefined;
const detailJob=ref<Job|null>(null),detailDialog=ref<HTMLDialogElement|null>(null);
let returnFocus:HTMLElement|null=null;
async function showDetails(job:Job){
 if(!job.report||job.state!=='done')return;
 returnFocus=document.activeElement as HTMLElement;
 detailJob.value=job;
 await nextTick();
 if(detailDialog.value&&!detailDialog.value.open){detailDialog.value.showModal();detailDialog.value.scrollTop=0;}
}
function closeDetails(){detailDialog.value?.close();}
function backdropClick(event:MouseEvent){
 const rect=detailDialog.value?.getBoundingClientRect();
 if(rect&&(event.clientX<rect.left||event.clientX>rect.right||event.clientY<rect.top||event.clientY>rect.bottom))closeDetails();
}
function onDetailsClosed(){detailJob.value=null;if(returnFocus?.isConnected)returnFocus.focus();returnFocus=null;}
function pairTooltip(job:Job){return JSON.stringify([{heading:tr('Оригинал'),text:job.reference},{heading:tr('Сравниваемая дорожка'),text:job.target}]);}
function transferDetail(delay:number){if(busy.value)return;closeDetails();emit('transfer',delay);}
onDeactivated(()=>{closeDetails();detailJob.value=null;});
const anyLoading=computed(()=>loading.reference||loading.target);
const canAcceptDrop=computed(()=>!busy.value&&!anyLoading.value&&tab.value==='matching');
const entryMaps=computed(()=>({reference:new Map(entries.reference.map(e=>[e.path,e])),target:new Map(entries.target.map(e=>[e.path,e]))}));
function entryAt(side:Side,i:number){return entryMaps.value[side].get(slots[side][i]||'');}
const rowCount=computed(()=>Math.max(slots.reference.length,slots.target.length));
const selectedEntry=computed(()=>selectedSlot.value?entryAt(selectedSlot.value.side,selectedSlot.value.index):undefined);
const readyPairs=computed(()=>Array.from({length:rowCount.value},(_,i)=>{const a=entryAt('reference',i),b=entryAt('target',i);return a&&b&&a.path!==b.path&&valid(a)&&valid(b)?[{a,b}]:[];}).flat());
function conflict(i:number){const a=entryAt('reference',i),b=entryAt('target',i);if(!a||!b)return false;const x=episodeIdentity(a.path),y=episodeIdentity(b.path);return !!x&&!!y&&(x.episode!==y.episode||x.season!==null&&y.season!==null&&x.season!==y.season);}
const analysisMethod=ref<AnalysisMethod>('auto');
const doubtfulJobs=computed(()=>jobs.value.filter(j=>j.state==='done'&&!confirmedReport(j.report)));
const doubtfulCount=computed(()=>doubtfulJobs.value.length);
const allDoubtfulSelected=computed(()=>doubtfulCount.value>0&&doubtfulJobs.value.every(j=>j.selected));
function selectDoubtful(){if(busy.value||!doubtfulCount.value)return;if(allDoubtfulSelected.value){for(const j of doubtfulJobs.value)j.selected=false;}else{for(const j of jobs.value)j.selected=j.state==='done'&&!confirmedReport(j.report);}}
const selectedCount=computed(()=>jobs.value.filter(j=>j.selected).length);
const completed=computed(()=>jobs.value.filter(j=>j.state==='done').length);
const overall=computed(()=>jobs.value.length?Math.round(jobs.value.reduce((sum,j)=>sum+j.percent,0)/jobs.value.length):0);
function valid(e:Entry){return !e.loading&&!e.error&&e.streams.some(s=>String(s.index)===e.stream);}
function invalidate(){jobs.value=[];copied.value=false;}
function padSlots(){const n=rowCount.value;for(const {key} of sides)while(slots[key].length<n)slots[key].push(null);}
function compactSlots(){padSlots();for(let i=rowCount.value-1;i>=0;i--)if(!slots.reference[i]&&!slots.target[i]){slots.reference.splice(i,1);slots.target.splice(i,1);}}
function autoMatch(){
 const ordered=(side:Side)=>[...new Set([...slots[side].filter((p):p is string=>p!==null&&entryMaps.value[side].has(p)),...entries[side].map(e=>e.path)])];
 const originals=ordered('reference'),targets=ordered('target');
 if(!originals.length){slots.reference=[];slots.target=targets;}
 else{const pairs=proposeMatches(originals,targets),used=new Set(Object.values(pairs));slots.reference=originals;slots.target=originals.map(a=>pairs[a]??null).concat(targets.filter(b=>!used.has(b)));}
 padSlots();manualLayout.value=false;selectedSlot.value=null;invalidate();
}
function addToLayout(side:Side,added:Entry[],replace:boolean){
 if(replace)slots[side]=[];
 if(replace||!manualLayout.value){autoMatch();return;}
 padSlots();const other=side==='reference'?'target':'reference';
 const vacant=slots[other].filter((p,i):p is string=>p!==null&&!slots[side][i]);
 const pairs=proposeMatches(added.map(e=>e.path),vacant);
 for(const e of added){const paired=pairs[e.path],i=paired?slots[other].indexOf(paired):-1;if(i>=0)slots[side][i]=e.path;else{slots[side].push(e.path);slots[other].push(null);}}invalidate();
}
function selectSlot(side:Side,index:number){selectedSlot.value={side,index};}
function moveSelected(step:number,edge=false){
 const current=selectedSlot.value;if(!current||anyLoading.value||busy.value||!selectedEntry.value)return;
 const i=current.index,j=edge?(step<0?0:rowCount.value-1):i+step;if(j<0||j>=rowCount.value||j===i)return;
 padSlots();const list=slots[current.side];if(edge){const [value]=list.splice(i,1);list.splice(j,0,value??null);}else [list[i],list[j]]=[list[j]??null,list[i]??null];
 while(rowCount.value>0&&!slots.reference[rowCount.value-1]&&!slots.target[rowCount.value-1]){slots.reference.pop();slots.target.pop();}
 selectedSlot.value={side:current.side,index:j};manualLayout.value=true;invalidate();notify('Порядок дорожек изменён');
}
function removeSelected(){
 const current=selectedSlot.value,e=selectedEntry.value;if(!current||!e||busy.value||anyLoading.value)return;
 entries[current.side]=entries[current.side].filter(v=>v.path!==e.path);slots[current.side][current.index]=null;selectedSlot.value=null;manualLayout.value=true;compactSlots();invalidate();notify('Файл удалён из списка');
}
function selectTab(value:'matching'|'verify'){if(busy.value)return;if(tab.value===value){cancelTabMotion();return;}changeWithMotion(()=>{tab.value=value;if(value==='verify'&&!jobs.value.length)makeQueue();});}
async function load(side:Side,paths:string[],replace=false){
 if(!paths.length||busy.value||loading[side])return;
 loading[side]=true;error.value='';
 try{
  const found:string[]=[];
  for(const path of paths)found.push(...await invoke<string[]>('mux_list',{path,kind:'sync',filter:''}));
  if(disposed)return;
  if(!found.length)throw Error('Нет подходящих аудио- или видеофайлов.');
  if(replace)entries[side]=[];
  const added=[...new Set(found)].filter(path=>!entries[side].some(e=>e.path===path)).map(path=>reactive<Entry>({path,stream:'',streams:[],loading:true,error:''}));
  entries[side].push(...added);sources[side]=paths.join(' ; ');lastPaths[side]=rememberSyncFolder('batch',side,found[0]!);addToLayout(side,added,replace);
  for(const e of added){
   if(disposed)break;
   try{e.streams=await invoke<Stream[]>('audio_sync_streams',{path:e.path,settings:props.settings});e.stream=String(e.streams[0]?.index??'');if(!e.streams.length)e.error='Нет аудиодорожек';}
   catch(err){e.error=String(err);}finally{e.loading=false;}
  }
  if(!disposed)notify('Файлов загружено',added.some(e=>!!e.error)?'warning':'success',String(added.length));
 }catch(err){error.value=String(err);notify(error.value,'error');}finally{loading[side]=false;}
}
async function choose(side:Side){if(busy.value||loading[side])return;try{const paths=await openRemembered(syncFolderKey('batch',side),{directory:true,multiple:false});if(paths)await load(side,Array.isArray(paths)?paths:[paths],true);}catch(e){error.value=String(e);}}
function setSources(paths:string[],side:Side){if(!canAcceptDrop.value)return;void load(side,paths,true);}
function clearSide(side:Side){if(busy.value||anyLoading.value)return;entries[side]=[];sources[side]='';autoMatch();notify('Список очищен');}
function clearAll(){if(busy.value||anyLoading.value)return;clearSide('reference');clearSide('target');error.value='';}
function makeQueue(){
 if(busy.value||anyLoading.value||!readyPairs.value.length)return;
 jobs.value=readyPairs.value.map(({a,b})=>({id:a.path,reference:a.path,target:b.path,referenceStream:Number(a.stream),targetStream:Number(b.stream),targetStreamCount:b.streams.length,selected:true,state:'waiting',percent:0,stage:'',error:'',report:null}));notifyCount('Очередь проверки сформирована',jobs.value.length);
}
function toggleAll(){const value=selectedCount.value!==jobs.value.length;for(const j of jobs.value)j.selected=value;}
function status(j:Job){if(j.state==='waiting')return 'Ожидание';if(j.state==='running')return 'Анализ';if(j.state==='cancelled')return 'Отменено';if(j.state==='error')return 'Ошибка';if(j.report?.status==='drift'&&j.report.delay_ms!==null)return 'Изменение скорости';if(j.report?.status==='constant'&&j.report.delay_ms!==null)return 'Постоянный сдвиг';if(j.report?.status==='variable')return 'Непостоянный сдвиг';if(j.report?.provisional_delay_ms!=null)return 'Предварительный';return 'Не подтверждён';}
function signed(n:number){return (n>0?'+':n<0?'−':'')+Math.abs(n).toLocaleString('ru-RU');}
function delay(j:Job){const r=j.report;if(!r)return '—';if(r.delay_ms!==null)return signed(r.delay_ms)+' '+tr('мс');return r.provisional_delay_ms!=null?'≈ '+signed(r.provisional_delay_ms)+' '+tr('мс'):'—';}
function correlation(j:Job){return j.report?Math.round(Math.max(0,Math.min(1,j.report.score))*100)+'%':'—';}
async function run(){
 if(busy.value||!props.ready||!selectedCount.value)return;
 const queue=jobs.value.filter(j=>j.selected);const method=analysisMethod.value;prepareOperationSound(()=>busy.value&&!stopping.value&&!disposed);busy.value=true;stopping.value=false;error.value='';emit('busy',true);notify('Анализ запущен','info',String(queue.length));let current:Job|undefined;
 try{
  unlisten=await listen<{percent:number;stage:string}>('audio-sync-progress',e=>{if(current?.state==='running'){current.percent=Math.max(0,Math.min(100,e.payload.percent));current.stage=e.payload.stage;}});
  for(const j of queue){
   if(stopping.value||disposed)break;
   const previous=j.report;current=j;j.state='running';j.percent=0;j.stage='Подготовка';j.error='';
   try{
    const report=await invoke<Report>('audio_sync_analyze',{reference:j.reference,referenceStream:j.referenceStream,target:j.target,targetStream:j.targetStream,settings:props.settings,method});
    if(stopping.value){j.state=previous?'done':'cancelled';j.percent=previous?100:0;break;}
    j.report=report;j.percent=100;j.state='done';
   }catch(e){j.state=previous?'done':stopping.value?'cancelled':'error';j.percent=previous?100:j.percent;j.error=stopping.value?'':String(e);if(stopping.value)break;}
   finally{j.stage='';current=undefined;}
  }
 }catch(e){error.value=String(e);}finally{const stopped=stopping.value,completed=queue.filter(j=>j.state==='done').length,failed=!!error.value||queue.some(j=>j.state==='error'||!!j.error);unlisten?.();unlisten=undefined;busy.value=false;stopping.value=false;emit('busy',false);if(!disposed)notifyFinished(failed?'Анализ завершён с ошибкой':stopped?'Анализ остановлен':'Анализ завершён',failed?'error':stopped?'warning':'success',completed+' / '+queue.length);}
}
async function stop(){if(!busy.value||stopping.value)return;stopping.value=true;try{await invoke('cancel_tasks');if(busy.value)notify('Запрошена остановка','info');}catch(e){error.value=String(e);stopping.value=false;}}
const reliableJobs=computed(()=>jobs.value.filter(j=>j.state==='done'&&j.report?.status==='constant'&&j.report.delay_ms!==null));
function exportDelay(j:Job){
 const r=j.state==='done'?j.report:null;
 if(!r)return '—';
 if(r.delay_ms!==null)return String(r.delay_ms)+' '+tr('мс')+(r.status==='drift'?' '+tr('(после смены скорости)'):'');
 return r.status==='variable'?'—':r.provisional_delay_ms!=null?'≈ '+r.provisional_delay_ms+' '+tr('мс'):'—';
}
const commonDelay=computed(()=>{
 if(jobs.value.length<2||busy.value||reliableJobs.value.length!==jobs.value.length)return null;
 const ds=reliableJobs.value.map(j=>j.report!.delay_ms!);
 const spread=Math.max(...ds)-Math.min(...ds);
 return spread<=40?{mean:Math.round(ds.reduce((a,b)=>a+b,0)/ds.length),spread}:null;
});
function sendCorrection(kind:'subtitle'|'chapter'){if(!busy.value&&jobs.value.length){const data:SubtitleTransfer={mode:'batch',items:jobs.value.map(j=>subtitleDelay(j.target,j.reference,j.state==='done'?j.report:null))};if(kind==='chapter')emit('chapter',data);else emit('subtitle',data);}}
function correctionDetail(kind:'subtitle'|'chapter'){const j=detailJob.value;if(!busy.value&&j){closeDetails();const data:SubtitleTransfer={mode:'simple',items:[subtitleDelay(j.target,j.reference,j.report)]};if(kind==='chapter')emit('chapter',data);else emit('subtitle',data);}}
function transferBatch(){if(!busy.value&&jobs.value.length)emit('transfer',jobs.value.map(j=>j.state==='done'?reportDelay(j.report):null));}
async function copyResults(){try{await navigator.clipboard.writeText(jobs.value.map(j=>fileName(j.target)+'\t'+exportDelay(j)).join('\r\n'));copied.value=true;notify('Задержки скопированы');clearTimeout(copyTimer);copyTimer=setTimeout(()=>copied.value=false,2000);}catch(e){error.value=String(e);}}
onBeforeUnmount(()=>{disposed=true;clearTimeout(copyTimer);unlisten?.();});
defineExpose({canAcceptDrop,setSources,tab,anyLoading,selectTab});
</script>

<template>
 <div class="sync-tab-content batch-sync">
  <div v-if="error" class="panel batch-error" role="alert">{{tr(error)}}</div>
  <template v-if="tab==='matching'">
   <section class="panel source">
    <div class="batch-sources sync-source-columns">
     <div v-for="{key,label} in sides" :key="key" class="batch-source sync-source-field">
      <label :for="'batch-sync-'+key">{{tr(label)}} · {{tr(entries[key].length)}}</label>
      <div class="source-row"><input :id="'batch-sync-'+key" v-model="sources[key]" :placeholder="tr('Путь к папке')" :disabled="loading[key]" @keydown.enter.prevent="load(key,sources[key].split(' ; ').map(p=>p.trim()).filter(Boolean),true)"/><button class="secondary icon-button" :data-tooltip="tr('Выбрать папку')" :aria-label="tr('Папка — '+label)" :disabled="loading[key]" @click="choose(key)"><FolderOpen :size="17"/></button><button class="secondary icon-button" :data-tooltip="tr('Загрузить по пути')" :aria-label="tr('Загрузить — '+label)" :disabled="loading[key]||!sources[key].trim()" @click="load(key,sources[key].split(' ; ').map(p=>p.trim()).filter(Boolean),true)"><RefreshCw :size="17" :class="{spinning:loading[key]}"/></button><button class="secondary icon-button" :data-tooltip="tr('Очистить список')" :aria-label="tr('Очистить — '+label)" :disabled="anyLoading||!entries[key].length&&!sources[key]" @click="clearSide(key)"><X :size="18"/></button></div>
     </div>
    </div>
    <div class="batch-actions sync-main-actions sync-toolbar"><div class="form-informer form-informer-inline">{{tr("Перетащите папку в левую или правую зону.")}}</div><button class="secondary" :disabled="anyLoading||(!entries.reference.length&&!entries.target.length&&!sources.reference&&!sources.target)" @click="clearAll"><Trash2 :size="17"/> {{tr("Очистить всё")}}</button></div>
   </section>
   <section class="panel mux-table mux-match batch-match">
    <div class="section-head sync-toolbar"><div class="section-heading-stack"><h2>{{tr("Сопоставление файлов")}}</h2><span class="muted">{{tr(readyPairs.length)}} / {{tr(Math.max(entries.reference.length,entries.target.length))}}</span></div><span class="spacer"/>
     <button class="secondary" :disabled="anyLoading||!readyPairs.length" @click="selectTab('verify')"><ListChecks :size="16"/> {{tr("К проверке")}}</button>
     <button class="secondary icon-button" :data-tooltip="tr('Автосопоставление')" :aria-label="tr('Автосопоставление')" :disabled="anyLoading||!entries.reference.length||!entries.target.length" @click="autoMatch();notify('Сопоставление обновлено')"><RefreshCw :size="17"/></button>
     <button class="secondary icon-button" :data-tooltip="tr('В начало списка')" :aria-label="tr('В начало списка')" :disabled="anyLoading||!selectedEntry||!selectedSlot||selectedSlot.index<=0" @click="moveSelected(-1,true)"><ChevronsUp :size="18"/></button>
     <button class="secondary icon-button" :data-tooltip="tr('Выше')" :aria-label="tr('Файл выше')" :disabled="anyLoading||!selectedEntry||!selectedSlot||selectedSlot.index<=0" @click="moveSelected(-1)"><ArrowUp :size="17"/></button>
     <button class="secondary icon-button" :data-tooltip="tr('Ниже')" :aria-label="tr('Файл ниже')" :disabled="anyLoading||!selectedEntry||!selectedSlot||selectedSlot.index>=rowCount-1" @click="moveSelected(1)"><ArrowDown :size="17"/></button>
     <button class="secondary icon-button" :data-tooltip="tr('В конец списка')" :aria-label="tr('В конец списка')" :disabled="anyLoading||!selectedEntry||!selectedSlot||selectedSlot.index>=rowCount-1" @click="moveSelected(1,true)"><ChevronsDown :size="18"/></button>
     <button class="secondary icon-button" :data-tooltip="tr('Удалить файл')" :aria-label="tr('Удалить файл')" :disabled="anyLoading||!selectedEntry" @click="removeSelected"><Trash2 :size="17"/></button>
    </div>
    <div class="mux-match-scroll">
     <div class="mux-match-head"><div>{{tr("Оригиналы ·")}} {{tr(entries.reference.length)}}</div><div>{{tr("Сравниваемые дорожки ·")}} {{tr(entries.target.length)}}</div></div>
     <div v-for="i in rowCount" :key="i" class="mux-match-row batch-match-row">
      <div v-for="{key,label} in sides" :key="key" class="mux-match-cell batch-match-cell" :class="{chosen: selectedSlot?.side===key&&selectedSlot.index===i-1, 'batch-unmatched': !entryAt(key,i-1)}" :tabindex="entryAt(key,i-1)?0:-1" :aria-label="tr(label+' '+i+': '+(entryAt(key,i-1)?fileName(entryAt(key,i-1)!.path):'Нет файла'))" @click="selectSlot(key,i-1)" @focus="selectSlot(key,i-1)" @keydown.ctrl.up.prevent="moveSelected(-1)" @keydown.ctrl.down.prevent="moveSelected(1)">
       <span class="mux-match-num">{{tr(i)}}</span>
       <div v-if="entryAt(key,i-1)" class="batch-file-name">
        <span :data-tooltip="entryAt(key,i-1)!.path">{{fileName(entryAt(key,i-1)!.path)}}</span>
        <small v-if="entryAt(key,i-1)!.loading" class="muted batch-inline"><LoaderCircle class="spinning" :size="13"/> {{tr("Чтение дорожек…")}}</small>
        <small v-else-if="entryAt(key,i-1)!.error" class="batch-warn" :title="tr(entryAt(key,i-1)!.error)">{{tr("Ошибка чтения аудио")}}</small>
        <small v-else-if="entryAt(key,i-1)!.streams.length>1" class="muted">{{tr(entryAt(key,i-1)!.streams.find(s=>String(s.index)===entryAt(key,i-1)!.stream)?.label)}}</small>
        <small v-if="key==='target'&&conflict(i-1)" class="batch-warn">{{tr("Номер серии отличается")}}</small>
       </div>
       <span v-else class="muted">—</span>
      </div>
     </div>
     <div v-if="!rowCount" class="empty"><FileAudio :size="28"/><strong>{{tr("Добавьте оригиналы и сравниваемые дорожки")}}</strong></div>
    </div>
    <div v-if="selectedEntry&&selectedEntry.streams.length>1" class="batch-stream-selection"><AppSelect v-model="selectedEntry.stream" :label="tr('Аудиодорожка — '+fileName(selectedEntry.path))" :options="selectedEntry.streams.map(s=>({value:String(s.index),label:s.label}))" @update:model-value="invalidate"/></div>
    <div class="queue-footer"><div class="form-informer">{{tr("Выберите файл слева или справа, затем используйте стрелки. Строки с пустой стороной не проверяются.")}}</div></div>
   </section>
  </template>
  <section v-else class="panel mux-table queue batch-queue">
   <div class="section-head batch-queue-head"><div class="section-heading-stack batch-queue-summary"><h2>{{tr("Очередь проверки")}}</h2><div class="section-heading-meta"><span class="muted">{{tr(selectedCount)}} / {{tr(jobs.length)}}</span><span class="batch-total-progress muted" :aria-label="tr('Общий прогресс проверки')">{{tr(completed)}} / {{tr(jobs.length)}} · {{tr(overall)}}%</span></div></div><AudioSyncMethod v-model="analysisMethod" :disabled="busy"/></div>
   <div class="batch-method-row sync-toolbar"><button class="secondary" :disabled="busy||!doubtfulCount" :aria-pressed="allDoubtfulSelected" @click="selectDoubtful"><ListChecks :size="16"/> {{tr(allDoubtfulSelected?'Снять сомнительные':'Выбрать сомнительные')}} ({{doubtfulCount}})</button><div class="batch-queue-actions sync-toolbar"><button class="secondary icon-button" :aria-label="tr('Сформировать очередь')" :data-tooltip="tr('Сформировать очередь')" :disabled="busy||!readyPairs.length" @click="makeQueue"><RefreshCw :size="16"/></button><button class="secondary icon-button" :aria-label="tr('Очистить')" :data-tooltip="tr('Очистить')" :disabled="busy||!jobs.length" @click="invalidate();notify('Очередь очищена')"><Trash2 :size="16"/></button><button class="secondary icon-button" :aria-label="tr('Копировать Delay')" :disabled="busy||!jobs.length" :data-tooltip="tr(copied?'Скопировано':'Копировать Delay')" @click="copyResults"><Copy :size="16"/></button><button class="secondary icon-button" :aria-label="tr('Передать в список задержек')" :disabled="busy||!jobs.length" :data-tooltip="tr('Передать в список задержек')" @click="transferBatch"><FolderPlus :size="17"/></button><button class="secondary icon-button" :disabled="busy||!jobs.length" :aria-label="tr('Передать в Subtitle Sync')" :data-tooltip="tr('Передать в Subtitle Sync')" @click="sendCorrection('subtitle')"><Captions :size="17"/></button><button class="secondary icon-button" :disabled="busy||!jobs.length" :aria-label="tr('Передать в Chapter Sync')" :data-tooltip="tr('Передать в Chapter Sync')" @click="sendCorrection('chapter')"><Bookmark :size="17"/></button><button v-if="busy" class="secondary queue-stop" :disabled="stopping" @click="stop"><Square :size="16"/> {{tr(stopping?'Остановка…':'Остановить')}}</button><button class="queue-run" :class="[busy||(ready&&selectedCount)?'primary':'secondary',{'batch-running':busy}]" :data-processing="busy?'true':undefined" :disabled="busy||!ready||!selectedCount" @click="run"><LoaderCircle v-if="busy" class="spinning" :size="17"/><ChevronRight v-else :size="17"/> {{tr(busy?'Анализ…':'Анализ выбранных')}}</button></div></div>
   <div v-if="readyPairs.length<entries.reference.length" class="batch-warning">{{tr("В очередь попадают только готовые сопоставленные пары. Остальные файлы требуют проверки на вкладке «Сопоставление».")}}</div>
   <div class="table-wrap batch-table"><table><thead><tr><th class="check"><input type="checkbox" :aria-label="tr('Выбрать все пары')" :checked="!!jobs.length&&selectedCount===jobs.length" :disabled="busy||!jobs.length" @change="toggleAll"/></th><th>{{tr("Оригинал / сравниваемая")}}</th><th>{{tr("Статус")}}</th><th>{{tr("Прогресс")}}</th><th>Delay</th><th>{{tr("Корреляция")}}</th><th></th><th :aria-label="tr('Результат')"></th></tr></thead><tbody><tr v-for="j in jobs" :key="j.id"><td class="check"><input type="checkbox" v-model="j.selected" :disabled="busy" :aria-label="tr('Проверить '+fileName(j.reference))"/></td><td class="filename batch-files" :data-tooltip="j.reference" :data-tooltip-sections="pairTooltip(j)"><strong>{{fileName(j.reference)}}</strong><small>{{fileName(j.target)}}</small></td><td><span :class="j.state==='error'||j.state==='done'&&j.report?.status!=='constant'?'batch-warn':j.state==='done'?'batch-ok':'muted'" :title="tr(j.error||j.stage)">{{tr(status(j))}}</span><small v-if="j.report?.method" class="muted batch-sub" :data-tooltip="tr(j.report.spectral_error|| (j.report.spectral_attempted&&j.report.method==='standard'?'Спектральная проверка не подтвердила задержку':j.report.method==='spectral'?'Спектральный анализ':'Стандартный анализ'))">{{tr(j.report.method==='spectral'?'Спектральный':j.report.spectral_attempted?'Стандартный + проверка':'Стандартный')}}</small><small v-if="j.report?.cached" class="muted batch-sub sync-cached-row" :data-tooltip="tr('Файлы проверены; использован сохранённый результат.')">{{tr("Из кэша")}}</small><small v-if="j.report?.status==='drift'&&j.report.tempo" class="muted batch-sub">{{tr(j.report.fps||'atempo '+j.report.tempo.toFixed(7))}}</small><small v-if="j.error" class="batch-warn batch-sub" :title="tr(j.error)">{{tr(j.error)}}</small></td><td><div class="batch-progress"><progress :value="j.percent" max="100"/><span>{{tr(j.percent)}}%</span></div><small v-if="j.stage" class="muted batch-sub" :title="tr(j.stage)">{{tr(j.stage)}}</small></td><td :class="j.report?.status==='constant'&&j.report.delay_ms!==null?'batch-ok':'batch-warn'">{{tr(delay(j))}}<small v-if="j.report?.status==='constant'&&j.report.precision_ms!=null" class="muted batch-sub">≈ {{tr(j.report.precision_ms)}} {{tr("мс точность")}}</small><small v-if="j.report?.status==='drift'&&j.report.delay_ms!==null" class="muted batch-sub">{{tr("После смены скорости")}}</small></td><td>{{tr(correlation(j))}}</td><td><button class="ghost icon-button" :disabled="busy" :aria-label="tr('Убрать из очереди '+fileName(j.reference))" @click="jobs=jobs.filter(x=>x.id!==j.id)"><X :size="16"/></button></td><td><button class="ghost icon-button batch-detail-button" :disabled="j.state!=='done'||!j.report" :aria-label="tr('Посмотреть результат — '+fileName(j.reference))" :data-tooltip="tr('Результат анализа')" @click="showDetails(j)"><Eye :size="18"/></button></td></tr></tbody></table><div v-if="!jobs.length" class="empty"><ListChecks :size="28"/><strong>{{tr("Нет заданий для проверки")}}</strong></div></div>

  <div v-if="commonDelay" class="batch-recommendation"><Info :size="18"/><div><strong>{{tr("Рекомендуемая общая задержка")}}: {{commonDelay.mean>0?'+':''}}{{commonDelay.mean}} {{tr("мс")}}</strong><small>{{tr("Среднее всех подтверждённых постоянных задержек; разброс не более 40 мс. Применяйте после проверки.")}} {{tr("Разброс")}}: {{commonDelay.spread}} {{tr("мс")}}</small></div></div>
</section>
  <dialog ref="detailDialog" class="batch-detail-dialog" :aria-label="tr('Результат анализа')" @close="onDetailsClosed" @click.self="backdropClick">
   <div v-if="detailJob?.report" class="batch-detail-content">
    <div class="batch-detail-header"><div :data-tooltip="detailJob.reference" :data-tooltip-sections="pairTooltip(detailJob)"><strong>{{fileName(detailJob.reference)}}</strong><small>{{fileName(detailJob.target)}}</small></div><button class="secondary icon-button" :aria-label="tr('Закрыть результат анализа')" :data-tooltip="tr('Закрыть')" @click="closeDetails" autofocus><X :size="19"/></button></div>
    <AudioSyncResult :report="detailJob.report" :settings="settings" :target-path="detailJob.target" :target-stream="detailJob.targetStream" :target-stream-count="detailJob.targetStreamCount" :transfer-disabled="busy" in-dialog @transfer="transferDetail" @subtitle="correctionDetail('subtitle')" @chapter="correctionDetail('chapter')"/>
   </div>
  </dialog>
  <OperationHelp :description="tr('Проверка нескольких пар без изменения исходных файлов.')" :steps="['Добавьте оригиналы и сравниваемые дорожки. Совпадающие имена и однозначные номера серий сопоставляются автоматически.','Проверьте соответствие каждой пары; неоднозначные пары сопоставьте стрелками вручную.','Перейдите на вкладку «Проверка», отметьте задания и запустите анализ.','В список задержек передаются все строки, включая предварительные значения и прочерки. Предварительные, непостоянные результаты и изменение скорости требуют отдельной проверки перед применением.']"/>
 </div>
</template>
<style scoped>


.batch-inline{display:flex;align-items:center;gap:7px;min-width:0}.batch-actions>.form-informer{flex:1;min-width:0}.batch-match .queue-footer>.form-informer{width:100%}
.batch-match .mux-match-head,.batch-match .mux-match-row{gap:16px}.batch-match .mux-match-scroll{padding:0 15px 15px}
.batch-match-cell{min-height:48px}.batch-match-cell.chosen{background:color-mix(in srgb,var(--accent) 15%,var(--dub-c-101315));border-color:color-mix(in srgb,var(--accent) 30%,var(--border))}
.batch-match-cell:focus-visible{outline:1px solid var(--accent);outline-offset:-1px}
.batch-file-name{min-width:0;flex:1;display:grid;gap:3px}.batch-file-name>span,.batch-file-name>small{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;min-width:0}
.batch-match-cell .batch-file-name .muted{color:var(--muted)}.batch-match-cell .batch-file-name .batch-warn{color:var(--dub-c-e9bc75)}.batch-unmatched{color:var(--muted);cursor:default}
.batch-match .queue-footer{flex-wrap:wrap}.batch-stream-selection{padding:0 15px 15px;max-width:620px}
.batch-warn,.batch-error{color:var(--dub-c-e9bc75)}.batch-ok{color:var(--accent)}.batch-error,.batch-warning{padding:12px 16px;overflow-wrap:anywhere}.batch-warning{font-size:12px;color:var(--dub-c-e9bc75);border-bottom:1px solid var(--border)}
.batch-method-row{display:flex;align-items:center;gap:var(--space-section);padding:var(--space-panel);flex-wrap:wrap;border-bottom:1px solid var(--border)}.batch-queue-head>:deep(.sync-method-inline){margin-left:auto}.batch-sub{margin-inline:auto}.batch-table{overflow-x:auto}.batch-table table{width:100%;min-width:820px;table-layout:fixed}.batch-table th:nth-child(1),.batch-table th:nth-child(7),.batch-table th:nth-child(8){width:44px}.batch-table th:nth-child(2){width:auto}.batch-table th:nth-child(3){width:17%}.batch-table th:nth-child(4){width:16%}.batch-table th:nth-child(5){width:12%}.batch-table th:nth-child(6){width:11%}.batch-table :is(th,td):is(:nth-child(1),:nth-child(7),:nth-child(8)){padding-inline:3px}.batch-table td .icon-button{width:34px;height:34px;padding:0;vertical-align:middle}.batch-table td{min-width:0;overflow-wrap:anywhere}.batch-table th:not(:nth-child(2)),.batch-table td:not(:nth-child(2)){text-align:center}.batch-files{min-width:0;max-width:none}.batch-files strong,.batch-files small{display:block;max-width:100%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.batch-progress{display:flex;align-items:center;gap:6px;min-width:0}.batch-progress span{flex:none;white-space:nowrap}.batch-progress progress{width:0;flex:1;height:8px;min-width:0}.batch-sub{display:block;max-width:150px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;margin-top:3px;font-size:11px}.batch-running:disabled{opacity:1}.batch-queue-head{justify-content:space-between;align-items:center;gap:var(--space-column);padding:var(--space-panel) var(--space-panel) 0}.batch-queue-actions{display:flex;align-items:center;gap:9px;flex-wrap:wrap}.batch-queue-summary h2{line-height:1.3}.batch-queue-summary .muted{line-height:1.3;white-space:nowrap;font-variant-numeric:tabular-nums}.batch-total-progress{border-left:1px solid var(--border);padding-left:var(--space-label)}.batch-queue-actions{margin-left:auto;justify-content:flex-end}.batch-queue .table-wrap{border-bottom:0;border-radius:0 0 8px 8px}

.batch-detail-button{color:var(--dub-c-76b9f3)}
.batch-detail-dialog{box-sizing:border-box;width:min(1240px,calc(100vw - 64px));max-width:calc(100vw - 64px);max-height:calc(100vh - 64px);padding:0;border:1px solid var(--border);border-radius:11px;background:var(--panel);color:inherit;overflow:auto;overscroll-behavior:contain;scrollbar-gutter:stable;box-shadow:0 18px 80px #0006}
.batch-detail-dialog::backdrop{background:#0009}
.batch-detail-content{padding:32px;display:grid;gap:16px;min-width:0}
.batch-detail-header{display:flex;align-items:center;justify-content:space-between;gap:16px;position:sticky;top:0;padding:12px 0;background:var(--panel);z-index:5}
.batch-detail-header>div{display:grid;gap:5px;min-width:0}.batch-detail-header strong,.batch-detail-header small{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.batch-detail-header small{color:var(--muted)}
.batch-detail-header button{flex-shrink:0;width:42px;height:42px}
@media(max-width:950px){.batch-detail-dialog :deep(.sync-command-head){flex-wrap:wrap}.batch-detail-dialog :deep(.sync-command-actions){flex-wrap:wrap}}
</style>
