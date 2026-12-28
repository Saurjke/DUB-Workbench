<script setup lang="ts">
import HomePane from './HomePane.vue';
import HistoryPane from './HistoryPane.vue';
import {cancelTabMotion,changeWithMotion,isCurrentNavigation,motionMode,type MotionMode} from './tabMotion';
import ScriptButton from './ScriptButton.vue';
import {themes,initialTheme,setTheme,initialAppearance,setAppearance,type Appearance} from './themes';
import {Check,Layers,ExternalLink,Palette,Music,Github,ArrowUpRight,Sun,Moon} from 'lucide-vue-next';

import AppSelect from './AppSelect.vue';
import PreferenceSwitch from './PreferenceSwitch.vue';
import OperationHelp from './OperationHelp.vue';
import {Wrench, ArrowLeftRight, Gauge, Tags, Pencil, ListMusic, Film} from 'lucide-vue-next';
import {getCurrentWindow} from '@tauri-apps/api/window';
import {ref,shallowRef,computed,onMounted,onBeforeUnmount,nextTick,watch} from 'vue';
import {invoke} from '@tauri-apps/api/core';
import {listen,type UnlistenFn} from '@tauri-apps/api/event';
import {open} from '@tauri-apps/plugin-dialog';
import {AudioLines,FolderOpen,RefreshCw,Play,Square,Settings as Gear,Files,Terminal,ChevronRight,CheckCircle2,AlertCircle,Clock,Search,Activity,FolderInput,X,Trash2,Upload} from 'lucide-vue-next';
import type AudioSyncPane from './AudioSyncPane.vue';
const syncComponent=shallowRef<typeof AudioSyncPane|null>(null);
const syncPane=ref<InstanceType<typeof AudioSyncPane>|null>(null);
import type MuxPane from './MuxPane.vue';
import type ToolsPane from './ToolsPane.vue';
const muxComponent=shallowRef<typeof MuxPane|null>(null),toolsComponent=shallowRef<typeof ToolsPane|null>(null);
const motionPreference=ref(motionMode());
function setMotion(value:string){motionPreference.value=value as MotionMode;localStorage.setItem('dub-tab-motion',value);}
type Engine='eac3to'|'ffmpeg'|'qaac'|'copy';
type Task={input:string;output:string;folder:string;name:string;delay:number;engine:Engine;warning:string|null};
type Settings={tools:{eac3to:string;ffmpeg:string;qaac:string;mkvmerge:string;mkvpropedit:string};qaac_quality:number;keep_dialnorm:boolean;qaac_encoder_quality:number;mp3_quality:number;vorbis_quality:number;eac3to_normalize:boolean;ffmpeg_bitrate:number;ffmpeg_aac_quality:number};
type Job={input:string;status:string;message:string;done:number;total:number};
type Log={message:string;error:boolean};
const settings=ref<Settings>({tools:{eac3to:'C:\\Media Tools\\eac3to\\eac3to.exe',ffmpeg:'C:\\Media Tools\\ffmpeg\\bin\\ffmpeg.exe',qaac:'C:\\Media Tools\\Qaac\\qaac64.exe',mkvmerge:'C:\\Media Tools\\mkvtoolnix\\mkvmerge.exe',mkvpropedit:'C:\\Media Tools\\mkvtoolnix\\mkvpropedit.exe'},qaac_quality:91,keep_dialnorm:true,qaac_encoder_quality:2,mp3_quality:0,vorbis_quality:8,eac3to_normalize:false,ffmpeg_bitrate:256,ffmpeg_aac_quality:2});
const expertMode=ref(localStorage.getItem('dub-expert-mode')==='true');
watch(expertMode,v=>localStorage.setItem('dub-expert-mode',String(v)));
const toolNames=['eac3to','ffmpeg','qaac','mkvmerge','mkvpropedit'] as const;
const availability=ref<boolean[]>([false,false,false,false,false]);
const checkingTools=ref(false),savingSettings=ref(false);
const settingsTab=ref('general'),settingsTabs=[{id:'general',label:'Общее',icon:Gear},{id:'audio',label:'Аудио',icon:Music},{id:'appearance',label:'Внешний вид',icon:Palette}];
const versionPaths=ref<string[]>([]),toolVersions=ref<(string|null)[]>([]),versionLoading=ref(false);
let versionRevision=0;
async function refreshVersions(snapshot:Settings){
 const revision=++versionRevision;versionLoading.value=true;
 versionPaths.value=toolNames.map(name=>snapshot.tools[name]);toolVersions.value=[];
 try{const result=await invoke<(string|null)[]>('tool_versions',{settings:snapshot});if(revision===versionRevision)toolVersions.value=result;}
 catch{if(revision===versionRevision)toolVersions.value=[];}
 finally{if(revision===versionRevision)versionLoading.value=false;}
}
function versionLabel(tool:typeof toolNames[number],i:number){
 if(toolStatus.value[i]!=='found')return 'Версия —';
 if(versionPaths.value[i]!==settings.value.tools[tool])return 'Версия не проверена';
 if(versionLoading.value)return 'Определяем версию…';
 return toolVersions.value[i]?'Версия '+toolVersions.value[i]:'Версию определить не удалось';
}
async function openGithub(){try{await invoke('open_project_repository');}catch(e){showError(e);}}
async function openUpdate(tool:typeof toolNames[number]){try{await invoke('open_tool_update',{tool});}catch(e){showError(e);}}
const checkedPaths=ref<string[]>([]);
const checkResult=ref<{kind:'success'|'warning'|'error';message:string}|null>(null);
const toolStatus=computed(()=>toolNames.map((name,i)=>checkedPaths.value[i]!==settings.value.tools[name]?'unchecked':availability.value[i]?'found':'missing'));
watch(()=>toolNames.map(name=>settings.value.tools[name]),()=>{checkResult.value=null;},{flush:'sync'});
const appearance=ref<Appearance>(initialAppearance());const theme=ref(initialTheme());
async function syncWindowAppearance(){try{await getCurrentWindow().setTheme(appearance.value);}catch{/* Browser preview or unsupported window manager: CSS theme remains active. */}}
function changeAppearance(value:Appearance){appearance.value=setAppearance(value);theme.value=initialTheme();void syncWindowAppearance();}
const muxPane=ref<InstanceType<typeof MuxPane>|null>(null);
const page=ref('home'), root=ref(''), scannedRoot=ref(''), tasks=shallowRef<Task[]>([]), warnings=shallowRef<string[]>([]);
const selection=ref<string[]>([]), logs=ref<Log[]>([]), jobs=ref<Record<string,Job>>({}), search=ref('');
const running=ref(false), scanning=ref(false), ready=ref(false), stopping=ref(false), error=ref(''), notice=ref('');
let noticeTimer:ReturnType<typeof setTimeout>|undefined,checkTimer:ReturnType<typeof setTimeout>|undefined;
watch(notice,()=>{clearTimeout(noticeTimer);if(notice.value)noticeTimer=setTimeout(()=>notice.value='',5000);});
watch(checkResult,()=>{clearTimeout(checkTimer);if(checkResult.value)checkTimer=setTimeout(()=>checkResult.value=null,5000);});
const done=ref(0), total=ref(0), logPanel=ref<HTMLElement|null>(null);
const childBusy=ref(false),batchError=ref('');
const navigation=[
 {id:'delayExtra',label:'Другие операции',icon:Wrench},
 {id:'fps',label:'FPS аудио',icon:Gauge},
 {id:'metadata',label:'Метаданные',icon:Tags},
 {id:'rename',label:'Переименование',icon:Pencil},
 {id:'tracks',label:'Звуковые дорожки',icon:ListMusic},
 {id:'convert',label:'Кодирование аудио',icon:ArrowLeftRight},
 {id:'encode',label:'Кодирование видео',icon:Film}
];
const folderDelayList=ref('');
const operationByPage=ref<Record<string,string>>({delay:'delay',delayExtra:'edit',fps:'fps',metadata:'tags',rename:'rename',tracks:'tracks',convert:'convert',encode:'encode'});
const activeKind=computed(()=>operationByPage.value[page.value]==='delay'?undefined:operationByPage.value[page.value]);
const batchActive=computed(()=>page.value==='delay'&&!activeKind.value);
const toolPane=ref<InstanceType<typeof ToolsPane>|null>(null);
const dragging=ref(false),dropError=ref('');
async function goPage(id:string){
 const rev=cancelTabMotion();
 if(id===page.value)return;
 try{
  if(id==='sync'&&!syncComponent.value)syncComponent.value=(await import('./AudioSyncPane.vue')).default;
  if(id==='mux'&&!muxComponent.value)muxComponent.value=(await import('./MuxPane.vue')).default;
  if(operationByPage.value[id]&&operationByPage.value[id]!=='delay'&&!toolsComponent.value)toolsComponent.value=(await import('./ToolsPane.vue')).default;
  if(isCurrentNavigation(rev)&&!running.value&&!childBusy.value)changeWithMotion(()=>page.value=id);
 }catch(e){if(isCurrentNavigation(rev))dropError.value=String(e);}
}
async function setOperation(kind:string){
 const rev=cancelTabMotion(),id=page.value;
 if(operationByPage.value[id]===kind)return;
 try{
  if(kind!=='delay'&&!toolsComponent.value)toolsComponent.value=(await import('./ToolsPane.vue')).default;
  if(isCurrentNavigation(rev)&&page.value===id&&!running.value&&!childBusy.value)changeWithMotion(()=>operationByPage.value[id]=kind);
 }catch(e){if(isCurrentNavigation(rev))dropError.value=String(e);}
}
async function transferDelay(delay:number){
 if(!Number.isSafeInteger(delay)||running.value||childBusy.value)return;
 const rev=cancelTabMotion();
 try{
  if(!toolsComponent.value)toolsComponent.value=(await import('./ToolsPane.vue')).default;
  if(isCurrentNavigation(rev)&&page.value==='sync'&&!running.value&&!childBusy.value){
   const entry=(delay>0?'+':'')+String(delay),previous=folderDelayList.value.trimEnd();
   folderDelayList.value=previous?previous+'\n'+entry:entry;
   changeWithMotion(()=>{operationByPage.value.delay='folders';page.value='delay';});
  }
 }catch(e){if(isCurrentNavigation(rev))dropError.value=String(e);}
}
function selectSettingsTab(id:string){if(settingsTab.value!==id)changeWithMotion(()=>settingsTab.value=id);else cancelTabMotion();}

const canDrop=computed(()=>ready.value&&!running.value&&!childBusy.value&&(batchActive.value||(page.value==='mux'&&muxPane.value?.canAcceptDrop)||(page.value==='sync'&&syncPane.value?.canAcceptDrop)||(!!activeKind.value&&!!toolPane.value)));
const mainView=ref<HTMLElement|null>(null);
watch(page,()=>{dragging.value=false;dropError.value='';error.value='';if(page.value==='settings')settingsTab.value='general';nextTick(()=>mainView.value?.scrollTo({top:0}));});
// Versions are only displayed in Settings. Defer spawning external tools until then.
watch([page,settingsTab],()=>{if(page.value==='settings'&&settingsTab.value==='general'&&!versionLoading.value&&ready.value&&toolNames.some((name,i)=>versionPaths.value[i]!==settings.value.tools[name]))void refreshVersions({...settings.value,tools:{...settings.value.tools}});});

const pageTitle=computed(()=>page.value==='mux'?'MKV Merge':page.value==='sync'?'Audio Sync':page.value==='history'?'История обновлений':page.value==='home'?'Главная':page.value==='delay'?'Пакетная задержка':page.value==='settings'?'Настройки':navigation.find(p=>p.id===page.value)?.label);
const unlisten:UnlistenFn[]=[];
const visible=computed(()=>tasks.value.filter(t=>(t.name+' '+t.folder+' '+t.engine).toLowerCase().includes(search.value.toLowerCase())));
const selectable=computed(()=>visible.value.filter(t=>!t.warning && jobs.value[t.input]?.status!=='done'));
const allChecked=computed(()=>selectable.value.length>0&&selectable.value.every(t=>selection.value.includes(t.input)));
const selectedCount=computed(()=>selection.value.length);
const failures=computed(()=>Object.values(jobs.value).filter(j=>j.status==='failed').length);
const complete=computed(()=>Object.values(jobs.value).filter(j=>j.status==='done').length);
const folders=computed(()=>new Set(tasks.value.map(t=>t.folder)).size);
const progress=computed(()=>total.value?Math.round(done.value/total.value*100):0);
const engineLabel:Record<Engine,string>={eac3to:'eac3to',ffmpeg:'FFmpeg',qaac:'FFmpeg → QAAC',copy:'Копирование'};
const statusLabel:Record<string,string>={running:'Обработка',done:'Готово',failed:'Ошибка',cancelled:'Отменено'};
function showError(e:unknown){error.value=String(e);}
async function refreshTools(feedback=false){
 if(checkingTools.value)return;
 checkingTools.value=true;checkResult.value=null;
 const snapshot={...settings.value,tools:{...settings.value.tools}};
 const paths=toolNames.map(name=>snapshot.tools[name]);
 const started=Date.now();
 try{
  const result=await invoke<boolean[]>('check_tools',{settings:snapshot});
  if(result.length!==toolNames.length || !result.every(v=>typeof v==='boolean'))throw new Error('Некорректный результат проверки.');
  checkedPaths.value=paths;availability.value=result;
  if(page.value==='settings')void refreshVersions(snapshot);
  if(feedback){
   const missing=toolNames.filter((_,i)=>!result[i]);
   checkResult.value=missing.length?{kind:'warning',message:`Найдено ${result.filter(Boolean).length} из ${toolNames.length}. Не найдены: ${missing.join(', ')}.`}:{kind:'success',message:`Проверка завершена: все ${toolNames.length} исполняемых файлов найдены.`};
  }
 }catch(e){
  checkedPaths.value=[];
  checkResult.value={kind:'error',message:'Не удалось проверить пути: '+String(e)};
 }finally{
  // Даже мгновенная проверка должна давать заметную обратную связь.
  if(feedback)await new Promise<void>(resolve=>setTimeout(resolve,Math.max(0,450-(Date.now()-started))));
  checkingTools.value=false;
 }
}
const removed=new Set<string>(),unchecked=new Set<string>();
let scanRevision=0,scanTimer:ReturnType<typeof setTimeout>|undefined;
function clearBatch(){
 scanRevision++;clearTimeout(scanTimer);scanning.value=false;root.value='';scannedRoot.value='';
 tasks.value=[];selection.value=[];warnings.value=[];jobs.value={};logs.value=[];search.value='';batchError.value='';done.value=total.value=0;
 removed.clear();unchecked.clear();
}
function scheduleBatch(){
 const token=++scanRevision;clearTimeout(scanTimer);
 batchError.value='';tasks.value=[];selection.value=[];warnings.value=[];jobs.value={};scannedRoot.value='';done.value=total.value=0;
 const path=root.value.trim();scanning.value=!!path;
 if(!path)return;
 scanTimer=setTimeout(async()=>{
  try{
   const result=await invoke<{root:string;tasks:Task[];warnings:string[]}>('scan_folders',{root:path});
   if(token!==scanRevision)return;
   tasks.value=result.tasks.filter(t=>!removed.has(t.input));warnings.value=result.warnings;
   scannedRoot.value=path;selection.value=tasks.value.filter(t=>!t.warning&&!unchecked.has(t.input)).map(t=>t.input);
  }catch(e){if(token===scanRevision)batchError.value=String(e);}
  finally{if(token===scanRevision)scanning.value=false;}
 },250);
}
watch(root,()=>{removed.clear();unchecked.clear();logs.value=[];search.value='';scheduleBatch();},{flush:'sync'});
function setBatchSource(path:string){if(running.value)return;if(path===root.value){clearBatch();root.value=path;}else root.value=path;}
async function selectFolder(){try{const path=await open({directory:true,multiple:false});if(typeof path==='string')setBatchSource(path);}catch(e){batchError.value=String(e);}}
function removeTask(id:string){
 if(running.value||scanning.value)return;
 removed.add(id);unchecked.delete(id);tasks.value=tasks.value.filter(t=>t.input!==id);selection.value=selection.value.filter(t=>t!==id);delete jobs.value[id];
 if(!tasks.value.length)clearBatch();
}
function handleDrop(paths:string[]){
 dragging.value=false;if(!canDrop.value)return;
 if(page.value==='mux'){muxPane.value?.setSources(paths);return;}
 if(page.value==='sync'){syncPane.value?.setSources(paths);return;}
 if(paths.length!==1){dropError.value='Перетащите один файл или одну папку. Для пакетной обработки выберите папку.';return;}
 dropError.value='';
 if(batchActive.value)setBatchSource(paths[0]!);
 else toolPane.value?.setSource(paths[0]!);
}
async function selectTool(k:typeof toolNames[number]){try{const p=await open({multiple:false,filters:[{name:'Исполняемые файлы',extensions:['exe']}]});if(typeof p==='string'){settings.value.tools[k]=p;await refreshTools(true);}}catch(e){showError(e);}}
function selectAll(){const ids=selectable.value.map(t=>t.input);if(allChecked.value){ids.forEach(id=>unchecked.add(id));selection.value=selection.value.filter(id=>!ids.includes(id));}else{ids.forEach(id=>unchecked.delete(id));selection.value=[...new Set([...selection.value,...ids])];}}
function toggle(id:string){if(selection.value.includes(id)){unchecked.add(id);selection.value=selection.value.filter(v=>v!==id);}else{unchecked.delete(id);selection.value=[...selection.value,id];}}
async function save(){if(savingSettings.value||checkingTools.value)return;savingSettings.value=true;error.value='';notice.value='';try{await invoke('save_settings',{settings:settings.value});await refreshTools(true);notice.value='Настройки сохранены.';}catch(e){showError(e);}finally{savingSettings.value=false;}}
async function start(){
 if(running.value||scanning.value||!ready.value||!selection.value.length||root.value.trim()!==scannedRoot.value)return;
 running.value=true;stopping.value=false;batchError.value='';logs.value=[];jobs.value={};done.value=0;total.value=selection.value.length;
 try{await invoke('run_tasks',{root:scannedRoot.value,selected:selection.value,settings:settings.value});selection.value=selection.value.filter(id=>jobs.value[id]?.status!=='done');}
 catch(e){batchError.value=String(e);}finally{running.value=false;stopping.value=false;}
}
async function stop(){stopping.value=true;try{await invoke('cancel_tasks');}catch(e){batchError.value=String(e);stopping.value=false;}}
onMounted(async()=>{
 void syncWindowAppearance();
 try{
 unlisten.push(await listen<Log>('dub-log',e=>{if(!running.value)return;logs.value.push(e.payload);if(logs.value.length>2000)logs.value.shift();nextTick(()=>{if(logPanel.value)logPanel.value.scrollTop=logPanel.value.scrollHeight;});}));
 unlisten.push(await listen<Job>('dub-job',e=>{if(!running.value)return;jobs.value[e.payload.input]=e.payload;done.value=e.payload.done;total.value=e.payload.total;}));
 // Native Tauri drag events carry absolute Windows Explorer paths (not browser filenames).
 unlisten.push(await listen<{paths:string[]}>('tauri://drag-enter',()=>{if(canDrop.value)dragging.value=true;}));
 unlisten.push(await listen('tauri://drag-leave',()=>{dragging.value=false;}));
 unlisten.push(await listen<{paths:string[]}>('tauri://drag-drop',e=>handleDrop(e.payload.paths)));
 settings.value={...settings.value,...await invoke<Settings>('load_settings')};await refreshTools();ready.value=true;
 }catch(e){showError(e);}
});
onBeforeUnmount(()=>{clearTimeout(noticeTimer);clearTimeout(checkTimer);scanRevision++;clearTimeout(scanTimer);unlisten.forEach(fn=>fn());});
</script>
<template>
<div class="shell">
 <aside class="sidebar">
  <button type="button" class="brand" aria-label="Главная" :aria-current="page==='home'?'page':undefined" :disabled="running||childBusy" @click="goPage('home')"><span class="brand-mark"><AudioLines :size="25" :stroke-width="2.4"/></span><div><strong>DUB</strong><small>WORKBENCH</small></div></button>
  <div class="nav-label">ИНСТРУМЕНТЫ</div>
  <button class="nav" :class="{active:page==='delay'}"  :disabled="running||childBusy" @click="goPage('delay')"><Clock :size="19"/> Пакетная задержка</button>
  <button v-for="item in navigation" :key="item.id" class="nav" :class="{active:page===item.id}" :disabled="running||childBusy" @click="goPage(item.id)"><component :is="item.icon" :size="19"/> {{item.label}}</button><div class="nav-label merge-label">ОБЪЕДИНЕНИЕ</div><button class="nav" :class="{active:page==='mux'}" :disabled="running||childBusy" @click="goPage('mux')"><Layers :size="19"/> MKV Merge</button><div class="nav-label merge-label">СРАВНЕНИЕ</div><button class="nav" :class="{active:page==='sync'}" :disabled="running||childBusy" @click="goPage('sync')"><Activity :size="19"/> Audio Sync</button><div class="sidebar-bottom">
   <button class="nav github-link" data-tooltip="Открыть DUB Workbench на GitHub" @click="openGithub"><Github :size="19"/> GitHub <ArrowUpRight :size="14" class="github-arrow"/></button>
   <button class="nav" :class="{active:page==='settings'}"  :disabled="running||childBusy" @click="goPage('settings')"><Gear :size="19"/> Настройки</button>
   <div class="sidebar-divider" role="separator"></div>
   <button type="button" class="nav sidebar-version" :class="{active:page==='history'}" :aria-current="page==='history'?'page':undefined" :disabled="running||childBusy" data-tooltip="История обновлений" @click="goPage('history')"><span>DUB Workbench · v0.3.25</span><ChevronRight :size="14"/></button>
  </div>
 </aside>
 <main ref="mainView">
  <header class="topbar"><span>Рабочая область</span><ChevronRight :size="15"/><strong>{{pageTitle}}</strong><span class="spacer"/><span class="platform"><Activity :size="15"/> Windows · Rust</span></header>
  <div class="content">
   <div v-if="dropError" class="alert error" role="alert"><AlertCircle :size="18"/><span>{{dropError}}</span><button class="ghost" @click="dropError=''">Закрыть</button></div>
   <div v-if="batchActive&&batchError" class="alert error" role="alert"><AlertCircle :size="18"/><span>{{batchError}}</span><button class="ghost" @click="batchError=''">Закрыть</button></div>
   <div v-if="error&&(page==='settings'||!ready)" class="alert error" role="alert"><AlertCircle :size="18"/><span>{{error}}</span><button class="ghost" @click="error=''">Закрыть</button></div>
   <HomePane v-if="page==='home'" :tool-status="toolStatus" :ready="ready" @navigate="goPage($event)"/>
   <HistoryPane v-else-if="page==='history'" current="0.3.25"/>
   <template v-else-if="batchActive">
    <div class="heading with-action"><div><h1 class="heading-icon tool-heading"><Clock :size="26"/> Пакетная задержка</h1></div><ScriptButton kind="delay" :disabled="running"/></div><div class="tool-tabs"><button v-for="[id,label] in [['delay','Пакетная задержка'],['manual_delay','Задержка вручную'],['folders','Создать папки из списка']]" :key="id" :class="id==='delay'?'primary':'secondary'" :disabled="running" @click="setOperation(id!)">{{label}}</button></div>
    <section class="source panel"><div class="field"><label for="root">Рабочая папка</label><div class="source-row"><div class="path-input"><FolderInput :size="19"/><input id="root" v-model="root" :disabled="running" placeholder="D:\Audio\Release" /></div><button class="secondary" :disabled="running" @click="selectFolder"><FolderOpen :size="17"/> Выбрать</button><button class="secondary icon-button" data-tooltip="Очистить источник" aria-label="Очистить источник" :disabled="running||!root" @click="clearBatch"><X :size="18"/></button></div></div></section>
    <div class="stats"><div><span>Файлы</span><strong>{{tasks.length}}</strong><Files :size="20"/></div><div><span>Папки</span><strong>{{folders}}</strong><FolderOpen :size="20"/></div><div><span>Выбрано</span><strong>{{selectedCount}}</strong><CheckCircle2 :size="20"/></div><div><span>Готово / ошибки</span><strong>{{complete}} <small>/ {{failures}}</small></strong><Activity :size="20"/></div></div>
    <section class="panel queue"><div class="section-head"><h2>Очередь обработки</h2><span class="spacer"/><label class="search"><Search :size="16"/><input v-model="search" placeholder="Поиск по файлам" aria-label="Поиск по файлам"/></label><button class="secondary compact-button" :disabled="running||(!root&&!tasks.length)" @click="clearBatch"><Trash2 :size="15"/> Очистить</button></div>
     <div v-if="warnings.length" class="warnings"><details><summary>{{warnings.length}} предупреждений сканирования</summary><div v-for="w in warnings" :key="w">{{w}}</div></details></div>
     <div class="table-wrap"><table><thead><tr><th class="check"><input type="checkbox" :checked="allChecked" :disabled="running||!selectable.length" aria-label="Выбрать все" @change="selectAll"/></th><th>Файл / папка</th><th>Задержка</th><th>Движок</th><th>Статус</th><th class="action-col"><span class="sr-only">Удалить из очереди</span></th></tr></thead><tbody><tr v-for="t in visible" :key="t.input"><td class="check"><input type="checkbox" :disabled="running||!!t.warning||jobs[t.input]?.status==='done'" :checked="selection.includes(t.input)" :aria-label="'Выбрать '+t.name" @change="toggle(t.input)"/></td><td class="filename" :data-tooltip="t.input"><strong>{{t.name}}</strong><small>{{t.folder}}</small></td><td><span class="delay" :class="{negative:t.delay<0}">{{t.delay>0?'+':''}}{{t.delay}} ms</span></td><td><span class="engine">{{engineLabel[t.engine]}}</span></td><td><span :data-tooltip="jobs[t.input]?.message||t.warning||''" class="status" :class="jobs[t.input]?.status||(t.warning?'failed':'pending')">{{jobs[t.input]?statusLabel[jobs[t.input].status]:t.warning||'Готов к запуску'}}</span></td><td class="action-col"><button class="ghost remove-row" :disabled="running||scanning" :aria-label="'Удалить из очереди '+t.name" data-tooltip="Удалить из очереди" @click="removeTask(t.input)"><X :size="17"/></button></td></tr></tbody></table>
     <div v-if="!visible.length" class="empty"><RefreshCw v-if="scanning" class="spinning" :size="34"/><FolderOpen v-else :size="34"/><strong>{{scanning?'Поиск аудиофайлов…':search?'Ничего не найдено':root?'Нет подходящих файлов':'Выберите папку для обработки'}}</strong><span v-if="!scannedRoot&&!scanning">Приложение покажет файлы, задержку и выбранный движок.</span></div></div>
     <div class="queue-footer"><span>{{selectedCount}} выбрано · {{tasks.length}} всего<span v-if="total"> · {{done}} / {{total}} · {{progress}}%</span></span><span class="spacer"/><button v-if="running" class="secondary" :disabled="stopping" @click="stop"><Square :size="15"/> {{stopping?'Остановка…':'Остановить'}}</button><button class="primary" :disabled="!ready||running||scanning||!selectedCount||root.trim()!==scannedRoot" @click="start"><Play :size="16" fill="currentColor"/> {{running?'Обработка…':'Запустить обработку'}}</button></div>
    </section>
    <section v-if="expertMode" class="panel log"><div class="section-head"><Terminal :size="19"/><h2>Журнал выполнения</h2><span class="spacer"/><span class="muted">{{done}} / {{total}} · {{progress}}%</span></div><progress :value="done" :max="total||1"/><div ref="logPanel" class="log-lines" role="log" aria-label="Журнал выполнения"><span v-if="!logs.length" class="muted">Ожидание запуска…</span><div v-for="(l,i) in logs" :key="i" :class="{err:l.error}">{{l.message}}</div></div></section>
    <OperationHelp description="Задержка берётся из имени каждой непосредственной подпапки; оригиналы не изменяются." :steps="['Разложите файлы по папкам с задержкой, например +120, -157ms или 0.','Выберите или перетащите родительскую папку — очередь заполнится автоматически.','Проверьте задержки и отметьте файлы; запустите обработку. Результаты с -new появятся в рабочей папке.','Перетащите рабочую папку в окно — очередь заполнится автоматически.']"/>
   </template>
   <template v-else-if="page==='settings'">
    <div class="heading"><div><h1>Настройки</h1></div></div>
    <div role="tablist" aria-label="Настройки приложения" class="settings-tabs"><button v-for="t in settingsTabs" :key="t.id" role="tab" :aria-selected="settingsTab===t.id" :class="settingsTab===t.id?'primary':'secondary'" @click="selectSettingsTab(t.id)"><component :is="t.icon" :size="17"/> {{t.label}}</button></div>
    <template v-if="settingsTab==='general'">
     <section class="panel preferences"><h2><Terminal :size="18"/> Экспертные настройки</h2><PreferenceSwitch v-model="expertMode" label="Показывать журналы выполнения во всех инструментах" description="Журналы собираются в фоне; включите отображение, чтобы просматривать команды и диагностировать ошибки."/></section>
     <section class="panel preferences"><h2><Gear :size="18"/> Исполняемые файлы</h2>
      <div v-for="(tool,i) in toolNames" :key="tool" class="pref-row tool-pref-row">
       <div class="tool-pref-head"><label :for="tool">{{tool}} <span class="health" :class="{good:toolStatus[i]==='found'}">{{checkingTools?'Проверка…':toolStatus[i]==='found'?'Найден':toolStatus[i]==='missing'?'Не найден':'Не проверен'}}</span></label><span v-if="versionLabel(tool,i)" class="tool-version" :data-tooltip="versionLabel(tool,i)">{{versionLabel(tool,i)}}</span></div>
       <div class="source-row"><input :id="tool" :placeholder="'Путь к '+tool+'.exe'" v-model="settings.tools[tool]" :disabled="running||checkingTools||savingSettings"/><button class="secondary" :disabled="running||checkingTools||savingSettings" @click="selectTool(tool)"><FolderOpen :size="17"/> Выбрать</button><button class="secondary update-tool" :aria-label="'Проверить обновление '+tool" @click="openUpdate(tool)"><ExternalLink :size="16"/> Проверить обновление</button></div>
      </div>
      <div class="check-tools-row"><button class="secondary" :disabled="checkingTools||savingSettings||!ready" @click="refreshTools(true)"><RefreshCw :size="16" :class="{spinning:checkingTools}"/> {{checkingTools?'Проверка путей…':'Проверить пути'}}</button><Transition name="settings-feedback" mode="out-in"><div v-if="checkingTools" class="check-feedback checking" role="status" aria-live="polite">Проверяем наличие исполняемых файлов…</div><div v-else-if="checkResult" class="check-feedback" :class="checkResult.kind" role="status" aria-live="polite"><CheckCircle2 v-if="checkResult.kind==='success'" :size="17"/><AlertCircle v-else :size="17"/><span>{{checkResult.message}}</span></div></Transition></div>
     </section>
    </template>
    <template v-else-if="settingsTab==='audio'">
     <section class="panel preferences"><h2><Music :size="18"/> eac3to</h2><PreferenceSwitch v-model="settings.keep_dialnorm" label="Сохранить DialNorm для AC3 / E-AC3 / TrueHD" description="Сохраняет значение нормализации диалогов при поддерживаемой обработке eac3to, не удаляя DialNorm."/><PreferenceSwitch v-model="settings.eac3to_normalize" label="Нормализация пиков до 0 dBFS" description="Выравнивает пиковый уровень при обработке PCM (WAV/W64) и FLAC. При копировании звук не изменяется."/></section>
     <section class="panel preferences"><h2><Music :size="18"/> QAAC</h2><div class="audio-settings-grid"><div class="pref-row"><label for="quality">TVBR по умолчанию: {{settings.qaac_quality}}</label><input id="quality" :style="{'--range-fill':(settings.qaac_quality/127*100)+'%'}" type="range" min="0" max="127" v-model.number="settings.qaac_quality"/></div><AppSelect label="Качество кодировщика QAAC" :model-value="String(settings.qaac_encoder_quality)" :options="[{value:'0',label:'0 · Быстро'},{value:'1',label:'1 · Баланс'},{value:'2',label:'2 · Максимум'}]" @update:model-value="settings.qaac_encoder_quality=Number($event)"/></div><small class="muted">TVBR используется при задержке M4A и как значение по умолчанию при выборе TVBR. Качество алгоритма — для всех операций QAAC.</small></section>
     <section class="panel preferences"><h2><Music :size="18"/> FFmpeg</h2><div class="audio-settings-grid"><div class="pref-row"><label for="mp3-quality">MP3 VBR: {{settings.mp3_quality}} (0 — наилучшее)</label><input id="mp3-quality" type="range" min="0" max="9" v-model.number="settings.mp3_quality" :style="{'--range-fill':(settings.mp3_quality/9*100)+'%'}"/></div><div class="pref-row"><label for="vorbis-quality">OGG Vorbis: {{settings.vorbis_quality}} (10 — наилучшее)</label><input id="vorbis-quality" type="range" min="0" max="10" v-model.number="settings.vorbis_quality" :style="{'--range-fill':(settings.vorbis_quality/10*100)+'%'}"/></div><AppSelect label="Битрейт AAC / AC3 по умолчанию, кбит/с" :model-value="String(settings.ffmpeg_bitrate)" :options="[32,40,48,56,64,80,96,112,128,160,192,224,256,320,384,448,512,576,640].map(n=>({value:String(n),label:String(n)}))" @update:model-value="settings.ffmpeg_bitrate=Number($event)"/><label class="pref-row">AAC VBR по умолчанию (1–5)<input type="number" min="1" max="5" v-model.number="settings.ffmpeg_aac_quality" placeholder="2"/></label></div><small class="muted">MP3 и OGG используют указанные качества при ненулевой задержке. Битрейт и AAC VBR — начальные значения кодирования, ручной выбор имеет приоритет.</small></section>
    </template>
    <section v-else class="panel preferences"><h2><Palette :size="18"/> Внешний вид</h2><div class="appearance-toggle"><button :class="appearance==='dark'?'primary':'secondary'" :aria-pressed="appearance==='dark'" @click="changeAppearance('dark')"><Moon :size="18"/> Тёмная</button><button :class="appearance==='light'?'primary':'secondary'" :aria-pressed="appearance==='light'" @click="changeAppearance('light')"><Sun :size="18"/> Светлая</button></div><AppSelect label="Плавные переходы" :model-value="motionPreference" :options="[{value:'on',label:'Включены'},{value:'system',label:'Как в системе'},{value:'off',label:'Выключены'}]" @update:model-value="setMotion"/><h2>Акцентный цвет</h2><div class="theme-swatches"><button v-for="t in themes" :key="t.id" class="theme-swatch" :style="{'--swatch':appearance==='dark'?t.color:t.light}" :aria-label="t.name" :data-tooltip="t.name" :aria-pressed="theme===t.id" @click="theme=setTheme(t.id)"><Check v-if="theme===t.id" :size="19" :stroke-width="2.5"/></button></div><small class="muted">В каждой теме своя палитра. Цвет и режим сохраняются для следующего запуска.</small></section>
    <div class="save settings-save"><button class="primary" :disabled="running||checkingTools||savingSettings||!ready" @click="save"><RefreshCw v-if="savingSettings" class="spinning" :size="16"/>{{savingSettings?'Сохранение…':'Сохранить настройки'}}</button><Transition name="settings-feedback"><span v-if="notice" role="status">{{notice}}</span></Transition></div>
   </template>
   <KeepAlive><component :is="syncComponent" v-if="page==='sync'&&syncComponent" ref="syncPane" @transfer="transferDelay" :settings="settings" :ready="ready" @busy="childBusy=$event"/></KeepAlive>
    <KeepAlive><component :is="muxComponent" v-if="page==='mux'&&muxComponent" ref="muxPane" :settings="settings" :ready="ready" :expert-mode="expertMode" @busy="childBusy=$event"/></KeepAlive>
   <KeepAlive><component :is="toolsComponent" v-if="activeKind&&toolsComponent" ref="toolPane" v-model:folder-list="folderDelayList" :key="activeKind" :page="page" :kind="activeKind" :settings="settings" :ready="ready" :expert-mode="expertMode" @busy="childBusy=$event" @operation="setOperation"/></KeepAlive>
  </div>
 </main>
 <div v-if="dragging&&canDrop" class="drop-overlay" aria-live="polite"><div><Upload :size="36"/><strong>{{batchActive?'Отпустите папку':'Отпустите файл или папку'}}</strong><span>Источник будет добавлен в текущую операцию</span></div></div>
</div>
</template>

