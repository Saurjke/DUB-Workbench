<script setup lang="ts">
import {t as tr} from './i18n';

import {cancelTabMotion,changeWithMotion} from './tabMotion';
import {computed,ref,onMounted,onBeforeUnmount,nextTick} from 'vue';
import {dialogKey,openRemembered} from './dialogPaths';
import {FolderOpen,X,Plus,Trash2,Star,Settings,FolderTree,FileType,Languages,SlidersHorizontal,Film,Music,Subtitles,BookOpen,Paperclip,FolderOutput} from 'lucide-vue-next';
import AppSelect from './AppSelect.vue';
import MuxMultiSelect from './MuxMultiSelect.vue';
import {compressions,extensions,kinds,languages,newProfile,favoriteOptions,type MuxPreferences} from './muxOptions';
const props=defineProps<{preferences:MuxPreferences;activeIndex:number;startup?:boolean}>();
const emit=defineEmits<{save:[MuxPreferences,number,boolean];close:[]}>();
const draft=ref<MuxPreferences>(JSON.parse(JSON.stringify(props.preferences))),index=ref(props.activeIndex),apply=ref(true),error=ref('');
const tab=ref('general');const tabs=[{id:'general',label:'Общее',icon:Settings},{id:'folders',label:'Папки',icon:FolderTree},{id:'formats',label:'Форматы',icon:FileType},{id:'tracks',label:'Звуковые дорожки',icon:Music}];
const directoryIcons={video:Film,audio:Music,subtitles:Subtitles,chapters:BookOpen,attachment:Paperclip,destination:FolderOutput};
const profile=computed(()=>draft.value.profiles[index.value]!);
const dialog=ref<HTMLElement|null>(null);let previous:HTMLElement|null=null;
onMounted(()=>{previous=document.activeElement as HTMLElement|null;nextTick(()=>dialog.value?.querySelector<HTMLElement>('button')?.focus());});
onBeforeUnmount(()=>previous?.focus());
function dialogKeys(e:KeyboardEvent){
 if(e.key==='Escape'&&!e.defaultPrevented){e.stopPropagation();emit('close');return;}
 if(e.key!=='Tab')return;
 const items=[...dialog.value?.querySelectorAll<HTMLElement>('button:not(:disabled),input:not(:disabled),[tabindex="0"]')??[]].filter(el=>el.getClientRects().length);
 const first=items[0],last=items.at(-1);
 if(e.shiftKey&&document.activeElement===first){e.preventDefault();last?.focus();}
 else if(!e.shiftKey&&document.activeElement===last){e.preventDefault();first?.focus();}
}
function add(){draft.value.profiles.push(newProfile('Профиль '+(draft.value.profiles.length+1)));index.value=draft.value.profiles.length-1;}
function remove(){if(draft.value.profiles.length<2)return;const i=index.value;draft.value.profiles.splice(i,1);if(draft.value.defaultIndex===i)draft.value.defaultIndex=0;else if(draft.value.defaultIndex>i)draft.value.defaultIndex--;index.value=Math.max(0,i-1);}
async function choose(k:string){try{const p=await openRemembered(dialogKey('mux.settings.'+k),{directory:k!=='mkvmerge',multiple:false,filters:k==='mkvmerge'?[{name:'mkvmerge',extensions:['exe']}]:undefined},k==='mkvmerge'?profile.value.mkvmerge:profile.value.dirs[k]);if(typeof p==='string'){if(k==='mkvmerge')profile.value.mkvmerge=p;else profile.value.dirs[k]=p;}}catch(e){error.value=String(e);}}
function save(){if(draft.value.profiles.some(p=>!p.name.trim()||(p.toolMode==='custom'&&!p.mkvmerge.trim()))){error.value='Укажите названия профилей и путь к mkvmerge для отдельной установки.';return;}emit('save',draft.value,index.value,apply.value);}
function selectTab(id:string){if(tab.value!==id)changeWithMotion(()=>tab.value=id,dialog.value??undefined);else cancelTabMotion();}
</script>
<template>
 <div class="mux-settings-backdrop" @keydown="dialogKeys">
 <section ref="dialog" class="panel mux-settings-dialog mux-preferences-dialog" role="dialog" aria-modal="true" :aria-label="tr('Настройки MKV Merge')">
  <div class="section-head"><div class="mux-modal-icon"><Settings :size="20"/></div><h2>{{tr("Настройки MKV Merge")}}</h2><span class="spacer"/><button class="secondary icon-button" :aria-label="tr('Закрыть настройки MKV Merge')" @click="emit('close')"><X :size="18"/></button></div>
  <div class="mux-settings-body">
   <div class="mux-inline"><AppSelect class="mux-flex" :label="tr('Профиль')" :model-value="String(index)" :options="draft.profiles.map((p,i)=>({value:String(i),label:p.name+(draft.defaultIndex===i?' · основной':'')}))" @update:model-value="index=Number($event)"/><button class="secondary icon-button" :aria-label="tr('Добавить профиль')" @click="add"><Plus :size="18"/></button><button class="secondary icon-button" :aria-label="tr('Удалить профиль')" :disabled="draft.profiles.length===1" @click="remove"><Trash2 :size="17"/></button><button class="secondary" :disabled="draft.defaultIndex===index" @click="draft.defaultIndex=index"><Star :size="16"/> {{tr("По умолчанию")}}</button></div>
   <div class="mux-settings-tabs" role="tablist" :aria-label="tr('Разделы настроек MKV Merge')"><button v-for="t in tabs" :key="t.id" role="tab" :aria-selected="tab===t.id" :class="tab===t.id?'primary':'secondary'" @click="selectTab(t.id)"><component :is="t.icon" :size="17"/> {{tr(t.label)}}</button></div>
   <label v-if="tab==='general'" class="mux-field">{{tr("Название профиля")}}<input v-model="profile.name" :placeholder="tr('Введите название профиля')"/></label>
   <label v-if="tab==='general'" class="option" :data-tooltip='tr("При первом открытии MKV Merge предложит выбрать профиль настроек для работы.")'><input type="checkbox" v-model="draft.ask"/> {{tr("Выбирать профиль при первом открытии MKV Merge")}}</label>
   <div v-if="tab==='folders'" class="mux-settings-group"><h3><span class="mux-setting-icon folder"><FolderTree :size="18"/></span> {{tr("Папки по умолчанию")}}</h3><div class="mux-dir-grid"><div v-for="[k,label] in kinds" :key="k" class="mux-dir-row"><label :for="'mux-pref-'+k"><component :is="directoryIcons[k]" :size="16"/> {{tr(label)}}</label><input :id="'mux-pref-'+k" v-model="profile.dirs[k]" :placeholder="tr('Путь к папке')"/><button class="secondary icon-button" :aria-label="tr('Выбрать папку '+label)" @click="choose(k)"><FolderOpen :size="17"/></button><button class="secondary icon-button" :aria-label="tr('Очистить папку '+label)" @click="profile.dirs[k]=''"><X :size="17"/></button></div></div></div>
   <div v-if="tab==='formats'" class="mux-settings-group"><h3><span class="mux-setting-icon formats"><FileType :size="18"/></span> {{tr("Форматы по умолчанию")}}</h3><div class="mux-option-grid"><MuxMultiSelect v-for="[k,label] in kinds.slice(0,4)" :key="k" :label="tr(label)" :options="extensions[k]!" v-model="profile.formats[k]!"/></div></div>
   <div v-if="tab==='tracks'" class="mux-settings-group"><h3><span class="mux-setting-icon languages"><Languages :size="18"/></span> {{tr("Языки дорожек")}}</h3><div class="mux-option-grid"><MuxMultiSelect :label="tr('Избранные языки аудио')" v-model="profile.audioLanguages" :options="languages" :empty-label="tr('Все языки')"/><MuxMultiSelect :label="tr('Избранные языки субтитров')" v-model="profile.subtitleLanguages" :options="languages" :empty-label="tr('Все языки')"/><AppSelect :label="tr('Язык аудио по умолчанию')" v-model="profile.audioLanguage" :options="favoriteOptions(profile.audioLanguages)"/><AppSelect :label="tr('Язык субтитров по умолчанию')" v-model="profile.subtitleLanguage" :options="favoriteOptions(profile.subtitleLanguages)"/></div></div>
   <div v-if="tab==='general'" class="mux-settings-group"><h3><span class="mux-setting-icon tools"><SlidersHorizontal :size="18"/></span> {{tr("MKVToolNix и объединение")}}</h3><div class="mux-option-grid"><AppSelect :label="tr('Сжатие исходных субтитров')" v-model="profile.compression" :options="compressions"/><AppSelect label="MKVToolNix" v-model="profile.toolMode" :options="[{value:'shared',label:'Из общих настроек DUB'},{value:'custom',label:'Отдельная установка'}]"/></div><div v-if="profile.toolMode==='custom'" class="source-row"><input v-model="profile.mkvmerge" :aria-label="tr('Путь к mkvmerge')" :placeholder="tr('Путь к mkvmerge.exe')"/><button class="secondary" @click="choose('mkvmerge')"><FolderOpen :size="17"/> {{tr("Выбрать")}}</button></div><label class="option" :data-tooltip='tr("Не записывает дату объединения в метаданные контейнера MKV.")'><input type="checkbox" v-model="profile.noDate"/> {{tr("Не записывать дату объединения")}}</label></div>
   <label class="option" :data-tooltip='tr("Применяет настройки выбранного профиля к текущей сессии MKV Merge. Ручные изменения форматов и языков сохраняют приоритет.")'><input type="checkbox" v-model="apply"/> {{tr("Применить выбранный профиль к текущей сессии")}}</label>
   <small>{{tr("В текущей сессии ручные изменения форматов и языков имеют приоритет; незаполненные поля получают значения профиля. Загруженные списки не заменяются.")}}</small><div v-if="error" class="alert">{{tr(error)}}</div>
  </div>
  <div class="queue-footer"><span class="spacer"/><button class="secondary" @click="emit('close')">{{tr("Отмена")}}</button><button class="primary" @click="save">{{tr("Сохранить настройки MKV")}}</button></div>
 </section>
 </div>
</template>
