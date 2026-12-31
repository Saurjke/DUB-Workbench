<script setup lang="ts">
import {computed,nextTick,onMounted,onBeforeUnmount,ref,watch} from 'vue';
import {invoke} from '@tauri-apps/api/core';
import {open} from '@tauri-apps/plugin-dialog';
import {ArrowLeft,ChevronRight,Check,CheckCircle2,AlertCircle,FolderOpen,RefreshCw,ExternalLink,Moon,Sun,SlidersHorizontal} from 'lucide-vue-next';
import {t as tr} from './i18n';
import {themes,type Appearance} from './themes';
import type {Locale} from './i18n';
import type {MotionMode} from './tabMotion';
import AppSelect from './AppSelect.vue';
import SetupFinish from './SetupFinish.vue';
import {toolNames,cloneSetup,checkMatches,type SetupDraft,type ToolName} from './setupState';
import SetupGift from './SetupGift.vue';
import PreferenceSwitch from './PreferenceSwitch.vue';

const props=defineProps<{initial:SetupDraft;saving:boolean;saveError:string}>();
const emit=defineEmits<{cancel:[];finish:[SetupDraft];preview:[Appearance,string]}>();
const draft=ref(cloneSetup(props.initial));
const dialog=ref<HTMLDialogElement|null>(null),heading=ref<HTMLElement|null>(null),body=ref<HTMLElement|null>(null);
const step=ref(0),checking=ref(false),choosing=ref(false),checkError=ref('');
const checked=ref<string[]>([]),available=ref<boolean[]>([]);
const stepNames=['Добро пожаловать','Внешние утилиты','Интерфейс','Аудио','Готово'];
const checkedCurrent=computed(()=>checkMatches(checked.value,draft.value.settings));
const found=computed(()=>checkedCurrent.value?available.value.filter(Boolean).length:0);
const missing=computed(()=>checkedCurrent.value?toolNames.filter((_,i)=>!available.value[i]):[]);
const locked=computed(()=>props.saving||checking.value||choosing.value);
const selectedTheme=computed(()=>themes.find(t=>t.id===draft.value.accent)??themes[0]);
const accents:Record<'dark'|'light',string>={
 dark:localStorage.getItem('dub-theme-dark')??localStorage.getItem('dub-theme')??'mint',
 light:localStorage.getItem('dub-theme-light')??'mint'
};
accents[draft.value.appearance]=draft.value.accent;
const descriptions:Record<ToolName,string>={
 eac3to:'Обработка и изменение FPS аудио',ffmpeg:'Анализ, кодирование и обработка медиа',qaac:'Кодирование AAC / M4A',mkvmerge:'Объединение MKV',mkvpropedit:'Редактирование метаданных MKV'
};
let active=true;
function appearance(value:'dark'|'light'){
 accents[draft.value.appearance]=draft.value.accent;
 draft.value.appearance=value;draft.value.accent=accents[value];
}
watch(()=>[draft.value.appearance,draft.value.accent] as const,([mode,accent])=>emit('preview',mode,accent));
function invalidate(){checked.value=[];available.value=[];checkError.value='';}
watch(()=>toolNames.map(name=>draft.value.settings.tools[name]),invalidate,{flush:'sync'});
async function checkPaths(){
 if(checking.value||choosing.value||props.saving)return;
 checking.value=true;checkError.value='';
 const snapshot=cloneSetup(draft.value).settings,paths=toolNames.map(name=>snapshot.tools[name]);
 try{
  const result=await invoke<boolean[]>('check_tools',{settings:snapshot});
  if(!Array.isArray(result)||result.length!==toolNames.length||!result.every(v=>typeof v==='boolean'))throw Error('Некорректный результат проверки.');
  if(active&&checkMatches(paths,draft.value.settings)){checked.value=paths;available.value=result;}
 }catch(e){if(active){invalidate();checkError.value=String(e);}}
 finally{checking.value=false;}
}
async function choose(name:ToolName){
 if(locked.value)return;
 choosing.value=true;checkError.value='';
 try{
  const dir=await invoke<string>('dialog_start_directory',{candidates:[draft.value.settings.tools[name]].filter(Boolean)});
  const result=await open({multiple:false,defaultPath:dir,filters:[{name:tr('Исполняемые файлы'),extensions:['exe']}]});
  if(active&&typeof result==='string')draft.value.settings.tools[name]=result;
 }catch(e){if(active)checkError.value=String(e);}
 finally{choosing.value=false;}
}
async function updateLink(name:ToolName){
 try{await invoke('open_tool_update',{tool:name});}catch(e){checkError.value=String(e);}
}
async function navigate(index:number){
 if(locked.value)return;
 step.value=index;
 await nextTick();body.value?.scrollTo({top:0});heading.value?.focus();
 if((index===1||index===4)&&!checkedCurrent.value)void checkPaths();
}
function cancel(){if(!props.saving&&!choosing.value)emit('cancel');}
function finish(){if(!locked.value)emit('finish',cloneSetup(draft.value));}
onMounted(()=>{dialog.value?.showModal();heading.value?.focus();});
onBeforeUnmount(()=>{active=false;dialog.value?.close();});
</script>

<template>
 <Teleport to="body">
  <dialog ref="dialog" class="setup-dialog" aria-labelledby="setup-title" @cancel.prevent="cancel">
   <div class="setup-layout" :aria-busy="saving">
    <header class="setup-header">
     <div class="setup-brand"><SlidersHorizontal :size="18"/><strong>{{tr('Мастер настройки')}}</strong></div>
     <span v-if="step>0" class="muted">{{step}} / 4</span>
    </header>
    <div v-if="step>0" class="setup-progress" :aria-label="tr('Этапы настройки')">
     <div v-for="(label,i) in stepNames.slice(1)" :key="label" :class="{current:step===i+1,done:step>i+1}" :aria-current="step===i+1?'step':undefined"><span class="setup-progress-dot">{{i+1}}</span><span>{{tr(label)}}</span></div>
    </div>
    <div ref="body" class="setup-body" :class="{'setup-welcome':step===0,'setup-complete':step===4}">
     <template v-if="step===0">
      <SetupGift/>
      <h1 id="setup-title" ref="heading" tabindex="-1">{{tr('Добро пожаловать в DUB Workbench!')}}</h1>
      <p>{{tr('Настроим рабочее пространство, подключим необходимые утилиты и подготовим приложение к работе.')}}</p>
      <p class="muted">{{tr('Все параметры можно изменить позже. Настройки сохранятся только после завершения мастера.')}}</p>
     </template>
     <template v-else>
      <SetupFinish v-if="step===4" :class="{'motion-off':draft.motion==='off'}"/>
      <h1 id="setup-title" ref="heading" tabindex="-1">{{tr(stepNames[step]!)}}</h1>
      <template v-if="step===1">
       <p>{{tr('Укажите пути к установленным исполняемым файлам. Утилиты не входят в комплект приложения.')}}</p>
       <div class="setup-tools">
        <div v-for="(name,i) in toolNames" :key="name" class="setup-tool">
         <div class="setup-tool-label"><label :for="'setup-'+name">{{name}}</label><span class="muted">{{tr(descriptions[name])}}</span><span class="setup-tool-status" :class="checkedCurrent?(available[i]?'found':'missing'):''"><CheckCircle2 v-if="checkedCurrent&&available[i]" :size="14"/><AlertCircle v-else-if="checkedCurrent" :size="14"/>{{tr(checkedCurrent?(available[i]?'Найден':'Не найден'):'Не проверен')}}</span></div>
         <div class="setup-tool-path"><input :id="'setup-'+name" v-model="draft.settings.tools[name]" :disabled="locked" placeholder="C:\Media Tools\… .exe" spellcheck="false"/><button type="button" class="secondary icon-button" :disabled="locked" :aria-label="tr('Выбрать')+' '+name" :data-tooltip="tr('Выбрать')" @click="choose(name)"><FolderOpen :size="17"/></button><button type="button" class="secondary icon-button" :disabled="locked" :aria-label="tr('Сайт утилиты')+' '+name" :data-tooltip="tr('Сайт утилиты')" @click="updateLink(name)"><ExternalLink :size="16"/></button></div>
        </div>
       </div>
       <div class="setup-check-row"><button type="button" class="secondary" :disabled="locked" @click="checkPaths"><RefreshCw :size="16" :class="{spinning:checking}"/> {{tr(checking?'Проверка…':'Проверить пути')}}</button><span class="muted" role="status">{{checkedCurrent?tr('Найдено')+' '+found+' / '+toolNames.length:''}}</span></div>
       <p v-if="missing.length" class="form-informer">{{tr('Отсутствующие утилиты можно подключить позже. Для операций, использующих их, потребуется установка и настройка.')}}</p>
      </template>
      <template v-else-if="step===2">
       <p>{{tr('Выберите удобный внешний вид и основные параметры интерфейса.')}}</p>
       <div class="setup-settings-grid">
        <AppSelect label="Язык интерфейса" :model-value="draft.locale" :options="[{value:'ru',label:'Русский'},{value:'en',label:'English'}]" @update:model-value="draft.locale=$event as Locale"/>
        <AppSelect label="Плавные переходы" :model-value="draft.motion" :options="[{value:'on',label:'Включены'},{value:'system',label:'Как в системе'},{value:'off',label:'Выключены'}]" @update:model-value="draft.motion=$event as MotionMode"/>
       </div>
       <div class="setup-field"><span>{{tr('Внешний вид')}}</span><div class="setup-appearance">
        <button type="button" v-for="mode in (['dark','light'] as const)" :key="mode" class="setup-theme-preview" :class="[mode,{selected:draft.appearance===mode}]" :aria-pressed="draft.appearance===mode" @click="appearance(mode)"><span class="setup-theme-window" :style="{'--preview-accent':mode==='dark'?selectedTheme.color:selectedTheme.light}"><i/><b/><em/><em/></span><span><Moon v-if="mode==='dark'" :size="16"/><Sun v-else :size="16"/>{{tr(mode==='dark'?'Тёмная':'Светлая')}}<Check :class="{'setup-theme-check-hidden':draft.appearance!==mode}" :size="16"/></span></button>
       </div></div>
       <div class="setup-field"><span>{{tr('Акцентный цвет')}} · {{tr(selectedTheme.name)}}</span><div class="theme-swatches"><button v-for="theme in themes" :key="theme.id" type="button" class="theme-swatch" :style="{'--swatch':draft.appearance==='dark'?theme.color:theme.light}" :aria-label="tr(theme.name)" :aria-pressed="draft.accent===theme.id" @click="draft.accent=theme.id"><Check v-if="draft.accent===theme.id" :size="18"/></button></div></div>
       <PreferenceSwitch v-model="draft.expert" :label="tr('Показывать журналы выполнения во всех инструментах')" :description="tr('Журналы помогают диагностировать ошибки и просматривать команды.')"/>
      </template>
      <template v-else-if="step===3">
       <p>{{tr('Эти значения используются по умолчанию. Дополнительные параметры доступны в настройках аудио.')}}</p>
       <div class="setup-audio">
        <label class="setup-field">QAAC TVBR <strong>{{draft.settings.qaac_quality}}</strong><input type="range" min="0" max="127" v-model.number="draft.settings.qaac_quality" :style="{'--range-fill':draft.settings.qaac_quality/127*100+'%'}"/></label>
        <label class="setup-field">MP3 VBR <strong>{{draft.settings.mp3_quality}}</strong><input type="range" min="0" max="9" v-model.number="draft.settings.mp3_quality" :style="{'--range-fill':draft.settings.mp3_quality/9*100+'%'}"/><small class="muted">{{tr('0 — наилучшее качество')}}</small></label>
        <label class="setup-field">OGG Vorbis <strong>{{draft.settings.vorbis_quality}}</strong><input type="range" min="0" max="10" v-model.number="draft.settings.vorbis_quality" :style="{'--range-fill':draft.settings.vorbis_quality/10*100+'%'}"/><small class="muted">{{tr('10 — наилучшее качество')}}</small></label>
        <PreferenceSwitch v-model="draft.settings.keep_dialnorm" :label="tr('Сохранять DialNorm для AC3 / E-AC3 / TrueHD')" :description="tr('Включено — сохранить исходную метку в поддерживаемых Dolby-выходах eac3to. Выключено — нейтрализовать до −31 dB, без ослабления при воспроизведении из-за DialNorm. Это не выравнивает громкость разных озвучек.')"/>
       </div>
      </template>
      <template v-else>
       <p>{{tr('Проверьте выбранные параметры и нажмите «Приступить», чтобы сохранить их и начать работу.')}}</p>
       <div class="setup-summary">
        <section><strong>{{tr('Внешние утилиты')}}</strong><span>{{checkedCurrent?found+' / '+toolNames.length+' '+tr('найдено'):tr('Не проверены')}}</span><button class="secondary" :disabled="locked" @click="navigate(1)">{{tr('Изменить')}}</button></section>
        <section><strong>{{tr('Интерфейс')}}</strong><span>{{tr(draft.appearance==='dark'?'Тёмная':'Светлая')}} · {{tr(selectedTheme.name)}} · {{draft.locale==='ru'?'Русский':'English'}}</span><button class="secondary" :disabled="locked" @click="navigate(2)">{{tr('Изменить')}}</button></section>
        <section><strong>{{tr('Аудио')}}</strong><span>TVBR {{draft.settings.qaac_quality}} · MP3 {{draft.settings.mp3_quality}} · OGG {{draft.settings.vorbis_quality}}</span><button class="secondary" :disabled="locked" @click="navigate(3)">{{tr('Изменить')}}</button></section>
       </div>
       <div v-if="missing.length" class="form-informer">{{tr('Не найдены:')}} {{missing.join(', ')}}. {{tr('Их можно подключить позже в настройках.')}}</div>
      </template>
      <div v-if="checkError&&[1,4].includes(step)" class="form-informer" role="alert">{{tr(checkError)}}</div>
      <div v-if="saveError" class="alert error" role="alert"><AlertCircle :size="18"/>{{tr(saveError)}}</div>
     </template>
    </div>
    <footer class="setup-footer">
     <button type="button" class="secondary" :disabled="saving||choosing" @click="cancel">{{tr('Отмена')}}</button>
     <span class="spacer"/>
     <button v-if="step>0" type="button" class="secondary" :disabled="locked" @click="navigate(step-1)"><ArrowLeft :size="16"/> {{tr('Назад')}}</button>
     <button v-if="step<4" type="button" class="primary" :disabled="locked" @click="navigate(step+1)">{{tr(step===0?'Продолжить настройки':'Далее')}} <ChevronRight :size="17"/></button>
     <button v-else type="button" class="primary" :disabled="locked" @click="finish"><RefreshCw v-if="saving" :size="17" class="spinning"/><Check v-else :size="17"/> {{tr(saving?'Сохранение…':'Приступить')}}</button>
    </footer>
   </div>
  </dialog>
 </Teleport>
</template>
