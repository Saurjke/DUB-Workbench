<script setup lang="ts">
import {computed, onBeforeUnmount, reactive, ref, watch} from 'vue';
import {invoke} from '@tauri-apps/api/core';
import {listen, type UnlistenFn} from '@tauri-apps/api/event';
import {open} from '@tauri-apps/plugin-dialog';
import {Activity, AudioLines, FileAudio, X, Trash2, FolderPlus, Search, Square, Copy, Check, AlertCircle, LoaderCircle, Clock, Gauge, ListChecks} from 'lucide-vue-next';
import AppSelect from './AppSelect.vue';
import OperationHelp from './OperationHelp.vue';

type Stream={index:number;label:string};
type Input={path:string;stream:string;streams:Stream[];loading:boolean;error:string;revision:number;preferred:string;lastPath:string};
type Point={time_ms:number;delay_ms:number;score:number;fine:boolean;accepted:boolean;outlier?:boolean;waveform?:boolean;previous_delay_ms?:number|null};
type Report={status:'constant'|'drift'|'variable'|'uncertain';delay_ms:number|null;provisional_delay_ms?:number|null;stereo_recovery?:boolean;before_delay_ms:number|null;tempo:number|null;fps:string|null;score:number;precision_ms:number|null;spread_ms:number|null;linearity?:number|null;reference_ms:number;target_ms:number;points:Point[]};
const props=defineProps<{settings:{tools:{ffmpeg:string;eac3to:string;mkvmerge:string;qaac:string};qaac_quality:number;qaac_encoder_quality:number};ready:boolean}>();
const emit=defineEmits<{busy:[boolean];transfer:[number]}>();
const makeInput=():Input=>({path:'',stream:'',streams:[],loading:false,error:'',revision:0,preferred:'',lastPath:''});
const inputs=reactive({reference:makeInput(),target:makeInput()});
const items=[{key:'reference' as const,label:'Оригинал',placeholder:'Путь к эталонной дорожке или видео'},{key:'target' as const,label:'Сравниваемая дорожка',placeholder:'Путь к озвучке или видео'}];
const busy=ref(false),stopping=ref(false),error=ref(''),stage=ref(''),percent=ref(0),result=ref<Report|null>(null),copied=ref('');
const timers:Partial<Record<keyof typeof inputs,ReturnType<typeof setTimeout>>>={};
let copyTimer:ReturnType<typeof setTimeout>|undefined,unlisten:UnlistenFn|undefined,disposed=false;
const canAnalyze=computed(()=>props.ready&&!busy.value&&items.every(({key})=>{
 const i=inputs[key];return !!i.path.trim()&&!i.loading&&!i.error&&i.streams.some(s=>String(s.index)===i.stream);
}));
const canAcceptDrop=computed(()=>!busy.value);
function invalidate(){result.value=null;error.value='';copied.value='';}
async function inspect(key:keyof typeof inputs,revision:number){
 const item=inputs[key];
 try{
  const tracks=await invoke<Stream[]>('audio_sync_streams',{path:item.path.trim(),settings:props.settings});
  if(item.revision!==revision||disposed)return;
  if(tracks.length)item.lastPath=parentFolder(item.path.trim());
  item.streams=tracks;item.stream=tracks.some(t=>String(t.index)===item.preferred)?item.preferred:String(tracks[0]?.index??'');item.preferred='';
  if(!tracks.length)item.error='Аудиодорожки не найдены.';
 }catch(e){if(item.revision===revision&&!disposed)item.error=String(e);}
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
function parentFolder(path:string){const i=Math.max(path.lastIndexOf('/'),path.lastIndexOf('\\'));return i<0?path:path.slice(0,i+1);}
async function choose(key:keyof typeof inputs){
 if(busy.value)return;
 try{const p=await open({multiple:false,defaultPath:inputs[key].lastPath||undefined,filters:[{name:'Аудио и видео',extensions:['wav','flac','ac3','eac3','dts','dtshd','aac','m4a','mka','mp3','ogg','opus','wma','alac','aiff','mkv','mp4','m2ts','ts','mov','avi','webm']},{name:'Все файлы',extensions:['*']}]});
 if(typeof p==='string'&&!busy.value){inputs[key].lastPath=parentFolder(p);inputs[key].path=p;}}
 catch(e){error.value=String(e);}
}
function setSources(paths:string[]){
 if(busy.value)return;
 if(paths.length===2){inputs.reference.path=paths[0]!;inputs.target.path=paths[1]!;}
 else if(paths.length===1){const key=inputs.reference.path?'target':'reference';inputs[key].path=paths[0]!;}
 else{error.value='Перетащите один или два файла.';}
}
const canClear=computed(()=>!busy.value&&(!!inputs.reference.path||!!inputs.target.path||!!result.value||!!error.value));
function clearAll(){
 if(busy.value)return;
 inputs.reference.path='';inputs.target.path='';invalidate();stage.value='';percent.value=0;
}
async function analyze(){
 if(!canAnalyze.value)return;
 busy.value=true;emit('busy',true);stopping.value=false;invalidate();percent.value=0;stage.value='Подготовка';
 const request={reference:inputs.reference.path.trim(),referenceStream:Number(inputs.reference.stream),target:inputs.target.path.trim(),targetStream:Number(inputs.target.stream),settings:props.settings};
 try{
  unlisten=await listen<{percent:number;stage:string}>('audio-sync-progress',e=>{if(busy.value){percent.value=e.payload.percent;stage.value=e.payload.stage;}});
  if(stopping.value){stage.value='Отменено';return;}
  result.value=await invoke<Report>('audio_sync_analyze',request);
 }catch(e){if(!stopping.value)error.value=String(e);else stage.value='Отменено';}
 finally{unlisten?.();unlisten=undefined;busy.value=false;stopping.value=false;emit('busy',false);}
}
async function stop(){
 if(!busy.value||stopping.value)return;
 stopping.value=true;stage.value='Отмена анализа…';
 try{await invoke('cancel_tasks');}catch(e){error.value=String(e);stopping.value=false;}
}
function signed(n:number){return (n>0?'+':n<0?'−':'')+Math.abs(n).toLocaleString('ru-RU');}
function time(ms:number){
 const value=Math.max(0,Math.floor(ms)),s=Math.floor(value/1000);
 return [Math.floor(s/3600),Math.floor(s/60)%60,s%60].map(n=>String(n).padStart(2,'0')).join(':')+'.'+String(value%1000).padStart(3,'0');
}
function percentScore(n:number){return Math.round(Math.max(0,Math.min(1,n))*100)+'%';}
const displayedDelay=computed(()=>result.value?.delay_ms??result.value?.provisional_delay_ms??null);
const suspectCount=computed(()=>result.value?.points.filter(p=>p.outlier).length??0);
const reliable=computed(()=>result.value?.delay_ms!=null);
const confirmedCount=computed(()=>result.value?.points.filter(p=>p.accepted).length??0);
const observedSpan=computed(()=>{
 const r=result.value, p=r?.points.filter(p=>p.accepted)??[];
 return r&&p.length>1?Math.round(100*(p[p.length-1].time_ms-p[0].time_ms)/Math.max(1,Math.min(r.reference_ms,r.target_ms))):0;
});
const recommendation=computed(()=>{
 const r=result.value;if(!r||r.delay_ms===null)return '';
 if(r.status==='drift')return 'Сначала скорректируйте скорость, затем примените указанную задержку.';
 if(r.delay_ms===0)return 'Сдвиг не требуется в пределах точности измерения.';
 return r.delay_ms>0?'Добавить задержку к сравниваемой дорожке.':'Убрать время в начале сравниваемой дорожки.';
});
const commandKind=ref('ffmpeg');
watch(result,()=>commandKind.value='ffmpeg');
const quote=(s:string)=>'"'+s.replaceAll('"','')+'"';
const audioExt=computed(()=>inputs.target.path.trim().split('.').pop()?.toLowerCase()??'');
const elementary=computed(()=>inputs.target.streams.length===1&&inputs.target.stream==='0'&&['wav','flac','ac3','eac3','dts','aac','mp3','ogg','opus'].includes(audioExt.value));
const commandOptions=computed(()=>[{value:'ffmpeg',label:'FFmpeg · FLAC'},...(props.settings.tools.qaac?[{value:'qaac',label:'FFmpeg + QAAC · M4A'}]:[]),...(elementary.value&&result.value?.status==='constant'?[{value:'mkvmerge',label:'MKVToolNix · MKA'},...(['wav','flac','ac3','eac3','dts','aac'].includes(audioExt.value)&&result.value.delay_ms!==0?[{value:'eac3to',label:'eac3to · Задержка'}]:[])]:[])]);
const ffmpegParams=computed(()=>{
 const r=result.value;if(!r||r.delay_ms===null)return '';
 const filters:string[]=[];
 if(r.status==='drift'&&r.tempo!==null)filters.push('atempo='+r.tempo.toFixed(7));
 if(r.delay_ms>0)filters.push('adelay='+r.delay_ms+':all=1');
 if(r.delay_ms<0)filters.push('atrim=start='+(-r.delay_ms/1000).toFixed(3),'asetpts=PTS-STARTPTS');
 const source=quote(inputs.target.path.trim());
 if(commandKind.value==='mkvmerge')return quote(props.settings.tools.mkvmerge)+' -o "synced.mka" --sync 0:'+r.delay_ms+' '+source;
 if(commandKind.value==='eac3to')return quote(props.settings.tools.eac3to)+' '+source+' "synced.'+audioExt.value+'" '+(r.delay_ms>0?'+':'')+r.delay_ms+'ms';
 const base=quote(props.settings.tools.ffmpeg)+' -n -i '+source+' -map 0:'+inputs.target.stream+(filters.length?' -af '+quote(filters.join(',')):'');
 if(commandKind.value==='qaac')return base+' -c:a pcm_s24le -f wav - | '+quote(props.settings.tools.qaac)+' --tvbr '+props.settings.qaac_quality+' --quality '+props.settings.qaac_encoder_quality+' -o "synced.m4a" -';
 return base+' -c:a flac "synced.flac"';
});
async function copy(value:string,key:string){
 try{
  await navigator.clipboard.writeText(value);copied.value=key;clearTimeout(copyTimer);copyTimer=setTimeout(()=>copied.value='',1800);
 }catch{
  error.value='Не удалось скопировать. Выделите текст результата и скопируйте вручную.';
 }
}
const activeGraphIndex=ref<number|null>(null),detailChart=ref(false);
watch(result,()=>{activeGraphIndex.value=null;detailChart.value=false;});
const chart=computed(()=>{
 const r=result.value, accepted=r?.points.filter(p=>p.accepted)??[];
 if(!r||!accepted.length)return {zero:50,points:[],ticks:[],times:[]};
 const values=accepted.map(p=>p.delay_ms),lo=detailChart.value?Math.min(...values):Math.min(0,...values),hi=detailChart.value?Math.max(...values):Math.max(0,...values);
 const span=Math.max(10,hi-lo,(r.precision_ms??40)*2),mid=(lo+hi)/2;
 const raw=span/4,power=10**Math.floor(Math.log10(raw)),step=([1,2,5,10].find(n=>n*power>=raw)??10)*power;
 const min=Math.floor((mid-span/2)/step)*step,max=Math.ceil((mid+span/2)/step)*step;
 const ticks=Array.from({length:Math.round((max-min)/step)+1},(_,i)=>({value:max-i*step,y:i*step/(max-min)*100}));
 return {zero:(max/(max-min))*100,ticks,times:[0,.25,.5,.75,1].map(f=>time(r.reference_ms*f).slice(0,8)),
 points:r.points.filter(p=>p.accepted||p.outlier).map(point=>({x:Math.min(100,Math.max(0,point.time_ms/Math.max(1,r.reference_ms)*100)),y:Math.max(0,Math.min(100,(max-point.delay_ms)/(max-min)*100)),point}))};
});
const activeGraphPoint=computed(()=>activeGraphIndex.value===null?null:chart.value.points[activeGraphIndex.value]??null);
function trackGraph(e:PointerEvent){
 const rect=(e.currentTarget as HTMLElement).getBoundingClientRect();
 const x=(e.clientX-rect.left)/rect.width*100;
 let best=-1,d=Infinity;chart.value.points.forEach((p,i)=>{if(Math.abs(p.x-x)<d){best=i;d=Math.abs(p.x-x);}});
 activeGraphIndex.value=best<0?null:best;
}
onBeforeUnmount(()=>{disposed=true;for(const t of Object.values(timers))clearTimeout(t);clearTimeout(copyTimer);unlisten?.();});
defineExpose({canAcceptDrop,setSources});
</script>

<template>
 <div class="heading"><h1 class="heading-icon tool-heading"><Activity :size="26"/> Audio Sync</h1><p>Сравнение звуковых дорожек и автоматическое определение задержки.</p></div>
 <section class="panel source sync-source">
  <div class="sync-input-layout">
   <div v-for="{key,label,placeholder} in items" :key="key" class="sync-input">
    <label :for="'sync-'+key">{{label}}</label>
    <div class="source-row">
     <input :id="'sync-'+key" v-model="inputs[key].path" :placeholder="placeholder" :disabled="busy" :title="inputs[key].path"/>
     <button class="secondary sync-square" :disabled="busy" :aria-label="'Выбрать '+label" data-tooltip="Выбрать файл" @click="choose(key)"><FileAudio :size="19"/></button>
     <button class="secondary sync-square" :disabled="busy||!inputs[key].path" :aria-label="'Очистить '+label" data-tooltip="Очистить" @click="inputs[key].path=''"><X :size="18"/></button>
    </div>
    <div v-if="inputs[key].loading" class="sync-meta muted"><LoaderCircle class="sync-spin" :size="15"/> Чтение аудиодорожек…</div>
    <div v-else-if="inputs[key].error" class="sync-meta sync-error" role="alert" :title="inputs[key].error"><AlertCircle :size="16"/> <span>{{inputs[key].error}}</span></div>
    <AppSelect v-else-if="inputs[key].streams.length" v-model="inputs[key].stream" :disabled="busy" :label="'Аудиодорожка — '+label" :options="inputs[key].streams.map(s=>({value:String(s.index),label:s.label}))"/>
   </div>

  </div>
  <div class="sync-actions">
   <span class="muted"><AudioLines :size="16"/> Анализ без изменения исходных файлов</span>
   <button v-if="busy" class="secondary" :disabled="stopping" @click="stop"><Square :size="16"/> {{stopping?'Отмена…':'Отменить'}}</button>
   <button class="secondary" :disabled="!canClear" @click="clearAll"><Trash2 :size="17"/> Очистить всё</button>
   <button class="primary sync-analyze" :class="{'sync-analyzing':busy}" :disabled="!canAnalyze" @click="analyze"><component :is="busy?LoaderCircle:Search" :class="{'sync-spin':busy}" :size="18"/> {{busy?'Анализ…':'Анализ'}}</button>
  </div>
  <div v-if="busy" class="sync-progress" role="status"><div><span>{{stage}}</span><span>{{percent}}%</span></div><div class="sync-progress-track" role="progressbar" :aria-valuenow="percent" aria-valuemin="0" aria-valuemax="100"><span :style="{width:percent+'%'}"/></div></div>
 </section>
 <div v-if="error" class="alert error" role="alert"><AlertCircle :size="18"/><span>{{error}}</span><button class="ghost" @click="error=''">Закрыть</button></div>
 <section v-if="result" class="panel sync-result">
  <div class="section-head"><h2>Результат анализа</h2><span class="spacer"/><span :class="['sync-status',reliable?'sync-ok':'sync-warn']"><component :is="reliable?Check:AlertCircle" :size="16"/>{{result.status==='constant'?'Постоянный сдвиг':result.status==='drift'?'Различие скорости':result.status==='variable'?'Непостоянная задержка':displayedDelay!==null?'Предварительный результат':'Недостаточно совпадений'}}</span></div>
  <div class="sync-result-body">
   <div class="sync-hero">
    <div><span class="muted">{{reliable||displayedDelay===null?'Итоговая задержка · Delay':'Предварительная задержка · Delay'}}</span><strong :class="{'sync-unknown':!reliable}">{{displayedDelay===null?'Не определена':signed(displayedDelay)}} <small v-if="displayedDelay!==null">мс</small></strong><p>{{recommendation||(displayedDelay!==null?'Наиболее согласованный сдвиг. Проверьте отмеченный участок вручную перед применением.':'Единый сдвиг не подтверждён. Проверьте контрольные точки и соответствие релизов.')}}</p></div>
    <button v-if="displayedDelay!==null" class="secondary" @click="copy((displayedDelay>0?'+':'')+displayedDelay,'delay')"><component :is="copied==='delay'?Check:Copy" :size="17"/> {{copied==='delay'?'Скопировано':'Копировать'}}</button>
   </div>
   <div class="sync-metrics">
    <div><span><Activity :size="16"/> Корреляция</span><strong>{{percentScore(result.score)}}</strong><small>Совпадение признаков, не вероятность</small><small>{{confirmedCount}} из {{result.points.length}} · охват {{observedSpan}}%</small></div>
    <div><span><Gauge :size="16"/> Скорость / FPS</span><strong>{{result.tempo===null?(displayedDelay!==null?'Без явного дрейфа*':'Не определена'):result.tempo===1?'Без дрейфа':result.fps||'Нестандартный темп'}}</strong><small v-if="result.tempo!==null&&result.tempo!==1">atempo {{result.tempo.toFixed(7)}} · {{result.tempo>1?'ускорить':'замедлить'}}<template v-if="result.linearity!=null"> · R² {{result.linearity.toFixed(4)}}</template></small><small v-else>{{result.tempo===null?(displayedDelay!==null?'* По основной группе; нужна проверка подозрительного участка':'Нет согласованной модели: '+confirmedCount+' из '+result.points.length+' подтверждено'):'Нет признаков изменения темпа; FPS видео не измеряется'}}</small></div>
    <div><span><Clock :size="16"/> Точность оценки</span><strong>{{result.precision_ms===null?'—':'≈ '+result.precision_ms+' мс'}}</strong><small>{{result.spread_ms===null?'Разброс не определён':'Разброс модели до '+result.spread_ms+' мс'}}</small></div>
   </div>
   <div v-if="result.status==='drift'" class="sync-note">До коррекции скорости: {{result.before_delay_ms===null?'—':signed(result.before_delay_ms)+' мс'}}. FPS-пара предполагаемая: аудио само по себе не хранит фактический FPS видео.</div>
   <div v-if="result.status==='variable'" class="sync-note">Подтверждённые замеры расходятся: возможны монтажные различия или нелинейный сдвиг. Не применяйте одну задержку ко всей дорожке.</div>
   <div v-if="result.status==='constant'&&confirmedCount<result.points.length" class="sync-note">Постоянный сдвиг подтверждён на {{confirmedCount}} из {{result.points.length}} участков с охватом {{observedSpan}}% хронометража. Остальные замеры не включены в модель.</div>
   <div v-if="suspectCount" class="sync-note">{{reliable?'Одиночный грубый выброс исключён после независимой перепроверки соседних и внутренних окон.':result.stereo_recovery?'Отмеченные противоречия не удалось независимо подтвердить. Показана предварительная задержка; автоматическая команда и передача в список задержек недоступны.':'Одиночный грубый выброс не согласуется с основной группой; перепроверка не дала достаточного подтверждения. Автоматическая команда и передача в список задержек недоступны.'}} Исходное значение сохранено в таблице и отмечено на графике жёлтым ромбом.</div>
   <div v-if="result.status==='uncertain'&&!suspectCount" class="sync-note">Недостаточно надёжных замеров или охвата хронометража для единого вывода. Неподтверждённые точки сами по себе не доказывают монтажные различия.</div>
   <div v-if="result.stereo_recovery" class="sync-note sync-neutral">Дополнительная проверка: общий сигнал и разность стереоканалов (L−R).<template v-if="result.points.some(p=>p.waveform)"> Спорные точки уточнены по форме волны в трёх независимых окнах.</template></div>
   <div class="sync-duration"><span>Оригинал: <b>{{time(result.reference_ms)}}</b></span><span>Сравниваемая: <b>{{time(result.target_ms)}}</b></span></div>
   <div v-if="chart.points.length" class="sync-graph" aria-label="График задержки">
    <div class="sync-chart-heading"><strong>Изменение задержки по хронометражу оригинала</strong><span class="muted">{{confirmedCount}} из {{result.points.length}} замеров подтверждено</span></div>
    <div class="sync-chart-legend"><span><i class="ref-line"/> Оригинал · 0 мс{{chart.zero<0||chart.zero>100?' (вне масштаба)':''}}</span><span><i class="target-line"/> Сравниваемая · измеренная коррекция</span><span v-if="suspectCount"><i class="outlier-legend"/> Подозрительный замер (может быть вне масштаба)</span><button class="ghost sync-chart-zoom" type="button" :aria-pressed="detailChart" @click="detailChart=!detailChart">{{detailChart?'Показать ноль':'Приблизить замеры'}}</button></div>
    <div class="sync-chart-grid">
     <span class="muted sync-axis-title">Delay, мс</span>
     <div class="sync-y-axis" aria-hidden="true"><span v-for="tick in chart.ticks" :key="tick.value" :style="{top:tick.y+'%'}">{{signed(tick.value)}}</span></div>
     <div class="sync-plot" @pointermove="trackGraph" @pointerleave="activeGraphIndex=null">
      <svg viewBox="0 0 1000 200" preserveAspectRatio="none" aria-hidden="true">
       <line v-for="tick in chart.ticks" :key="tick.value" x1="0" x2="1000" :y1="tick.y*2" :y2="tick.y*2" stroke="var(--border)" stroke-dasharray="4 5"/>
       <line v-if="chart.zero>=0&&chart.zero<=100" x1="0" x2="1000" :y1="chart.zero*2" stroke-dasharray="6 4" :y2="chart.zero*2" stroke="var(--sync-blue)" stroke-width="2" vector-effect="non-scaling-stroke"/>
       <polyline :points="chart.points.filter(p=>!p.point.outlier).map(p=>p.x*10+','+p.y*2).join(' ')" fill="none" stroke="var(--accent)" stroke-width="2.5" vector-effect="non-scaling-stroke" stroke-linejoin="round"/>
      </svg>
      <div v-if="activeGraphPoint" class="sync-crosshair" :style="{left:activeGraphPoint.x+'%'}"/>
      <button v-for="(p,i) in chart.points" :key="i" type="button" class="sync-dot" :class="{active:activeGraphIndex===i,outlier:p.point.outlier}" :style="{left:p.x+'%',top:p.y+'%'}" :aria-label="time(p.point.time_ms)+' · '+signed(p.point.delay_ms)+' мс'" @focus="activeGraphIndex=i" @blur="activeGraphIndex=null" @click="activeGraphIndex=i"><span/></button>
      <div v-if="activeGraphPoint" class="sync-chart-tooltip" role="tooltip" :style="{left:'clamp(113px, '+activeGraphPoint.x+'%, calc(100% - 113px))',top:activeGraphPoint.y<48?'8px':'auto',bottom:activeGraphPoint.y>=48?'8px':'auto'}">
       <strong>{{time(activeGraphPoint.point.time_ms)}}</strong>
       <span>Сравниваемая <b>{{time(activeGraphPoint.point.time_ms-activeGraphPoint.point.delay_ms)}}</b></span>
       <span>Delay <b>{{signed(activeGraphPoint.point.delay_ms)}} мс</b></span>
       <span>Корреляция <b>{{percentScore(activeGraphPoint.point.score)}}</b></span>
       <small>{{activeGraphPoint.point.outlier?(reliable?'Выброс · перепроверен':'Подозрительная точка'):activeGraphPoint.point.waveform?'Подтверждён по форме волны':activeGraphPoint.point.fine?'Уточнённый замер':'Грубый замер'}}</small>
       <small v-if="activeGraphPoint.point.previous_delay_ms!=null">Первичный замер: {{signed(activeGraphPoint.point.previous_delay_ms)}} мс</small>
      </div>
     </div>
     <div class="sync-graph-axis muted"><span v-for="t in chart.times" :key="t">{{t}}</span></div>
    </div>
    <div class="muted sync-chart-foot">Хронометраж оригинала · Наведите на график, чтобы увидеть замер</div>
   </div>
   <aside class="sync-algorithm"><AlertCircle :size="20"/><div><strong>Как работает сравнение</strong><p>FFmpeg декодирует обе дорожки. Алгоритм сопоставляет изменение энергии звука в контрольных окнах по всему хронометражу (корреляция), сначала с шагом 40 мс, затем уточняет совпадения с шагом 1 мс. Синий уровень — нулевая задержка оригинала; акцентная линия — измеренная коррекция сравниваемой дорожки. Пересечение нуля означает отсутствие локальной задержки, а не идентичность звука.</p><p>Сначала проверяется постоянная задержка, в том числе при разных интро. Затем анализируется линейный дрейф: до 13–15 контрольных зон для длинных файлов, типовые и вычисленные по замерам коэффициенты, в том числе нестандартные. R² показывает, насколько хорошо измерения описываются прямой (ближе к 1 — лучше). Неподтверждённые точки не считаются расхождениями. Принимается согласованная группа надёжных замеров с достаточным охватом, включая начало, середину и конец при неполном наборе. Одиночный грубый выброс перепроверяется в независимых окнах. При неоднозначном результате анализируется разность стереоканалов L−R: она ослабляет центральные голоса, сохраняя общую стереофоническую музыку и эффекты. Для оставшихся спорных точек дополнительно проверяется совпадение формы сигнала в трёх коротких окнах; при отсутствии такого подтверждения результат остаётся предварительным. Если проверка не подтверждает основной сдвиг, выводится предварительная оценка без автоматической команды. Повторные и уточнённые противоречия блокируют общую команду. Аудиофайл сам по себе не содержит достоверного FPS видео; разный средний FPS (VFR) не обязательно означает изменение скорости аудио. Оценка точности — ориентир, а не гарантия.</p></div></aside>
   <h3 class="sync-subtitle"><ListChecks :size="18"/> Контрольные замеры</h3>
   <div v-if="!result.points.length" class="muted">Недостаточно данных с общими звуковыми событиями.</div>
   <div v-else class="sync-table" role="table" aria-label="Контрольные замеры">
    <div role="row" class="sync-table-head"><span role="columnheader">Таймкод</span><span role="columnheader">Delay</span><span role="columnheader">Корреляция</span><span role="columnheader">Замер</span></div>
    <div v-for="(p,i) in result.points" :key="i" role="row" class="sync-table-row"><span role="cell">{{time(p.time_ms)}}</span><span role="cell">{{(p.accepted||p.outlier)?signed(p.delay_ms)+' мс':'—'}}</span><span role="cell">{{percentScore(p.score)}}</span><span role="cell" :class="p.accepted?'sync-ok':'sync-warn'">{{p.outlier?(reliable?'Выброс · перепроверен':'Подозрительный'):p.accepted?(p.waveform?'Форма волны':p.fine?'Уточнённый':'Грубый'):'Не подтверждён'}}</span></div>
   </div>
   <div v-if="reliable" class="sync-command">
    <div class="sync-command-head"><AppSelect v-model="commandKind" label="Инструмент исправления" :options="commandOptions"/><span class="spacer"/><div class="sync-command-actions"><button class="secondary" @click="copy(ffmpegParams,'command')"><component :is="copied==='command'?Check:Copy" :size="16"/> {{copied==='command'?'Скопировано':'Копировать'}}</button><button class="secondary" :disabled="result.status==='drift'" :title="result.status==='drift'?'Сначала исправьте скорость: список задержек не меняет темп':''" @click="emit('transfer',result.delay_ms!)"><FolderPlus :size="17"/> Передать в список задержек</button></div></div>
    <h3>Команда исправления</h3>
    <code>{{ffmpegParams}}</code><small class="muted">Команда для создания отдельной дорожки (не запускается автоматически). Для MKV с несколькими дорожками используйте значение Delay в MKV Merge. Перед запуском убедитесь, что имя результата свободно.</small>
    <small v-if="result.status==='drift'" class="muted">Список задержек не меняет темп; используйте команду с atempo. Передаётся задержка после коррекции скорости.</small>
   </div>
  </div>
 </section>
 <section v-else-if="!busy" class="panel sync-empty"><Activity :size="32"/><strong>Нет результатов анализа</strong><span>Выберите две дорожки и нажмите «Анализ».</span></section>
 <OperationHelp description="Сопоставление звуковых событий в разных версиях релиза. Результат зависит от наличия общего звука в обеих дорожках." :steps="['Выберите оригинал и сравниваемую дорожку в любом поддерживаемом FFmpeg формате.','Для контейнера выберите нужную аудиодорожку.','Запустите анализ. Плюс означает добавить задержку к сравниваемой дорожке, минус — убрать.','При расхождении скорости сначала корректируйте скорость, затем Delay. При непостоянном сдвиге проверьте монтаж.']"/>
</template>
<style scoped>
.sync-source{gap:16px}.sync-input-layout{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px;align-items:start}.sync-input{display:grid;gap:7px;min-width:0}.sync-square{width:42px;height:42px;min-width:42px;padding:0}.sync-input .source-row input{min-width:0;width:100%;height:42px}.sync-meta{min-width:0;display:flex;align-items:center;gap:7px;font-size:12px}.sync-meta svg{flex-shrink:0}.sync-error{color:var(--dub-c-e7a5c1)}.sync-error span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.sync-actions{display:flex;align-items:center;justify-content:flex-end;gap:10px}.sync-actions>.muted{margin-right:auto;display:flex;align-items:center;gap:7px}.sync-progress{display:grid;gap:8px}.sync-progress>div:first-child{display:flex;justify-content:space-between;font-size:12px;color:var(--muted)}.sync-progress-track{height:8px;border-radius:20px;background:var(--surface);overflow:hidden}.sync-progress-track span{display:block;height:100%;border-radius:20px;background:var(--accent);transition:width .5s ease}.sync-spin{animation:sync-spin .9s linear infinite}@keyframes sync-spin{to{transform:rotate(360deg)}}.sync-result .section-head{border-bottom:1px solid var(--border)}.sync-status{display:flex;align-items:center;gap:6px;font-size:12px}.sync-ok{color:var(--accent)}.sync-warn{color:var(--dub-c-e9bc75)}.sync-result-body{padding:20px;display:grid;gap:18px}.sync-hero{display:flex;align-items:center;justify-content:space-between;gap:16px;background:color-mix(in srgb,var(--accent) 8%,var(--panel));border:1px solid color-mix(in srgb,var(--accent) 20%,var(--border));padding:20px;border-radius:8px}.sync-hero strong{font-size:clamp(28px,4vw,48px);display:block;letter-spacing:-.04em;line-height:1.2;color:var(--accent);font-variant-numeric:tabular-nums;overflow-wrap:anywhere}.sync-hero strong.sync-unknown{color:var(--dub-c-e9bc75);font-size:25px}.sync-hero strong small{font-size:19px;letter-spacing:0}.sync-hero p{margin:8px 0 0;color:var(--muted);font-size:13px}.sync-metrics{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:12px}.sync-metrics>div{background:var(--surface);border:1px solid var(--border);border-radius:8px;padding:14px;display:grid;gap:7px;min-width:0}.sync-metrics span{display:flex;align-items:center;gap:6px;color:var(--muted);font-size:12px}.sync-metrics svg{color:var(--accent);flex-shrink:0}.sync-metrics strong{font-size:19px;overflow-wrap:anywhere}.sync-metrics small{font-size:11px;color:var(--muted)}.sync-note{border-left:3px solid var(--dub-c-e9bc75);padding:10px 12px;background:var(--surface);font-size:13px;border-radius:4px}.sync-duration{display:flex;justify-content:space-between;flex-wrap:wrap;gap:12px;color:var(--muted);font-variant-numeric:tabular-nums}.sync-duration b{color:var(--dub-c-e5e8ea)}.sync-graph{padding:14px;background:var(--surface);border:1px solid var(--border);border-radius:8px;display:grid;gap:8px}.sync-graph svg{position:absolute;inset:0;width:100%;height:100%;overflow:visible}.sync-graph-axis{display:flex;justify-content:space-between;font-variant-numeric:tabular-nums}.sync-subtitle{display:flex;align-items:center;gap:8px;font-size:15px;margin:0}.sync-subtitle svg{color:var(--accent)}.sync-table{border:1px solid var(--border);border-radius:8px;overflow:hidden}.sync-table-head,.sync-table-row{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:12px;align-items:center;text-align:center;padding:11px 10px;font-size:12px;font-variant-numeric:tabular-nums}.sync-table-head{background:var(--surface);font-weight:600;color:var(--muted)}.sync-table-row{border-top:1px solid var(--border)}.sync-table-row:hover{background:var(--surface)}.sync-table-row span{overflow-wrap:anywhere}.sync-command{display:grid;gap:9px}.sync-command-head{display:flex;justify-content:space-between;align-items:flex-end;gap:12px}.sync-command h3{margin:0;font-size:15px;flex-shrink:0}.sync-command-head :deep(.select-field){width:240px;min-width:0}.sync-command-head :deep(.select-trigger),.sync-input :deep(.select-trigger){height:42px;min-height:42px}.sync-command code{background:var(--surface);padding:12px;border:1px solid var(--border);border-radius:7px;white-space:pre-wrap;overflow-wrap:anywhere;font-size:12px;user-select:text}.sync-empty{min-height:180px;display:grid;justify-items:center;align-content:center;gap:9px;color:var(--muted);text-align:center}.sync-empty strong{color:var(--dub-c-e5e8ea)}.sync-empty span{font-size:13px}@media(max-width:1050px){.sync-input-layout{gap:7px}.sync-square{width:42px;min-width:42px}.sync-result-body{padding:16px}.sync-metrics{gap:8px}.sync-metrics>div{padding:10px}}@media(prefers-reduced-motion:reduce){.sync-spin{animation:none}.sync-progress-track span{transition:none}}

.sync-actions button,.sync-command-head button,.sync-hero button{height:42px}
.sync-chart-heading{display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap;font-size:13px}
.sync-chart-grid{display:grid;grid-template-columns:78px minmax(0,1fr);grid-template-rows:auto 200px auto;gap:8px 12px;padding:4px 12px 0 0}
.sync-axis-title{grid-column:1/-1;font-size:12px}.sync-y-axis{position:relative;font-size:11px;color:var(--muted);font-variant-numeric:tabular-nums}.sync-y-axis span{position:absolute;right:0;transform:translateY(-50%)}
.sync-plot{position:relative;min-width:0;touch-action:pan-y;cursor:crosshair}.sync-graph-axis{grid-column:2;font-size:11px}.sync-chart-foot{font-size:11px;text-align:center}
.sync-dot{position:absolute;z-index:1;transform:translate(-50%,-50%);width:26px;height:26px;min-width:0;padding:0;border:0;background:transparent;display:grid;place-items:center;cursor:pointer;box-shadow:none}.sync-dot:hover,.sync-dot:active,.sync-dot.active{transform:translate(-50%,-50%);background:transparent;box-shadow:none}.sync-dot span{width:9px;height:9px;border-radius:50%;background:var(--accent);transition:scale .15s}.sync-dot.active span,.sync-dot:focus-visible span{scale:1.55}.sync-crosshair{position:absolute;inset-block:0;border-left:1px dashed var(--muted);pointer-events:none}
.sync-chart-tooltip{position:absolute;z-index:2;transform:translateX(-50%);width:200px;display:grid;gap:5px;padding:10px 12px;background:var(--panel);border:1px solid var(--border);border-radius:8px;box-shadow:0 6px 18px #0003;pointer-events:none;font-size:12px;color:var(--muted);font-variant-numeric:tabular-nums}.sync-chart-tooltip strong,.sync-chart-tooltip b{color:var(--accent)}.sync-chart-tooltip span{display:flex;justify-content:space-between;gap:8px}.sync-chart-tooltip small{font-size:11px}
.sync-command-label{font-size:13px;color:var(--muted)}.sync-command-head :deep(.app-select){height:42px}.sync-command-actions{display:flex;align-items:center;justify-content:flex-end;gap:10px;margin-left:auto;max-width:100%;flex-shrink:0}.sync-command-actions button{white-space:nowrap}
@media(max-width:1050px){.sync-chart-grid{grid-template-columns:62px minmax(0,1fr)}.sync-command-head{flex-wrap:wrap}.sync-command-label{font-size:12px}.sync-chart-heading{font-size:12px}}

.sync-analyze.sync-analyzing:disabled{opacity:1;background:var(--accent);cursor:wait;filter:none}
.sync-graph{--sync-blue:#72aef0}.sync-chart-legend{display:flex;gap:18px;flex-wrap:wrap;font-size:12px;color:var(--muted)}.sync-chart-legend span{display:flex;align-items:center;gap:7px}.sync-chart-legend i{width:24px;height:3px;border-radius:4px;background:var(--accent)}.sync-chart-legend .ref-line{background:repeating-linear-gradient(90deg,var(--sync-blue) 0 7px,transparent 7px 10px)}.sync-chart-zoom{margin-left:auto;font-size:12px;padding:4px 8px}:global(html[data-appearance="light"]) .sync-graph{--sync-blue:#1769b3}.sync-chart-tooltip{width:225px}
.sync-algorithm{display:flex;gap:12px;padding:16px;border:1px solid color-mix(in srgb,var(--dub-c-e9bc75) 25%,var(--border));background:color-mix(in srgb,var(--dub-c-e9bc75) 8%,var(--panel));border-radius:8px;font-size:13px;line-height:1.55}.sync-algorithm>svg{color:var(--dub-c-e9bc75);flex-shrink:0}.sync-algorithm strong{color:var(--dub-c-e9bc75)}.sync-algorithm p{margin:6px 0 0;color:var(--muted)}
.sync-dot.outlier span,.sync-chart-legend .outlier-legend{background:var(--dub-c-e9bc75);width:10px;height:10px;border-radius:1px;transform:rotate(45deg)}
.sync-neutral{border-color:var(--accent)}
</style>
