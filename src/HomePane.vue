<script setup lang="ts">
import {ref} from 'vue';
import {invoke} from '@tauri-apps/api/core';
import {Clock, Wrench, Gauge, Tags, Pencil, ListMusic, ArrowLeftRight, Film, ArrowUpRight, ArrowRight, AudioLines, Music, Layers, Settings, CheckCircle2, AlertCircle, Activity} from 'lucide-vue-next';
defineProps<{toolStatus:string[];ready:boolean}>();
const emit=defineEmits<{navigate:[string]}>();
const shortcuts=[
 {id:'delay',title:'Пакетная задержка',description:'Синхронизировать аудио по задержкам в именах папок.',icon:Clock},
 {id:'delayExtra',title:'Другие операции',description:'Сдвинуть аудио вручную, вставить или вырезать фрагмент.',icon:Wrench},
 {id:'fps',title:'FPS аудио',description:'Подогнать длительность дорожки к частоте кадров видео.',icon:Gauge},
 {id:'metadata',title:'Метаданные',description:'Изменить или удалить метаданные контейнера.',icon:Tags},
 {id:'rename',title:'Переименование',description:'Пакетно изменить названия дорожек.',icon:Pencil},
 {id:'tracks',title:'Звуковые дорожки',description:'Управлять порядком, флагами и добавлением аудио.',icon:ListMusic},
 {id:'convert',title:'Кодирование аудио',description:'Преобразовать аудио или контейнер, настроить QAAC.',icon:ArrowLeftRight},
 {id:'encode',title:'Кодирование видео',description:'Кодировать видео в H.264 или HEVC через NVIDIA NVENC.',icon:Film},
 {id:'sync',title:'Audio Sync',description:'Найти задержку между оригиналом и озвучкой, проверить скорость и различия монтажа.',icon:Activity},
 {id:'mux',title:'MKV Merge',description:'Объединить видео, звук, субтитры, главы и вложения.',icon:Layers},
];
const utilities=[
 {key:'eac3to',name:'eac3to',icon:AudioLines,tone:'mint',description:'Обработка и синхронизация аудиодорожек.',guide:'Задержка, вставка / вырезка и преобразование FPS.',link:'Форум разработчика'},
 {key:'ffmpeg',name:'FFmpeg',icon:Film,tone:'green',description:'Универсальный медиаконвертер.',guide:'Конвертация аудио, ремультиплексирование и NVENC.',link:'Документация'},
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
 <div class="heading"><h1>Главная</h1><p>Выберите задачу — DUB Workbench подготовит нужный инструмент.</p></div>
 <section class="home-intro panel">
  <div class="home-intro-mark"><AudioLines :size="36"/></div>
  <div class="home-intro-copy"><h2>Рабочая станция для аудио и видео</h2><p>Выберите операцию, добавьте источник, проверьте очередь и запустите обработку.</p></div>
  <button class="secondary" @click="emit('navigate','settings')"><Settings :size="17"/> Настроить утилиты</button>
 </section>
 <section class="home-section">
  <h2>Что нужно сделать?</h2>
  <div class="shortcut-grid">
   <button v-for="item in shortcuts" :key="item.id" class="shortcut panel" :aria-label="'Открыть: '+item.title" @click="emit('navigate',item.id)">
    <span class="shortcut-icon"><component :is="item.icon" :size="22"/></span><ArrowRight class="shortcut-arrow" :size="17"/>
    <strong>{{item.title}}</strong><span class="shortcut-description">{{item.description}}</span>
   </button>
  </div>
 </section>
 <section class="home-section">
  <div class="home-section-title"><div><h2>Используемые утилиты</h2><p class="muted">Назначение, применение в DUB и руководства разработчиков.</p></div><span class="muted">{{toolStatus.filter(s=>s==='found').length}} / {{utilities.length}} найдены</span></div>
  <div v-if="error" class="alert" role="alert"><AlertCircle :size="17"/><span>{{error}}</span></div>
  <div class="utility-grid">
   <article v-for="(tool,i) in utilities" :key="tool.key" class="utility panel">
    <div class="utility-head"><span class="utility-icon" :class="tool.tone"><component :is="tool.icon" :size="24"/></span><div><h3>{{tool.name}}</h3><span class="utility-status" :class="{found:toolStatus[i]==='found'}"><CheckCircle2 v-if="toolStatus[i]==='found'" :size="13"/><AlertCircle v-else :size="13"/>{{!ready?'Проверка…':toolStatus[i]==='found'?'Найдена':toolStatus[i]==='missing'?'Не найдена':'Не проверена'}}</span></div></div>
    <p>{{tool.description}}</p><p class="utility-guide">{{tool.guide}}</p>
    <button class="secondary utility-link" :disabled="!!pending" @click="guide(tool.key)">{{tool.link}} <ArrowUpRight :size="15"/></button>
   </article>
  </div>
 </section>
</template>
