<script setup lang="ts">
import {computed,ref,watch} from 'vue';
import {invoke} from '@tauri-apps/api/core';
import {CheckCircle2,Save,Trash2} from 'lucide-vue-next';
import AppSelect from './AppSelect.vue';
import {t as tr} from './i18n';
import {notify} from './notifications';
import {codecHelp,encoderHelp,outputHelp,audioModeHelp} from './audioConversionHelp';

type Request={format:string;audio_profile:string;audio_output:string;audio_args:string;audio_custom:boolean;audio_rate:number;audio_quality:number|null;mode:string;bitrate:number;quality:number;ffmpeg_mode:string;ffmpeg_quality:number};
type Preset={id:string;name:string;codec:string;encoder:string;output:string;args:string};
const props=defineProps<{request:Request;disabled:boolean;defaultBitrate:number}>();
const r=props.request;
const options=(items:[string,string][])=>items.map(([value,label])=>({value,label}));
const codecs=options([['copy','Без перекодирования (Copy)'],['lc','LC-AAC'],['he','HE-AAC'],['alac','ALAC'],['ac3','AC3 · Dolby Digital']]);
const codec=computed(()=>r.format==='qaac'?r.audio_profile:r.format==='aac'?'lc':r.format==='ac3'?'ac3':'copy');
const encoder=computed(()=>r.format==='qaac'?'qaac':codec.value!=='copy'?'ffmpeg':['mkv','mka'].includes(r.format)?'mkvmerge':'ffcopy');
const output=computed(()=>r.audio_output||(r.format==='qaac'?'m4a':r.format));
const encoders=computed(()=>options(codec.value==='copy'?[['mkvmerge','MKVToolNix · mkvmerge'],['ffcopy','FFmpeg']]:codec.value==='lc'?[['qaac','QAAC · Apple CoreAudio'],['ffmpeg','FFmpeg']]:codec.value==='ac3'?[['ffmpeg','FFmpeg']]:[['qaac','QAAC · Apple CoreAudio']]));
const containerNames:Record<string,string>={mkv:'.mkv · Matroska',mka:'.mka · Matroska Audio',mp4:'.mp4 · MPEG-4',m4a:'.m4a · MPEG-4 Audio',aac:'.aac · ADTS',caf:'.caf · Core Audio Format',ac3:'.ac3 · Dolby Digital'};
function allowedOutputs(c:string,e:string){return c==='copy'?e==='mkvmerge'?['mkv','mka']:['mp4','m4a','aac']:c==='ac3'?['ac3']:c==='alac'?['m4a','caf']:e==='qaac'?['m4a','aac','caf']:['aac','m4a'];}
const outputs=computed(()=>allowedOutputs(codec.value,encoder.value).map(value=>({value,label:containerNames[value]!})));
function resetCustom(){r.audio_custom=false;r.audio_args='';r.audio_rate=0;r.audio_quality=null;chosen.value='';name.value='';}
function setTuple(c:string,e:string,o?:string){
 const list=allowedOutputs(c,e),target=o&&list.includes(o)?o:list[0]!;
 resetCustom();
 r.audio_profile=c==='copy'?'lc':c;
 r.format=c==='copy'?e==='mkvmerge'||target==='mp4'?target:'copy_audio':e==='qaac'?'qaac':c==='ac3'?'ac3':'aac';
 r.audio_output=target;
 if(c==='he'){r.mode='cvbr';r.bitrate=96;}
 else if(c==='lc'&&e==='qaac'){r.mode='smart';r.bitrate=props.defaultBitrate;}
 else if(c==='lc'){r.ffmpeg_mode='cbr';r.bitrate=props.defaultBitrate;}
 else if(c==='ac3'){r.ffmpeg_mode='cbr';r.bitrate=props.defaultBitrate;}
}
function setCodec(c:string){if(c!==codec.value)setTuple(c,c==='copy'?'mkvmerge':c==='ac3'?'ffmpeg':'qaac');}
function setEncoder(e:string){if(e!==encoder.value)setTuple(codec.value,e,output.value);}
function setOutput(o:string){
 if(o===output.value)return;
 if(codec.value==='copy')r.format=encoder.value==='mkvmerge'||o==='mp4'?o:'copy_audio';
 r.audio_output=o;
}
const currentMode=computed(()=>r.audio_custom?'custom':r.format==='qaac'?r.mode:r.ffmpeg_mode);
const modes=computed(()=>options([
 ...(codec.value==='alac'?[]:r.format==='qaac'?
   [...(codec.value==='lc'?[['smart','Smart · 256 / 192 / 256 кбит/с'],['smart_hq','Smart HQ · 256 / 384 / 512 кбит/с'],['tvbr','True VBR']] as [string,string][]:[]),['cvbr','Constrained VBR'],['abr','Average Bitrate'],['cbr','Фиксированный битрейт (CBR)']] as [string,string][]:
   [['cbr','Фиксированный битрейт (CBR)'],...(codec.value==='lc'?[['vbr','VBR · качество']] as [string,string][]:[]),['smart','Smart · по числу каналов'],['smart_hq','Smart HQ · по числу каналов']] as [string,string][]),
 ...(codec.value==='alac'?[['lossless','Без потерь']] as [string,string][]:[]),['custom','Пользовательские параметры']]));
const modeValue=computed(()=>codec.value==='alac'&&!r.audio_custom?'lossless':currentMode.value);
function defaultArgs(){return r.format==='qaac'?codec.value==='alac'?'--rate keep':codec.value==='he'?'--cvbr 96 --quality 2':'--tvbr '+r.quality+' --quality 2':codec.value==='ac3'?'-b:a 256k':'-b:a 192k';}
function changeMode(v:string){
 if(v==='custom'){r.audio_custom=true;r.audio_args=defaultArgs();r.audio_rate=0;r.audio_quality=null;return;}
 r.audio_custom=false;r.audio_args='';chosen.value='';name.value='';
 if(r.format==='qaac'&&v!=='lossless')r.mode=v;else if(r.format!=='qaac')r.ffmpeg_mode=v;
}
const rates=computed(()=>[{value:'0',label:'Как у источника / автоматически'},...(codec.value==='ac3'?[32000,44100,48000]:[8000,11025,12000,16000,22050,24000,32000,44100,48000,64000,88200,96000,176400,192000]).map(v=>({value:String(v),label:v+' Hz'}))]);
const ac3Rates=[32,40,48,56,64,80,96,112,128,160,192,224,256,320,384,448,512,576,640].map(v=>({value:String(v),label:v+' кбит/с'}));
const qaacQuality=options([['default','Как в настройках'],['2','2 · Максимальное'],['1','1 · Среднее'],['0','0 · Быстрое']]);
const modeHelp=computed(()=>r.audio_custom?'Пользовательские аргументы заменяют настройки режима. Программа управляет входом, выходом и контейнером.':r.format==='qaac'&&r.mode==='abr'?'ABR — целевой средний битрейт. Кодировщик распределяет биты по сложности сигнала.':r.format==='qaac'&&r.mode==='cbr'?'CBR — режим постоянного битрейта QAAC. Некоторые версии CoreAudio имеют известные проблемы с этим режимом; предпочтительнее CVBR.':codec.value==='alac'||codec.value==='copy'?'':audioModeHelp(r.format,r.mode,r.ffmpeg_mode));
const savedKey='dub-audio-presets';
function readSaved():Preset[]{try{const data=JSON.parse(localStorage.getItem(savedKey)||'[]');return Array.isArray(data)?data.filter(p=>p&&['lc','he','alac','ac3'].includes(p.codec)&&((p.codec==='lc'&&['qaac','ffmpeg'].includes(p.encoder))||(p.codec==='ac3'&&p.encoder==='ffmpeg')||(['he','alac'].includes(p.codec)&&p.encoder==='qaac'))&&typeof p.id==='string'&&typeof p.name==='string'&&typeof p.args==='string'&&allowedOutputs(p.codec,p.encoder).includes(p.output)):[];}catch{return [];}}
const saved=ref<Preset[]>(readSaved()),chosen=ref(''),name=ref(''),checking=ref(false),feedback=ref(''),invalid=ref(false);
const presetItems=computed(()=>[{value:'',label:'Новый пресет'},...saved.value.map(p=>({value:p.id,label:p.name+' · '+p.codec.toUpperCase()}))]);
function usePreset(id:string){
 const p=saved.value.find(x=>x.id===id);
 if(!p){chosen.value='';name.value='';return;}
 setTuple(p.codec,p.encoder,p.output);r.audio_custom=true;r.audio_args=p.args;chosen.value=id;name.value=p.name;
}
watch(()=>[r.audio_args,r.format,r.audio_profile,r.audio_output],()=>{feedback.value='';invalid.value=false;});
async function check(save=false){
 if(checking.value||props.disabled)return;
 if(save&&!name.value.trim()){feedback.value=tr('Укажите название пресета.');invalid.value=true;return;}
 checking.value=true;feedback.value='';
 const snapshot=JSON.stringify(r),id=chosen.value,presetName=name.value.trim();
 try{
  await invoke('audio_preview',{request:{...r,kind:'convert'}});
  if(snapshot!==JSON.stringify(r))return;
  if(save){
   const item:Preset={id:id||globalThis.crypto?.randomUUID?.()||Date.now().toString(36),name:presetName,codec:codec.value,encoder:encoder.value,output:output.value,args:r.audio_args.trim()};
   const next=[...saved.value.filter(x=>x.id!==item.id),item];
   localStorage.setItem(savedKey,JSON.stringify(next));saved.value=next;chosen.value=item.id;notify('Пресет сохранён');
  }else{feedback.value=tr('Параметры прошли проверку совместимости. Кодирование не запускалось.');invalid.value=false;notify('Параметры проверены');}
 }catch(e){feedback.value=String(e);invalid.value=true;notify(feedback.value,'error');}
 finally{checking.value=false;}
}
function remove(){
 if(!chosen.value)return;
 try{const next=saved.value.filter(x=>x.id!==chosen.value);localStorage.setItem(savedKey,JSON.stringify(next));saved.value=next;chosen.value='';name.value='';notify('Пресет удалён');}catch(e){notify(String(e),'error');}
}
</script>
<template>
 <div class="audio-conversion-selects full-field">
  <AppSelect :label="tr('Формат кодирования')" :model-value="codec" :options="codecs" :disabled="disabled||checking" @update:model-value="setCodec"/>
  <AppSelect :label="tr('Инструмент кодирования')" :model-value="encoder" :options="encoders" :disabled="disabled||checking||encoders.length===1" @update:model-value="setEncoder"/>
  <AppSelect :label="tr('Формат файла')" :model-value="output" :options="outputs" :disabled="disabled||checking||outputs.length===1" @update:model-value="setOutput"/>
 </div>
 <AppSelect v-if="codec!=='copy'" :class="{'full-field':r.audio_custom}" :label="tr('Режим кодирования')" :model-value="modeValue" :options="modes" :disabled="disabled||checking" @update:model-value="changeMode"/>
 <AppSelect v-if="codec!=='copy'&&!r.audio_custom" :label="tr('Частота дискретизации')" :model-value="String(r.audio_rate)" :options="rates" :disabled="disabled" @update:model-value="r.audio_rate=Number($event)"/>
 <template v-if="codec!=='copy'&&!r.audio_custom">
  <label v-if="r.format==='qaac'&&codec!=='alac'&&r.mode==='tvbr'">TVBR (0–127)<input type="number" min="0" max="127" v-model.number="r.quality"/></label>
  <AppSelect v-if="r.format==='qaac'&&codec!=='alac'" :label="tr('Качество кодировщика QAAC')" :model-value="r.audio_quality===null?'default':String(r.audio_quality)" :options="qaacQuality" :disabled="disabled" @update:model-value="r.audio_quality=$event==='default'?null:Number($event)"/>
  <label v-if="r.format==='aac'&&r.ffmpeg_mode==='vbr'">{{tr('Качество AAC (1–5)')}}<input type="number" min="1" max="5" v-model.number="r.ffmpeg_quality"/></label>
  <AppSelect v-if="r.format==='ac3'&&r.ffmpeg_mode==='cbr'" :label="tr('Битрейт, кбит/с')" :model-value="String(r.bitrate)" :options="ac3Rates" :disabled="disabled" @update:model-value="r.bitrate=Number($event)"/>
  <label v-if="(r.format==='aac'&&r.ffmpeg_mode==='cbr')||(r.format==='qaac'&&codec!=='alac'&&['cvbr','abr','cbr'].includes(r.mode))">{{tr('Битрейт, кбит/с')}}<input type="number" min="32" :max="r.format==='qaac'?768:1024" v-model.number="r.bitrate"/></label>
 </template>
 <div v-if="codec!=='copy'&&r.audio_custom" class="custom-preset-editor full-field">
  <AppSelect :label="tr('Пользовательские пресеты')" :model-value="chosen" :options="presetItems" :disabled="disabled||checking" @update:model-value="usePreset"/>
  <label>{{tr('Название пресета')}}<input v-model="name" :disabled="disabled||checking" :placeholder="tr('Название пресета')"/></label>
  <label class="full-field">{{tr('Параметры кодировщика')}}<textarea v-model="r.audio_args" :disabled="disabled||checking" rows="3" spellcheck="false" :placeholder="defaultArgs()"/></label>
  <div class="form-informer form-informer-neutral full-field">{{tr('Допустимые параметры:')}} {{r.format==='qaac'?(codec==='alac'?'--rate, --bits-per-sample':(codec==='lc'?'--tvbr, ':'')+'--cvbr, --abr, --cbr, --quality, --rate, --lowpass'):(codec==='ac3'?'-b:a, -ar':'-b:a, -q:a, -ar, -cutoff')}}</div>
  <div class="audio-preset-actions full-field">
   <button class="secondary" :disabled="disabled||checking||!r.audio_args.trim()" @click="check()"><CheckCircle2 :size="17"/> {{tr('Проверить параметры')}}</button>
   <button class="secondary icon-button" :disabled="disabled||checking||!chosen" :data-tooltip="tr('Удалить пресет')" :aria-label="tr('Удалить пресет')" @click="remove"><Trash2 :size="17"/></button>
   <button class="primary" :disabled="disabled||checking||!name.trim()||!r.audio_args.trim()" @click="check(true)"><Save :size="17"/> {{tr('Сохранить пресет')}}</button>
  </div>
  <div v-if="feedback" class="form-informer full-field" :class="invalid?'':'form-informer-success'" role="status">{{feedback}}</div>
 </div>
 <div class="form-informer full-field audio-format-informer" aria-live="polite">
  <p>{{tr(codecHelp[codec]??'')}}</p>
  <p>{{tr(encoderHelp[encoder]??'')}}</p>
  <p>{{tr(outputHelp[output]??'')}}</p>
  <p v-if="codec==='copy'&&['aac','m4a'].includes(output)">{{tr('Copy: только первая совместимая аудиодорожка. AAC поддерживается в обоих форматах, ALAC — только в M4A.')}}</p>
  <p v-if="codec!=='copy'&&modeHelp">{{tr(modeHelp)}}</p>
 </div>
</template>
<style scoped>
.audio-conversion-selects{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:var(--space-help,12px);min-width:0}
.audio-preset-actions{display:flex;justify-content:flex-end;align-items:center;gap:8px;flex-wrap:wrap}
@media(max-width:850px){.audio-conversion-selects{grid-template-columns:1fr}}
</style>
