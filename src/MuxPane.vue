<script setup lang="ts">
import LogToggle from './LogToggle.vue';
import {t as tr} from './i18n';
import {notify,notifyCount,notifyFinished,prepareOperationSound} from './notifications';
import {removeMatchAt,trimPadding} from './muxMatching';
import MuxRunControls from './MuxRunControls.vue';

import {cancelTabMotion,changeWithMotion} from './tabMotion';
import {computed,ref,reactive,watch,onMounted,onBeforeUnmount,onDeactivated,nextTick} from 'vue';
import {invoke} from '@tauri-apps/api/core';
import {listen,type UnlistenFn} from '@tauri-apps/api/event';
import {dialogKey,openRemembered,saveRemembered,rememberDialogFolder} from './dialogPaths';
import {Film,Music,Subtitles,BookOpen,Paperclip,Settings,FolderOpen,Files,Plus,X,ArrowUp,ArrowDown,ChevronsUp,ChevronsDown,Layers,RefreshCw,ChevronRight,Pause,Square,Download,Info,Trash2,LoaderCircle,AlertCircle,CheckCircle2,Clock,ListChecks} from 'lucide-vue-next';
import AppSelect from './AppSelect.vue';
import SignedDelay from './SignedDelay.vue';
import OperationHelp from './OperationHelp.vue';
import MuxMultiSelect from './MuxMultiSelect.vue';
import MuxSettings from './MuxSettings.vue';
import MuxJobOptions,{type JobGroup} from './MuxJobOptions.vue';
import {attachmentAssignment,parseEpisodeRange} from './episodeRange';
import {extensions,languages,fpsOptions,compressions,readPreferences,favoriteOptions,type MuxPreferences,type Profile} from './muxOptions';
const props=defineProps<{settings:object;ready:boolean;expertMode?:boolean}>();
const emit=defineEmits<{busy:[boolean]}>();
type Options={language:string;name:string;default:boolean;forced:boolean;commentary:boolean;delay:number;compression:string;position:number};
type Track={id:number;type:string;codec:string;name:string;language:string;default:boolean;forced:boolean;commentary:boolean};
type Edit=Omit<Track,'type'|'codec'>&{keep:boolean};
type Video={path:string;edits:Edit[]};
type Group={kind:string;sourcePath:string;extensionFilter:string;files:(string|null)[];options:Options;overrides:(Options|null)[]};
type Job={input:string;output:string;args:string[];warning:string|null;input_size?:number;audio_count?:number};
type Event={input:string;status:string;message:string;done:number;total:number;output_size?:number};
const base=(kind:string):Options=>({language:'',name:'',default:kind==='audio',forced:false,commentary:false,delay:0,compression:'none',position:0});
const group=(kind:string):Group=>({kind,sourcePath:'',extensionFilter:'',files:[],options:base(kind),overrides:[]});
const tabs=[{id:'video',label:'Видео',icon:Film},{id:'audio',label:'Аудио',icon:Music},{id:'subtitles',label:'Субтитры',icon:Subtitles},{id:'chapters',label:'Главы',icon:BookOpen},{id:'attachment',label:'Вложения',icon:Paperclip},{id:'mux',label:'Объединение',icon:Settings}];
const tab=ref('video'),videoSelection=ref(-1),matchSelection=ref(-1),groupIndex=ref(0),attachmentScope=ref("all"),attachmentRange=ref(""),attachmentFiles=ref<string[]>([]);
const req=reactive({videos:[] as Video[],groups:[group('audio'),group('subtitles')],chapters:[] as (string|null)[],destination:'',remove_audio:false,remove_subtitles:false,audio_keep:'',subtitle_keep:'',audio_default:'',subtitle_default:'',audio_forced:'',subtitle_forced:'',discard_chapters:false,discard_attachments:false,dedup_attachments:true,title_mode:localStorage.getItem('dub-mux-title-mode')==='remove'?'remove':'keep',title:'',no_date:false,source_compression:'none',video_name:null as string|null,video_language:null as string|null,fps:'',abort_on_error:true,remove_crc:false,add_crc:false,keep_log:false,require_audio:true,filename_template:''});
watch(()=>req.title_mode,mode=>localStorage.setItem("dub-mux-title-mode",mode==="remove"?"remove":"keep"));
watch(()=>req.add_crc,enabled=>{if(enabled)req.remove_crc=true;});
const source=reactive<Record<string,string>>({video:'',audio:'',subtitles:'',chapters:'',attachment:''});
const filters=reactive<Record<string,string>>({video:'',audio:'',subtitles:'',chapters:'',attachment:''});
const manualFilters=new Set<string>(),manualGroupFilters=new WeakSet<Group>(),manualLanguages=new WeakSet<Group>();
const activeGroups=computed(()=>req.groups.filter(g=>g.kind===tab.value));
const activeGroup=computed(()=>activeGroups.value[groupIndex.value]);
const currentSource=computed({get:()=>activeGroup.value?.sourcePath??source[tab.value]??'',set:(v:string)=>{if(activeGroup.value)activeGroup.value.sourcePath=v;source[tab.value]=v;}});
const currentFilter=computed({get:()=>activeGroup.value?.extensionFilter??filters[tab.value]??'',set:(v:string)=>{if(activeGroup.value){activeGroup.value.extensionFilter=v;manualGroupFilters.add(activeGroup.value);}else{filters[tab.value]=v;manualFilters.add(tab.value);}}});
const matchFiles=computed(()=>(tab.value==='chapters'?req.chapters:activeGroup.value?.files)??[]);
const attachFiles=attachmentFiles;
const attachmentView=ref<'shared'|'individual'>('shared');
const attachmentExpert=ref(false),attachmentConfirm=ref(false),rememberAttachmentMode=ref(false),attachmentVideo=ref('');
const individualAttachments=reactive<Record<string,string[]>>({});
const expertVideos=computed(()=>req.videos.map((v,i)=>({value:v.path,label:(i+1)+'. '+name(v.path)+' · '+(individualAttachments[v.path]?.length??0)+' влож.'})));
const individualView=computed(()=>attachmentExpert.value&&attachmentView.value==='individual');
const individualCount=computed(()=>Object.values(individualAttachments).reduce((n,files)=>n+files.length,0));
watch(attachmentExpert,()=>{attachmentView.value='shared';});
const selectedAttachments=computed(()=>individualAttachments[attachmentVideo.value]??[]);
const expertCount=computed(()=>req.videos.filter(v=>individualAttachments[v.path]?.length).length);
watch(()=>req.videos.map(v=>v.path),paths=>{
 const set=new Set(paths);
 for(const key of Object.keys(individualAttachments))if(!set.has(key))delete individualAttachments[key];
 for(const key of Object.keys(metadata.value))if(!set.has(key))delete metadata.value[key];
 for(const path of metadataDetails.keys())if(!set.has(path))metadataDetails.delete(path);
 if(!set.has(attachmentVideo.value))attachmentVideo.value=paths[0]??'';
});
function toggleAttachmentExpert(e:globalThis.Event){
 const input=e.target as HTMLInputElement;
 if(!input.checked){attachmentExpert.value=false;notify('Режим индивидуальных вложений отключён');return;}
 if(localStorage.getItem('dub-attachment-expert-skip')==='true'){attachmentExpert.value=true;notify('Режим индивидуальных вложений включён');return;}
 input.checked=false;rememberAttachmentMode.value=false;attachmentConfirm.value=true;
}
function enableAttachmentExpert(){if(rememberAttachmentMode.value)localStorage.setItem('dub-attachment-expert-skip','true');attachmentExpert.value=true;attachmentConfirm.value=false;notify('Режим индивидуальных вложений включён');}
async function chooseIndividual(directory:boolean){
 const video=attachmentVideo.value;if(!video||queueLocked.value||loading.value)return;
 try{const p=await openRemembered(dialogKey('mux.attachment.individual'),{directory,multiple:!directory});if(p)await loadIndividualPaths(Array.isArray(p)?p:[p],video);}catch(e){error.value=String(e);}
}
async function loadIndividualPaths(paths:string[],video=attachmentVideo.value){
 if(!video||queueLocked.value||loading.value||busy.value||!paths.length)return;
 loading.value=true;error.value='';
 try{
 const list:string[]=[];for(const path of paths)list.push(...await invoke<string[]>('mux_list',{path,kind:'attachment',filter:''}));
 if(!list.length)throw Error('В папке нет файлов вложений');
 if(req.videos.some(v=>v.path===video)){const previous=individualAttachments[video]??[];const updated=[...new Set([...previous,...list])];individualAttachments[video]=updated;notifyCount('Добавлено вложений',updated.length-previous.length);}
 }catch(e){error.value=String(e);}finally{loading.value=false;}
}
function removeIndividual(path:string){const list=individualAttachments[attachmentVideo.value];if(list){individualAttachments[attachmentVideo.value]=list.filter(x=>x!==path);notify('Вложение удалено');}}
let attachmentFocus:HTMLElement|null=null;
watch(attachmentConfirm,async opened=>{if(opened){attachmentFocus=document.activeElement as HTMLElement;await nextTick();document.querySelector<HTMLElement>('.attachment-confirm .primary')?.focus();}else{await nextTick();if(attachmentFocus?.isConnected)attachmentFocus.focus();attachmentFocus=null;}});
function attachmentModalKeys(e:KeyboardEvent){if(e.key==='Escape'){e.preventDefault();attachmentConfirm.value=false;}if(e.key==='Tab'){const els=[...document.querySelectorAll<HTMLElement>('.attachment-confirm button,.attachment-confirm input')];if(e.shiftKey&&document.activeElement===els[0]){e.preventDefault();els.at(-1)?.focus();}else if(!e.shiftKey&&document.activeElement===els.at(-1)){e.preventDefault();els[0]?.focus();}}}

const attachmentTargets=computed(()=>parseEpisodeRange(attachmentRange.value,req.videos.length));
const attachmentError=computed(()=>attachFiles.value.length&&attachmentScope.value==='selected'&&!attachmentTargets.value.ok?attachmentTargets.value.error:'');
const busy=ref(false),loading=ref(false),stopping=ref(false),paused=ref(false),pausePending=ref(false),error=ref(''),jobs=ref<Job[]>([]),selected=ref<string[]>([]),events=ref<Record<string,Event>>({}),logs=ref<string[]>([]),progress=ref(0),total=ref(0),logPanel=ref<HTMLElement|null>(null);
const logExpanded=ref(true);
const hasRun=ref(false);
const queueLocked=computed(()=>jobs.value.length>0&&!hasRun.value);
const queuedSettings=ref<object|null>(null),queuedRequest=ref<ReturnType<typeof toRequest>|null>(null);
const info=ref<{tracks:Track[];attachments:string[];details:unknown}|null>(null),infoIndex=ref(-1),showDetails=ref(false),showOld=ref(false);
const preferences=ref(readPreferences()),profileIndex=ref(preferences.value.defaultIndex),settingsOpen=ref(preferences.value.ask),startupProfile=ref(preferences.value.ask);
const sessionProfile=ref<Profile>(JSON.parse(JSON.stringify(preferences.value.profiles[profileIndex.value])));
const effectiveSettings=computed(()=>{const s=props.settings as {tools?:Record<string,string>};return sessionProfile.value.toolMode==='custom'?{...s,tools:{...s.tools,mkvmerge:sessionProfile.value.mkvmerge}}:s;});
function applyProfile(p:Profile,initial=false){
 sessionProfile.value=JSON.parse(JSON.stringify(p));
 for(const key of Object.keys(source)){if(initial||!source[key])source[key]=p.dirs[key]??'';if(!manualFilters.has(key))filters[key]=p.formats[key]??'';}
 for(const g of req.groups){if(!g.files.some(Boolean)&&(initial||!g.sourcePath))g.sourcePath=p.dirs[g.kind]??'';if(!manualGroupFilters.has(g))g.extensionFilter=p.formats[g.kind]??'';if(!manualLanguages.has(g))g.options.language=(g.kind==='audio'?p.audioLanguage:p.subtitleLanguage).replace(/^und$/,'');}
 if(initial||!req.destination)req.destination=p.dirs.destination??'';
 req.source_compression=p.compression;req.no_date=p.noDate;
 jobs.value=[];selected.value=[];events.value={};progress.value=total.value=0;
}
applyProfile(sessionProfile.value,true);
function savePreferences(value:MuxPreferences,index:number,apply:boolean){
 try{localStorage.setItem('dub-mux-settings-v1',JSON.stringify(value));}catch(e){error.value='Не удалось сохранить настройки: '+String(e);return;}
 preferences.value=value;profileIndex.value=index;if(apply||startupProfile.value)applyProfile(value.profiles[index]!);
 settingsOpen.value=false;startupProfile.value=false;notify(apply?'Настройки MKV Merge применены':'Настройки MKV Merge сохранены');if(tab.value==='mux')void loadMetadata(true);
}
const groupOptions=computed(()=>[...activeGroups.value.map((_,i)=>({value:String(i),label:(tab.value==='audio'?'Аудио':'Субтитры')+' '+(i+1)})),{value:'new',label:'+ Новая группа'}]);
function pickGroup(v:string){if(v==='new')addGroup();else groupIndex.value=Number(v);}
const trackLanguages=computed(()=>favoriteOptions(tab.value==='audio'?sessionProfile.value.audioLanguages:sessionProfile.value.subtitleLanguages));
const customFPS=ref(false),customVideoLanguage=ref(false);
const fpsChoice=computed(()=>customFPS.value?'custom':req.fps);
function chooseFPS(v:string){customFPS.value=v==='custom';req.fps=customFPS.value?(req.fps||'24'):v;}
type VideoInfo={tracks:Track[];attachments:string[];details:unknown};
const metadata=ref<Record<string,Track[]>>({}),metadataLoading=ref(false),metadataRefreshing=ref(false),metadataError=ref('');
const metadataDetails=new Map<string,VideoInfo>(),metadataFailures=ref<Record<string,string>>({});
let metadataGeneration=0;
const sourceTracks=computed(()=>req.videos.flatMap(v=>metadata.value[v.path]??[]));
const positionOptions=computed(()=>[{value:'0',label:'В конец'},{value:'1',label:'Первым'},...Array.from({length:Math.max(6,req.groups.length+2,...req.videos.map(v=>(metadata.value[v.path]??[]).filter(t=>tab.value==='mux'?t.type==='audio'||t.type==='subtitles':t.type===tab.value).length))},(_,i)=>({value:String(i+2),label:'После '+(i+1)+'-й (позиция '+(i+2)+')'}))]);
const nameToken=(n:string)=>'name:'+Array.from(new TextEncoder().encode(n),b=>b.toString(16).padStart(2,'0')).join('');
const languageName=(code:string)=>languages.find(l=>l.value===({ger:'deu',fre:'fra',chi:'zho',cze:'ces',dut:'nld'} as Record<string,string>)[code]||l.value===code)?.label??code;
function sourceOptions(kind:string){
 const tracks=sourceTracks.value.filter(t=>t.type===kind), unique=<T,>(a:T[])=>[...new Set(a)];
 return [...unique(tracks.map(t=>t.id)).sort((a,b)=>a-b).map(id=>({value:String(id),label:'ID '+id,group:'Дорожки'})),
 ...unique(tracks.map(t=>t.language||'und')).sort().map(code=>({value:code,label:languageName(code),group:'Язык'})),
 ...unique(tracks.map(t=>t.name).filter(Boolean)).sort((a,b)=>a.localeCompare(b,'ru')).map(n=>({value:nameToken(n),label:n,group:'Название дорожки'}))];
}
const audioSourceOptions=computed(()=>sourceOptions('audio')),subtitleSourceOptions=computed(()=>sourceOptions('subtitles'));
const audioKeep=computed({get:()=>req.remove_audio?'__discard__':req.audio_keep,set:(v:string)=>{req.remove_audio=v==='__discard__';req.audio_keep=req.remove_audio?'':v;}});
const subtitleKeep=computed({get:()=>req.remove_subtitles?'__discard__':req.subtitle_keep,set:(v:string)=>{req.remove_subtitles=v==='__discard__';req.subtitle_keep=req.remove_subtitles?'':v;}});
function changeDefault(kind:'audio'|'subtitle',value:string){req[`${kind}_default`]=value;req[`${kind}_forced`]='';}

async function loadMetadata(force=false){
 const generation=++metadataGeneration;metadataLoading.value=true;metadataError.value='';metadataFailures.value={};
 const paths=req.videos.map(v=>v.path).filter(path=>force||!metadataDetails.has(path));metadataRefreshing.value=force&&paths.some(path=>metadataDetails.has(path));const settings=JSON.parse(JSON.stringify(effectiveSettings.value));
 try{
  // Bounded concurrent inspection: each result is committed as soon as it arrives.
  let index=0;
  async function worker(){
   while(generation===metadataGeneration&&index<paths.length){
    const path=paths[index++]!;
    if(!req.videos.some(v=>v.path===path))continue;
    try{
     const data=await invoke<VideoInfo>('mux_inspect',{path,settings});
     if(generation!==metadataGeneration||!req.videos.some(v=>v.path===path))continue;
     const old=metadataDetails.get(path);
     if(old&&JSON.stringify(old.tracks)!==JSON.stringify(data.tracks)){const v=req.videos.find(v=>v.path===path);if(v)v.edits=[];}
     metadataDetails.set(path,data);metadata.value[path]=data.tracks;
    }catch(e){if(generation===metadataGeneration&&req.videos.some(v=>v.path===path)){metadataFailures.value[path]=String(e);metadataDetails.delete(path);delete metadata.value[path];}}
   }
  }
  await Promise.all(Array.from({length:Math.min(4,paths.length)},()=>worker()));
  if(generation!==metadataGeneration)return;
  metadataError.value=Object.keys(metadataFailures.value).length?'Не удалось прочитать дорожки некоторых видео. Проверьте проблемные файлы или обновите список.':'';
  if(!metadataError.value&&!jobs.value.length&&!busy.value&&!loading.value){
   for(const kind of ['audio','subtitle'] as const){const valid=new Set(sourceOptions(kind==='audio'?'audio':'subtitles').map(o=>o.value));for(const suffix of ['keep','default','forced'] as const){const key=kind+'_'+suffix as 'audio_keep'|'audio_default'|'audio_forced'|'subtitle_keep'|'subtitle_default'|'subtitle_forced';req[key]=req[key].split(',').filter(v=>valid.has(v)).join(',');}}
  }
 }finally{if(generation===metadataGeneration){metadataLoading.value=false;metadataRefreshing.value=false;}}
}
let preserveQueue=false;
function clearAllJobs(){hasRun.value=false;queuedSettings.value=null;queuedRequest.value=null;jobs.value=[];selected.value=[];events.value={};jobPercent.value={};progress.value=total.value=0;}
watch([req,attachFiles,attachmentScope,attachmentRange,individualAttachments,attachmentExpert],()=>{if(!busy.value&&!preserveQueue){hasRun.value=false;queuedSettings.value=null;queuedRequest.value=null;jobs.value=[];selected.value=[];events.value={};jobPercent.value={};progress.value=total.value=0;}},{deep:true});
watch([tab,groupIndex],()=>{matchSelection.value=-1;});
function selectTab(id:string){if(tab.value===id){cancelTabMotion();return;}changeWithMotion(()=>{info.value=null;showOld.value=false;tab.value=id;groupIndex.value=0;if(id==='mux'&&!queueLocked.value&&!metadataLoading.value&&req.videos.some(v=>!metadata.value[v.path]))void loadMetadata();});}
function selectAttachmentView(id:'shared'|'individual'){if(attachmentView.value!==id)changeWithMotion(()=>attachmentView.value=id);else cancelTabMotion();}
function addGroup(){const g=group(tab.value);g.extensionFilter=sessionProfile.value.formats[tab.value]??'';g.sourcePath=sessionProfile.value.dirs[tab.value]??'';g.options.language=(tab.value==='audio'?sessionProfile.value.audioLanguage:sessionProfile.value.subtitleLanguage).replace(/^und$/,'');req.groups.push(g);groupIndex.value=activeGroups.value.length-1;notify('Создана новая группа дорожек');}
function deleteGroup(){const g=activeGroup.value;if(!g)return;const i=req.groups.indexOf(g);req.groups.splice(i,1);if(!req.groups.some(x=>x.kind===tab.value)){addGroup();notify('Группа очищена');}else{notify('Группа удалена');}groupIndex.value=Math.max(0,groupIndex.value-1);}
function name(path:string|null|undefined){return path?.split(/[\\/]/).pop()??'—';}
function rowCount(){return Math.max(req.videos.length,matchFiles.value.length)}
function swap<T>(list:T[],a:number,b:number){if(a<0||b<0||a>=list.length||b>=list.length)return;[list[a],list[b]]=[list[b]!,list[a]!];}
function moveVideo(step:number){if(queueLocked.value||loading.value||busy.value)return;const i=videoSelection.value,j=i+step;if(i<0||j<0||j>=req.videos.length)return;swap(req.videos,i,j);videoSelection.value=j;info.value=null;showOld.value=false;notify('Порядок видео изменён');}
function removeVideo(i:number){if(queueLocked.value||loading.value||busy.value)return;const path=req.videos[i]?.path;if(path){delete metadata.value[path];delete metadataFailures.value[path];metadataDetails.delete(path);if(!Object.keys(metadataFailures.value).length)metadataError.value='';}req.videos.splice(i,1);videoSelection.value=-1;info.value=null;showOld.value=false;notify('Видео удалено');}
function moveMatch(step:number){if(queueLocked.value||loading.value||busy.value)return;const i=matchSelection.value,j=i+step;const files=matchFiles.value;if(i<0||j<0||j>=rowCount())return;while(files.length<rowCount())files.push(null);swap(files,i,j);if(activeGroup.value){const overrides=activeGroup.value.overrides;while(overrides.length<files.length)overrides.push(null);swap(overrides,i,j);}trimPadding(files,activeGroup.value?.overrides);matchSelection.value=Math.min(j,rowCount()-1);notify('Порядок дорожек изменён');}
function moveMatchEdge(end:boolean){if(queueLocked.value||loading.value||busy.value)return;const i=matchSelection.value,n=rowCount(),j=end?n-1:0;if(i<0||i===j||n<2)return;const files=matchFiles.value;while(files.length<n)files.push(null);const [file]=files.splice(i,1);files.splice(j,0,file??null);if(activeGroup.value){const list=activeGroup.value.overrides;while(list.length<n)list.push(null);const [o]=list.splice(i,1);list.splice(j,0,o??null);}trimPadding(files,activeGroup.value?.overrides);matchSelection.value=Math.min(j,rowCount()-1);notify('Порядок дорожек изменён');}
function removeMatch(i:number){if(queueLocked.value||loading.value||busy.value||i<0||!matchFiles.value[i])return;removeMatchAt(matchFiles.value,i,activeGroup.value?.overrides);matchSelection.value=Math.min(i,rowCount()-1);notify('Соответствие удалено');}
function clearCurrent(){if(tab.value==='video'){++metadataGeneration;metadataLoading.value=false;metadataRefreshing.value=false;metadata.value={};metadataFailures.value={};metadataDetails.clear();metadataError.value='';req.videos=[];req.chapters=[];for(const g of req.groups){g.files=[];g.overrides=[];}videoSelection.value=-1;info.value=null;showOld.value=false;}else if(tab.value==='attachment'){attachFiles.value.splice(0);}else{matchFiles.value.splice(0);if(activeGroup.value)activeGroup.value.overrides=[];}currentSource.value='';notify('Список очищен');}
function assign(paths:string[],append=false,refresh=false){
 if(tab.value==='video'){const previous=new Map(req.videos.map(v=>[v.path,v]));const present=new Set(paths);const vs=append?[...req.videos]:refresh?req.videos.filter(v=>present.has(v.path)):[];for(const path of paths)if(!vs.some(v=>v.path===path))vs.push(previous.get(path)??{path,edits:[]});if(!append&&!refresh){req.chapters=[];for(const g of req.groups){g.files=[];g.overrides=[];}}req.videos=vs;info.value=null;showOld.value=false;}
 else if(tab.value==='attachment'){const target=attachFiles.value;if(!append)target.splice(0);for(const p of paths)if(!target.includes(p))target.push(p);}
 else if(tab.value==='chapters'){req.chapters=append?[...req.chapters,...paths]:paths;}
 else if(activeGroup.value){activeGroup.value.files=append?[...activeGroup.value.files,...paths]:paths;if(!append)activeGroup.value.overrides=[];}
}
async function loadPath(paths:string[],append=false,refresh=false){
 if(paths.length===0||busy.value||loading.value||queueLocked.value||tab.value==='mux')return;
 loading.value=true;error.value='';
 try{
  const result:string[]=[];
  for(const path of paths)result.push(...await invoke<string[]>('mux_list',{path,kind:tab.value,filter:currentFilter.value}));
  if(!result.length&&!refresh)throw Error('Нет подходящих файлов');
  const files=[...new Set(result)];
  const before=tab.value==='video'?req.videos.length:tab.value==='attachment'?attachFiles.value.length:matchFiles.value.filter(Boolean).length;
  assign(files,append,refresh);
  const after=tab.value==='video'?req.videos.length:tab.value==='attachment'?attachFiles.value.length:matchFiles.value.filter(Boolean).length;
  const labels:Record<string,string>={video:'Видеофайлов добавлено',audio:'Аудиодорожек добавлено',subtitles:'Файлов субтитров добавлено',chapters:'Файлов глав добавлено',attachment:'Добавлено вложений'};
  notifyCount(labels[tab.value]??'Файлов добавлено',append?Math.max(0,after-before):after);
  if(result.length)rememberDialogFolder(dialogKey('mux.source.'+tab.value),result[0]!);currentSource.value=paths.length===1?paths[0]!:paths.join(' ; ');if(tab.value==='video')void loadMetadata(true);
 }catch(e){error.value=String(e)}finally{loading.value=false;}
}
async function choose(directory:boolean){try{const p=await openRemembered(dialogKey('mux.source.'+tab.value),{directory,multiple:!directory},currentSource.value.split(' ; ')[0]);if(p)await loadPath(Array.isArray(p)?p:[p],!directory,directory&&p===currentSource.value);}catch(e){error.value=String(e)}}
function setDestination(path:string){req.destination=path;error.value='';rememberDialogFolder(dialogKey('mux.destination'),path,true);notify('Папка результата выбрана');}
async function chooseDestination(){try{const p=await openRemembered(dialogKey('mux.destination'),{directory:true,multiple:false},req.destination);if(typeof p==='string'&&!busy.value&&!loading.value&&!queueLocked.value)setDestination(p);}catch(e){error.value=String(e)}}
async function dropDestinationFolder(paths:string[]){
 if(!canAcceptDrop.value||tab.value!=='mux')return;
 if(paths.length!==1){error.value='Перетащите одну папку результата.';return;}
 loading.value=true;error.value='';
 try{
  if(!await invoke<boolean>('is_existing_directory',{path:paths[0]})){error.value='Перетащите существующую папку, а не файл.';return;}
  if(tab.value==='mux'&&!busy.value&&!queueLocked.value)setDestination(paths[0]!);
 }catch(e){error.value=String(e);}finally{loading.value=false;}
}
async function chooseMatch(i:number){try{const p=await openRemembered(dialogKey('mux.match.'+tab.value),{multiple:false},matchFiles.value[i]??'');if(typeof p==='string'){const r=await invoke<string[]>('mux_list',{path:p,kind:tab.value,filter:currentFilter.value});if(!r.length)throw Error('Формат не поддерживается');matchFiles.value[i]=r[0]!;if(activeGroup.value)activeGroup.value.overrides[i]=null;notify('Файл сопоставлен');}}catch(e){error.value=String(e)}}
async function inspectVideo(i:number,edit=false){
 if(i<0||loading.value)return;
 const video=req.videos[i];if(!video)return;
 const cached=metadataDetails.get(video.path);
 if(!cached&&metadataLoading.value&&!metadataFailures.value[video.path])return;
 error.value='';
 try{
  const data=cached??await invoke<VideoInfo>('mux_inspect',{path:video.path,settings:effectiveSettings.value});
  if(req.videos[i]?.path!==video.path||tab.value!=='video')return;
  metadataDetails.set(video.path,data);metadata.value[video.path]=data.tracks;delete metadataFailures.value[video.path];
  if(!Object.keys(metadataFailures.value).length)metadataError.value='';
  info.value=data;infoIndex.value=i;showDetails.value=false;showOld.value=edit;
  if(edit&&video.edits.length===0)video.edits=data.tracks.map(t=>({id:t.id,keep:true,name:t.name,language:t.language,default:t.default,forced:t.forced,commentary:t.commentary}));
 }catch(e){error.value=String(e);}
}

let infoFocus:HTMLElement|null=null;
watch(info,async value=>{if(value){infoFocus=document.activeElement as HTMLElement;await nextTick();document.querySelector<HTMLElement>('.video-info-dialog button.video-info-close')?.focus();}else{await nextTick();if(infoFocus?.isConnected)infoFocus.focus();infoFocus=null;}});
function infoModalKey(e:KeyboardEvent){if(e.key==='Escape'){e.preventDefault();info.value=null;showOld.value=false;}if(e.key==='Tab'){const els=[...document.querySelectorAll<HTMLElement>('.video-info-dialog button:not(:disabled),.video-info-dialog input:not(:disabled)')];if(e.shiftKey&&document.activeElement===els[0]){e.preventDefault();els.at(-1)?.focus();}else if(!e.shiftKey&&document.activeElement===els.at(-1)){e.preventDefault();els[0]?.focus();}}}
onDeactivated(()=>{info.value=null;showOld.value=false;attachmentConfirm.value=false;});
const currentEdits=computed(()=>req.videos[infoIndex.value]?.edits??[]);
const jobPercent=ref<Record<string,number>>({});
function toRequest(){
 const assignment=attachmentAssignment(attachFiles.value,attachmentScope.value,attachmentRange.value,req.videos.length);
 if(attachmentExpert.value)req.videos.forEach((v,i)=>{assignment.per_video_attachments[i]=[...new Set([...(assignment.per_video_attachments[i]??[]),...(individualAttachments[v.path]??[])])];});
 return {...JSON.parse(JSON.stringify(req)),...assignment};
}
async function plan(){if(loading.value||busy.value||metadataRefreshing.value||jobs.value.length)return;loading.value=true;emit('busy',true);hasRun.value=false;error.value='';jobs.value=[];jobPercent.value={};try{
 if(req.groups.some(g=>g.files.slice(req.videos.length).some(Boolean))||req.chapters.slice(req.videos.length).some(Boolean))throw Error('Есть файлы без соответствующего видео. Удалите лишние строки или добавьте видео.');
 const snapshot=JSON.parse(JSON.stringify(effectiveSettings.value)),request=toRequest();jobs.value=await invoke<Job[]>('mux_plan',{request,sourceInfo:Object.fromEntries(metadataDetails),settings:snapshot});queuedSettings.value=jobs.value.length?snapshot:null;queuedRequest.value=jobs.value.length?request:null;selected.value=jobs.value.filter(j=>!j.warning).map(j=>j.input);events.value={};progress.value=0;total.value=jobs.value.length;notify('Очередь объединения сформирована',selected.value.length===jobs.value.length?'success':'warning',selected.value.length+' / '+jobs.value.length);
 }catch(e){error.value=String(e)}finally{loading.value=false;emit('busy',false);}}
const jobDialog=ref<Job|null>(null),jobSaving=ref(false),jobError=ref(''),dialogKind=ref<'audio'|'subtitles'>('audio');
const dialogGroups=computed<JobGroup[]>(()=>{
 const row=req.videos.findIndex(v=>v.path===jobDialog.value?.input);if(row<0)return [];
 const counters:Record<string,number>={};
 return req.groups.flatMap((g,index)=>{counters[g.kind]=(counters[g.kind]??0)+1;const file=g.files[row];if(!file||g.kind!==dialogKind.value)return [];
 return [{index,kind:g.kind,label:(g.kind==='audio'?'Аудио ':'Субтитры ')+counters[g.kind],file,options:{...g.options},override:g.overrides[row]??null,languages:favoriteOptions(g.kind==='audio'?sessionProfile.value.audioLanguages:sessionProfile.value.subtitleLanguages)}];});
});
const externalCounts=computed(()=>Object.fromEntries(req.videos.map((v,row)=>[v.path,{audio:req.groups.filter(g=>g.kind==='audio'&&!!g.files[row]).length,subtitles:req.groups.filter(g=>g.kind==='subtitles'&&!!g.files[row]).length}])));
function externalCount(j:Job,kind:'audio'|'subtitles'){return externalCounts.value[j.input]?.[kind]??0;}
function openJob(j:Job,kind:'audio'|'subtitles'){if(busy.value||!externalCount(j,kind))return;dialogKind.value=kind;jobDialog.value=j;jobError.value='';}
async function saveJobOptions(changes:{index:number;options:Options|null}[]){
 if(!jobDialog.value||jobSaving.value||busy.value||events.value[jobDialog.value.input]?.status==='done')return;if(!changes.length){jobDialog.value=null;return;}
 const input=jobDialog.value.input,row=req.videos.findIndex(v=>v.path===input);if(row<0)return;
 jobSaving.value=true;jobError.value='';
 try{const candidate=JSON.parse(JSON.stringify(queuedRequest.value??toRequest()));for(const c of changes){candidate.groups[c.index].overrides[row]=c.options;}
 for(const c of changes)if(c.options&&(!Number.isSafeInteger(c.options.delay)||Math.abs(c.options.delay)>3600000))throw Error(tr("Задержка должна быть от -3600000 до 3600000 мс"));
 preserveQueue=true;queuedRequest.value=candidate;for(const c of changes)req.groups[c.index]!.overrides[row]=c.options;await nextTick();preserveQueue=false;jobDialog.value=null;notify('Параметры задания применены');
 }catch(e){jobError.value=String(e);}finally{preserveQueue=false;jobSaving.value=false;}
}
async function start(){
 if(busy.value||loading.value||!selected.value.length||!jobs.value.length)return;
 const ids=jobs.value.filter(j=>selected.value.includes(j.input)&&events.value[j.input]?.status!=='done').map(j=>j.input);
 if(!ids.length)return;
 prepareOperationSound(()=>busy.value&&!stopping.value&&!paused.value);busy.value=true;paused.value=false;pausePending.value=false;stopping.value=false;emit('busy',true);notify('Объединение запущено','info',String(ids.length));error.value='';logs.value=[];progress.value=0;total.value=ids.length;
 for(const id of ids){delete events.value[id];jobPercent.value[id]=0;}
 events.value[ids[0]!]={input:ids[0]!,status:'preparing',message:'Проверка дорожек задания',done:0,total:ids.length};
 try{await invoke('mux_run',{request:queuedRequest.value??toRequest(),settings:queuedSettings.value??effectiveSettings.value,selected:ids});}
 catch(e){error.value=String(e);for(const id of ids)if(['preparing','running','finalizing'].includes(events.value[id]?.status??''))events.value[id]={input:id,status:'failed',message:String(e),done:progress.value,total:total.value};}
 finally{
  const completed=ids.filter(id=>events.value[id]?.status==='done').length,failed=ids.filter(id=>events.value[id]?.status==='failed').length;
  const stopped=stopping.value,hadError=!!error.value||failed>0;
  selected.value=selected.value.filter(p=>events.value[p]?.status!=='done');hasRun.value=true;busy.value=false;paused.value=false;pausePending.value=false;stopping.value=false;emit('busy',false);
  notifyFinished(hadError?'Объединение завершено с ошибками':stopped?'Объединение остановлено':completed===ids.length?'Объединение завершено':'Объединение не завершено',hadError?'error':stopped||completed!==ids.length?'warning':'success',completed+' / '+ids.length);
 }
}
async function togglePause(){
 if(!busy.value||stopping.value||pausePending.value)return;
 const next=!paused.value;pausePending.value=true;
 try{await invoke('mux_pause',{paused:next});if(busy.value&&!stopping.value){paused.value=next;notify(next?'Пауза после текущего файла':'Объединение продолжено','info');}}
 catch(e){error.value=String(e);}finally{pausePending.value=false;}
}
async function stop(){if(!busy.value||stopping.value)return;stopping.value=true;try{await invoke('cancel_tasks');if(busy.value)notify('Запрошена остановка','info');}catch(e){error.value=String(e);stopping.value=false;}}
async function saveLog(){try{const path=await saveRemembered(dialogKey('mux.log'),{defaultPath:'mkv-merge-log.txt',filters:[{name:'Log',extensions:['txt']}]});if(path){await invoke('save_reference',{path,content:logs.value.join('\r\n')});notify('Журнал сохранён');}}catch(e){error.value=String(e)}}
function toggleJob(id:string){const i=selected.value.indexOf(id);if(i>=0)selected.value.splice(i,1);else selected.value.push(id);}
const selectableJobs=computed(()=>jobs.value.filter(j=>!j.warning&&events.value[j.input]?.status!=='done'));
const isChosen=computed(()=>selectableJobs.value.length>0&&selectableJobs.value.every(j=>selected.value.includes(j.input)));
function allJobs(){selected.value=isChosen.value?[]:jobs.value.filter(j=>!j.warning&&events.value[j.input]?.status!=='done').map(j=>j.input);}
function size(n:number|undefined){return n===undefined?'—':n>=1073741824?(n/1073741824).toFixed(2)+' ГБ':(n/1048576).toFixed(1)+' МБ';}
const statusLabels:Record<string,string>={preparing:'Подготовка…',finalizing:'Сохранение…',running:'Объединение',done:'Готово',failed:'Ошибка',cancelled:'Отменено'};
const unlisten:UnlistenFn[]=[];
onMounted(async()=>{try{unlisten.push(await listen<Event>('mux-job',e=>{if(!busy.value)return;events.value[e.payload.input]=e.payload;if(e.payload.status==='running'){jobPercent.value[e.payload.input]=0;}else if(e.payload.status==='done'){jobPercent.value[e.payload.input]=100;const j=jobs.value.find(x=>x.input===e.payload.input);if(j)j.output=e.payload.message;}progress.value=e.payload.done;total.value=e.payload.total}));unlisten.push(await listen<{input:string;percent:number}>('mux-progress',e=>{if(busy.value&&events.value[e.payload.input]?.status!=='done')jobPercent.value[e.payload.input]=Math.max(jobPercent.value[e.payload.input]??0,Math.min(99,e.payload.percent));}));unlisten.push(await listen<{message:string;error:boolean}>('mux-log',e=>{if(!busy.value)return;logs.value.push(e.payload.message);if(logs.value.length>5000)logs.value.shift();nextTick(()=>{if(logPanel.value)logPanel.value.scrollTop=logPanel.value.scrollHeight;});}));}catch(e){error.value=String(e)}});
watch(error,value=>{if(value)notify(value,'error');},{flush:'sync'});
watch(jobError,value=>{if(value)notify(value,'error');},{flush:'sync'});
onBeforeUnmount(()=>{unlisten.forEach(fn=>fn());});
const canAcceptDrop=computed(()=>(!individualView.value||tab.value!=='attachment'||!!attachmentVideo.value)&&!busy.value&&!queueLocked.value&&!loading.value&&!settingsOpen.value&&!jobDialog.value&&!info.value&&!attachmentConfirm.value);
const droppingDestination=computed(()=>tab.value==='mux');
function setSources(paths:string[]){
 if(!canAcceptDrop.value)return;
 if(droppingDestination.value)return dropDestinationFolder(paths);
 return tab.value==='attachment'&&individualView.value?loadIndividualPaths(paths):loadPath(paths,true);
}
defineExpose({setSources,canAcceptDrop,droppingDestination});

</script>
<template>
 <div class="heading with-action"><div><h1 class="heading-icon"><Layers :size="26"/> MKV Merge</h1><p>{{tr("Пакетное объединение контейнеров Matroska без перекодирования.")}}</p></div><button class="secondary" :disabled="busy||loading||queueLocked" @click="settingsOpen=true"><Settings :size="17"/> {{tr("Настройки MKV Merge")}}</button></div>
 <div class="mux-tabs" role="tablist" aria-label="MKV Merge"><button v-for="t in tabs" :key="t.id" role="tab" :aria-selected="tab===t.id" :class="tab===t.id?'primary':'secondary'" :disabled="busy||loading" @click="selectTab(t.id)"><component :is="t.icon" :size="17"/> {{tr(t.label)}}</button></div>

 <div v-if="error" class="alert" role="alert"><Info :size="18"/><span>{{tr(error)}}</span><button class="ghost" @click="error=''">{{tr("Закрыть")}}</button></div>
 <div v-if="queueLocked" class="queue-locked-hint" role="status"><Info :size="16"/> {{tr("Параметры зафиксированы. Чтобы изменить их, очистите очередь объединения.")}}</div>
 <fieldset :disabled="busy||loading||queueLocked" class="mux-fields">
   <div v-if="tab==='attachment'&&attachmentExpert" class="attachment-tabs" role="tablist" :aria-label="tr('Тип вложений')">
    <button type="button" role="tab" :aria-selected="!individualView" :class="!individualView?'primary':'secondary'" @click="selectAttachmentView('shared')"><Paperclip :size="18"/> {{tr("Общие вложения")}} <span class="attachment-tab-count">{{tr(attachFiles.length)}}</span></button>
    <button type="button" role="tab" :aria-selected="individualView" :class="individualView?'primary':'secondary'" @click="selectAttachmentView('individual')"><Files :size="18"/> {{tr("Индивидуальные вложения")}} <span class="attachment-tab-count">{{tr(individualCount)}}</span></button>
   </div>
  <section v-if="tab!=='mux'" class="source panel">

   <div v-if="tab!=='attachment'||!individualView" class="mux-source-layout" :class="{grouped:activeGroup}">
    <div v-if="activeGroup" class="mux-groupbar"><AppSelect :label="tr('Группа дорожек: ('+activeGroups.length+')')" class="mux-flex" :model-value="String(groupIndex)" :options="groupOptions" @update:model-value="pickGroup"/><button class="secondary icon-button" :data-tooltip="tr('Удалить группу')" :aria-label="tr('Удалить группу')" @click="deleteGroup"><Trash2 :size="17"/></button></div>
    <div class="mux-source-field">   <label :for="'mux-source-'+tab">{{tr("Источник")}} {{tr(tab==='video'?'видео':tab==='audio'?'аудио':tab==='subtitles'?'субтитров':tab==='chapters'?'глав':attachmentExpert?'общих вложений':'вложений')}}</label>
   <div class="source-row"><input :id="'mux-source-'+tab" v-model="currentSource" :placeholder="tr('Путь к папке или файлу')" @keydown.enter.prevent="loadPath(currentSource.split(' ; ').map(p=>p.trim()).filter(Boolean),false,true)"/><button class="secondary" @click="choose(true)"><FolderOpen :size="17"/> {{tr("Папка")}}</button><button class="secondary" @click="choose(false)"><Files :size="17"/> {{tr("Файлы")}}</button><button class="secondary icon-button" :data-tooltip="tr('Загрузить по пути')" :aria-label="tr('Загрузить по пути')" @click="loadPath(currentSource.split(' ; ').map(p=>p.trim()).filter(Boolean),false,true)"><RefreshCw :size="17" :class="{spinning:loading||(tab==='video'&&metadataLoading)}"/></button><button class="secondary icon-button" :data-tooltip="tr('Очистить список')" :aria-label="tr('Очистить список')" @click="clearCurrent"><X :size="17"/></button></div>
    </div>
   </div>
   <template v-if="tab==='video'">
    <div class="mux-option-grid mux-video-fields"><label class="mux-field">{{tr("Название видео")}}<input :value="req.video_name??''" :disabled="req.video_name===null" :placeholder="tr('Название дорожки')" @input="req.video_name=($event.target as HTMLInputElement).value"/></label><MuxMultiSelect :label="tr('Фильтр видео')" v-model="currentFilter" :options="extensions.video!"/><AppSelect :label="tr('FPS видео')" :model-value="fpsChoice" :options="[...fpsOptions,{value:'custom',label:'Другое значение…'}]" @update:model-value="chooseFPS"/><AppSelect :label="tr('Язык видео')" :model-value="customVideoLanguage?'custom':req.video_language??''" :options="[{value:'',label:'Как в источнике'},...languages,{value:'custom',label:'Другой код…'}]" @update:model-value="customVideoLanguage=$event==='custom';req.video_language=customVideoLanguage?'und':$event||null"/><label v-if="customFPS" class="mux-field">{{tr("Свой FPS")}}<input v-model="req.fps" :placeholder="tr('24.5 или 24000/1001p')"/></label><label v-if="customVideoLanguage" class="mux-field">{{tr("Код языка видео")}}<input :placeholder="tr('Например, jpn')" :value="req.video_language??''" @input="req.video_language=($event.target as HTMLInputElement).value"/></label></div><label class="option" :data-tooltip='tr("Сохранить исходное название видеодорожки. Если снять галочку, можно задать новое название или оставить его пустым.")'><input type="checkbox" :checked="req.video_name===null" @change="req.video_name=($event.target as HTMLInputElement).checked?null:''"/> {{tr("Сохранить название видео из источника")}}</label>
   </template>
   <template v-else-if="activeGroup">
    <div class="mux-track-fields" :class="{subtitles:tab==='subtitles'}"><label class="mux-field">{{tr(tab==='subtitles'?'Название субтитров':'Название дорожки')}}<input v-model="activeGroup.options.name" :placeholder="tr(tab==='subtitles'?'Например, Русские субтитры':'Например, StudioBand')"/></label><MuxMultiSelect :label="tr(tab==='audio'?'Аудиоформаты':'Форматы субтитров')" v-model="currentFilter" :options="extensions[tab]!"/><MuxMultiSelect custom :label="tr('Язык дорожки')" :model-value="activeGroup.options.language" @update:model-value="activeGroup.options.language=$event;manualLanguages.add(activeGroup)" :options="trackLanguages" :empty-label="tr('Не определён')"/><AppSelect :label="tr('Позиция')" :model-value="String(activeGroup.options.position)" :options="positionOptions" @update:model-value="activeGroup.options.position=Number($event)"/><SignedDelay compact :key="tab+'-'+groupIndex" sync :model-value="activeGroup.options.delay" @update:model-value="activeGroup.options.delay=$event??0"/><AppSelect v-if="tab==='subtitles'" :label="tr('Сжатие')" v-model="activeGroup.options.compression" :options="compressions"/></div>
    
    <div class="mux-inline"><label class="option" :data-tooltip='tr("Отмечает дорожку как предпочтительную для автоматического выбора плеером. Можно указать несколько дорожек.")'><input type="checkbox" v-model="activeGroup.options.default"/> {{tr("По умолчанию")}}</label><label class="option" :data-tooltip='tr("Помечает дорожку как принудительную. Для субтитров это может включать показ нужных реплик даже при выключенных обычных субтитрах; поведение зависит от плеера.")'><input type="checkbox" v-model="activeGroup.options.forced"/> {{tr("Форсированный")}}</label><label class="option" :data-tooltip='tr("Указывает, что дорожка содержит комментарии (например, режиссёра). Не изменяет само аудио или субтитры.")'><input type="checkbox" v-model="activeGroup.options.commentary"/> {{tr("Комментарий")}}</label></div>
   </template>
   <template v-else-if="tab==='chapters'"><MuxMultiSelect :label="tr('Форматы глав')" v-model="currentFilter" :options="extensions.chapters!"/><label class="option" :data-tooltip='tr("Удалить главы из исходного контейнера. Если добавлены новые главы, в результате останутся новые.")'><input type="checkbox" v-model="req.discard_chapters"/> {{tr("Удалить старые главы (в том числе при добавлении новых)")}}</label></template>
   <template v-if="tab==='attachment'">
    <div class="attachment-flags"><label class="option" :data-tooltip='tr("Не переносить исходные вложения MKV, например шрифты. Новые выбранные вложения будут добавлены.")'><input type="checkbox" v-model="req.discard_attachments"/> {{tr("Удалить старые вложения")}}</label><label class="option" :data-tooltip='tr("Разрешить добавление вложений с одинаковыми именами. Если выключено, дубликаты имён не добавляются.")'><input type="checkbox" :checked="!req.dedup_attachments" @change="req.dedup_attachments=!($event.target as HTMLInputElement).checked"/> {{tr("Разрешить дубликаты")}}</label><label class="option" :data-tooltip='tr("Разрешает назначать отдельные вложения каждому видео, а не только общие для всех файлов.")'><input type="checkbox" :checked="attachmentExpert" @change="toggleAttachmentExpert"/> {{tr("Экспертные настройки")}}</label></div>
    <div class="attachment-scope" v-if="attachFiles.length&&!individualView"><AppSelect :label="tr('Добавлять вложения')" v-model="attachmentScope" :options="[{value:'all',label:'Ко всем сериям'},{value:'selected',label:'К конкретным сериям'}]"/><label v-if="attachmentScope==='selected'" class="mux-field">{{tr("Номера серий")}}<input v-model="attachmentRange" placeholder="1-5, 7, 9" :aria-invalid="!!attachmentError"/></label></div>
    <small v-if="attachFiles.length&&!individualView&&attachmentScope==='selected'" :class="{'range-error':attachmentError}" role="status">{{tr(attachmentError||('Выбрано серий: '+(attachmentTargets.ok?attachmentTargets.indices.length:0)+' из '+req.videos.length))}}</small>
   </template>
   
  </section>
  <template v-if="tab==='video'">
   <section class="panel mux-table">
    <div class="section-head"><div class="section-heading-stack"><h2>{{tr("Видео")}}</h2><span class="muted" :data-tooltip="tr('Видео с прочитанными дорожками / всего видео')">{{tr(req.videos.filter(v=>metadata[v.path]).length)}} {{tr("из")}} {{tr(req.videos.length)}}</span></div><span class="spacer"/><button class="secondary icon-button" :data-tooltip="tr('Выше')" :aria-label="tr('Видео выше')" :disabled="videoSelection<=0" @click="moveVideo(-1)"><ArrowUp :size="17"/></button><button class="secondary icon-button" :data-tooltip="tr('Ниже')" :aria-label="tr('Видео ниже')" :disabled="videoSelection<0||videoSelection>=req.videos.length-1" @click="moveVideo(1)"><ArrowDown :size="17"/></button><button class="secondary" :disabled="videoSelection<0||!metadata[req.videos[videoSelection]?.path||'']" @click="inspectVideo(videoSelection,true)">{{tr("Изменить исходные дорожки")}}</button></div>
    <div class="table-wrap mux-scroll mux-video-scroll"><table><thead><tr><th>№</th><th>{{tr("Видео")}}</th><th>{{tr("Дорожки")}}</th><th>{{tr("Удалить")}}</th></tr></thead><tbody><tr v-for="(v,i) in req.videos" :key="v.path" :class="{chosen:videoSelection===i}" @click="videoSelection=i" @keydown.ctrl.up.prevent="moveVideo(-1)" @keydown.ctrl.down.prevent="moveVideo(1)" :tabindex="queueLocked?-1:0"><td>{{tr(i+1)}}</td><td class="filename"><strong :data-tooltip="tr(v.path)">{{tr(name(v.path))}}</strong><small>{{tr(v.path)}}</small></td><td><span v-if="metadataLoading&&!metadata[v.path]&&!metadataFailures[v.path]" class="mux-meta-status muted" role="status"><LoaderCircle :size="17" class="spinning"/> {{tr("Чтение…")}}</span><button v-else-if="metadataFailures[v.path]" class="ghost mux-video-info mux-meta-error" :data-tooltip="tr(metadataFailures[v.path])" @click.stop="inspectVideo(i)"><AlertCircle :size="17"/> {{tr("Повторить")}}</button><button v-else class="ghost mux-video-info" :aria-label="tr('Инфо о видео '+name(v.path))" @click.stop="inspectVideo(i)"><Music :size="18"/> <span>{{metadata[v.path]?.filter(t=>t.type==='audio').length??'—'}}</span><Subtitles :size="18" class="video-subtitle-count"/> <span>{{metadata[v.path]?.filter(t=>t.type==='subtitles').length??'—'}}</span></button></td><td><button class="ghost" :aria-label="tr('Удалить '+name(v.path))" @click.stop="removeVideo(i)"><X :size="17"/></button></td></tr></tbody></table><div v-if="!req.videos.length" class="empty"><Film :size="30"/><strong>{{tr("Добавьте видео")}}</strong></div></div>
   </section>

  </template>
  <template v-else-if="['audio','subtitles','chapters'].includes(tab)">
   
   <section class="panel mux-table mux-match"><div class="section-head"><div class="section-heading-stack"><h2>{{tr("Сопоставление файлов")}}</h2><span class="muted">{{tr(matchFiles.filter(Boolean).length)}} / {{tr(req.videos.length)}}</span></div><span class="spacer"/><button class="secondary icon-button" :data-tooltip="tr('В начало списка')" :aria-label="tr('В начало списка')" :disabled="matchSelection<=0" @click="moveMatchEdge(false)"><ChevronsUp :size="18"/></button><button class="secondary icon-button" :data-tooltip="tr('Выше')" :aria-label="tr('Дорожка выше')" :disabled="matchSelection<=0" @click="moveMatch(-1)"><ArrowUp :size="17"/></button><button class="secondary icon-button" :data-tooltip="tr('Ниже')" :aria-label="tr('Дорожка ниже')" :disabled="matchSelection<0||matchSelection>=rowCount()-1" @click="moveMatch(1)"><ArrowDown :size="17"/></button><button class="secondary icon-button" :data-tooltip="tr('В конец списка')" :aria-label="tr('В конец списка')" :disabled="matchSelection<0||matchSelection>=rowCount()-1" @click="moveMatchEdge(true)"><ChevronsDown :size="18"/></button><button v-if="tab==='chapters'" class="secondary icon-button" :data-tooltip="tr('Выбрать файл')" :aria-label="tr('Выбрать файл сопоставления')" :disabled="matchSelection<0" @click="chooseMatch(matchSelection)"><FolderOpen :size="17"/></button><button class="secondary icon-button" :data-tooltip="tr('Удалить соответствие')" :aria-label="tr('Удалить соответствие')" :disabled="!matchFiles[matchSelection]" @click="removeMatch(matchSelection)"><Trash2 :size="17"/></button></div>
    <div class="mux-match-scroll" :aria-label="tr('Сопоставление видео и внешних файлов')"><div class="mux-match-head"><div>{{tr("Видео")}}</div><div>{{tr(tab==='audio'?'Аудио':tab==='subtitles'?'Субтитры':'Главы')}}</div></div>
     <div v-for="(_,i) in rowCount()" :key="i" class="mux-match-row" :class="{chosen:matchSelection===i}" :tabindex="queueLocked?-1:0" @click="matchSelection=i" @focus="matchSelection=i" @keydown.ctrl.up.prevent="moveMatch(-1)" @keydown.ctrl.down.prevent="moveMatch(1)"><div class="mux-match-cell"><span class="mux-match-num">{{tr(i+1)}}</span><span :data-tooltip="tr(req.videos[i]?.path)">{{tr(name(req.videos[i]?.path))}}</span></div><div class="mux-match-cell"><span class="mux-match-num">{{tr(i+1)}}</span><span :data-tooltip="tr(matchFiles[i]??'')">{{tr(name(matchFiles[i]))}}<small v-if="activeGroup?.overrides[i]">{{tr("Индивидуальные параметры")}}</small></span></div></div>
     <div v-if="!rowCount()" class="empty"><Music :size="30"/><strong>{{tr("Добавьте видео и внешние файлы")}}</strong></div></div>
   </section>
  </template>
  <template v-else-if="tab==='attachment'">

   <section v-if="!individualView" class="panel source shared-attachments" role="tabpanel" :aria-label="tr('Общие вложения')"><div class="section-head attachment-head"><div class="section-heading-stack"><h2>{{tr(attachmentExpert?'Общие вложения':'Файлы вложений')}}</h2><span class="muted">{{tr(attachFiles.length)}}</span></div></div><div class="attachment-list"><div v-for="(a,i) in attachFiles" :key="a" class="attach-item"><Paperclip :size="17"/><div class="filename"><strong>{{tr(name(a))}}</strong><small :data-tooltip="tr(a)">{{tr(a)}}</small></div><button class="ghost" :aria-label="tr('Удалить '+name(a))" @click="attachFiles.splice(i,1);notify('Вложение удалено')"><X :size="16"/></button></div><div v-if="!attachFiles.length" class="empty"><Paperclip :size="28"/><strong>{{tr("Нет вложений")}}</strong><small>{{tr("Если список пуст, новые вложения не добавляются.")}}</small></div></div></section>
   <section v-if="individualView" class="panel source expert-attachments" role="tabpanel" :aria-label="tr('Индивидуальные вложения')">
    <div class="section-head attachment-head"><div class="section-heading-stack"><h2><Paperclip :size="19"/> {{tr("Индивидуальные вложения")}}</h2><span class="muted">{{tr(expertCount)}} / {{tr(req.videos.length)}} {{tr("видео")}}</span></div></div>
    <small>{{tr("Общие вложения на соседней вкладке сохраняются. Здесь можно добавить отдельные файлы к выбранному видео; назначение остаётся привязанным к файлу при перестановке серий.")}}</small>
    <div v-if="req.videos.length" class="expert-attachment-controls"><AppSelect :label="tr('Видео')" v-model="attachmentVideo" :options="expertVideos"/><button class="secondary" @click="chooseIndividual(false)"><Files :size="17"/> {{tr("Файлы")}}</button><button class="secondary" @click="chooseIndividual(true)"><FolderOpen :size="17"/> {{tr("Папка")}}</button></div>
    <div v-if="selectedAttachments.length" class="attachment-list"><div v-for="a in selectedAttachments" :key="a" class="attach-item"><Paperclip :size="17"/><div class="filename"><strong>{{tr(name(a))}}</strong><small :data-tooltip="tr(a)">{{tr(a)}}</small></div><button class="ghost" :aria-label="tr('Удалить индивидуальное вложение '+name(a))" @click="removeIndividual(a)"><X :size="17"/></button></div></div>
    <div v-else class="empty expert-empty"><Paperclip :size="28"/><strong>{{tr(req.videos.length?'Нет индивидуальных вложений':'Сначала добавьте видео')}}</strong><small v-if="req.videos.length">{{tr("Выберите файлы или папку для этого видео.")}}</small></div>
   </section></template>
  <template v-else>
   <section class="panel source mux-output"><div class="mux-source-field"><label for="mux-dest">{{tr("Папка результата")}}</label><div class="source-row"><input id="mux-dest" v-model="req.destination" :placeholder="tr('Выберите существующую папку')"/><button class="secondary" @click="chooseDestination"><FolderOpen :size="17"/> {{tr("Папка")}}</button></div></div>
    <div v-if="attachmentError" class="alert"><Info :size="17"/><span>{{tr("Вложения:")}} {{tr(attachmentError)}}</span></div>
    <div v-if="metadataError" class="alert"><span>{{tr(metadataError)}}</span><button class="secondary" @click="loadMetadata(true)">{{tr("Повторить")}}</button></div>
    <div class="mux-output-grid">
     <MuxMultiSelect discard :label="tr('Исходное аудио')" v-model="audioKeep" :options="audioSourceOptions" :empty-label="tr('Сохранить все')" :disabled="metadataLoading||!req.videos.length"/>
     <MuxMultiSelect :label="tr('Аудио по-умолчанию')" :model-value="req.audio_default" @update:model-value="changeDefault('audio',$event)" :options="audioSourceOptions" :empty-label="tr('Без изменений')" :disabled="metadataLoading||!req.videos.length"/>
     
     <MuxMultiSelect discard :label="tr('Исходные субтитры')" v-model="subtitleKeep" :options="subtitleSourceOptions" :empty-label="tr('Сохранить все')" :disabled="metadataLoading||!req.videos.length"/>
     <MuxMultiSelect :label="tr('Субтитры по-умолчанию')" :model-value="req.subtitle_default" @update:model-value="changeDefault('subtitle',$event)" :options="subtitleSourceOptions" :empty-label="tr('Без изменений')" :disabled="metadataLoading||!req.videos.length"/>
     
    </div>
    <div class="mux-option-grid mux-title-fields"><label class="mux-field">{{tr("Шаблон имени результата")}}<input v-model="req.filename_template" placeholder="%source% - %episode% [%resolution%]"/></label><AppSelect :label="tr('Заголовок MKV')" v-model="req.title_mode" :options="[{value:'keep',label:'Как в источнике'},{value:'remove',label:'Удалить заголовок'},{value:'set',label:'Задать заголовок'}]"/><label class="mux-field">{{tr("Новый заголовок")}}<input v-model="req.title" :disabled="req.title_mode!=='set'"/></label></div><div class="form-informer">{{tr("%source% — исходное имя, %episode% — номер из имени файла, %index% — номер задания, %resolution% — разрешение. Расширение MKV добавляется автоматически.")}}</div><div class="mux-output-flags"><label class="option" :data-tooltip='tr("Не позволяет создать MKV без аудиодорожек. Если после объединения не останется ни одной дорожки, задание будет заблокировано.")'><input type="checkbox" v-model="req.require_audio"/> {{tr("Требовать аудио в результате")}}</label><label class="option" :data-tooltip='tr("Вычисляет CRC32 готового MKV и добавляет контрольную сумму в квадратных скобках к имени файла. Старый CRC автоматически удаляется из имени.")'><input type="checkbox" v-model="req.add_crc"/> {{tr("Добавить CRC32")}}</label><label class="option" :data-tooltip='tr("При ошибке объединения останавливает очередь. Если выключено, обработка следующих заданий продолжается.")'><input type="checkbox" v-model="req.abort_on_error"/> {{tr("Остановка при ошибке")}}</label><label class="option" :data-tooltip='tr("Удаляет старую контрольную сумму [CRC32] из имени результата. Не меняет содержимое файла.")'><input type="checkbox" v-model="req.remove_crc" :disabled="req.add_crc"/> {{tr("Удалить старый CRC")}}</label><label class="option" :data-tooltip='tr("Сохраняет журнал объединения в текстовый файл в папке результата.")'><input type="checkbox" v-model="req.keep_log"/> {{tr("Сохранить журнал")}}</label></div>
   </section>
  </template>
 </fieldset>
 <template v-if="tab==='mux'">
  <div class="stats mux-job-stats"><div><span>{{tr("Задания")}}</span><strong>{{jobs.length}}</strong><ListChecks :size="20"/></div><div><span>{{tr("Завершено")}}</span><strong>{{jobs.filter(j=>events[j.input]?.status==='done').length}}</strong><CheckCircle2 :size="20"/></div><div><span>{{tr("Выполняется")}}</span><strong>{{jobs.filter(j=>['preparing','running','finalizing'].includes(events[j.input]?.status??'')).length}}</strong><LoaderCircle :size="20"/></div><div><span>{{tr("Ожидает")}}</span><strong>{{jobs.filter(j=>!events[j.input]&&!j.warning).length}}</strong><Clock :size="20"/></div></div>
   <section class="panel mux-table queue mux-job-queue"><div class="section-head"><div class="section-heading-stack"><h2>{{tr("Очередь объединения")}}</h2><span class="muted">{{tr(selected.length)}} / {{tr(jobs.length)}}</span></div><span class="spacer"/><MuxRunControls header :busy="busy" :loading="loading" :paused="paused" :stopping="stopping" :pause-pending="pausePending" :can-start="selected.length>0" @pause="togglePause" @stop="stop" @start="start">
    <button class="secondary icon-button" :aria-label="tr('Сформировать очередь')" :data-tooltip="tr('Сформировать очередь')" :disabled="busy||loading||metadataRefreshing||jobs.length>0||!!attachmentError||!ready||!req.videos.length||!req.destination" @click="plan"><RefreshCw :size="17" :class="{spinning:loading}"/></button>
    <button class="secondary icon-button" :aria-label="tr('Очистить')" :data-tooltip="tr('Очистить')" :disabled="busy||loading||!jobs.length" @click="clearAllJobs();notify('Очередь очищена')"><Trash2 :size="17"/></button>
   </MuxRunControls></div>
   <div class="table-wrap mux-scroll"><table><thead><tr><th class="check"><input type="checkbox" :aria-label="tr('Выбрать все задания')" :checked="isChosen" :disabled="busy||!selectableJobs.length" @change="allJobs"/></th><th>{{tr("Видео / результат")}}</th><th>{{tr("Статус")}}</th><th class="mux-count-col">{{tr("Аудио")}}</th><th class="mux-count-col">{{tr("Субтитры")}}</th><th>{{tr("До")}}</th><th>{{tr("Прогресс")}}</th><th>{{tr("После")}}</th></tr></thead><tbody><tr v-for="j in jobs" :key="j.input"><td class="check"><input type="checkbox" :checked="selected.includes(j.input)" :disabled="busy||!!j.warning||events[j.input]?.status==='done'" @change="toggleJob(j.input)"/></td><td class="filename"><strong>{{tr(name(j.input))}}</strong><small :data-tooltip="tr(j.output)">{{tr(j.output)}}</small></td><td><span class="status" :class="events[j.input]?.status" :data-tooltip="tr(events[j.input]?.message)"><LoaderCircle v-if="['preparing','finalizing'].includes(events[j.input]?.status??'')" :size="14" class="spinning"/> {{tr(events[j.input]?statusLabels[events[j.input]!.status]:j.warning||'Готово к запуску')}}</span></td><td v-for="kind in (['audio','subtitles'] as const)" :key="kind" class="mux-count-col"><button class="ghost mux-job-info" :disabled="busy||!externalCount(j,kind)" :data-tooltip="tr(kind==='audio'?'Добавленные аудиофайлы (без исходных дорожек)':'Добавленные файлы субтитров (без исходных дорожек)')" :aria-label="tr(kind==='audio'?'Параметры аудио':'Параметры субтитров')+' '+name(j.input)" @click.stop="openJob(j,kind)"><component :is="kind==='audio'?Music:Subtitles" :size="18"/> <span>{{externalCount(j,kind)}}</span></button></td><td>{{tr(size(j.input_size))}}</td><td><div class="mux-job-progress"><div class="job-progress-track" role="progressbar" :aria-valuenow="jobPercent[j.input]??0" aria-valuemin="0" aria-valuemax="100" :aria-label="tr('Прогресс '+name(j.input))"><span class="job-progress-fill" :class="{running:events[j.input]?.status==='running'}" :style="{width:(jobPercent[j.input]??0)+'%'}"></span></div><span>{{tr(jobPercent[j.input]??0)}}%</span></div></td><td>{{tr(size(events[j.input]?.output_size))}}</td></tr></tbody></table><div v-if="!jobs.length" class="empty"><Film :size="32"/><strong>{{tr("Сформируйте очередь объединения")}}</strong><small>{{tr(req.videos.length)}} {{tr("видео ·")}} {{tr(req.groups.filter(g=>g.files.some(Boolean)).length)}} {{tr("внешних групп")}}</small></div></div>
   <div class="queue-footer"><span>{{tr(progress)}} / {{tr(total)}}{{tr(paused?' · Пауза после текущего файла':'')}}</span><span class="spacer"/><MuxRunControls :busy="busy" :loading="loading" :paused="paused" :stopping="stopping" :pause-pending="pausePending" :can-start="selected.length>0" @pause="togglePause" @stop="stop" @start="start"/></div></section>
  <section v-if="expertMode" class="panel log"><div class="section-head"><h2>{{tr("Журнал MKV Merge")}}</h2><span class="spacer"/><button class="secondary compact-button" :disabled="!logs.length" @click="saveLog"><Download :size="15"/> {{tr("Сохранить журнал")}}</button><LogToggle v-model="logExpanded"/></div><progress v-show="logExpanded" :value="progress" :max="total||1"/><div v-show="logExpanded" ref="logPanel" class="log-lines" role="log"><div v-for="(l,i) in logs" :key="i">{{tr(l)}}</div><span v-if="!logs.length" class="muted">{{tr("Ожидание запуска…")}}</span></div></section>
 </template>
 <OperationHelp v-if="tab==='video'" :description="tr('Добавьте видео, сопоставьте дополнительные потоки по строкам, настройте объединение.')" :steps="['Можно перетащить файлы или папку в окно. После изменения фильтра нажмите обновление, чтобы пересобрать список.','Видео задаёт порядок заданий; дополнительные файлы сопоставляются по позиции.','В «Объединение» выберите папку результата, сформируйте очередь, проверьте её и запустите. Исходники не перезаписываются.']"/>
 <OperationHelp v-if="tab==='audio'||tab==='subtitles'" :description="tr('Добавьте внешние дорожки, задайте порядок и параметры.')" :steps="['Можно перетащить файлы или папку в окно. После изменения фильтра нажмите обновление, чтобы пересобрать список.','Один язык назначается всем дорожкам файла; несколько — по порядку дорожек (число языков должно совпасть).','Перемещайте строки для сопоставления; индивидуальные параметры доступны после формирования очереди.']"/>
   <Teleport to="body"><div v-if="attachmentConfirm" class="mux-settings-backdrop" @click.self="attachmentConfirm=false" @keydown="attachmentModalKeys"><section class="panel mux-settings-dialog attachment-confirm" role="dialog" aria-modal="true" :aria-label="tr('Экспертные настройки вложений')"><div class="section-head"><Info :size="22" class="mux-video-info"/><h2>{{tr("Экспертные настройки вложений")}}</h2><span class="spacer"/><button class="secondary icon-button" :aria-label="tr('Закрыть')" @click="attachmentConfirm=false"><X :size="18"/></button></div><div class="mux-settings-body"><p>{{tr("В этом режиме можно добавить файлы или папки с вложениями отдельно для каждого видео. Общие вложения сохраняются.")}}</p><label class="option" :data-tooltip='tr("Запоминает подтверждение и больше не показывает это предупреждение при включении экспертного режима вложений.")'><input type="checkbox" v-model="rememberAttachmentMode"/> {{tr("Больше не показывать это сообщение")}}</label></div><div class="queue-footer"><span class="spacer"/><button class="secondary" @click="attachmentConfirm=false">{{tr("Отмена")}}</button><button class="primary" @click="enableAttachmentExpert">{{tr("Включить режим")}}</button></div></section></div></Teleport>
   <Teleport to="body"><div v-if="info" class="mux-settings-backdrop" @click.self="info=null;showOld=false" @keydown="infoModalKey"><section class="panel mux-settings-dialog video-info-dialog" role="dialog" aria-modal="true" :aria-label="tr('Дорожки видео')"><div class="section-head"><ListChecks :size="20" class="mux-video-info"/><h2 class="video-info-title" :data-tooltip="tr(req.videos[infoIndex]?.path)">{{tr(name(req.videos[infoIndex]?.path))}} {{tr("· Дорожки")}}</h2><span class="spacer"/><button class="secondary" @click="showDetails=!showDetails">{{tr(showDetails?'Скрыть JSON':'Media info JSON')}}</button><button class="secondary icon-button video-info-close" :aria-label="tr('Закрыть информацию о видео')" @click="info=null;showOld=false"><X :size="18"/></button></div><div class="mux-settings-body">
    <div v-if="showDetails" class="log-lines">{{tr(JSON.stringify(info.details,null,2))}}</div>
    <div v-if="showOld" class="old-track-list"><div v-for="(t,i) in currentEdits" :key="t.id" class="old-track-row"><label class="option" :data-tooltip='tr("Сохранить выбранную исходную дорожку в результате. Если выключено, дорожка не будет перенесена.")'><input type="checkbox" v-model="t.keep"/> ID {{tr(t.id)}} · {{tr(info.tracks.find(x=>x.id===t.id)?.type)}}</label><input v-model="t.name" :placeholder="tr('Название')" :aria-label="tr('Название исходной дорожки')"/><input v-model="t.language" :placeholder="tr('Язык')" :aria-label="tr('Язык исходной дорожки')"/><label class="option" :data-tooltip='tr("Отмечает дорожку как предпочтительную для автоматического выбора плеером. Можно указать несколько дорожек.")'><input type="checkbox" v-model="t.default"/> {{tr("По умолчанию")}}</label><label class="option" :data-tooltip='tr("Помечает дорожку как принудительную. Для субтитров это может включать показ нужных реплик даже при выключенных обычных субтитрах; поведение зависит от плеера.")'><input type="checkbox" v-model="t.forced"/> {{tr("Форсированный")}}</label><label class="option" :data-tooltip='tr("Указывает, что дорожка содержит комментарии (например, режиссёра). Не изменяет само аудио или субтитры.")'><input type="checkbox" v-model="t.commentary"/> {{tr("Комментарий")}}</label><div class="tool-tabs"><button class="ghost" :disabled="i===0" @click="swap(currentEdits,i,i-1)" :data-tooltip="tr('Выше')"><ArrowUp :size="16"/></button><button class="ghost" :disabled="i===currentEdits.length-1" @click="swap(currentEdits,i,i+1)" :data-tooltip="tr('Ниже')"><ArrowDown :size="16"/></button></div></div><button class="secondary" @click="req.videos[infoIndex]!.edits=[];showOld=false;notify('Параметры дорожек сброшены')">{{tr("Сбросить изменения дорожек")}}</button><small>{{tr("Индивидуальные изменения исходных дорожек имеют приоритет над глобальными фильтрами.")}}</small></div>
    <div v-else class="track-info" v-for="t in info.tracks" :key="t.id"><span>ID {{tr(t.id)}} · {{tr(t.type)}}</span><span>{{tr(t.language)}} · {{tr(t.codec)}}</span><span>{{tr(t.name)}}</span></div>
   </div></section></div></Teleport>
 <MuxJobOptions v-if="jobDialog" :filename="name(jobDialog.input)" :groups="dialogGroups" :kind="dialogKind" :readonly="events[jobDialog.input]?.status==='done'" :positions="positionOptions" :saving="jobSaving" :error="jobError" @close="jobDialog=null" @save="saveJobOptions"/>
 <MuxSettings v-if="settingsOpen" :preferences="preferences" :active-index="profileIndex" :startup="startupProfile" @save="savePreferences" @close="settingsOpen=false;startupProfile=false"/>

</template>
