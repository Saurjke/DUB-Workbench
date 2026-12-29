<script setup lang="ts">
import {t as tr,locale,setLocale} from './i18n';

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
type Engine='eac3to'|'ffmpeg'|'rawaac'|'rawmp3'|'qaac'|'copy';
type Task={input:string;output:string;folder:string;name:string;delay:number;engine:Engine;warning:string|null};
type Settings={tools:{eac3to:string;ffmpeg:string;qaac:string;mkvmerge:string;mkvpropedit:string};qaac_quality:number;keep_dialnorm:boolean;qaac_encoder_quality:number;mp3_quality:number;vorbis_quality:number;eac3to_normalize:boolean;eac3to_true_peak:number|null;eac3to_loudness:boolean;eac3to_allow_drc:boolean;eac3to_apply_dialnorm:boolean;ffmpeg_bitrate:number;ffmpeg_aac_quality:number};
type Job={input:string;status:string;message:string;done:number;total:number};
type Log={message:string;error:boolean};
const settings=ref<Settings>({tools:{eac3to:'C:\\Media Tools\\eac3to\\eac3to.exe',ffmpeg:'C:\\Media Tools\\ffmpeg\\bin\\ffmpeg.exe',qaac:'C:\\Media Tools\\Qaac\\qaac64.exe',mkvmerge:'C:\\Media Tools\\mkvtoolnix\\mkvmerge.exe',mkvpropedit:'C:\\Media Tools\\mkvtoolnix\\mkvpropedit.exe'},qaac_quality:91,keep_dialnorm:true,qaac_encoder_quality:2,mp3_quality:0,vorbis_quality:8,eac3to_normalize:false,eac3to_true_peak:null,eac3to_loudness:false,eac3to_allow_drc:false,eac3to_apply_dialnorm:false,ffmpeg_bitrate:256,ffmpeg_aac_quality:2});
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
const eac3toVersion=computed(()=>versionPaths.value[0]===settings.value.tools.eac3to?toolVersions.value[0]:null);
const eac3toRequiredVersion=computed(()=>settings.value.eac3to_loudness||(settings.value.eac3to_normalize&&settings.value.eac3to_true_peak!==null)?5:settings.value.eac3to_allow_drc||settings.value.eac3to_apply_dialnorm?1:null);
const eac3toVersionWarning=computed(()=>{
 const need=eac3toRequiredVersion.value,version=eac3toVersion.value;
 if(need===null||!version)return '';
 const m=version.match(/^(\d+)\.(\d+)/);
 return m&&(Number(m[1])<4||(Number(m[1])===4&&Number(m[2])<need))?'Выбранные параметры требуют eac3to 4.0'+need+' или новее. Сейчас установлена версия '+version+'. Обновите утилиту или отключите новые параметры.':'';
});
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
async function transferDelay(delay:number|(number|null)[]){
 const delays=Array.isArray(delay)?delay:[delay];
 if(!delays.length||!delays.every(value=>value===null||Number.isSafeInteger(value))||running.value||childBusy.value)return;
 const rev=cancelTabMotion();
 try{
  if(!toolsComponent.value)toolsComponent.value=(await import('./ToolsPane.vue')).default;
  if(isCurrentNavigation(rev)&&page.value==='sync'&&!running.value&&!childBusy.value){
   const entry=delays.map(value=>value===null?'—':(value>0?'+':'')+String(value)).join('\n'),previous=folderDelayList.value.trimEnd();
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
const engineLabel:Record<Engine,string>={eac3to:'eac3to',ffmpeg:'FFmpeg',rawaac:'AAC · ADTS',rawmp3:'MP3 · frames',qaac:'FFmpeg → QAAC',copy:'Копирование'};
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
const batchFamily=ref('lossless');
const batchMode=ref('lossless');
const batchMethods=computed(()=>batchFamily.value==='lossless'?[{value:'lossless',label:'Автоматически · без потерь'},{value:'native',label:'eac3to · WAV / W64 / FLAC / AC3 / E-AC3 / DTS'},{value:'packet',label:'FFmpeg · AAC-LC / MP3 (кадры)'}]:[{value:'recode',label:'FFmpeg · исходный формат'},{value:'qaac',label:'QAAC · M4A'},{value:'ac3',label:'FFmpeg · AC3'}]);
watch(batchFamily,()=>{batchMode.value=batchFamily.value==='lossless'?'lossless':'recode';},{flush:'sync'});
const batchExplanation=computed(()=>[
 ...(batchMode.value==='native'||batchMode.value==='lossless'?['eac3to: WAV, W64 и FLAC сохраняют формат без потерь; AC3, E-AC3 и DTS сдвигаются по кадрам. Учитываются настройки DialNorm и нормализации.']:[]),
 ...(batchMode.value==='packet'||batchMode.value==='lossless'?['FFmpeg: сырые AAC-LC (ADTS) и MP3. Исходные кадры не перекодируются; при плюсе добавляется кодированная тишина, при минусе удаляются целые кадры. MP3 требует независимой границы кадров; точность ограничена. MKA, M4A, OGG и Opus не поддерживаются в этом режиме.']:[]),
 ...(batchMode.value==='recode'?['FFmpeg: AAC, MP3, OGG (Vorbis/Opus), Opus и MKA (FLAC внутри контейнера); M4A через QAAC. WAV, W64, FLAC, AC3, E-AC3 и DTS — выберите другой метод.']:[]),
 ...(batchMode.value==='qaac'?['QAAC: все поддерживаемые форматы с одним аудиопотоком → M4A (AAC, TVBR из настроек).']:[]),
 ...(batchMode.value==='ac3'?['FFmpeg: все поддерживаемые форматы с одним аудиопотоком → AC3, до 6 каналов; 192 / 384 / 640 кбит/с по числу каналов.']:[]),
 'Несовместимые файлы остаются в очереди с предупреждением. При нулевой задержке всегда копируется оригинал.'
]);

watch(batchMode,()=>{removed.clear();unchecked.clear();scheduleBatch();});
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
   const result=await invoke<{root:string;tasks:Task[];warnings:string[]}>('scan_folders',{root:path,mode:batchMode.value});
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
 try{await invoke('run_tasks',{root:scannedRoot.value,mode:batchMode.value,selected:selection.value,settings:settings.value});selection.value=selection.value.filter(id=>jobs.value[id]?.status!=='done');}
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
  <button type="button" class="brand" :aria-label="tr('Главная')" :aria-current="page==='home'?'page':undefined" :disabled="running||childBusy" @click="goPage('home')"><span class="brand-mark"><AudioLines :size="25" :stroke-width="2.4"/></span><div><strong>DUB</strong><small>WORKBENCH</small></div></button>
  <div class="nav-label">{{tr("ИНСТРУМЕНТЫ")}}</div>
  <button class="nav" :class="{active:page==='delay'}"  :disabled="running||childBusy" @click="goPage('delay')"><Clock :size="19"/> {{tr("Пакетная задержка")}}</button>
  <button v-for="item in navigation" :key="item.id" class="nav" :class="{active:page===item.id}" :disabled="running||childBusy" @click="goPage(item.id)"><component :is="item.icon" :size="19"/> {{tr(item.label)}}</button><div class="nav-label merge-label">{{tr("ОБЪЕДИНЕНИЕ")}}</div><button class="nav" :class="{active:page==='mux'}" :disabled="running||childBusy" @click="goPage('mux')"><Layers :size="19"/> MKV Merge</button><div class="nav-label merge-label">{{tr("СРАВНЕНИЕ")}}</div><button class="nav" :class="{active:page==='sync'}" :disabled="running||childBusy" @click="goPage('sync')"><Activity :size="19"/> Audio Sync</button><div class="sidebar-bottom">
   <button class="nav github-link" :data-tooltip="tr('Открыть DUB Workbench на GitHub')" @click="openGithub"><Github :size="19"/> GitHub <ArrowUpRight :size="14" class="github-arrow"/></button>
   <button class="nav" :class="{active:page==='settings'}"  :disabled="running||childBusy" @click="goPage('settings')"><Gear :size="19"/> {{tr("Настройки")}}</button>
   <div class="sidebar-divider" role="separator"></div>
   <button type="button" class="nav sidebar-version" :class="{active:page==='history'}" :aria-current="page==='history'?'page':undefined" :disabled="running||childBusy" :data-tooltip="tr('История обновлений')" @click="goPage('history')"><span>DUB Workbench · v0.3.31</span><ChevronRight :size="14"/></button>
  </div>
 </aside>
 <main ref="mainView">
  <header class="topbar"><span>{{tr("Рабочая область")}}</span><ChevronRight :size="15"/><strong>{{tr(pageTitle)}}</strong><span class="spacer"/><span class="platform"><Activity :size="15"/> Windows · Rust</span></header>
  <div class="content">
   <div v-if="dropError" class="alert error" role="alert"><AlertCircle :size="18"/><span>{{tr(dropError)}}</span><button class="ghost" @click="dropError=''">{{tr("Закрыть")}}</button></div>
   <div v-if="batchActive&&batchError" class="alert error" role="alert"><AlertCircle :size="18"/><span>{{tr(batchError)}}</span><button class="ghost" @click="batchError=''">{{tr("Закрыть")}}</button></div>
   <div v-if="error&&(page==='settings'||!ready)" class="alert error" role="alert"><AlertCircle :size="18"/><span>{{tr(error)}}</span><button class="ghost" @click="error=''">{{tr("Закрыть")}}</button></div>
   <HomePane v-if="page==='home'" :tool-status="toolStatus" :ready="ready" @navigate="goPage($event)"/>
   <HistoryPane v-else-if="page==='history'" current="0.3.31"/>
   <template v-else-if="batchActive">
    <div class="heading with-action"><div><h1 class="heading-icon tool-heading"><Clock :size="26"/> {{tr("Пакетная задержка")}}</h1></div><ScriptButton :kind="'delay_'+batchMode" :disabled="running"/></div><div class="tool-tabs"><button v-for="[id,label] in [['delay','Пакетная задержка'],['manual_delay','Задержка вручную'],['folders','Создать папки из списка']]" :key="id" :class="id==='delay'?'primary':'secondary'" :disabled="running" @click="setOperation(id!)">{{tr(label)}}</button></div>
    <section class="source panel"><div class="field"><label for="root">{{tr("Рабочая папка")}}</label><div class="source-row"><div class="path-input"><FolderInput :size="19"/><input id="root" v-model="root" :disabled="running" placeholder="D:\Audio\Release" /></div><button class="secondary" :disabled="running" @click="selectFolder"><FolderOpen :size="17"/> {{tr("Выбрать")}}</button><button class="secondary icon-button" :data-tooltip="tr('Очистить источник')" :aria-label="tr('Очистить источник')" :disabled="running||!root" @click="clearBatch"><X :size="18"/></button></div></div><div class="batch-mode-grid"><AppSelect :label="tr('Тип обработки')" v-model="batchFamily" :disabled="running" :options="[{value:'lossless',label:'Без перекодирования'},{value:'transcode',label:'Перекодирование'}]"/><AppSelect :label="tr('Способ обработки')" v-model="batchMode" :disabled="running" :options="batchMethods"/></div><div class="batch-mode-help"><small v-for="line in batchExplanation" :key="line">{{tr(line)}}</small></div></section>
    <div class="stats"><div><span>{{tr("Файлы")}}</span><strong>{{tr(tasks.length)}}</strong><Files :size="20"/></div><div><span>{{tr("Папки")}}</span><strong>{{tr(folders)}}</strong><FolderOpen :size="20"/></div><div><span>{{tr("Выбрано")}}</span><strong>{{tr(selectedCount)}}</strong><CheckCircle2 :size="20"/></div><div><span>{{tr("Готово / ошибки")}}</span><strong>{{tr(complete)}} <small>/ {{tr(failures)}}</small></strong><Activity :size="20"/></div></div>
    <section class="panel queue"><div class="section-head"><h2>{{tr("Очередь обработки")}}</h2><span class="spacer"/><label class="search"><Search :size="16"/><input v-model="search" :placeholder="tr('Поиск по файлам')" :aria-label="tr('Поиск по файлам')"/></label><button class="secondary compact-button" :disabled="running||(!root&&!tasks.length)" @click="clearBatch"><Trash2 :size="15"/> {{tr("Очистить")}}</button></div>
     <div v-if="warnings.length" class="warnings"><details><summary>{{tr(warnings.length)}} {{tr("предупреждений сканирования")}}</summary><div v-for="w in warnings" :key="w">{{tr(w)}}</div></details></div>
     <div class="table-wrap"><table><thead><tr><th class="check"><input type="checkbox" :checked="allChecked" :disabled="running||!selectable.length" :aria-label="tr('Выбрать все')" @change="selectAll"/></th><th>{{tr("Файл / папка")}}</th><th>{{tr("Задержка")}}</th><th>{{tr("Движок")}}</th><th>{{tr("Статус")}}</th><th class="action-col"><span class="sr-only">{{tr("Удалить из очереди")}}</span></th></tr></thead><tbody><tr v-for="t in visible" :key="t.input"><td class="check"><input type="checkbox" :disabled="running||!!t.warning||jobs[t.input]?.status==='done'" :checked="selection.includes(t.input)" :aria-label="tr('Выбрать '+t.name)" @change="toggle(t.input)"/></td><td class="filename" :data-tooltip="t.input+' → '+t.output"><strong>{{tr(t.name)}}</strong><small>{{tr(t.folder)}}</small></td><td><span class="delay" :class="{negative:t.delay<0}">{{tr(t.delay>0?'+':'')}}{{tr(t.delay)}} ms</span></td><td><span class="engine">{{tr(engineLabel[t.engine])}}</span></td><td><span :data-tooltip="tr(jobs[t.input]?.message||t.warning||'')" class="status" :class="jobs[t.input]?.status||(t.warning?'failed':'pending')">{{tr(jobs[t.input]?statusLabel[jobs[t.input].status]:t.warning||'Готов к запуску')}}</span></td><td class="action-col"><button class="ghost remove-row" :disabled="running||scanning" :aria-label="tr('Удалить из очереди '+t.name)" :data-tooltip="tr('Удалить из очереди')" @click="removeTask(t.input)"><X :size="17"/></button></td></tr></tbody></table>
     <div v-if="!visible.length" class="empty"><RefreshCw v-if="scanning" class="spinning" :size="34"/><FolderOpen v-else :size="34"/><strong>{{tr(scanning?'Поиск аудиофайлов…':search?'Ничего не найдено':root?'Нет подходящих файлов':'Выберите папку для обработки')}}</strong><span v-if="!scannedRoot&&!scanning">{{tr("Приложение покажет файлы, задержку и выбранный движок.")}}</span></div></div>
     <div class="queue-footer"><span>{{tr(selectedCount)}} {{tr("выбрано ·")}} {{tr(tasks.length)}} {{tr("всего")}}<span v-if="total"> · {{tr(done)}} / {{tr(total)}} · {{tr(progress)}}%</span></span><span class="spacer"/><button v-if="running" class="secondary" :disabled="stopping" @click="stop"><Square :size="15"/> {{tr(stopping?'Остановка…':'Остановить')}}</button><button class="primary" :disabled="!ready||running||scanning||!selectedCount||root.trim()!==scannedRoot" @click="start"><Play :size="16" fill="currentColor"/> {{tr(running?'Обработка…':'Запустить обработку')}}</button></div>
    </section>
    <section v-if="expertMode" class="panel log"><div class="section-head"><Terminal :size="19"/><h2>{{tr("Журнал выполнения")}}</h2><span class="spacer"/><span class="muted">{{tr(done)}} / {{tr(total)}} · {{tr(progress)}}%</span></div><progress :value="done" :max="total||1"/><div ref="logPanel" class="log-lines" role="log" :aria-label="tr('Журнал выполнения')"><span v-if="!logs.length" class="muted">{{tr("Ожидание запуска…")}}</span><div v-for="(l,i) in logs" :key="i" :class="{err:l.error}">{{tr(l.message)}}</div></div></section>
    <OperationHelp :description="tr('Задержка берётся из имени каждой непосредственной подпапки; оригиналы не изменяются.')" :steps="['Разложите файлы по папкам с задержкой, например +120, -157ms или 0.','Выберите или перетащите родительскую папку — очередь заполнится автоматически.','Проверьте задержки и отметьте файлы; запустите обработку. Результаты с -new появятся в рабочей папке.','Выберите тип обработки и подходящий метод до запуска. Список поддерживаемых форматов и ограничения показаны под переключателями.']"/>
   </template>
   <template v-else-if="page==='settings'">
    <div class="heading"><div><h1>{{tr("Настройки")}}</h1></div></div>
    <div role="tablist" :aria-label="tr('Настройки приложения')" class="settings-tabs"><button v-for="t in settingsTabs" :key="t.id" role="tab" :aria-selected="settingsTab===t.id" :class="settingsTab===t.id?'primary':'secondary'" @click="selectSettingsTab(t.id)"><component :is="t.icon" :size="17"/> {{tr(t.label)}}</button></div>
    <template v-if="settingsTab==='general'">
     <section class="panel preferences"><h2><Gear :size="18"/> {{tr("Язык")}}</h2><AppSelect :label="tr('Язык интерфейса')" :model-value="locale" :options="[{value:'ru',label:'Русский / Russian'},{value:'en',label:'English'}]" @update:model-value="setLocale"/><small>{{tr("Язык интерфейса сохраняется автоматически.")}}</small></section>
     <section class="panel preferences"><h2><Terminal :size="18"/> {{tr("Экспертные настройки")}}</h2><PreferenceSwitch v-model="expertMode" :label="tr('Показывать журналы выполнения во всех инструментах')" :description="tr('Журналы собираются в фоне; включите отображение, чтобы просматривать команды и диагностировать ошибки.')"/></section>
     <section class="panel preferences"><h2><Gear :size="18"/> {{tr("Исполняемые файлы")}}</h2>
      <div v-for="(tool,i) in toolNames" :key="tool" class="pref-row tool-pref-row">
       <div class="tool-pref-head"><label :for="tool">{{tr(tool)}} <span class="health" :class="{good:toolStatus[i]==='found'}">{{tr(checkingTools?'Проверка…':toolStatus[i]==='found'?'Найден':toolStatus[i]==='missing'?'Не найден':'Не проверен')}}</span></label><span v-if="versionLabel(tool,i)" class="tool-version" :data-tooltip="tr(versionLabel(tool,i))">{{tr(versionLabel(tool,i))}}</span></div>
       <div class="source-row"><input :id="tool" :placeholder="tr('Путь к '+tool+'.exe')" v-model="settings.tools[tool]" :disabled="running||checkingTools||savingSettings"/><button class="secondary" :disabled="running||checkingTools||savingSettings" @click="selectTool(tool)"><FolderOpen :size="17"/> {{tr("Выбрать")}}</button><button class="secondary update-tool" :aria-label="tr('Проверить обновление '+tool)" @click="openUpdate(tool)"><ExternalLink :size="16"/> {{tr("Проверить обновление")}}</button></div>
      </div>
      <div class="check-tools-row"><button class="secondary" :disabled="checkingTools||savingSettings||!ready" @click="refreshTools(true)"><RefreshCw :size="16" :class="{spinning:checkingTools}"/> {{tr(checkingTools?'Проверка путей…':'Проверить пути')}}</button><Transition name="settings-feedback" mode="out-in"><div v-if="checkingTools" class="check-feedback checking" role="status" aria-live="polite">{{tr("Проверяем наличие исполняемых файлов…")}}</div><div v-else-if="checkResult" class="check-feedback" :class="checkResult.kind" role="status" aria-live="polite"><CheckCircle2 v-if="checkResult.kind==='success'" :size="17"/><AlertCircle v-else :size="17"/><span>{{tr(checkResult.message)}}</span></div></Transition></div>
     </section>
    </template>
    <template v-else-if="settingsTab==='audio'">
     <section class="panel preferences"><h2><Music :size="18"/> eac3to</h2><PreferenceSwitch v-model="settings.keep_dialnorm" :label="tr('Сохранить DialNorm для AC3 / E-AC3 / TrueHD')" :description="tr('Сохраняет значение нормализации диалогов при поддерживаемой обработке eac3to, не удаляя DialNorm.')"/><PreferenceSwitch v-model="settings.eac3to_normalize" :label="tr('Нормализация пиков')" :description="tr('Изменяет уровень при обработке PCM (WAV/W64) и FLAC; не применяется к копированию. Цель 0 dBFS — пик отсчётов, dBTP — истинный пик с учётом межсемпловых максимумов.')"/>
      <AppSelect v-if="settings.eac3to_normalize" :label="tr('Целевой пиковый уровень')" :model-value="settings.eac3to_true_peak===null?'sample':String(settings.eac3to_true_peak)" :options="[{value:'sample',label:'0 dBFS · пик отсчётов'},...[-1,-2,-3,-4,-5,-6,-8,-10,-12].map(n=>({value:String(n),label:n+' dBTP · истинный пик (4.05+)'}))]" @update:model-value="settings.eac3to_true_peak=$event==='sample'?null:Number($event)"/>
      <PreferenceSwitch v-model="settings.eac3to_loudness" :label="tr('Измерять громкость (LUFS / True Peak)')" :description="tr('eac3to 4.05+. Выводит интегральную громкость, диапазон громкости и пиковые уровни в журнал обработки. Само измерение не нормализует звук; может увеличить время выполнения.')"/>
      <PreferenceSwitch v-model="settings.eac3to_allow_drc" :label="tr('Применять динамическую компрессию Dolby (DRC)')" :description="tr('eac3to 4.01+. При декодировании AC3 / E-AC3 в WAV, W64 или FLAC учитывает метаданные динамического диапазона. Для сохранения исходной динамики оставьте выключенным.')"/>
      <PreferenceSwitch v-model="settings.eac3to_apply_dialnorm" :label="tr('Применять DialNorm при декодировании')" :description="tr('eac3to 4.01+. Учитывает уровень диалогов AC3 / E-AC3 / TrueHD при декодировании в WAV, W64 или FLAC. Имеет приоритет над сохранением DialNorm для такого декодирования; сжатые дорожки не перекодируются этой настройкой.')"/>
      <div v-if="eac3toVersionWarning" class="alert" role="status">{{tr(eac3toVersionWarning)}}</div><hr class="preference-divider"/><small class="muted">{{tr("Рекомендуется eac3to 4.05 или новее. Новые параметры проверяются перед обработкой; устаревшие версии не получают неподдерживаемые команды. Для просмотра измерений включите журналы в общих настройках. Настройки не влияют на Audio Sync и FFmpeg.")}}</small></section>
     <section class="panel preferences"><h2><Music :size="18"/> QAAC</h2><div class="audio-settings-grid qaac-settings-grid"><div class="pref-row"><label for="quality">{{tr("TVBR по умолчанию:")}} {{tr(settings.qaac_quality)}}</label><input id="quality" :style="{'--range-fill':(settings.qaac_quality/127*100)+'%'}" type="range" min="0" max="127" v-model.number="settings.qaac_quality"/></div><AppSelect :label="tr('Качество кодировщика QAAC')" :model-value="String(settings.qaac_encoder_quality)" :options="[{value:'0',label:'0 · Быстро'},{value:'1',label:'1 · Баланс'},{value:'2',label:'2 · Максимум'}]" @update:model-value="settings.qaac_encoder_quality=Number($event)"/></div><small class="muted">{{tr("TVBR используется при задержке M4A и как значение по умолчанию при выборе TVBR. Качество алгоритма — для всех операций QAAC. FFmpeg декодирует вход в PCM, QAAC кодирует AAC в M4A. Нужен Apple CoreAudioToolbox соответствующей разрядности; рекомендуется QAAC 2.87+ (исправления длинных путей и зависаний на FLAC), предпочтительно 2.89. Обновление QAAC само по себе не требует изменения TVBR или битрейта.")}}</small></section>
     <section class="panel preferences"><h2><Music :size="18"/> FFmpeg</h2><div class="audio-settings-grid"><div class="pref-row"><label for="mp3-quality">MP3 VBR: {{tr(settings.mp3_quality)}} {{tr("(0 — наилучшее)")}}</label><input id="mp3-quality" type="range" min="0" max="9" v-model.number="settings.mp3_quality" :style="{'--range-fill':(settings.mp3_quality/9*100)+'%'}"/></div><div class="pref-row"><label for="vorbis-quality">OGG Vorbis: {{tr(settings.vorbis_quality)}} {{tr("(10 — наилучшее)")}}</label><input id="vorbis-quality" type="range" min="0" max="10" v-model.number="settings.vorbis_quality" :style="{'--range-fill':(settings.vorbis_quality/10*100)+'%'}"/></div><AppSelect :label="tr('Битрейт AAC / AC3 по умолчанию, кбит/с')" :model-value="String(settings.ffmpeg_bitrate)" :options="[32,40,48,56,64,80,96,112,128,160,192,224,256,320,384,448,512,576,640].map(n=>({value:String(n),label:String(n)}))" @update:model-value="settings.ffmpeg_bitrate=Number($event)"/><label class="pref-row">{{tr("AAC VBR по умолчанию (1–5)")}}<input type="number" min="1" max="5" v-model.number="settings.ffmpeg_aac_quality" placeholder="2"/></label></div><small class="muted">{{tr("MP3 и OGG используют указанные качества при ненулевой задержке. Битрейт и AAC VBR — начальные значения кодирования, ручной выбор имеет приоритет.")}}</small></section>
    </template>
    <section v-else class="panel preferences"><h2><Palette :size="18"/> {{tr("Внешний вид")}}</h2><div class="appearance-toggle"><button :class="appearance==='dark'?'primary':'secondary'" :aria-pressed="appearance==='dark'" @click="changeAppearance('dark')"><Moon :size="18"/> {{tr("Тёмная")}}</button><button :class="appearance==='light'?'primary':'secondary'" :aria-pressed="appearance==='light'" @click="changeAppearance('light')"><Sun :size="18"/> {{tr("Светлая")}}</button></div><AppSelect :label="tr('Плавные переходы')" :model-value="motionPreference" :options="[{value:'on',label:'Включены'},{value:'system',label:'Как в системе'},{value:'off',label:'Выключены'}]" @update:model-value="setMotion"/><h2>{{tr("Акцентный цвет")}}</h2><div class="theme-swatches"><button v-for="t in themes" :key="t.id" class="theme-swatch" :style="{'--swatch':appearance==='dark'?t.color:t.light}" :aria-label="tr(t.name)" :data-tooltip="tr(t.name)" :aria-pressed="theme===t.id" @click="theme=setTheme(t.id)"><Check v-if="theme===t.id" :size="19" :stroke-width="2.5"/></button></div><small class="muted">{{tr("В каждой теме своя палитра. Цвет и режим сохраняются для следующего запуска.")}}</small></section>
    <div class="save settings-save"><button class="primary" :disabled="running||checkingTools||savingSettings||!ready" @click="save"><RefreshCw v-if="savingSettings" class="spinning" :size="16"/>{{tr(savingSettings?'Сохранение…':'Сохранить настройки')}}</button><Transition name="settings-feedback"><span v-if="notice" role="status">{{tr(notice)}}</span></Transition></div>
   </template>
   <KeepAlive><component :is="syncComponent" v-if="page==='sync'&&syncComponent" ref="syncPane" @transfer="transferDelay" :settings="settings" :ready="ready" @busy="childBusy=$event"/></KeepAlive>
    <KeepAlive><component :is="muxComponent" v-if="page==='mux'&&muxComponent" ref="muxPane" :settings="settings" :ready="ready" :expert-mode="expertMode" @busy="childBusy=$event"/></KeepAlive>
   <KeepAlive><component :is="toolsComponent" v-if="activeKind&&toolsComponent" ref="toolPane" v-model:folder-list="folderDelayList" :key="activeKind" :page="page" :kind="activeKind" :settings="settings" :ready="ready" :expert-mode="expertMode" @busy="childBusy=$event" @operation="setOperation"/></KeepAlive>
  </div>
 </main>
 <div v-if="dragging&&canDrop" class="drop-overlay" aria-live="polite"><div><Upload :size="36"/><strong>{{tr(batchActive?'Отпустите папку':'Отпустите файл или папку')}}</strong><span>{{tr("Источник будет добавлен в текущую операцию")}}</span></div></div>
</div>
</template>

