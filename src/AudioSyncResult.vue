<script setup lang="ts">
import {notify,notifyCount} from './notifications';
import {t as tr} from './i18n';

import {computed,ref,watch,watchPostEffect,onBeforeUnmount} from 'vue';
import {tooltipPosition} from './tooltips';
import {Activity,AlertCircle,Check,Clock,Copy,FolderPlus,Gauge,ListChecks,ZoomIn,ZoomOut,ChartNoAxesCombined,Grid2X2,Captions,Bookmark,Database} from 'lucide-vue-next';
import {displayDelay,type Report,type SyncSettings} from './audioSyncTypes';
const props=defineProps<{report:Report;settings:SyncSettings;targetPath:string;targetStream:number;targetStreamCount:number;transferDisabled?:boolean;inDialog?:boolean}>();
const emit=defineEmits<{transfer:[number];subtitle:[];chapter:[]}>();
const result=computed(()=>props.report);
const error=ref(''),copied=ref('');
let copyTimer:ReturnType<typeof setTimeout>|undefined;
function signed(n:number){return (n>0?'+':n<0?'−':'')+Math.abs(n).toLocaleString('ru-RU');}
function time(ms:number){
 const value=Math.max(0,Math.floor(ms)),s=Math.floor(value/1000);
 return [Math.floor(s/3600),Math.floor(s/60)%60,s%60].map(n=>String(n).padStart(2,'0')).join(':')+'.'+String(value%1000).padStart(3,'0');
}
function percentScore(n:number){return Math.round(Math.max(0,Math.min(1,n))*100)+'%';}
const displayedDelay=computed(()=>displayDelay(result.value));
const suspectCount=computed(()=>result.value?.points.filter(p=>p.outlier).length??0);
const reliable=computed(()=>result.value?.delay_ms!=null);
const confirmedCount=computed(()=>result.value?.points.filter(p=>p.accepted).length??0);
const smallStep=computed(()=>result.value.status==='variable'&&displayedDelay.value!==null&&result.value.spread_ms!=null&&result.value.spread_ms<=30);
const dominantCount=computed(()=>result.value.status==='variable'&&displayedDelay.value!==null?result.value.points.filter(p=>p.accepted&&Math.abs(p.delay_ms-displayedDelay.value!)<=10).length:0);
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
const heatView=ref(false);
const heatPoints=computed(()=>{
 const points=result.value.points,refDelay=result.value.delay_ms??result.value.provisional_delay_ms;
 const accepted=points.filter(p=>p.accepted).map(p=>p.delay_ms).sort((a,b)=>a-b);
 const baseline=(result.value.status==='drift'?result.value.before_delay_ms:null)??refDelay??accepted[Math.floor(accepted.length/2)]??0;
 return points.map(p=>{
  const delta=p.delay_ms-(baseline+(result.value.status==='drift'&&result.value.tempo? p.time_ms*(1-result.value.tempo):0));
  return {point:p,x:100*p.time_ms/Math.max(1,result.value.reference_ms),delta,color:!p.accepted&&!p.outlier?'var(--muted)':p.outlier?'#e77b7b':Math.abs(delta)<=10?'var(--accent)':Math.abs(delta)<=40?'#e9bc75':'#e77b7b'};
 });
});
async function copy(value:string,key:string){
 try{
  await navigator.clipboard.writeText(value);copied.value=key;notify('Скопировано');clearTimeout(copyTimer);copyTimer=setTimeout(()=>copied.value='',1800);
 }catch{
  error.value='Не удалось скопировать. Выделите текст результата и скопируйте вручную.';
 }
}
const activeGraphIndex=ref<number|null>(null),detailChart=ref(false);
const graphPlot=ref<HTMLElement|null>(null),graphTip=ref<HTMLElement|null>(null),graphPointer=ref<{x:number;y:number}|null>(null);
const activeResidualIndex=ref<number|null>(null),residualPlot=ref<HTMLElement|null>(null),residualTip=ref<HTMLElement|null>(null),residualPointer=ref<{x:number;y:number}|null>(null);
watch(result,()=>{activeGraphIndex.value=null;activeResidualIndex.value=null;graphPointer.value=null;residualPointer.value=null;detailChart.value=false;heatView.value=false;});
watch(heatView,()=>{activeGraphIndex.value=null;activeResidualIndex.value=null;});
// Models are diagnostic overlays. Never infer a new correction in the UI:
// use only the global/initial delay and tempo already returned by analysis.
const syncModel=computed(()=>{
 const r=result.value;
 const drift=r.status==='drift'&&r.delay_ms!==null&&r.before_delay_ms!=null&&r.tempo!=null&&r.tempo!==1;
 const baseline=drift?r.before_delay_ms:r.delay_ms??r.provisional_delay_ms??null;
 return baseline===null?null:{baseline,slope:drift?1-r.tempo!:0,drift,provisional:r.delay_ms===null};
});
function modelDelay(timeMs:number){const m=syncModel.value;return m?m.baseline+m.slope*timeMs:null;}
const chart=computed(()=>{
 const r=result.value, accepted=r?.points.filter(p=>p.accepted&&!p.outlier)??[],m=syncModel.value;
 if(!r||!accepted.length)return {zero:50,points:[],ticks:[],times:[],constant:null,speed:null};
 const x=(t:number)=>Math.min(100,Math.max(0,t/Math.max(1,r.reference_ms)*100));
 const first=accepted[0].time_ms,last=accepted[accepted.length-1].time_ms;
 const values=accepted.map(p=>p.delay_ms);
 if(m){values.push(m.baseline);if(m.drift)values.push(modelDelay(first)!,modelDelay(last)!);}
 const lo=detailChart.value?Math.min(...values):Math.min(0,...values),hi=detailChart.value?Math.max(...values):Math.max(0,...values);
 const span=Math.max(10,hi-lo,(r.precision_ms??40)*2),mid=(lo+hi)/2;
 const raw=span/4,power=10**Math.floor(Math.log10(raw)),step=([1,2,5,10].find(n=>n*power>=raw)??10)*power;
 const min=Math.floor((mid-span/2)/step)*step,max=Math.ceil((mid+span/2)/step)*step;
 const y=(v:number)=>(max-v)/(max-min)*100;
 const ticks=Array.from({length:Math.round((max-min)/step)+1},(_,i)=>({value:max-i*step,y:i*step/(max-min)*100}));
 const line=(a:number,b:number)=>({x1:x(first)*10,x2:x(last)*10,y1:y(a)*2,y2:y(b)*2});
 return {zero:(max/(max-min))*100,ticks,times:[0,.25,.5,.75,1].map(f=>time(r.reference_ms*f).slice(0,8)),
 constant:m&&accepted.length>1?line(m.baseline,m.baseline):null,speed:m?.drift&&accepted.length>1?line(modelDelay(first)!,modelDelay(last)!):null,
 points:r.points.filter(p=>p.accepted||p.outlier).map(point=>({x:x(point.time_ms),y:Math.max(0,Math.min(100,y(point.delay_ms))),point}))};
});
// A separate scale preserves subtle local discrepancies even when the main
// plot contains seconds of delay/drift. Missing/outlier points are not edits.
const residualChart=computed(()=>{
 const r=result.value,m=syncModel.value;
 if(!m&&r.status!=='variable')return null;
 const accepted=r.points.filter(p=>p.accepted&&!p.outlier);
 if(accepted.length<2)return null;
 const points=accepted.flatMap((p,i)=>{
  const expected=m?modelDelay(p.time_ms):i?accepted[i-1].delay_ms:null;
  return expected===null?[]:[{time:p.time_ms,point:p,x:Math.min(100,Math.max(0,p.time_ms/Math.max(1,r.reference_ms)*100)),delta:p.delay_ms-expected}];
 });
 if(!points.length)return null;
 const peak=Math.max(10,...points.map(p=>Math.abs(p.delta))),power=10**Math.floor(Math.log10(peak)),limit=([1,2,5,10].find(n=>n*power>=peak)??10)*power;
 const mapped=points.map(p=>({...p,y:50-p.delta/limit*50}));
 return {points:mapped,limit,maxDeviation:Math.max(...mapped.map(p=>Math.abs(p.delta))),relative:!!m,path:mapped.map((p,i)=>(i?'L':'M')+(p.x*10)+','+p.y).join(' ')};
});
const activeGraphPoint=computed(()=>activeGraphIndex.value===null?null:chart.value.points[activeGraphIndex.value]??null);
const activeResidualPoint=computed(()=>activeResidualIndex.value===null?null:residualChart.value?.points[activeResidualIndex.value]??null);
function placeGraphTip(point:{x:number;y:number}|null,plot:HTMLElement|null,tip:HTMLElement|null,cursor:{x:number;y:number}|null,boundsElement?:HTMLElement|null){
 if(!point||!plot||!tip)return;
 const r=plot.getBoundingClientRect(),t=tip.getBoundingClientRect();
 const bounds=boundsElement?.getBoundingClientRect()??r;
 const position=tooltipPosition(cursor?.x??r.left+r.width*point.x/100,cursor?.y??r.top+r.height*point.y/100,t.width,t.height,{left:Math.max(0,r.left),top:Math.max(0,bounds.top),right:Math.min(innerWidth,r.right),bottom:Math.min(innerHeight,bounds.bottom)});
 tip.style.left=(position.left-r.left)+'px';tip.style.top=(position.top-r.top)+'px';
}
watchPostEffect(()=>placeGraphTip(activeGraphPoint.value,graphPlot.value,graphTip.value,graphPointer.value));
watchPostEffect(()=>placeGraphTip(activeResidualPoint.value,residualPlot.value,residualTip.value,residualPointer.value,residualPlot.value?.closest<HTMLElement>('.sync-graph')));
function focusGraph(i:number){graphPointer.value=null;activeGraphIndex.value=i;}
function nearestGraphIndex(e:PointerEvent,points:{x:number}[]){
 const rect=(e.currentTarget as HTMLElement).getBoundingClientRect();
 const x=(e.clientX-rect.left)/rect.width*100;
 let best=-1,d=Infinity;points.forEach((p,i)=>{if(Math.abs(p.x-x)<d){best=i;d=Math.abs(p.x-x);}});
 return best<0?null:best;
}
function trackGraph(e:PointerEvent){
 graphPointer.value={x:e.clientX,y:e.clientY};
 activeGraphIndex.value=nearestGraphIndex(e,chart.value.points);
}
function trackResidual(e:PointerEvent){
 residualPointer.value={x:e.clientX,y:e.clientY};
 activeResidualIndex.value=nearestGraphIndex(e,residualChart.value?.points??[]);
}
function focusResidual(i:number){residualPointer.value=null;activeResidualIndex.value=i;}
onBeforeUnmount(()=>clearTimeout(copyTimer));
</script>
<template>
 <section v-if="result" class="panel sync-result">
  <div class="section-head"><div class="section-heading-stack"><h2>{{tr("Результат анализа")}}</h2><div v-if="result.method||result.cached" class="section-heading-meta"><span v-if="result.method" class="muted sync-cache-label">{{tr(result.method==='spectral'?'Спектральный анализ':'Стандартный анализ')}}</span><span v-if="result.cached" class="muted sync-cache-label" :data-tooltip="tr('Файлы проверены; использован сохранённый результат.')"><Database :size="14"/> {{tr("Из кэша")}}</span></div></div><span class="spacer"/><span :class="['sync-status',reliable?'sync-ok':'sync-warn']"><component :is="reliable?Check:AlertCircle" :size="16"/>{{tr(result.status==='constant'?'Постоянный сдвиг':result.status==='drift'?'Различие скорости':result.status==='variable'?'Непостоянная задержка':displayedDelay!==null?'Предварительный результат':'Недостаточно совпадений')}}</span></div>
  <div class="sync-result-body">
    <div v-if="error" class="alert error" role="alert"><AlertCircle :size="18"/><span>{{tr(error)}}</span><button class="ghost" @click="error=''">{{tr("Закрыть")}}</button></div>
   <div class="sync-hero">
    <div><span class="muted">{{tr(smallStep?'Ориентировочная задержка · Delay':result.status==='variable'&&displayedDelay!==null?'Основной сдвиг · Delay':reliable||displayedDelay===null?'Итоговая задержка · Delay':'Предварительная задержка · Delay')}}</span><strong :class="{'sync-unknown':!reliable}">{{tr(displayedDelay===null?'Не определена':(result.status==='variable'?'≈ ':'')+signed(displayedDelay))}} <small v-if="displayedDelay!==null">{{tr("мс")}}</small></strong><p>{{tr(recommendation||(smallStep?'Компромиссная задержка для небольшого локального расхождения. Не передаётся автоматически; оставшееся отклонение показано на графике.':result.status==='variable'&&displayedDelay!==null?'Основной сдвиг большинства замеров; есть локальные расхождения. Не применяйте его ко всей дорожке.':displayedDelay!==null?'Наиболее согласованный сдвиг. Проверьте отмеченный участок вручную перед применением.':'Единый сдвиг не подтверждён. Проверьте контрольные точки и соответствие релизов.'))}}</p></div>
    <button v-if="displayedDelay!==null" class="secondary" @click="copy((displayedDelay>0?'+':'')+displayedDelay,'delay')"><component :is="copied==='delay'?Check:Copy" :size="17"/> {{tr(copied==='delay'?'Скопировано':'Копировать')}}</button>
   </div>
   <div class="sync-metrics">
    <div><span><Activity :size="16"/> {{tr("Корреляция")}}</span><strong>{{tr(percentScore(result.score))}}</strong><small>{{tr("Совпадение признаков, не вероятность")}}</small><small>{{tr(confirmedCount)}} {{tr("из")}} {{tr(result.points.length)}} {{tr("· охват")}} {{tr(observedSpan)}}%</small></div>
    <div><span><Gauge :size="16"/> {{tr("Скорость / FPS")}}</span><strong>{{tr(result.tempo===null?(displayedDelay!==null&&result.status!=='variable'?'Без явного дрейфа*':'Не определена'):result.tempo===1?'Без дрейфа':result.fps||'Нестандартный темп')}}</strong><small v-if="result.tempo!==null&&result.tempo!==1">atempo {{tr(result.tempo.toFixed(7))}} · {{tr(result.tempo>1?'ускорить':'замедлить')}}<template v-if="result.linearity!=null"> · R² {{tr(result.linearity.toFixed(4))}}</template></small><small v-else>{{tr(result.tempo===null?(displayedDelay!==null&&result.status!=='variable'?'* По основной группе; нужна проверка подозрительного участка':'Нет согласованной модели: '+confirmedCount+' из '+result.points.length+' подтверждено'):'Нет признаков изменения темпа; FPS видео не измеряется')}}</small></div>
    <div><span><Clock :size="16"/> {{tr("Точность оценки")}}</span><strong>{{tr(result.precision_ms===null?'—':'≈ '+result.precision_ms+' мс')}}</strong><small>{{tr(result.spread_ms===null?'Разброс не определён':'Разброс модели до '+result.spread_ms+' мс')}}</small></div>
   </div>
   <div v-if="result.status==='drift'" class="sync-note">{{tr("До коррекции скорости:")}} {{tr(result.before_delay_ms===null?'—':signed(result.before_delay_ms)+' мс')}}{{tr(". FPS-пара предполагаемая: аудио само по себе не хранит фактический FPS видео.")}}</div>
   <div v-if="result.status==='variable'&&dominantCount&&!smallStep" class="sync-note sync-neutral">{{tr("Замеры в пределах ±10 мс от основного сдвига:")}} {{dominantCount}} / {{result.points.length}}</div><div v-if="result.status==='variable'" class="sync-note">{{tr("Подтверждённые замеры расходятся: возможны монтажные различия или нелинейный сдвиг. Не применяйте одну задержку ко всей дорожке.")}}</div>
   <div v-if="result.status==='constant'&&confirmedCount<result.points.length" class="sync-note">{{tr("Постоянный сдвиг подтверждён на")}} {{tr(confirmedCount)}} {{tr("из")}} {{tr(result.points.length)}} {{tr("участков с охватом")}} {{tr(observedSpan)}}{{tr("% хронометража. Остальные замеры не включены в модель.")}}</div>
   <div v-if="suspectCount" class="sync-note">{{tr(reliable?'Одиночный грубый выброс исключён после независимой перепроверки соседних и внутренних окон.':result.stereo_recovery?'Отмеченные противоречия не удалось независимо подтвердить. Показана предварительная задержка; проверьте её перед применением.':'Подозрительные грубые совпадения исключены из модели: независимая перепроверка не подтвердила их. Проверьте итоговую оценку перед применением.')}} {{tr("Исходное значение сохранено в таблице и отмечено на графике жёлтым ромбом.")}}</div>
   <div v-if="result.status==='uncertain'&&!suspectCount" class="sync-note">{{tr("Недостаточно надёжных замеров или охвата хронометража для единого вывода. Неподтверждённые точки сами по себе не доказывают монтажные различия.")}}</div>
   <div v-if="result.method==='spectral'&&Math.abs(result.reference_ms-result.target_ms)>2000" class="sync-note">{{tr(result.status==='constant'?'Длительности различаются; постоянная задержка подтверждена на общей части дорожек. Проверьте неперекрывающийся конец отдельно.':Math.min(result.reference_ms,result.target_ms)*100<Math.max(result.reference_ms,result.target_ms)*95?'Общая длительность меньше 95% более длинной дорожки: единый сдвиг для всей записи не подтверждён.':'Длительности различаются. Проверьте участки, для которых нет подтверждённых замеров.')}}</div><div v-if="result.method==='spectral'" class="sync-note sync-neutral">{{tr(result.status==='drift'?'Изменение скорости подтверждено независимыми спектральными замерами по хронометражу.':'Сопоставление изменений спектра.')}} {{tr("Корреляция спектрального метода не сравнима напрямую со стандартной.")}}</div><div v-if="result.method==='standard'&&result.spectral_attempted" class="sync-note sync-neutral">{{tr("Спектральная проверка не подтвердила задержку")}}<template v-if="result.spectral_error"> — {{tr(result.spectral_error)}}</template></div><div v-if="result.stereo_recovery" class="sync-note sync-neutral">{{tr("Дополнительная проверка: общий сигнал и разность стереоканалов (L−R).")}}<template v-if="result.points.some(p=>p.waveform)"> {{tr("Спорные точки уточнены по форме волны в трёх независимых окнах.")}}</template></div>
   <div class="sync-duration"><span>{{tr("Оригинал:")}} <b>{{tr(time(result.reference_ms))}}</b></span><span>{{tr("Сравниваемая:")}} <b>{{tr(time(result.target_ms))}}</b></span></div>
   <div v-if="chart.points.length" class="sync-graph" :aria-label="tr('График задержки')">
    <div class="sync-chart-heading"><strong>{{tr("Изменение задержки по хронометражу оригинала")}}</strong><span class="muted">{{tr(confirmedCount)}} {{tr("из")}} {{tr(result.points.length)}} {{tr("замеров подтверждено")}}</span></div>
    <div class="sync-chart-legend"><span><i class="ref-line"/> {{tr("Оригинал · 0 мс")}}{{tr(chart.zero<0||chart.zero>100?' (вне масштаба)':'')}}</span><span><i class="target-line"/> {{tr("Сравниваемая · измеренная коррекция")}}</span><span v-if="!heatView&&chart.constant"><i class="constant-model-line"/> {{tr(syncModel?.drift?'Начальный сдвиг':syncModel?.provisional?'Основной сдвиг (предварительно)':'Модель постоянного сдвига')}}</span><span v-if="!heatView&&chart.speed"><i class="speed-model-line"/> {{tr("Модель изменения скорости")}}</span><span v-if="suspectCount"><i class="outlier-legend"/> {{tr("Подозрительный замер (может быть вне масштаба)")}}</span><div class="sync-chart-controls"><button class="secondary sync-chart-zoom" type="button" :disabled="heatView" :aria-pressed="detailChart" @click="detailChart=!detailChart"><component :is="detailChart?ZoomOut:ZoomIn" :size="15"/> {{tr(detailChart?'Показать ноль':'Приблизить замеры')}}</button><button v-if="!inDialog" class="secondary sync-chart-zoom" type="button" :aria-pressed="heatView" @click="heatView=!heatView"><component :is="heatView?ChartNoAxesCombined:Grid2X2" :size="15"/> {{tr(heatView?'График':'Карта расхождений')}}</button></div></div>
    <div v-if="heatView" class="sync-heat"><div class="heat-key"><span><i style="background:var(--accent)"/> ≤ 10 {{tr("мс")}}</span><span><i style="background:#e9bc75"/> 10–40 {{tr("мс")}}</span><span><i style="background:#e77b7b"/> > 40 {{tr("мс")}} / {{tr("Подозрительный")}}</span><span><i style="background:var(--muted)"/> {{tr("Не подтверждён")}}</span></div><div class="heat-track"><button v-for="(p,i) in heatPoints" :key="i" :style="{left:'clamp(7px, '+p.x+'%, calc(100% - 7px))',background:p.color}" :data-tooltip="time(p.point.time_ms)+' · '+(p.point.accepted||p.point.outlier?signed(p.point.delay_ms)+' '+tr('мс')+' · '+tr('Разброс')+': '+signed(Math.round(p.delta))+' '+tr('мс'):tr('Не подтверждён'))" :aria-label="time(p.point.time_ms)+' · '+(p.point.accepted||p.point.outlier?signed(p.point.delay_ms):tr('Не подтверждён'))"/></div><div class="sync-heat-axis muted"><span v-for="t in chart.times" :key="t">{{t}}</span></div><small class="muted">{{tr("Цвет показывает отклонение замера от согласованной модели, а не частотный спектр. Серые точки — нет надёжного совпадения.")}}</small></div>
    <div v-else class="sync-chart-grid">
     <span class="muted sync-axis-title">{{tr("Delay, мс")}}</span>
     <div class="sync-y-axis" aria-hidden="true"><span v-for="tick in chart.ticks" :key="tick.value" :style="{top:tick.y+'%'}">{{tr(signed(tick.value))}}</span></div>
     <div ref="graphPlot" class="sync-plot" @pointermove="trackGraph" @pointerleave="activeGraphIndex=null;graphPointer=null">
      <svg viewBox="0 0 1000 200" preserveAspectRatio="none" aria-hidden="true">
       <line v-for="tick in chart.ticks" :key="tick.value" x1="0" x2="1000" :y1="tick.y*2" :y2="tick.y*2" stroke="var(--border)" stroke-dasharray="4 5"/>
       <line v-if="chart.zero>=0&&chart.zero<=100" x1="0" x2="1000" :y1="chart.zero*2" stroke-dasharray="6 4" :y2="chart.zero*2" stroke="var(--sync-blue)" stroke-width="2" vector-effect="non-scaling-stroke"/>
       <polyline :points="chart.points.filter(p=>!p.point.outlier).map(p=>p.x*10+','+p.y*2).join(' ')" fill="none" stroke="var(--accent)" stroke-width="2.5" vector-effect="non-scaling-stroke" stroke-linejoin="round"/>
       <line v-if="chart.constant" class="sync-constant-model" v-bind="chart.constant" stroke="var(--sync-constant)" stroke-dasharray="3 5" stroke-width="2" vector-effect="non-scaling-stroke"/>
       <line v-if="chart.speed" class="sync-speed-model" v-bind="chart.speed" stroke="var(--sync-speed)" stroke-dasharray="8 5" stroke-width="3" vector-effect="non-scaling-stroke"/>
      </svg>
      <div v-if="activeGraphPoint" class="sync-crosshair" :style="{left:activeGraphPoint.x+'%'}"/>
      <button v-for="(p,i) in chart.points" :key="i" type="button" class="sync-dot" :class="{active:activeGraphIndex===i,outlier:p.point.outlier}" :style="{left:p.x+'%',top:p.y+'%'}" :aria-label="tr(time(p.point.time_ms)+' · '+signed(p.point.delay_ms)+' мс')" @focus="focusGraph(i)" @blur="activeGraphIndex=null" @click="activeGraphIndex=i;graphPointer=$event.detail?{x:$event.clientX,y:$event.clientY}:null"><span/></button>
      <div v-if="activeGraphPoint" ref="graphTip" class="sync-chart-tooltip" role="tooltip">
       <strong>{{tr("Оригинал:")}} {{tr(time(activeGraphPoint.point.time_ms))}}</strong>
       <span>{{tr(activeGraphPoint.point.outlier?"Предполагаемое совпадение":"Сравниваемая")}} <b>{{tr(time(activeGraphPoint.point.time_ms-activeGraphPoint.point.delay_ms))}}</b></span>
       <span>{{tr(activeGraphPoint.point.outlier?"Неподтверждённая коррекция":"Исходная коррекция")}} <b>{{tr(signed(activeGraphPoint.point.delay_ms))}} {{tr("мс")}}</b></span>
       <span v-if="activeGraphPoint.point.accepted&&displayedDelay!==null&&result.status!=='drift'">{{tr("После общего сдвига")}} <b>{{tr(signed(activeGraphPoint.point.delay_ms-displayedDelay))}} {{tr("мс")}}</b></span>
       <span v-if="activeGraphPoint.point.accepted&&!activeGraphPoint.point.outlier&&syncModel?.drift">{{tr("Отклонение от модели")}} <b>{{tr(signed(Math.round(activeGraphPoint.point.delay_ms-modelDelay(activeGraphPoint.point.time_ms)!)))}} {{tr("мс")}}</b></span>
       <span>{{tr("Корреляция")}} <b>{{tr(percentScore(activeGraphPoint.point.score))}}</b></span>
       <small>{{tr(activeGraphPoint.point.outlier?(reliable?'Выброс · перепроверен':'Подозрительная точка'):activeGraphPoint.point.waveform?'Подтверждён по форме волны':activeGraphPoint.point.fine?'Уточнённый замер':'Грубый замер')}}</small>
       <small v-if="activeGraphPoint.point.previous_delay_ms!=null">{{tr("Первичный замер:")}} {{tr(signed(activeGraphPoint.point.previous_delay_ms))}} {{tr("мс")}}</small>
      </div>
     </div>
     <div class="sync-graph-axis muted"><span v-for="t in chart.times" :key="t">{{tr(t)}}</span></div>
    </div>
    <div v-if="!heatView&&residualChart" class="sync-residual-grid">
     <div class="sync-residual-heading"><span><i/>{{tr(residualChart.relative?'Локальные отклонения от модели':'Перепады между замерами')}} · {{tr('мс')}}</span><small class="muted" :data-tooltip="tr('Выраженные локальные скачки могут указывать на монтажные различия, но сами по себе их не доказывают.')">{{tr('Макс. отклонение:')}} {{Math.round(residualChart.maxDeviation)}} {{tr('мс')}}</small></div>
     <div class="sync-y-axis residual-axis"><span style="top:0%">{{tr(signed(residualChart.limit))}}</span><span style="top:50%">0</span><span style="top:100%">{{tr(signed(-residualChart.limit))}}</span></div>
     <div ref="residualPlot" class="sync-residual-plot" :aria-label="tr('График локальных расхождений')" @pointermove="trackResidual" @pointerleave="activeResidualIndex=null;residualPointer=null">
      <svg viewBox="0 0 1000 100" preserveAspectRatio="none" aria-hidden="true"><line x1="0" x2="1000" y1="50" y2="50" stroke="var(--border)" stroke-dasharray="4 5" vector-effect="non-scaling-stroke"/><path class="sync-residual-line" :d="residualChart.path" fill="none" stroke="var(--sync-local)" stroke-width="2" vector-effect="non-scaling-stroke" stroke-linejoin="round"/></svg>
      <div v-if="activeResidualPoint" class="sync-crosshair" :style="{left:activeResidualPoint.x+'%'}"/>
      <button v-for="(p,i) in residualChart.points" :key="i" type="button" class="sync-dot sync-residual-dot" :class="{active:activeResidualIndex===i}" :style="{left:p.x+'%',top:p.y+'%'}" :aria-label="tr(time(p.time)+' · '+signed(Math.round(p.delta))+' мс')" @focus="focusResidual(i)" @blur="activeResidualIndex=null" @click="activeResidualIndex=i;residualPointer=$event.detail?{x:$event.clientX,y:$event.clientY}:null"><span/></button>
      <div v-if="activeResidualPoint" ref="residualTip" class="sync-chart-tooltip sync-residual-tooltip" role="tooltip">
       <strong>{{tr("Оригинал:")}} {{tr(time(activeResidualPoint.time))}}</strong>
       <span>{{tr("Сравниваемая")}} <b>{{tr(time(activeResidualPoint.time-activeResidualPoint.point.delay_ms))}}</b></span>
       <span>{{tr("Исходная коррекция")}} <b>{{tr(signed(activeResidualPoint.point.delay_ms))}} {{tr("мс")}}</b></span>
       <span>{{tr(residualChart.relative?"Отклонение от модели":"Перепады между замерами")}} <b>{{tr(signed(Math.round(activeResidualPoint.delta)))}} {{tr("мс")}}</b></span>
       <span>{{tr("Корреляция")}} <b>{{tr(percentScore(activeResidualPoint.point.score))}}</b></span>
       <small>{{tr(activeResidualPoint.point.waveform?'Подтверждён по форме волны':activeResidualPoint.point.fine?'Уточнённый замер':'Грубый замер')}}</small>
      </div>
     </div>
    </div>
    <div class="muted sync-chart-foot">{{tr("Хронометраж оригинала · Наведите на график, чтобы увидеть замер")}}</div>
   </div>
   <aside class="sync-algorithm"><AlertCircle :size="20"/><div><strong>{{tr("Как работает сравнение")}}</strong><p>{{tr("FFmpeg декодирует обе дорожки. Алгоритм сопоставляет изменение энергии звука в контрольных окнах по всему хронометражу (корреляция), сначала с шагом 40 мс, затем уточняет совпадения с шагом 1 мс. Синий уровень — нулевая задержка оригинала; акцентная линия — измеренная коррекция сравниваемой дорожки. Пересечение нуля означает отсутствие локальной задержки, а не идентичность звука.")}}</p><p>{{tr("Сначала проверяется постоянная задержка, в том числе при разных интро. Затем анализируется линейный дрейф: до 13–15 контрольных зон для длинных файлов, типовые и вычисленные по замерам коэффициенты, в том числе нестандартные. R² показывает, насколько хорошо измерения описываются прямой (ближе к 1 — лучше). Неподтверждённые точки не считаются расхождениями. Принимается согласованная группа надёжных замеров с достаточным охватом, включая начало, середину и конец при неполном наборе. Одиночный грубый выброс перепроверяется в независимых окнах. При неоднозначном результате анализируется разность стереоканалов L−R: она ослабляет центральные голоса, сохраняя общую стереофоническую музыку и эффекты. Для оставшихся спорных точек дополнительно проверяется совпадение формы сигнала в трёх коротких окнах; при отсутствии такого подтверждения результат остаётся предварительным. Если проверка не подтверждает основной сдвиг, выводится предварительная оценка без автоматической команды. Повторные и уточнённые противоречия блокируют общую команду. Аудиофайл сам по себе не содержит достоверного FPS видео; разный средний FPS (VFR) не обязательно означает изменение скорости аудио. Оценка точности — ориентир, а не гарантия.")}}</p></div></aside>
   <h3 class="sync-subtitle"><ListChecks :size="18"/> {{tr("Контрольные замеры")}}</h3>
   <div v-if="!result.points.length" class="muted">{{tr("Недостаточно данных с общими звуковыми событиями.")}}</div>
   <div v-else class="sync-table" role="table" :aria-label="tr('Контрольные замеры')">
    <div role="row" class="sync-table-head"><span role="columnheader">{{tr("Таймкод")}}</span><span role="columnheader">Delay</span><span role="columnheader">{{tr("Корреляция")}}</span><span role="columnheader">{{tr("Замер")}}</span></div>
    <div v-for="(p,i) in result.points" :key="i" role="row" class="sync-table-row"><span role="cell">{{tr(time(p.time_ms))}}</span><span role="cell">{{tr((p.accepted||p.outlier)?signed(p.delay_ms)+' мс':'—')}}</span><span role="cell">{{tr(percentScore(p.score))}}</span><span role="cell" :class="p.accepted?'sync-ok':'sync-warn'">{{tr(p.outlier?(reliable?'Выброс · перепроверен':'Подозрительный'):p.accepted?(p.waveform?'Форма волны':p.fine?'Уточнённый':'Грубый'):'Не подтверждён')}}</span></div>
   </div>
   <div v-if="displayedDelay!==null&&result.status!=='variable'" class="sync-transfer sync-toolbar"><button class="secondary" :disabled="transferDisabled" :data-tooltip="tr(result.status==='drift'?'Сначала исправьте скорость: список задержек не меняет темп':!reliable?'Предварительную задержку нужно проверить перед применением.':'Передать в список задержек')" @click="emit('transfer',displayedDelay!)"><FolderPlus :size="17"/> {{tr("Передать в список задержек")}}</button><button v-if="result.status==='constant'||result.status==='uncertain'" class="secondary" :disabled="transferDisabled" :data-tooltip="tr('Передать в Subtitle Sync')" @click="emit('subtitle')"><Captions :size="17"/> {{tr('Передать в Subtitle Sync')}}</button><button v-if="result.status==='constant'||result.status==='uncertain'" class="secondary" :disabled="transferDisabled" :data-tooltip="tr('Передать в Chapter Sync')" @click="emit('chapter')"><Bookmark :size="17"/> {{tr('Передать в Chapter Sync')}}</button></div>
  </div>
 </section>
</template>
<style scoped>
.sync-result .section-head{border-bottom:1px solid var(--border);flex-wrap:wrap}.sync-cache-label{display:inline-flex;align-items:center;gap:5px;white-space:nowrap}.sync-status{display:flex;align-items:center;gap:6px;font-size:12px}.sync-ok{color:var(--accent)}.sync-warn{color:var(--dub-c-e9bc75)}.sync-result-body{padding:20px;display:grid;gap:18px}.sync-hero{display:flex;align-items:center;justify-content:space-between;gap:16px;background:color-mix(in srgb,var(--accent) 8%,var(--panel));border:1px solid color-mix(in srgb,var(--accent) 20%,var(--border));padding:20px;border-radius:8px}.sync-hero strong{font-size:clamp(28px,4vw,48px);display:block;letter-spacing:-.04em;line-height:1.2;color:var(--accent);font-variant-numeric:tabular-nums;overflow-wrap:anywhere}.sync-hero strong.sync-unknown{color:var(--dub-c-e9bc75);font-size:25px}.sync-hero strong small{font-size:19px;letter-spacing:0}.sync-hero p{margin:8px 0 0;color:var(--muted);font-size:13px}.sync-metrics{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:12px}.sync-metrics>div{background:var(--surface);border:1px solid var(--border);border-radius:8px;padding:14px;display:grid;gap:7px;min-width:0}.sync-metrics span{display:flex;align-items:center;gap:6px;color:var(--muted);font-size:12px}.sync-metrics svg{color:var(--accent);flex-shrink:0}.sync-metrics strong{font-size:19px;overflow-wrap:anywhere}.sync-metrics small{font-size:11px;color:var(--muted)}.sync-duration{display:flex;justify-content:space-between;flex-wrap:wrap;gap:12px;color:var(--muted);font-variant-numeric:tabular-nums}.sync-duration b{color:var(--dub-c-e5e8ea)}.sync-graph{padding:14px;background:var(--surface);border:1px solid var(--border);border-radius:8px;display:grid;gap:8px}.sync-plot > svg{position:absolute;inset:0;width:100%;height:100%;overflow:visible}.sync-graph-axis{display:flex;justify-content:space-between;font-variant-numeric:tabular-nums}.sync-subtitle{display:flex;align-items:center;gap:8px;font-size:15px;margin:0}.sync-subtitle svg{color:var(--accent)}.sync-table{border:1px solid var(--border);border-radius:8px;overflow:hidden}.sync-table-head,.sync-table-row{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:12px;align-items:center;text-align:center;padding:11px 10px;font-size:12px;font-variant-numeric:tabular-nums}.sync-table-head{background:var(--surface);font-weight:600;color:var(--muted)}.sync-table-row{border-top:1px solid var(--border)}.sync-table-row:hover{background:var(--surface)}.sync-table-row span{overflow-wrap:anywhere}.sync-command{display:grid;gap:9px}.sync-command-head{display:flex;justify-content:space-between;align-items:flex-end;gap:12px}.sync-command h3{margin:0;font-size:15px;flex-shrink:0}.sync-command-head :deep(.select-field){width:240px;min-width:0}.sync-command-head :deep(.select-trigger){height:42px;min-height:42px}.sync-command code{background:var(--surface);padding:12px;border:1px solid var(--border);border-radius:7px;white-space:pre-wrap;overflow-wrap:anywhere;font-size:12px;user-select:text}@media(max-width:1050px){.sync-result-body{padding:16px}.sync-metrics{gap:8px}.sync-metrics>div{padding:10px}}
.sync-command-head button,.sync-hero button{height:42px}
.sync-transfer{display:flex;align-items:center;gap:12px;flex-wrap:wrap}
.sync-chart-heading{display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap;font-size:13px}
.sync-chart-grid{display:grid;grid-template-columns:78px minmax(0,1fr);grid-template-rows:auto 200px auto;gap:8px 12px;padding:4px 12px 0 0}
.sync-axis-title{grid-column:1/-1;font-size:12px}.sync-y-axis{position:relative;font-size:11px;color:var(--muted);font-variant-numeric:tabular-nums}.sync-y-axis span{position:absolute;right:0;transform:translateY(-50%)}
.sync-plot{position:relative;min-width:0;touch-action:pan-y;cursor:crosshair}.sync-graph-axis{grid-column:2;font-size:11px}.sync-chart-foot{font-size:11px;text-align:center}
.sync-dot{position:absolute;z-index:1;transform:translate(-50%,-50%);width:26px;height:26px;min-width:0;padding:0;border:0;background:transparent;display:grid;place-items:center;cursor:pointer;box-shadow:none}.sync-dot:hover,.sync-dot:active,.sync-dot.active{transform:translate(-50%,-50%);background:transparent;box-shadow:none}.sync-dot span{width:9px;height:9px;border-radius:50%;background:var(--accent);transition:scale .15s}.sync-dot.active span,.sync-dot:focus-visible span{scale:1.55}.sync-crosshair{position:absolute;inset-block:0;border-left:1px dashed var(--muted);pointer-events:none}
.sync-chart-tooltip{position:absolute;z-index:2;width:200px;display:grid;gap:5px;padding:10px 12px;background:var(--panel);border:1px solid var(--border);border-radius:8px;box-shadow:0 6px 18px #0003;pointer-events:none;font-size:12px;color:var(--muted);font-variant-numeric:tabular-nums}.sync-chart-tooltip strong,.sync-chart-tooltip b{color:var(--accent)}.sync-chart-tooltip span{display:flex;justify-content:space-between;gap:8px}.sync-chart-tooltip small{font-size:11px}
.sync-command-label{font-size:13px;color:var(--muted)}.sync-command-head :deep(.app-select){height:42px}.sync-command-actions{display:flex;align-items:center;justify-content:flex-end;gap:10px;margin-left:auto;max-width:100%;flex-shrink:0}.sync-command-actions button{white-space:nowrap}
@media(max-width:1050px){.sync-chart-grid{grid-template-columns:62px minmax(0,1fr)}.sync-command-head{flex-wrap:wrap}.sync-command-label{font-size:12px}.sync-chart-heading{font-size:12px}}

.sync-graph{--sync-blue:#72aef0}.sync-chart-legend{display:flex;gap:18px;flex-wrap:wrap;font-size:12px;color:var(--muted)}.sync-chart-legend span{display:flex;align-items:center;gap:7px}.sync-chart-legend i{width:24px;height:3px;border-radius:4px;background:var(--accent)}.sync-chart-legend .ref-line{background:repeating-linear-gradient(90deg,var(--sync-blue) 0 7px,transparent 7px 10px)}.sync-chart-zoom{margin-left:auto;font-size:12px;padding:4px 8px}:global(html[data-appearance="light"]) .sync-graph{--sync-blue:#1769b3}.sync-chart-tooltip{width:225px}
.sync-algorithm{display:flex;gap:12px;padding:16px;border:1px solid color-mix(in srgb,var(--dub-c-e9bc75) 25%,var(--border));background:color-mix(in srgb,var(--dub-c-e9bc75) 8%,var(--panel));border-radius:8px;font-size:13px;line-height:1.55}.sync-algorithm>svg{color:var(--dub-c-e9bc75);flex-shrink:0}.sync-algorithm strong{color:var(--dub-c-e9bc75)}.sync-algorithm p{margin:6px 0 0;color:var(--muted)}
.sync-dot.outlier span,.sync-chart-legend .outlier-legend{background:var(--dub-c-e9bc75);width:10px;height:10px;border-radius:1px;transform:rotate(45deg)}
.sync-neutral{border-color:var(--accent)}
.sync-chart-controls{display:flex;gap:8px;margin-left:auto;flex-wrap:wrap}.sync-chart-controls .sync-chart-zoom{margin-left:0;padding:7px 10px}.sync-heat{display:grid;gap:12px;padding:8px 4px}.heat-key{display:flex;gap:16px;flex-wrap:wrap;font-size:12px;color:var(--muted)}.heat-key span{display:flex;align-items:center;gap:6px}.heat-key i{width:12px;height:12px;border-radius:3px}.heat-track{height:150px;background:var(--panel);border:1px solid var(--border);border-radius:8px;position:relative}.heat-track button{position:absolute;top:8px;bottom:8px;width:13px;padding:0;transform:translateX(-50%);border-radius:4px}.sync-heat-axis{display:flex;justify-content:space-between;font-size:11px}
.sync-graph{--sync-constant:#e4b66a;--sync-speed:#b3a1ef;--sync-local:#ea8181}
:global(html[data-appearance="light"]) .sync-graph{--sync-constant:#9a651a;--sync-speed:#7253ba;--sync-local:#ad3d46}
.sync-chart-legend .constant-model-line{background:repeating-linear-gradient(90deg,var(--sync-constant) 0 3px,transparent 3px 8px)}.sync-chart-legend .speed-model-line{background:repeating-linear-gradient(90deg,var(--sync-speed) 0 8px,transparent 8px 13px)}
.sync-residual-grid{display:grid;grid-template-columns:78px minmax(0,1fr);grid-template-rows:auto 68px;gap:8px 12px;padding:4px 12px 4px 0;margin-top:8px;border-top:1px solid var(--border)}
.sync-residual-heading{grid-column:1/-1;display:flex;align-items:center;justify-content:space-between;gap:8px;flex-wrap:wrap;font-size:12px;padding-top:5px}.sync-residual-heading span{display:flex;align-items:center;gap:7px}.sync-residual-heading i{width:24px;height:3px;border-radius:4px;background:var(--sync-local)}
.sync-residual-plot{position:relative;min-width:0;touch-action:pan-y;cursor:crosshair}.sync-residual-plot svg{position:absolute;inset:0;width:100%;height:100%;overflow:visible}.sync-residual-dot span{width:7px;height:7px;background:var(--sync-local)}.sync-residual-tooltip strong,.sync-residual-tooltip b{color:var(--sync-local)}
@media(max-width:1050px){.sync-residual-grid{grid-template-columns:62px minmax(0,1fr)}}
</style>
