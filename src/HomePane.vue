<script setup lang="ts">
import {t as tr} from './i18n';

import {ref} from 'vue';
import {pageAvailability,toolList} from './toolAvailability';
import {invoke} from '@tauri-apps/api/core';
import {Clock, Wrench, Gauge, Tags, ListMusic, ArrowLeftRight, Film, ArrowUpRight, ArrowRight, AudioLines, Music, Layers, Settings, CheckCircle2, AlertCircle, Activity,Captions,Bookmark} from 'lucide-vue-next';
defineProps<{toolStatus:string[];ready:boolean}>();
const emit=defineEmits<{navigate:[string]}>();
const shortcuts=[
 {id:'delay',title:'Пакетная задержка',description:'Синхронизировать аудио по задержкам в именах папок.',icon:Clock},
 {id:'delayExtra',title:'Другие операции',description:'Сдвинуть аудио вручную, вставить или вырезать фрагмент.',icon:Wrench},
 {id:'fps',title:'FPS аудио',description:'Подогнать длительность дорожки к частоте кадров видео.',icon:Gauge},
 {id:'metadata',title:'Метаданные',description:'Изменить или удалить метаданные контейнера.',icon:Tags},
 {id:'tracks',title:'Звуковые дорожки',description:'Управлять порядком и флагами, добавлять и удалять аудио.',icon:ListMusic},
 {id:'convert',title:'Кодирование аудио',description:'Преобразовать аудио или контейнер, настроить QAAC.',icon:ArrowLeftRight},
 {id:'encode',title:'Кодирование видео',description:'Кодировать видео с NVENC, CPU или Vulkan.',icon:Film},
 {id:'sync',title:'Audio Sync',description:'Найти задержку между оригиналом и озвучкой, проверить скорость и различия монтажа.',icon:Activity},
 {id:'subtitle',title:'Subtitle Sync',description:'Сдвиг тайминга субтитров по сериям.',icon:Captions},
 {id:'chapter',title:'Chapter Sync',description:'Сдвиг тайминга XML-глав по сериям.',icon:Bookmark},
 {id:'mux',title:'MKV Merge',description:'Объединить видео, звук, субтитры, главы и вложения.',icon:Layers},
];
const utilities=[
 {key:'eac3to',name:'eac3to',icon:AudioLines,tone:'mint',description:'Обработка и синхронизация аудиодорожек.',guide:'Задержка, вставка / вырезка и преобразование FPS.',link:'Форум разработчика'},
 {key:'ffmpeg',name:'FFmpeg',icon:Film,tone:'green',description:'Универсальный медиаконвертер.',guide:'Конвертация аудио, ремультиплексирование и кодирование видео.',link:'Документация'},
 {key:'qaac',name:'QAAC',icon:Music,tone:'violet',description:'Кодировщик AAC / ALAC на основе Apple CoreAudio.',guide:'Выберите QAAC в кодировании аудио; настройте качество TVBR.',link:'Руководство'},
 {key:'mkvmerge',name:'mkvmerge',icon:Layers,tone:'blue',description:'Сборка и изменение контейнеров Matroska.',guide:'Порядок потоков, импорт дорожек и упаковка MKV / MKA.',link:'Руководство'},
 {key:'mkvpropedit',name:'mkvpropedit',icon:Tags,tone:'amber',description:'Редактирование свойств Matroska.',guide:'Названия, флаги, языки и метаданные дорожек.',link:'Руководство'},
];
const pending=ref(''),error=ref('');
async function guide(key:string){
 if(pending.value)return;
 pending.value=key;error.value='';
 try{await invoke('open_tool_guide',{tool:key});}
 catch(e){error.value='Не удалось открыть руководство: '+String(e);}
 finally{pending.value='';}
}
</script>
<template>
 <div class="heading"><h1>{{tr("Главная")}}</h1><p>{{tr("Выберите задачу — DUB Workbench подготовит нужный инструмент.")}}</p></div>
 <section class="home-intro panel">
  <div class="home-intro-mark"><AudioLines :size="36"/></div>
  <div class="home-intro-copy"><h2>{{tr("Рабочая станция для аудио и видео")}}</h2><p>{{tr("Выберите операцию, добавьте источник, проверьте очередь и запустите обработку.")}}</p></div>
  <button class="secondary" @click="emit('navigate','settings')"><Settings :size="17"/> {{tr("Настроить утилиты")}}</button>
 </section>
 <section class="home-section">
  <h2>{{tr("Что нужно сделать?")}}</h2>
  <div class="shortcut-grid">
   <button v-for="item in shortcuts" :key="item.id" class="shortcut panel" :class="{'shortcut-limited':ready&&pageAvailability(item.id,toolStatus).missing.length}" :aria-label="tr('Открыть: '+item.title)" @click="emit('navigate',item.id)">
    <span class="shortcut-icon"><component :is="item.icon" :size="22"/></span><ArrowRight class="shortcut-arrow" :size="17"/>
    <strong>{{tr(item.title)}}</strong><span class="shortcut-description">{{tr(item.description)}}</span><span v-if="ready&&pageAvailability(item.id,toolStatus).missing.length" class="shortcut-warning" :data-tooltip="tr('Установите утилиты или проверьте пути в настройках:')+' '+toolList(pageAvailability(item.id,toolStatus).missing)"><AlertCircle :size="14"/> <span>{{tr(pageAvailability(item.id,toolStatus).blocked?'Недоступно':'Частично доступно')}} · {{toolList(pageAvailability(item.id,toolStatus).missing)}}</span></span>
   </button>
  </div>
 </section>
 <section class="home-section">
  <div class="home-section-title"><div><h2>{{tr("Используемые утилиты")}}</h2><p class="muted">{{tr("Назначение, применение в DUB и руководства разработчиков.")}}</p></div><span class="muted">{{tr(toolStatus.filter(s=>s==='found').length)}} / {{tr(utilities.length)}} {{tr("найдены")}}</span></div>
  <div v-if="error" class="alert" role="alert"><AlertCircle :size="17"/><span>{{tr(error)}}</span></div>
  <div class="utility-grid">
   <article v-for="(tool,i) in utilities" :key="tool.key" class="utility panel">
    <div class="utility-head"><span class="utility-icon" :class="tool.tone"><component :is="tool.icon" :size="24"/></span><div><h3>{{tr(tool.name)}}</h3><span class="utility-status" :class="{found:toolStatus[i]==='found'}"><CheckCircle2 v-if="toolStatus[i]==='found'" :size="13"/><AlertCircle v-else :size="13"/>{{tr(!ready?'Проверка…':toolStatus[i]==='found'?'Найдена':toolStatus[i]==='missing'?'Не найдена':'Не проверена')}}</span></div></div>
    <p>{{tr(tool.description)}}</p><p class="utility-guide">{{tr(tool.guide)}}</p>
    <button class="secondary utility-link" :disabled="!!pending" @click="guide(tool.key)">{{tr(tool.link)}} <ArrowUpRight :size="15"/></button>
   </article>
  </div>
 </section>
</template>
