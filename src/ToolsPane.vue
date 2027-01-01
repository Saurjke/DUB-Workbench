<script setup lang="ts">
import LogToggle from './LogToggle.vue';
import {notify,notifyCount,notifyFinished,prepareOperationSound} from './notifications';
import {t as tr} from './i18n';
import {operationIcons,delayTabs} from './operationTabs';
import AudioConversionOptions from './AudioConversionOptions.vue';
import {FileAudio,ListOrdered,SlidersHorizontal,Files} from 'lucide-vue-next';
import {metadataInputState,metadataPreviewRequest,isMetadataQueue,prepareBatchJobs,batchResult} from './metadataInput';

import ScriptButton from './ScriptButton.vue';
import OperationHelp from './OperationHelp.vue';
import ToolAvailabilityNotice from './ToolAvailabilityNotice.vue';
import {operationTools,manualDelayTools,missingTools,distinctTools,toolList} from './toolAvailability';
import SignedDelay from './SignedDelay.vue';
import AppSelect from './AppSelect.vue';
import {computed,ref,shallowRef,reactive,watch,onActivated,onBeforeUnmount,onDeactivated,nextTick} from 'vue';
import {invoke} from '@tauri-apps/api/core';
import {listen,type UnlistenFn} from '@tauri-apps/api/event';
import {dialogKey,openRemembered} from './dialogPaths';
import {FolderOpen,File,RefreshCw,ChevronRight,Square,Terminal,AlertCircle,X,Trash2,Info,CheckCircle2,ArrowUpDown,RotateCcw,Pencil,Plus,Clock,Wrench,Gauge,Tags,ListMusic,ArrowLeftRight,Film,Music,LoaderCircle} from 'lucide-vue-next';
const props=defineProps<{page:string;kind:string;settings:object;ready:boolean;toolStatus:string[];expertMode?:boolean;folderList?:string;folderTransferRevision?:number}>();
const emit=defineEmits<{busy:[boolean];operation:[string];'configure-tools':[];'update:folderList':[string]}>();
const groups:Record<string,{title:string;items:[string,string][]}>={
 delay:{title:'Пакетная задержка',items:delayTabs},
 delayExtra:{title:'Другие операции',items:[['edit','Вставка / вырезка'],['collect','Собрать файлы']]},
 convert:{title:'Кодирование аудио',items:[['convert','Контейнеры и аудио']]},
 fps:{title:'Изменение FPS аудио',items:[['fps','Изменить скорость']]},
 metadata:{title:'Метаданные',items:[['tags','Параметры энкода'],['rename','Переименование дорожек'],['clear_tags','Очистить теги'],['attachments','Удалить вложения'],['crc','Удалить CRC32']]},
 rename:{title:'Переименование дорожек',items:[['rename','Названия аудиодорожек']]},
 tracks:{title:'Звуковые дорожки',items:[['tracks','Порядок и параметры'],['flags','Флаги default'],['import','Добавить внешнее аудио'],['remove_audio','Удаление аудио']]},
 encode:{title:'Кодирование видео',items:[['encode','NVENC / CPU / Vulkan']]}
};
const group=computed(()=>groups[props.page]!);
const headingIcons:Record<string,typeof Wrench>={delay:Clock,delayExtra:Wrench,fps:Gauge,metadata:Tags,rename:Pencil,tracks:ListMusic,convert:ArrowLeftRight,encode:Film};
const req=reactive({kind:'convert',root:'',recursive:false,format:'mkv',audio_profile:'lc',audio_output:'',audio_args:'',audio_custom:false,audio_rate:0,audio_quality:null as number|null,bitrate:256,quality:91,mode:'smart',ffmpeg_mode:'cbr',ffmpeg_quality:2,custom_codec:'h264_nvenc',custom_args:'',from_fps:'23.976',to_fps:'24.000',fps_bitrate_mode:'source',fps_bitrate:'384',delay:1000 as number|null,timestamp:'0:00:01.000',text:'',order:'',defaults:'',languages:'',dimensions:'',audio_folder:'',audio_ext:'flac',language:'rus',video_language:'',preset:'h264_max',cq:16,gpu_decode:'none',keep_other:true,in_place:props.kind==='rename'||props.kind==='flags'});
const opts=(items:[string,string][])=>items.map(([value,label])=>({value,label}));
const fpsValues=['23.976','24.000','25.000','29.970','30.000','50.000','59.940','60.000'].map(value=>({value,label:value+' FPS'}));
const fpsFormats=opts([['auto','Автоматически'],['flac','FLAC · без потерь'],['wav','WAV · PCM'],['ac3','AC3 · Dolby Digital'],['eac3','E-AC3 · Dolby Digital Plus'],['dts','DTS'],['aac','AAC']]);
const fpsRateValues:Record<string,number[]>={ac3:[32,40,48,56,64,80,96,112,128,160,192,224,256,320,384,448,512,576,640],eac3:[96,128,192,224,256,320,384,448,512,576,640,768,1024,1536,2048,3072,4096,6144],dts:[768,1509,1536],aac:[32,48,64,80,96,112,128,160,192,224,256,320,384,448,512]};
const fpsHasBitrate=computed(()=>req.format==='auto'||!!fpsRateValues[req.format]);
const fpsBitrateModes=computed(()=>opts(req.format==='auto'?[['source','Как в оригинале'],['auto','Автоматический']]:[['source','Как в оригинале'],['auto','Автоматический'],['manual','Указать вручную']]));
const fpsRates=computed(()=>(fpsRateValues[req.format]??[]).map(rate=>({value:String(rate),label:rate+' '+tr('кбит/с')})));
function setFpsFormat(format:string){
 req.format=format;
 if(!fpsRateValues[format]){if(req.fps_bitrate_mode==='manual')req.fps_bitrate_mode='source';return;}
 if(!fpsRateValues[format].includes(Number(req.fps_bitrate)))req.fps_bitrate=String(({ac3:384,eac3:640,dts:1509,aac:192} as Record<string,number>)[format]);
}
const delayModes=opts([['manual','Вручную'],['folder','Из имени подпапки']]);
const audioExtensions=['flac','wav','ac3','eac3','dts','aac','m4a','mp3','ogg','opus','thd','dtshd','mka'].map(value=>({value,label:value.toUpperCase()}));
const videoPresets=opts([['h264_max','H.264 · Max CQ16 (P7)'],['h264_balanced','H.264 · Balanced CQ18 (P5)'],['hevc_main10','HEVC · Main10 CQ15 (P7)'],['hevc_balanced','HEVC · Main10 Balanced CQ18 (P5)']]);
const encoderOptions=opts([['h264_nvenc','H.264 NVENC'],['hevc_nvenc','HEVC NVENC'],['libx264','H.264 · CPU (x264)'],['libx265','HEVC · CPU (x265)'],['h264_vulkan','H.264 Vulkan'],['hevc_vulkan','HEVC Vulkan'],['av1_vulkan','AV1 Vulkan']]);
const encoderDefaults:Record<string,string>={h264_nvenc:'-preset p7 -tune hq -rc vbr -cq 16 -b:v 0 -multipass fullres',hevc_nvenc:'-preset p7 -tune hq -rc vbr -cq 16 -b:v 0 -multipass fullres',libx264:'-preset medium -crf 18',libx265:'-preset medium -crf 20',h264_vulkan:'-b:v 8M',hevc_vulkan:'-b:v 6M',av1_vulkan:'-b:v 5M'};
type CustomPreset={id:string;name:string;codec:string;args:string};
function readPresets():CustomPreset[]{try{const data=JSON.parse(localStorage.getItem('dub-video-presets')||'[]');return Array.isArray(data)?data.filter(p=>p&&typeof p.id==='string'&&typeof p.name==='string'&&encoderOptions.some(o=>o.value===p.codec)&&typeof p.args==='string'):[];}catch{return [];}}
const customs=ref<CustomPreset[]>(readPresets()),chosenPreset=ref('h264_max'),editing=ref(false),draft=reactive({id:'',name:'',codec:'h264_nvenc',args:'-preset p7 -tune hq -rc vbr -cq 16 -b:v 0 -multipass fullres'}),customError=ref(''),savingPreset=ref(false);
const presetOptions=computed(()=>[...videoPresets,...customs.value.filter(p=>!videoPresets.some(v=>v.value===p.id)).map(p=>({value:p.id,label:p.name})),{value:'new',label:editing.value&&!draft.id?'Создание пресета':'+ Создать свой пресет'}]);
const creatingPreset=computed(()=>editing.value&&!draft.id);
const draftBaseline=ref(''),confirmPreset=ref<'leave'|'replace'|null>(null),pendingPreset=ref('');
function applyPreset(id:string){
 editing.value=false;chosenPreset.value=id;const p=customs.value.find(x=>x.id===id);
 if(p){req.preset='custom';req.custom_codec=p.codec;req.custom_args=p.args;}
 else{req.preset=id;req.custom_args='';setPreset(id);}
}
function choosePreset(id:string){
 if(savingPreset.value||presetTesting.value||running.value)return;
 if(creatingPreset.value&&id==='new')return;
 if((editing.value&&JSON.stringify(draft)!==draftBaseline.value)||commandDirty.value){
  pendingPreset.value=id;confirmPreset.value='leave';return;
 }
 switchPreset(id);
}
function switchPreset(id:string){
 if(id==='new'){openPreset();return;}
 applyPreset(id);
}
function openPreset(existing=false){
 const p=existing?customs.value.find(x=>x.id===chosenPreset.value):undefined;
 Object.assign(draft,p??{id:'',name:'',codec:req.preset==='custom'?req.custom_codec:req.preset.startsWith('hevc')?'hevc_nvenc':'h264_nvenc',args:encoderDefaults[req.preset==='custom'?req.custom_codec:req.preset.startsWith('hevc')?'hevc_nvenc':'h264_nvenc']!});
 draftBaseline.value=JSON.stringify(draft);customError.value='';presetResult.value='';editing.value=true;
}
function persistPreset(item:CustomPreset){
 const updated=[...customs.value.filter(p=>p.id!==item.id),item];
 localStorage.setItem('dub-video-presets',JSON.stringify(updated));customs.value=updated;
}
async function saveCustom(){
 if(savingPreset.value)return;
 if(!draft.name.trim()||!draft.args.trim()){customError.value='Укажите название и параметры пресета.';return;}
 savingPreset.value=true;customError.value='';
 try{
  await invoke('encode_preview',{request:{...req,preset:'custom',custom_codec:draft.codec,custom_args:draft.args}});
  const item={...draft,name:draft.name.trim(),id:draft.id||'custom-'+(globalThis.crypto?.randomUUID?.()??Date.now().toString(36)+'-'+Math.random().toString(36).slice(2))};
  persistPreset(item);applyPreset(item.id);notify('Пресет сохранён');
 }catch(e){customError.value=String(e);}finally{savingPreset.value=false;}
}
function deleteCustom(){
 try{const id=chosenPreset.value,updated=customs.value.filter(p=>p.id!==id);localStorage.setItem('dub-video-presets',JSON.stringify(updated));customs.value=updated;applyPreset(videoPresets.some(p=>p.value===id)?id:'h264_max');notify('Пресет удалён');}catch(e){customError.value=String(e);}
}
const gpuDecoders=['none','auto','cuda','vaapi','dxva2','qsv','d3d11va','opencl','vulkan','d3d12va'].map(value=>({value,label:value==='none'?'none (CPU)':value}));
const meta='HEVC_NVENC / cq=15 / preset=p7 / profile=main10 / level=5 / tier=high / pix_fmt=p010le / rc=vbr / bufsize=20M / tune=hq / bf=4 / b_ref_mode=1 / nonref_p=1 / rc-lookahead=25 / spatial-aq=1 / aq-strength=6 / temporal-aq=1 / qmin=1 / qmax=99 / no-scenecut=0';
type Row={input:string;output:string;name:string;engine:string;warning:string|null};
type Job={input:string;status:string;message:string;done:number;total:number};
type Log={message:string;error:boolean};
const rows=shallowRef<Row[]>([]),selected=ref<string[]>([]),jobs=ref<Record<string,Job>>({}),logs=ref<Log[]>([]),error=ref(''),running=ref(false),scanning=ref(false),stopping=ref(false),done=ref(0),total=ref(0),signature=ref(''),logPanel=ref<HTMLElement|null>(null);
const logExpanded=ref(true);
const operationMissing=computed(()=>missingTools([...operationTools(req.kind,req.format)],props.toolStatus));
const inspectMissing=computed(()=>missingTools(['mkvmerge'],props.toolStatus));
function rowMissing(r:Row){return req.kind==='manual_delay'?missingTools(manualDelayTools(r.input,req.delay),props.toolStatus):operationMissing.value;}
function rowWarning(r:Row){const list=rowMissing(r);return r.warning||(list.length?tr('Требуются утилиты:')+' '+toolList(list):null);}
const requiredMissing=computed(()=>req.kind==='manual_delay'?(rows.value.length?distinctTools(rows.value.filter(r=>!r.warning).flatMap(rowMissing)):req.delay===0?[]:missingTools(['eac3to','ffmpeg','qaac'],props.toolStatus)):operationMissing.value);
const optionalInspectMissing=computed(()=>['rename','flags'].includes(req.kind)?inspectMissing.value:[]);
const presetUnavailable=computed(()=>!props.ready||missingTools(['ffmpeg'],props.toolStatus).length>0);
watch(()=>props.toolStatus,()=>{if(!running.value)selected.value=selected.value.filter(id=>rows.value.some(r=>r.input===id&&!rowWarning(r)));});
const presetArgs=ref(''),presetPreviewError=ref(''),presetTesting=ref(false),presetResult=ref(''),presetError=ref(''),presetModal=ref(false);
const commandDraft=ref('');
const commandDirty=computed(()=>!!presetArgs.value&&commandDraft.value!==presetArgs.value);
function editedRequest(){
 const original=presetArgs.value.trim().split(/\s+/),edited=commandDraft.value.trim().split(/\s+/);
 const i=original.indexOf('-c:v');
 if(i<0||edited.length<i+5||edited.slice(0,i+1).join(' ')!==original.slice(0,i+1).join(' ')||edited.at(-1)!==original.at(-1)){
  throw new Error('Вход, выход, карта потоков и параметры декодирования задаются программой. Изменяйте только кодек и его параметры.');
 }
 const codec=edited[i+1]!;
 if(!encoderOptions.some(o=>o.value===codec))throw new Error('Выберите поддерживаемый видеокодек.');
 return {...req,preset:'custom',custom_codec:codec,custom_args:edited.slice(i+2,-1).join(' ')};
}
function resetCommand(){commandDraft.value=presetArgs.value;presetResult.value='';presetError.value='';}
async function saveCommand(){
 if(savingPreset.value||!commandDirty.value)return;
 savingPreset.value=true;customError.value='';
 try{
  const request=editedRequest();
  const normalized=await invoke<string>('encode_preview',{request});
  const id=chosenPreset.value,name=presetOptions.value.find(p=>p.value===id)?.label??id;
  persistPreset({id,name,codec:request.custom_codec,args:request.custom_args});
  applyPreset(id);
  // If only whitespace was changed, the underlying request might stay identical.
  presetArgs.value=normalized;commandDraft.value=normalized;notify('Пресет сохранён');
 }catch(e){presetError.value=String(e);presetModal.value=true;}
 finally{savingPreset.value=false;}
}
function confirmPresetAction(){
 const action=confirmPreset.value;confirmPreset.value=null;
 if(action==='replace'){void saveCommand();return;}
 if(action==='leave'){const id=pendingPreset.value;resetCommand();editing.value=false;switchPreset(id);}
}
let confirmFocus:HTMLElement|null=null;
watch(confirmPreset,async open=>{
 if(open){confirmFocus=document.activeElement as HTMLElement;await nextTick();document.querySelector<HTMLElement>('.preset-confirm-dialog .queue-footer button')?.focus();}
 else{await nextTick();if(confirmFocus?.isConnected)confirmFocus.focus();confirmFocus=null;}
});
function confirmKey(e:KeyboardEvent){
 if(e.key==='Escape'){e.preventDefault();confirmPreset.value=null;}
 if(e.key==='Tab'){const buttons=[...document.querySelectorAll<HTMLElement>('.preset-confirm-dialog button')];if(e.shiftKey&&document.activeElement===buttons[0]){e.preventDefault();buttons.at(-1)?.focus();}else if(!e.shiftKey&&document.activeElement===buttons.at(-1)){e.preventDefault();buttons[0]?.focus();}}
}
function cancelDraft(){if(JSON.stringify(draft)!==draftBaseline.value){pendingPreset.value=chosenPreset.value;confirmPreset.value='leave';}else editing.value=false;}
function commandChanged(){presetResult.value='';presetError.value='';}
let previewRevision=0;
watch(()=>[req.kind,req.preset,req.cq,req.gpu_decode,req.format,req.custom_codec,req.custom_args] as const,async()=>{
 if(req.kind!=='encode')return;
 const token=++previewRevision;presetResult.value='';presetError.value='';presetModal.value=false;presetArgs.value='';commandDraft.value='';presetPreviewError.value='';
 try{const result=await invoke<string>('encode_preview',{request:JSON.parse(JSON.stringify(req))});if(token===previewRevision){presetArgs.value=result;commandDraft.value=result;}}
 catch(e){if(token===previewRevision)presetPreviewError.value=String(e);}
},{immediate:true});
let presetNoticeTimer:ReturnType<typeof setTimeout>|undefined;
watch(presetResult,()=>{clearTimeout(presetNoticeTimer);if(presetResult.value)presetNoticeTimer=setTimeout(()=>presetResult.value='',5000);});
async function testPreset(useDraft=false){
 if(presetTesting.value||running.value||presetUnavailable.value)return;
 const token=previewRevision;presetTesting.value=true;presetError.value='';presetResult.value='';emit('busy',true);
 try{
  const source=rows.value.find(r=>selected.value.includes(r.input))?.input??rows.value[0]?.input??null;
  const result=await invoke<string>('test_encode',{request:useDraft?{...req,preset:'custom',custom_codec:draft.codec,custom_args:draft.args}:commandDirty.value?editedRequest():JSON.parse(JSON.stringify(req)),settings:props.settings,source});
  if(token===previewRevision){presetResult.value=result;notify('Тестирование пресета завершено');}
 }catch(e){if(token===previewRevision){presetError.value=String(e);presetModal.value=true;}}
 finally{presetTesting.value=false;emit('busy',false);}
}
let presetFocus:HTMLElement|null=null;
watch(presetModal,async opened=>{
 if(opened){presetFocus=document.activeElement as HTMLElement;await nextTick();document.querySelector<HTMLElement>('.preset-error-dialog button')?.focus();}
 else {await nextTick();if(presetFocus?.isConnected)presetFocus.focus();presetFocus=null;}
});
function presetModalKey(e:KeyboardEvent){if(e.key==='Escape'){e.preventDefault();presetModal.value=false;}if(e.key==='Tab'){const buttons=[...document.querySelectorAll<HTMLElement>('.preset-error-dialog button')];if(e.shiftKey&&document.activeElement===buttons[0]){e.preventDefault();buttons.at(-1)?.focus();}else if(!e.shiftKey&&document.activeElement===buttons.at(-1)){e.preventDefault();buttons[0]?.focus();}}}
onDeactivated(()=>{presetModal.value=false;confirmPreset.value=null;});
watch(()=>req.root,()=>{presetResult.value='';presetError.value='';presetModal.value=false;});
const hasTracks=computed(()=>['tracks','flags','rename','import'].includes(req.kind));
const configurationIssue=ref('');
const metadataState=computed(()=>metadataInputState(req.kind,req.text,req.defaults));
const metadataHint=computed(()=>{
 if(metadataState.value==='valid')return isMetadataQueue(req.kind)||!configurationIssue.value?'':tr('Для продолжения заполните параметры операции.')+' '+tr(configurationIssue.value);
 if(req.kind==='rename')return metadataState.value==='missing'
   ? 'Для продолжения укажите данные в поле «ID = имя» (например, 11=Persona99). Вы можете просмотреть дорожки файлов в очереди.'
   : 'Проверьте поле «ID = имя»: один уникальный ID и непустое имя на строку (например, 11=Persona99).';
 return metadataState.value==='missing'
   ? 'Для продолжения укажите данные в поле «ID = флаг (0 / 1)» (например, 11=1). Вы можете просмотреть дорожки файлов в очереди.'
   : 'Проверьте поле «ID = флаг (0 / 1)»: один уникальный ID и значение 0 или 1 на строку.';
});
const canStart=computed(()=>metadataState.value==='valid'&&!configurationIssue.value&&props.ready&&!running.value&&!presetTesting.value&&!editing.value&&!commandDirty.value&&!savingPreset.value&&!scanning.value&&valid.value&&selected.value.length>0);
const valid=computed(()=>signature.value===previewSnapshot());
const selectable=computed(()=>rows.value.filter(r=>!rowWarning(r)&&jobs.value[r.input]?.status!=='done'));
const all=computed(()=>selectable.value.length>0&&selectable.value.every(r=>selected.value.includes(r.input)));
const status:Record<string,string>={running:'Обработка',done:'Готово',failed:'Ошибка',cancelled:'Отменено'};
const help:Record<string,string>={
 manual_delay:'Одна задержка для всех выбранных файлов. Результат -new рядом с оригиналом.',
 edit:'eac3to: положительное значение вставляет / зацикливает аудио, отрицательное вырезает фрагмент в указанной позиции. HD-аудио → FLAC.',
 collect:'Перемещает существующие аудиофайлы -new из вложенных папок в выбранную корневую папку. Исходник удаляется только после успешного сохранения копии.',
 folders:'По одной задержке или строке «номер задержка». Одинаковые значения объединяются.',
 convert:'Кодирование обрабатывает первую аудиодорожку. Copy не перекодирует потоки; состав результата зависит от выбранного контейнера.',
 fps:'eac3to меняет длительность дорожки с исходного FPS на целевой. Можно выбрать любое значение; поддержка конкретной частоты зависит от eac3to. FLAC — без потерь после обработки.',
 tags:'Добавляет тег Encoding settings к первой видеодорожке. Укажите фактические настройки исходного видео.',
 clear_tags:'Удаляет глобальные теги, теги дорожек и статистику дорожек при remux.',
 attachments:'Удаляет вложения Matroska (например, шрифты). Остальные дорожки сохраняются.',
 crc:'FFmpeg remux без CRC32: видеопотоки и звук копируются.',
 rename:'ID аудиодорожки из окна «Дорожки файла» = новое имя. ID начинается с 0. Можно задать несколько строк.',
 flags:'ID любой дорожки из окна «Дорожки файла» = 0 или 1. ID начинается с 0. Изменяются только указанные флаги.',
 tracks:'ID дорожек mkvmerge (начиная с 0). Неуказанные дорожки сохраняются. Список ID можно посмотреть в MKVToolNix.',
 import:'Для каждого видео ищется аудио с совпадающим именем в указанной папке. Добавленное аудио получает default; у исходных аудиодорожек снимается default.',
 remove_audio:'FFmpeg удаляет все аудиодорожки без перекодирования видео. Файлы без звука пропускаются, оригиналы и существующие результаты сохраняются.',
 encode:'Видео перекодируется выбранным кодировщиком; доступны NVIDIA NVENC, CPU и Vulkan при поддержке FFmpeg. В MKV звук, субтитры и остальные потоки копируются; MP4 сохраняет видео и звук. CQ не означает математически идентичное изображение; HEVC Main10 не гарантирует сохранение Dolby Vision / HDR metadata.'
};
const instructions:Record<string,string[]>={
 manual_delay:['Выберите аудиофайл или папку (при необходимости включите вложенные папки).','Выберите «Добавить» (+) или «Убрать» (−) и укажите величину в миллисекундах.','Очередь обновится автоматически. Удалите лишние задания или снимите отметки, затем запустите.'],
 edit:['Выберите аудиофайлы; для режима «Из имени подпапки» укажите родительский каталог.','Выберите «Вставить» (+) или «Вырезать» (−), либо задержку из имени подпапки; задайте позицию H:MM:SS.mmm.','Проверьте автоматически сформированную очередь, затем запустите обработку.'],
 collect:['Выберите корневую папку, где должны быть собраны результаты.','Проверьте автоматически сформированный список перемещаемых файлов.','Отметьте нужные файлы и запустите; проверьте журнал.'],
 folders:['Выберите папку, в которой нужно создать подпапки.','Введите задержки по строкам или загрузите TXT, например +120, -157, 0.','Проверьте имена в очереди и нажмите «Запустить».'],
 convert:['Выберите исходный файл или папку.','Выберите кодек, кодировщик и формат файла. Для кодирования укажите режим качества или собственные параметры.','Проверьте выходные пути в очереди и запустите выбранные задания.'],
 fps:['Выберите исходный аудиофайл или папку.','Укажите исходный и целевой FPS (например 23.976 → 24.000), затем формат результата.','Проверьте очередь и запустите отмеченные файлы.'],
 tags:['Выберите MKV или папку с файлами.','Введите фактические параметры кодирования в поле Encoding settings.','Проверьте выходные пути в очереди и запустите.'],
 clear_tags:['Выберите MKV или папку с файлами.','Проверьте очередь и убедитесь, что выбранные файлы действительно нужно очистить.','Отметьте задания, нажмите «Запустить» и проверьте выходные копии.'],
 attachments:['Выберите MKV или папку; учтите, что могут удалиться шрифты субтитров.','Проверьте очередь, отметьте файлы для обработки.','Запустите и проверьте выходные копии.'],
 crc:['Выберите MKV или папку.','Проверьте имена файлов результата в очереди.','Запустите обработку без перекодирования потоков.'],
 rename:['Выберите MKV или папку.','Введите строки «ID=имя» (например 11=Persona99). Для пресета проверьте ID в каждом файле.','При необходимости откройте «Дорожки» в очереди, затем запустите.'],
 flags:['Выберите MKV или папку.','Укажите строки «ID=0» или «ID=1». Используйте ID из окна «Дорожки файла».','В очереди проверьте дорожки и запустите выбранные задания.'],
 tracks:['Выберите MKV или папку.','Задайте порядок через запятую и нужные поля в виде ID=значение либо выберите пресет.','В очереди откройте «Дорожки» для проверки ID, затем запустите обработку.'],
 import:['Выберите видеоролик или папку с видео.','Укажите папку аудио, расширение и язык; имена без расширения должны совпадать.','Проверьте соответствия в очереди и запустите.'],
 remove_audio:['Выберите видео или папку (при необходимости с подпапками).','Выберите контейнер результата и режим сохранения остальных потоков.','Проверьте очередь и запустите. Результат: _no_audio; FFprobe проверяет наличие звука.'],
 encode:['Выберите видеоролик или папку.','Выберите готовый NVENC-пресет или создайте собственный для NVENC, CPU или Vulkan. Меньший CQ / CRF обычно означает выше качество и больше размер.','Проверьте пресет, затем очередь и запустите. Для аппаратного кодирования нужны совместимые GPU, драйвер и FFmpeg.']
};
function initialize(kind:string){req.kind=kind;req.mode=kind==='edit'?'manual':'smart';if(kind==="remove_audio"){req.format="source";req.keep_other=false;}else if(kind==="fps")req.format="auto";else if(kind==="convert"||kind==="encode")req.format="mkv";req.text=kind==='tags'?meta:kind==='folders'?(props.folderList??''):'';req.defaults='';}
initialize(props.kind);if(props.kind==='encode'&&customs.value.some(p=>p.id==='h264_max'))applyPreset('h264_max');
watch(()=>props.folderList,value=>{if(req.kind==='folders'&&req.text!==(value??''))req.text=value??'';},{flush:'sync'});
watch(()=>req.text,value=>{if(req.kind==='folders'&&value!==props.folderList)emit('update:folderList',value);},{flush:'sync'});
const defaults=computed(()=>props.settings as {qaac_quality?:number;ffmpeg_bitrate?:number;ffmpeg_aac_quality?:number});
watch(()=>[defaults.value.qaac_quality??91,defaults.value.ffmpeg_bitrate??256,defaults.value.ffmpeg_aac_quality??2] as const,(values,previous)=>{if(req.kind!=='convert')return;if(!previous||req.quality===previous[0])req.quality=values[0];if(!previous||req.bitrate===previous[1])req.bitrate=values[1];if(!previous||req.ffmpeg_quality===previous[2])req.ffmpeg_quality=values[2];},{immediate:true});
function setPreset(preset:string){req.cq=preset==='hevc_main10'?15:preset.endsWith('balanced')?18:16;}
function renamePreset(v:string){
  if(v==='single')req.text='1=MVO, R5';
  else if(v==='pair')req.text='5=AVO | Гаврилов А. | DTS-HD MA | 5.1 | 1909 kbps\n6=AVO | Немахов Ю. | DTS-HD MA | 5.1 | 1909 kbps';
  else req.text='1=DUB | Blu-ray\n2=DUB | Видеосервис/Нева-1\n3=MVO | Superbit\n4=MVO | Киномания\n5=MVO | Jaskier\n6=MVO | СТС\n7=MVO | ОРТ\n8=DVO | НТВ+\n9=AVO | А.Гаврилов\n10=AVO | Ю.Живов\n11=AVO | В.Завгородний\n12=AVO | В.Назаров\n13=AVO | И.Дольский\n14=AVO | Н.Антонов\n15=AVO | М.Латышев\n18=Original | Blu-ray';
}
function trackPreset(v:string){req.order=v==='v6'?'0,7,2,8,1,5,3,4,6,9,10,11,12,13,14,15':v==='only'?'0,1,3,4,2,5,6':'0,1,2,3,4,5,6,7';req.defaults=v==='v6'?'8=0\n2=1':v==='only'?'':'1=0\n3=1';req.text=v==='v6'?'7=Original':v==='only'?'':'2=Original (FLAC 5.1)';req.languages=v==='v6'||v==='only'?'':'0=jpn\n1=jpn\n2=jpn\n3=rus\n4=rus\n5=rus\n6=rus\n7=rus';req.dimensions=v==='v6'||v==='only'?'':'0=1920x1080';}
// Each mounted operation owns its source, exclusions, settings and queue.
const excluded=new Set<string>(), unchecked=new Set<string>();
const folderEditor=ref<HTMLTextAreaElement|null>(null),folderGutter=ref<HTMLElement|null>(null);
const folderLines=computed(()=>req.text.split(/\r?\n/));
const folderKnown=computed(()=>folderLines.value.map(line=>line.trim().split(/\s+/).at(-1)?.replace(/ms$/i,'')??'').filter(line=>/^[+-]?\d+$/.test(line)&&Math.abs(Number(line))<=3600000));
function syncGutter(){if(folderGutter.value&&folderEditor.value)folderGutter.value.scrollTop=folderEditor.value.scrollTop;}
function rebuildFolders(){excluded.clear();unchecked.clear();scheduleScan(false,true);}
// Explicit transfers start a fresh folder queue, even when the new text is identical.
// Manual editing and ordinary navigation still preserve the current list and source.
watch(()=>props.folderTransferRevision,()=>{if(req.kind==='folders'){excluded.clear();unchecked.clear();logs.value=[];scheduleScan(false,false);}},{flush:'post'});
function clearFolderQueue(){revision++;clearTimeout(timer);scanning.value=false;rows.value=[];selected.value=[];jobs.value={};signature.value='';done.value=total.value=0;error.value='';configurationIssue.value='';notify('Очередь очищена');}
let revision=0,timer:ReturnType<typeof setTimeout>|undefined;
function clearQueue(){
 revision++;clearTimeout(timer);scanning.value=false;
 rows.value=[];selected.value=[];jobs.value={};logs.value=[];signature.value='';
 done.value=total.value=0;error.value='';configurationIssue.value='';inspected.value=[];inspectName.value='';
 excluded.clear();unchecked.clear();req.root='';
}
function setSource(path:string){
 if(running.value||presetTesting.value)return;
 if(req.root===path){if(isMetadataQueue(req.kind))scheduleScan(false,true);else{clearQueue();req.root=path;}}
 else req.root=path;
}
defineExpose({setSource});
async function choose(key:'root'|'audio_folder',directory=true){try{const p=await openRemembered(dialogKey('tool.'+req.kind+'.'+key),{directory,multiple:false},req[key]);if(typeof p==='string'){if(key==='root')setSource(p);else{req[key]=p;notify('Папка выбрана');}}}catch(e){error.value=String(e);}}
function unsigned(value:unknown){return typeof value==='number'&&Number.isInteger(value)&&value>=0&&value<=0xffffffff?value:0xffffffff;}
function normalizedRequest(){return {...req,root:req.root.trim(),
 delay:req.kind==='edit'&&req.mode==='folder'?0:typeof req.delay==='number'&&Number.isInteger(req.delay)&&Math.abs(req.delay)<=3600000?req.delay:3600001,
 bitrate:unsigned(req.bitrate),fps_bitrate:unsigned(Number(req.fps_bitrate)),quality:unsigned(req.quality),ffmpeg_quality:unsigned(req.ffmpeg_quality),cq:unsigned(req.cq)};}
function requestSnapshot(){return JSON.stringify(normalizedRequest());}
function previewSnapshot(){return JSON.stringify(metadataPreviewRequest(normalizedRequest()));}
function scheduleScan(sourceChanged:boolean,announce=sourceChanged){
 const token=++revision;clearTimeout(timer);trackCounts.value={};trackLoading.value={};
 if(sourceChanged){excluded.clear();unchecked.clear();logs.value=[];inspected.value=[];inspectName.value='';}
 error.value='';configurationIssue.value='';if(sourceChanged){rows.value=[];selected.value=[];}if(sourceChanged||!isMetadataQueue(req.kind))jobs.value={};signature.value='';done.value=total.value=0;
 scanning.value=!!req.root.trim();
 if(!scanning.value)return;
 const snapshot=previewSnapshot();
 timer=setTimeout(async()=>{
  try{
   const result=await invoke<{rows:Row[];issue:string|null}>('scan_tool',{request:JSON.parse(snapshot)});
   if(token!==revision)return;
   rows.value=result.rows.filter(r=>!excluded.has(r.input));
   configurationIssue.value=isMetadataQueue(req.kind)?'':result.issue??'';
   signature.value=snapshot;
   selected.value=rows.value.filter(r=>!rowWarning(r)&&!unchecked.has(r.input)&&jobs.value[r.input]?.status!=='done').map(r=>r.input);if(hasTracks.value)void loadTrackCounts(token);if(announce)notify('Очередь обработки сформирована',rows.value.some(r=>!!rowWarning(r))?'warning':'success',selected.value.length+' / '+rows.value.length);
  }catch(e){if(token===revision){error.value=String(e);rows.value=[];selected.value=[];}}
  finally{if(token===revision)scanning.value=false;}
 },250);
}
let previousRoot=req.root;
watch(previewSnapshot,()=>{
 const changed=previousRoot!==req.root;
 previousRoot=req.root;scheduleScan(changed);
},{flush:'sync'});
function toggle(id:string){
 if(!selectable.value.some(r=>r.input===id))return;
 if(selected.value.includes(id)){unchecked.add(id);selected.value=selected.value.filter(i=>i!==id);}
 else{unchecked.delete(id);selected.value=[...selected.value,id];}
}
function toggleAll(){const ids=selectable.value.map(r=>r.input);if(all.value){ids.forEach(id=>unchecked.add(id));selected.value=[];}else{ids.forEach(id=>unchecked.delete(id));selected.value=ids;}}
function removeRow(id:string){
 if(running.value||scanning.value)return;
 excluded.add(id);unchecked.delete(id);rows.value=rows.value.filter(r=>r.input!==id);selected.value=selected.value.filter(i=>i!==id);delete jobs.value[id];
 if(inspectName.value===id){inspected.value=[];inspectName.value='';trackDialog.value=false;}
 if(!rows.value.length)clearQueue();notify('Файл удалён из очереди');
}
async function start(){if(!canStart.value||rows.value.some(r=>selected.value.includes(r.input)&&!!rowWarning(r)))return;const executionRequest=JSON.parse(requestSnapshot());const batchIds=selected.value.filter(id=>selectable.value.some(r=>r.input===id));if(!batchIds.length)return;prepareOperationSound(()=>running.value&&!stopping.value);running.value=true;stopping.value=false;emit('busy',true);notify('Обработка запущена','info');error.value='';jobs.value=prepareBatchJobs(jobs.value,batchIds,isMetadataQueue(req.kind));logs.value=[];done.value=0;total.value=batchIds.length;try{await connect();await invoke('run_tool',{request:executionRequest,selected:batchIds,settings:props.settings});selected.value=selected.value.filter(i=>jobs.value[i]?.status!=='done');if(hasTracks.value)void loadTrackCounts(revision);}catch(e){error.value=String(e);}finally{const stopped=stopping.value,result=batchResult(jobs.value,batchIds),completed=result.completed,failed=!!error.value||result.failed;running.value=false;stopping.value=false;emit('busy',false);notifyFinished(failed?'Обработка завершена с ошибками':stopped?'Обработка остановлена':completed===total.value?'Обработка завершена':'Обработка не завершена',failed?'error':stopped||completed!==total.value?'warning':'success',completed+' / '+total.value);}}
async function stop(){if(!running.value||stopping.value)return;stopping.value=true;try{await invoke('cancel_tasks');if(running.value)notify('Запрошена остановка','info');}catch(e){error.value=String(e);stopping.value=false}}
watch(error,value=>{if(value)notify(value,'error');});
watch(customError,value=>{if(value)notify(value,'error');});
watch(presetError,value=>{if(value)notify(value,'error');});
type TrackInfo={id:number;kind:string;codec:string;name:string;language:string;default:boolean};
const inspected=ref<TrackInfo[]>([]), inspectName=ref(''),inspecting=ref('');
const trackCounts=ref<Record<string,number>>({}),trackLoading=ref<Record<string,boolean>>({});
let countGeneration=0;
async function loadTrackCounts(token:number){
 const generation=++countGeneration;trackCounts.value={};trackLoading.value={};
 if(!props.ready||inspectMissing.value.length||!hasTracks.value)return;
 const paths=rows.value.map(r=>r.input);let index=0;
 async function worker(){while(generation===countGeneration&&token===revision&&index<paths.length){
  const path=paths[index++]!;trackLoading.value[path]=true;
  try{const t=await invoke<TrackInfo[]>('inspect_tracks',{path,settings:props.settings});if(token===revision&&generation===countGeneration)trackCounts.value[path]=t.filter(x=>x.kind==='audio').length;}
  catch{}finally{if(generation===countGeneration)delete trackLoading.value[path];}
 }}
 await Promise.all(Array.from({length:Math.min(4,paths.length)},()=>worker()));
}
const trackDialog=ref(false);
let trackFocus:HTMLElement|null=null;
watch(trackDialog,async open=>{if(open){trackFocus=document.activeElement as HTMLElement;await nextTick();document.querySelector<HTMLElement>('.tool-track-dialog .track-close')?.focus();}else{await nextTick();if(trackFocus?.isConnected)trackFocus.focus();}});
function trackKeys(e:KeyboardEvent){if(e.key==='Escape'){e.preventDefault();trackDialog.value=false;}else if(e.key==='Tab'){e.preventDefault();document.querySelector<HTMLElement>('.tool-track-dialog .track-close')?.focus();}}

async function inspect(path:string){if(!props.ready||inspectMissing.value.length||inspecting.value)return;inspecting.value=path;const token=revision;try{const result=await invoke<TrackInfo[]>('inspect_tracks',{path,settings:props.settings});if(token===revision&&rows.value.some(r=>r.input===path)){inspected.value=result;inspectName.value=path;trackCounts.value[path]=result.filter(x=>x.kind==='audio').length;trackDialog.value=true;}}catch(e){if(token===revision)error.value=String(e);}finally{inspecting.value='';}}
async function importTxt(){try{const p=await openRemembered(dialogKey('tool.folders.importTxt'),{multiple:false,filters:[{name:'TXT',extensions:['txt']}]});if(typeof p==='string'){req.text=await invoke<string>('read_delay_file',{path:p});notify('Список задержек загружен');}}catch(e){error.value=String(e);}}
watch(()=>req.kind,()=>{inspected.value=[];inspectName.value='';});
const unlisten:UnlistenFn[]=[];let subscriptionGeneration=0,subscription:Promise<void>|null=null;
function disconnect(){subscriptionGeneration++;unlisten.splice(0).forEach(f=>f());subscription=null;}
function connect(){
 if(subscription)return subscription;
 const token=++subscriptionGeneration;
 const retain=(fn:UnlistenFn)=>{if(token===subscriptionGeneration)unlisten.push(fn);else fn();};
 subscription=(async()=>{retain(await listen<Job>('tool-job',e=>{if(!running.value)return;jobs.value[e.payload.input]=e.payload;done.value=e.payload.done;total.value=e.payload.total;}));if(token!==subscriptionGeneration)return;retain(await listen<Log>('tool-log',e=>{if(!running.value)return;logs.value.push(e.payload);if(logs.value.length>2000)logs.value.shift();if(logPanel.value)nextTick(()=>{if(logPanel.value)logPanel.value.scrollTop=logPanel.value.scrollHeight});}));})();
 return subscription;
}
onActivated(()=>{void connect().catch(e=>{disconnect();error.value=String(e);});});
onDeactivated(()=>{disconnect();trackDialog.value=false;});
onBeforeUnmount(()=>{revision++;clearTimeout(timer);clearTimeout(presetNoticeTimer);disconnect();});
</script>
<template>
 <div class="heading with-action"><div><h1 class="heading-icon tool-heading"><component :is="headingIcons[page]" :size="26"/> {{tr(group.title)}}</h1></div><ScriptButton :kind="req.kind" :format="req.format" :disabled="running||presetTesting"/></div>
 <div v-if="group.items.length>1" class="tool-tabs operation-tabs"><button v-for="[key,label] in group.items" :key="key" :class="req.kind===key?'primary':'secondary'"  :disabled="running||presetTesting" @click="emit('operation',key)"><component :is="operationIcons[key]" :size="17"/> {{tr(label)}}</button></div>
 <div v-if="error" class="alert error"><AlertCircle :size="18"/><span>{{tr(error)}}</span><button class="ghost" @click="error=''">{{tr("Закрыть")}}</button></div>
 <ToolAvailabilityNotice v-if="ready" :missing="requiredMissing" :partial="req.kind==='manual_delay'&&(!rows.length||rows.some(r=>!rowWarning(r)))" @settings="emit('configure-tools')"/>
 <ToolAvailabilityNotice v-if="ready&&!requiredMissing.length" :missing="optionalInspectMissing" partial @settings="emit('configure-tools')"/>
 <section class="panel source">
  <div class="field"><label>{{tr("Источник")}}</label><div class="source-row"><input v-model="req.root" :aria-label="tr('Источник')" :disabled="running||presetTesting" :placeholder="tr('Абсолютный путь к папке или файлу')"/><button class="secondary" :disabled="running||presetTesting" @click="choose('root')"><FolderOpen :size="17"/> {{tr("Папка")}}</button><button v-if="!['folders','collect'].includes(req.kind)&&!(req.kind==='edit'&&req.mode==='folder')" class="secondary" :disabled="running||presetTesting" @click="choose('root',false)"><File :size="17"/> {{tr("Файл")}}</button><button v-if="req.kind==='folders'" class="secondary" :disabled="running||presetTesting" @click="importTxt"><File :size="17"/> {{tr("Файл")}}</button><button class="secondary icon-button" :disabled="running||presetTesting||!req.root" :data-tooltip="tr('Очистить источник')" :aria-label="tr('Очистить источник')" @click="clearQueue();notify('Очередь очищена')"><X :size="18"/></button></div></div>
  <label v-if="!['folders','collect'].includes(req.kind)" class="option" :data-tooltip='tr("Включает в обработку подходящие файлы из вложенных папок выбранного источника.")'><input type="checkbox" v-model="req.recursive" :disabled="running||presetTesting"/> {{tr("Обрабатывать вложенные папки")}}</label>
 </section>
 <section v-if="!['collect','clear_tags','attachments','crc'].includes(req.kind)" class="panel source tool-options"><fieldset :disabled="running||presetTesting">
  <AudioConversionOptions v-if="req.kind==='convert'" :request="req" :disabled="running||presetTesting" :default-bitrate="defaults.ffmpeg_bitrate??256"/>
  <template v-if="req.kind==='fps'">
   <div class="full-field fps-row" :class="{'fps-manual-rate':fpsHasBitrate&&req.fps_bitrate_mode==='manual','fps-lossless':!fpsHasBitrate}"><AppSelect :label="tr('Формат результата')" :model-value="req.format" @update:model-value="setFpsFormat" :options="fpsFormats" :disabled="running||presetTesting"/>
   <AppSelect v-if="fpsHasBitrate" :label="tr('Режим битрейта')" v-model="req.fps_bitrate_mode" :options="fpsBitrateModes" :disabled="running||presetTesting"/>
   <AppSelect v-if="fpsHasBitrate&&req.fps_bitrate_mode==='manual'" :label="tr('Битрейт, кбит/с')" v-model="req.fps_bitrate" :options="fpsRates" :disabled="running||presetTesting" :editable="['eac3','aac'].includes(req.format)"/>
   <AppSelect :label="tr('Исходный FPS')" v-model="req.from_fps" :options="fpsValues" :disabled="running||presetTesting" editable/>
   <AppSelect :label="tr('Целевой FPS')" v-model="req.to_fps" :options="fpsValues" :disabled="running||presetTesting" editable/>
   <button class="secondary icon-button" :aria-label="tr('Поменять FPS местами')" :data-tooltip="tr('Поменять исходный и целевой FPS местами')" @click="[req.from_fps,req.to_fps]=[req.to_fps,req.from_fps]"><ArrowUpDown :size="18"/></button></div>
   <div class="form-informer full-field">{{tr("Автоматически: WAV/W64, FLAC, AC3 и DTS сохраняют подходящий формат, AAC, E-AC3 и HD-аудио преобразуются в FLAC. FPS можно выбрать из списка или ввести вручную.")}}<br/>{{tr("Входные форматы: WAV, W64, FLAC, AC3, E-AC3, DTS, AAC, THD / TrueHD, DTS-HD. Поддержка выходного формата зависит от версии eac3to.")}}<template v-if="fpsHasBitrate"><br/>{{tr(req.fps_bitrate_mode==='source'?'Как в оригинале: битрейт определяется для каждого файла. При смене кодека или неизвестном битрейте выберите автоматический или ручной режим.':req.fps_bitrate_mode==='auto'?'Автоматический битрейт: параметры выбирает eac3to.':'Ручной битрейт применяется ко всем выбранным файлам.') }}<template v-if="req.format==='auto'"> {{tr('Для ручного битрейта выберите конкретный формат результата.')}}</template><template v-if="req.format==='aac'&&req.fps_bitrate_mode==='source'"> {{tr('Для AAC используется оценка среднего битрейта; размер результата может отличаться.')}}</template></template><br/>{{tr('Результаты с суффиксом _fps сохраняются на один уровень выше папки исходного файла.')}}</div>
  </template>
  <SignedDelay v-if="req.kind==='manual_delay'" class="full-field" v-model="req.delay"/>
  <template v-if="req.kind==='edit'">
   <div class="full-field edit-options-row" :class="{'folder-mode':req.mode==='folder'}">
    <SignedDelay v-if="req.mode!=='folder'" v-model="req.delay" edit/>
    <AppSelect :label="tr('Источник задержки')" v-model="req.mode" :options="delayModes" :disabled="running||presetTesting"/>
    <label>{{tr("Позиция (H:MM:SS.mmm)")}}<input v-model="req.timestamp" placeholder="0:00:01.000"/></label>
   </div>
  </template>
  <div v-if="req.kind==='rename'" class="tool-tabs preset-tabs full-field"><button class="secondary" @click="renamePreset('single')"><FileAudio :size="17"/> {{tr("Одна дорожка")}}</button><button class="secondary" @click="renamePreset('pair')"><Files :size="17"/> {{tr("ID 5 и 6")}}</button><button class="secondary" @click="renamePreset('multi')"><ListMusic :size="17"/> {{tr("Набор ID до 18")}}</button><span class="spacer"/><button class="secondary" :disabled="!req.text.trim()" @click="req.text=''"><RotateCcw :size="16"/> {{tr("Сбросить")}}</button></div><label v-if="['tags','rename'].includes(req.kind)" class="full-field">{{tr(req.kind==='tags'?'Encoding settings':req.kind==='rename'?'ID = имя':'Список задержек')}}<textarea rows="5" v-model="req.text" :placeholder="tr(req.kind==='folders'?'+120\n-157\n0':req.kind==='tags'?'Параметры кодирования':'1=MVO, R5')"/></label>
  <div v-if="req.kind==='folders'" class="full-field folder-list-editor"><div class="section-head folder-list-head"><div class="folder-list-title"><label for="folder-delay-list">{{tr("Список задержек")}}</label><span class="muted">{{folderLines.filter(l=>l.trim()).length}} {{tr("строк")}} · {{new Set(folderKnown.map(Number)).size}} {{tr("уникальных задержек")}}</span></div><span class="spacer"/><button class="secondary icon-button" :disabled="!req.text" :aria-label="tr('Очистить список')" :data-tooltip="tr('Очистить список')" @click="req.text=''"><Trash2 :size="16"/></button></div><div class="numbered-editor"><div ref="folderGutter" class="line-gutter" aria-hidden="true"><div v-for="(_,i) in folderLines" :key="i">{{i+1}}</div></div><textarea id="folder-delay-list" ref="folderEditor" rows="10" wrap="off" v-model="req.text" @scroll="syncGutter" placeholder="+120&#10;-157&#10;0"/></div><div class="form-informer">{{tr("Одинаковые задержки создают одну общую папку. Строки с прочерком сохраняются в списке, но не создают папок.")}}</div></div>
   <div v-if="req.kind==='flags'" class="full-field flag-editor"><div class="tool-tabs"><label for="default-flags">{{tr("ID = флаг (0 / 1)")}}</label><span class="spacer"/><button class="secondary" :disabled="!req.defaults.trim()" @click="req.defaults=''"><RotateCcw :size="16"/> {{tr("Сбросить")}}</button></div><textarea id="default-flags" rows="4" v-model="req.defaults" placeholder="12=0&#10;2=1"/></div>
  <template v-if="req.kind==='tracks'"><div class="tool-tabs preset-tabs full-field"><button class="secondary" @click="trackPreset('v2')"><SlidersHorizontal :size="17"/> {{tr("Пресет v2–v5")}}</button><button class="secondary" @click="trackPreset('v6')"><SlidersHorizontal :size="17"/> {{tr("Пресет v6")}}</button><button class="secondary" @click="trackPreset('only')"><ListOrdered :size="17"/> {{tr("Только порядок")}}</button><span class="spacer"/><button class="secondary" :disabled="![req.order,req.text,req.defaults,req.languages,req.dimensions].some(v=>v.length>0)" @click="Object.assign(req,{order:'',text:'',defaults:'',languages:'',dimensions:''})"><RotateCcw :size="16"/> {{tr("Сбросить")}}</button></div><label class="full-field">{{tr("Порядок ID (через запятую)")}}<input v-model="req.order" placeholder="0,1,3,4,2,5,6"/></label><label>{{tr("Названия (ID=имя)")}}<textarea rows="4" v-model="req.text" :placeholder="tr('1=Название дорожки')"/></label><label>{{tr("Флаги (ID=0/1)")}}<textarea rows="4" v-model="req.defaults" :placeholder="tr('1=0, 2=1 (по строкам)')"/></label><label>{{tr("Языки (ID=rus/jpn)")}}<textarea rows="4" v-model="req.languages" placeholder="0=jpn"/></label><label>{{tr("Размер отображения (ID=1920x1080)")}}<textarea rows="4" v-model="req.dimensions" placeholder="0=1920x1080"/></label></template>
  <template v-if="req.kind==='import'"><label class="full-field">{{tr("Папка внешнего аудио")}}<div class="source-row"><input v-model="req.audio_folder" :placeholder="tr('Путь к папке с аудио')"/><button class="secondary" @click="choose('audio_folder')"><FolderOpen :size="17"/> {{tr("Папка")}}</button></div></label><div class="full-field import-options"><AppSelect :label="tr('Расширение')" v-model="req.audio_ext" :options="audioExtensions" :disabled="running||presetTesting"/><label>{{tr("Язык добавленного аудио")}}<input v-model="req.language" :placeholder="tr('Например, rus')"/></label><label>{{tr("Язык видео (необязательно)")}}<input v-model="req.video_language" :placeholder="tr('Например, jpn')"/></label></div></template>
  <template v-if="req.kind==='encode'">
   <div class="full-field encode-options-row">
    <AppSelect :label="tr('Пресет')" :model-value="creatingPreset?'new':chosenPreset" :options="presetOptions" :disabled="running||presetTesting||savingPreset" @update:model-value="choosePreset"/>
    <label v-if="req.preset!=='custom'&&!creatingPreset">CQ (1–51)<input type="number" min="1" max="51" placeholder="16" v-model.number="req.cq" :disabled="editing||commandDirty"/></label>
    <div v-else-if="!creatingPreset" class="custom-preset-actions"><button class="secondary" :disabled="editing||commandDirty" @click="openPreset(true)"><Pencil :size="16"/> {{tr("Изменить")}}</button><button class="secondary" :disabled="editing||commandDirty" @click="deleteCustom"><Trash2 :size="16"/> {{tr(videoPresets.some(p=>p.value===chosenPreset)?'Сбросить':'Удалить')}}</button></div>
    <AppSelect label="GPU Decode" v-model="req.gpu_decode" :options="gpuDecoders" :disabled="running||presetTesting||commandDirty"/>
    <AppSelect :label="tr('Формат результата')" v-model="req.format" :options="opts([['mkv','MKV'],['mp4','MP4']])" :disabled="running||presetTesting||commandDirty"/>
   </div>
<div v-if="editing" class="full-field custom-preset-editor"><label>{{tr("Название пресета")}}<input v-model="draft.name" :placeholder="tr('Например, HEVC HQ 10-bit')"/></label><AppSelect :label="tr('Кодек')"  :model-value="draft.codec" :options="encoderOptions" @update:model-value="draft.codec=$event;draft.args=encoderDefaults[$event]??'';presetResult=''"/><label class="full-field">{{tr("Параметры кодирования")}}<textarea rows="4" v-model="draft.args" @input="presetResult=''" placeholder="-preset p7 -rc vbr -cq 16"/></label><small class="full-field">{{tr("Только параметры видеокодека. Вход, выход, карта потоков и защита исходников задаются программой. Vulkan: декодирование CPU, загрузка кадров NV12 (8 бит), совместимый GPU, драйвер и сборка FFmpeg. Проверьте пресет перед сохранением. CPU-пресеты используют CRF.")}}</small><div class="full-field custom-preset-actions"><button class="secondary" :disabled="presetUnavailable||savingPreset||presetTesting||!draft.args.trim()" @click="testPreset(true)"><RefreshCw :size="16" :class="{spinning:presetTesting}"/> {{tr(presetTesting?'Проверка…':'Тестирование пресета')}}</button><span v-if="presetResult" class="preset-success" role="status">{{tr(presetResult)}}</span><span v-if="customError" class="preset-error" role="alert">{{tr(customError)}}</span><span class="spacer"/><button class="primary" :disabled="savingPreset" @click="saveCustom">{{tr(savingPreset?'Проверка…':'Сохранить пресет')}}</button><button class="secondary" :disabled="savingPreset" @click="cancelDraft">{{tr("Отмена")}}</button></div></div>
       <div v-if="!editing" class="full-field preset-command"><label class="field-label" for="encode-command">{{tr("Параметры FFmpeg")}}</label><textarea id="encode-command" rows="3" v-model="commandDraft" :disabled="!presetArgs||presetTesting||savingPreset" :placeholder="tr(presetPreviewError||'Подготовка параметров…')" @input="commandChanged"/><div class="form-informer">{{tr(req.format==='mp4'?'MP4: видео кодируется, аудио копируется; субтитры и вложения не переносятся.':'MKV: остальные типы потоков копируются.')}} {{tr("Вход, выход и карта потоков защищены.")}}</div></div>
    <div v-if="!editing" class="full-field preset-test-row"><button type="button" class="secondary" :disabled="presetUnavailable||presetTesting||running||scanning||savingPreset||!presetArgs" @click="testPreset()"><RefreshCw :size="17" :class="{spinning:presetTesting}"/> {{tr(presetTesting?'Тестирование…':'Тестирование пресета')}}</button><span v-if="presetResult" class="preset-success" role="status"><CheckCircle2 :size="17"/> {{tr(presetResult)}}</span><button v-if="presetError" class="ghost preset-error" @click="presetModal=true"><Info :size="17"/> {{tr("Ошибка")}}</button><span class="spacer"/><template v-if="commandDirty"><button class="secondary" @click="resetCommand" :disabled="presetTesting||savingPreset">{{tr("Сбросить изменения")}}</button><button class="primary" :disabled="presetTesting||savingPreset" @click="confirmPreset='replace'">{{tr("Сохранить в пресете")}}</button></template></div>
  </template>
  <AppSelect v-if="req.kind==='remove_audio'" class="full-field" :label="tr('Контейнер результата')" v-model="req.format" :options="opts([['source','Как у источника'],['mkv','MKV']])" :disabled="running||presetTesting"/><label v-if="req.kind==='remove_audio'" class="option full-field" :data-tooltip='tr("Удаляет только звуковые дорожки, сохраняя видео, субтитры и остальные потоки. Если выключено, остаётся только видео.")'><input type="checkbox" v-model="req.keep_other"/> {{tr("Сохранить субтитры и остальные потоки")}}</label>
   <div v-if="metadataHint" class="form-informer form-informer-neutral form-informer-inline full-field" role="status"><Info :size="17"/><span>{{tr(metadataHint)}}</span></div>
  <label v-if="['rename','flags'].includes(req.kind)" class="option full-field"><input type="checkbox" v-model="req.in_place"/> {{tr('Редактировать исходный файл без копирования')}}</label>
  <div v-if="['rename','flags','tags','tracks'].includes(req.kind)" class="form-informer full-field">{{tr(req.in_place&&['rename','flags'].includes(req.kind)?'Изменяются метаданные исходного файла без муксинга. При остановке текущий файл завершится. Снимите отметку для создания копии.':'Безопасный режим: создаётся новая копия, исходный файл не изменяется.')}}</div>
  </fieldset>
 </section>
 <section class="panel queue generic-queue"><div class="section-head"><div class="section-heading-stack"><h2>{{tr("Очередь обработки")}}</h2><span class="muted">{{tr(rows.length)}} {{tr("файлов /")}} {{tr(selected.length)}} {{tr("выбрано")}}</span></div><span class="spacer"/><button v-if="req.kind==='folders'" class="secondary icon-button queue-rebuild" :aria-label="tr('Сформировать очередь')" :data-tooltip="tr('Сформировать очередь')" :disabled="running||scanning||!req.root||!req.text.trim()" @click="rebuildFolders"><RefreshCw :size="17"/></button><button class="secondary icon-button queue-clear" :aria-label="tr('Очистить')" :data-tooltip="tr('Очистить')" :disabled="running||presetTesting||(!req.root&&!rows.length)" @click="req.kind==='folders'?clearFolderQueue():(clearQueue(),notify('Очередь очищена'))"><Trash2 :size="17"/></button><button v-if="running" class="secondary queue-stop" :disabled="stopping" @click="stop"><Square :size="15"/> {{tr(stopping?'Остановка…':'Остановить')}}</button><button class="queue-run" :class="running||canStart?'primary':'secondary'" :disabled="!canStart" :data-processing="running?'true':undefined" @click="start"><LoaderCircle v-if="running" class="spinning" :size="16"/><ChevronRight v-else :size="16"/> {{tr(running?'Обработка…':'Запустить')}}</button></div><div class="table-wrap"><table><thead><tr><th class="check"><input type="checkbox" :checked="all" :disabled="running||presetTesting||!valid||!selectable.length" @change="toggleAll" :aria-label="tr('Выбрать все')"/></th><th>{{tr("Источник / результат")}}</th><th v-if="hasTracks" class="track-count-col">{{tr("Дорожки")}}</th><th class="queue-engine-col">{{tr("Движок")}}</th><th class="queue-state-col">{{tr("Статус")}}</th><th class="action-col"><span class="sr-only">{{tr("Удалить из очереди")}}</span></th></tr></thead><tbody><tr v-for="r in rows" :key="r.input"><td class="check"><input type="checkbox" :checked="selected.includes(r.input)" :aria-label="tr('Выбрать '+r.name)" :disabled="running||presetTesting||!valid||!!rowWarning(r)||jobs[r.input]?.status==='done'" @change="toggle(r.input)"/></td><td class="filename" :data-tooltip="r.input" :data-tooltip-sections="JSON.stringify([{heading:tr('Исходный'),text:r.input},{heading:tr('Результат'),text:r.output}])"><strong>{{tr(r.name)}}</strong><small>{{tr(r.output)}}</small></td><td v-if="hasTracks" class="track-count-col"><button class="ghost mux-job-info" :aria-label="tr('Дорожки файла')+' '+r.name" :disabled="running||!!inspecting||!ready||!!inspectMissing.length" @click="inspect(r.input)"><LoaderCircle v-if="inspecting===r.input||trackLoading[r.input]" :size="17" class="spinning"/><Music v-else :size="18"/> <span>{{trackCounts[r.input]??'—'}}</span></button></td><td class="queue-engine"><span class="engine">{{tr(r.engine)}}</span></td><td class="queue-state"><span class="status" :class="jobs[r.input]?.status||(rowWarning(r)?'failed':'pending')" :data-tooltip="tr(jobs[r.input]?.message||rowWarning(r)||'')">{{tr(jobs[r.input]?status[jobs[r.input]!.status]:rowWarning(r)||((metadataState!=='valid'||configurationIssue)?'Ожидает параметров':'Готов к запуску'))}}</span></td><td class="action-col"><button class="ghost remove-row" :disabled="running||presetTesting||scanning" :aria-label="tr('Удалить из очереди '+r.name)" :data-tooltip="tr('Удалить из очереди')" @click="removeRow(r.input)"><X :size="17"/></button></td></tr></tbody></table><div v-if="!rows.length" class="empty"><RefreshCw v-if="scanning" class="spinning" :size="32"/><FolderOpen v-else :size="32"/><strong>{{tr(scanning?'Обновление очереди…':req.root?(configurationIssue?'Ожидает параметров':'Нет подходящих файлов'):'Нет файлов в очереди')}}</strong><span v-if="!scanning">{{tr("Выберите или перетащите источник, настройте операцию.")}}</span></div></div><div class="queue-footer"><span>{{tr(selected.length)}} {{tr("выбрано")}}</span><span class="spacer"/><button v-if="running" class="secondary queue-stop" :disabled="stopping" @click="stop"><Square :size="15"/> {{tr("Остановить")}}</button><button class="queue-run" :class="running||canStart?'primary':'secondary'" :disabled="!canStart" :data-processing="running?'true':undefined" @click="start"><LoaderCircle v-if="running" class="spinning" :size="16"/><ChevronRight v-else :size="16"/> {{tr(running?'Обработка…':'Запустить')}}</button></div></section>
 <Teleport to="body"><div v-if="trackDialog" class="mux-settings-backdrop" @click.self="trackDialog=false" @keydown="trackKeys"><section class="panel mux-settings-dialog tool-track-dialog" role="dialog" aria-modal="true" :aria-label="tr('Дорожки файла')"><div class="section-head"><Music :size="20"/><h2>{{tr("Дорожки файла")}}</h2><span class="spacer"/><button class="secondary icon-button track-close" :aria-label="tr('Закрыть')" @click="trackDialog=false"><X :size="18"/></button></div><div class="mux-settings-body"><small class="muted">{{inspectName}}</small><div class="table-wrap"><table><thead><tr><th class="track-id-col">ID</th><th>{{tr('Дорожки')}}</th><th>{{tr('Название дорожки')}}</th><th>Default</th></tr></thead><tbody><tr v-for="t in inspected" :key="t.id"><td class="track-id-col">{{t.id}}</td><td>{{tr(t.kind)}} · {{t.codec}} · {{t.language}}</td><td>{{t.name||'—'}}</td><td>{{t.default?'✓':'—'}}</td></tr></tbody></table></div></div></section></div></Teleport><section v-if="expertMode" class="panel log"><div class="section-head"><Terminal :size="19"/><h2>{{tr("Журнал выполнения")}}</h2><span class="spacer"/><span class="muted">{{tr(done)}} / {{tr(total)}}</span><LogToggle v-model="logExpanded"/></div><progress v-show="logExpanded" :value="done" :max="total||1"/><div v-show="logExpanded" ref="logPanel" class="log-lines" role="log"><span v-if="!logs.length" class="muted">{{tr("Ожидание запуска…")}}</span><div v-for="(l,i) in logs" :key="i" :class="{err:l.error}">{{tr(l.message)}}</div></div></section>
 <OperationHelp :description="tr(help[req.kind])" :steps="[...instructions[req.kind],['folders','collect'].includes(req.kind)?'Перетащите папку в окно — очередь заполнится автоматически.':'Перетащите файл или папку в окно — очередь заполнится автоматически.']"/>
 <Teleport to="body"><div v-if="presetModal" class="mux-settings-backdrop" @click.self="presetModal=false" @keydown="presetModalKey"><section class="panel mux-settings-dialog preset-error-dialog" role="dialog" aria-modal="true" :aria-label="tr('Ошибка тестирования пресета')"><div class="section-head"><AlertCircle :size="20" class="preset-error"/><h2>{{tr("Ошибка тестирования пресета")}}</h2><span class="spacer"/><button class="secondary icon-button" :aria-label="tr('Закрыть ошибку')" @click="presetModal=false"><X :size="18"/></button></div><div class="mux-settings-body"><pre class="preset-error-log">{{tr(presetError)}}</pre></div><div class="queue-footer"><span class="spacer"/><button class="secondary" @click="presetModal=false">{{tr("Закрыть")}}</button></div></section></div></Teleport>
 <Teleport to="body"><div v-if="confirmPreset" class="mux-settings-backdrop" @click.self="confirmPreset=null" @keydown="confirmKey"><section class="panel mux-settings-dialog preset-error-dialog preset-confirm-dialog" role="dialog" aria-modal="true" :aria-label="tr(confirmPreset==='replace'?'Замена пресета':'Несохранённые изменения')"><div class="section-head"><AlertCircle :size="20" class="preset-error"/><h2>{{tr(confirmPreset==='replace'?'Замена пресета':'Несохранённые изменения')}}</h2></div><div class="mux-settings-body"><p>{{tr(confirmPreset==='replace'?'Вы уверены, что хотите заменить параметры готового пресета?':'Вы уверены, что хотите выйти из редактирования пресета? Несохранённые настройки будут потеряны.')}}</p></div><div class="queue-footer"><span class="spacer"/><button class="secondary" @click="confirmPreset=null">{{tr("Отмена")}}</button><button class="primary" @click="confirmPresetAction">{{tr(confirmPreset==='replace'?'Да, заменить':'Да, выйти')}}</button></div></section></div></Teleport>
</template>
