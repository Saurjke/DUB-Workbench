<script setup lang="ts">
import {t as tr,locale} from './i18n';
import {computed} from 'vue';
import {historyEn} from './history-en';

import {History,CheckCircle2} from 'lucide-vue-next';
import changelog from '../CHANGELOG.md?raw';
const props=defineProps<{current:string}>();
type Entry={version:string;title:string;items:{kind:string;text:string}[]};
function classify(line:string){
 const marker=line.match(/^\[([^\]]+)\]\s*/);
 const kinds:Record<string,string>={'Новое':'Новое','Исправление':'Исправление','Исправлено':'Исправление','Улучшение':'Улучшение','Улучшено':'Улучшение','Проверка':'Проверка','Проверки':'Проверка','Важно':'Изменение','Документация':'Изменение','Интерфейс':'Улучшение','Производительность':'Улучшение','Изменение':'Изменение'};
 if(marker&&Object.hasOwn(kinds,marker[1]))return {kind:kinds[marker[1]],text:line.slice(marker[0].length)};
 const kind=/^(исправ|убран|устран|возвращ)/i.test(line)?'Исправление':/^(новый|новая|новое|добавлен)/i.test(line)?'Новое':/^(провер|тест)/i.test(line)?'Проверка':/^(улучш|оптимиз|обновл)/i.test(line)?'Улучшение':'Изменение';
 return {kind,text:line};
}
const releases:Entry[]=[];
let entry:Entry|undefined;
for(const line of changelog.split(/\r?\n/)){
 const heading=line.match(/^#{1,2}\s+v?(\d+\.\d+\.\d+)\s*(?:[—–-]\s*)?(.*)$/);
 if(heading){entry={version:heading[1],title:heading[2].trim().replace(/^./u,letter=>letter.toLocaleUpperCase('ru')),items:[]};releases.push(entry);}
 else if(entry&&/^\s*[-*]\s+/.test(line))entry.items.push(classify(line.replace(/^\s*[-*]\s+/,'')));
}
releases.sort((a,b)=>{const x=a.version.split('.').map(Number),y=b.version.split('.').map(Number);return y[0]-x[0]||y[1]-x[1]||y[2]-x[2];});
const displayReleases=computed(()=>locale.value==='ru'?releases:releases.map(r=>{const e=historyEn[r.version];return e?{...r,title:e[0],items:e[1].map(text=>({kind:'Изменение',text}))}:r;}));
</script>
<template>
 <div class="heading"><h1 class="heading-icon"><History :size="26"/> {{tr("История обновлений")}}</h1><p>{{tr("Новые возможности, улучшения и исправления. Самая свежая версия — наверху.")}}</p></div>
 <div class="history-summary"><span>{{tr(releases.length)}} {{tr("выпусков")}}</span><span>·</span><span>v{{tr(props.current)}} {{tr("актуальная")}}</span></div>
 <div class="history-timeline">
  <article v-for="release in displayReleases" :key="release.version" class="panel history-release" :class="{current:release.version===props.current}">
   <div class="history-badges"><span class="history-version">v{{tr(release.version)}}</span><span v-if="release.version===props.current" class="history-current"><CheckCircle2 :size="14"/> {{tr("Актуальная версия")}}</span></div>
   <h2 v-if="release.title">{{tr(release.title)}}</h2>
   <div v-for="(item,i) in release.items" :key="i" class="history-item"><span class="history-kind" :data-kind="item.kind">{{tr(item.kind)}}</span><span>{{tr(item.text)}}</span></div>
  </article>
 </div>
</template>
<style scoped>
.history-summary{display:inline-flex;align-items:center;gap:8px;align-self:flex-start;border:1px solid var(--border);background:var(--surface);padding:8px 12px;border-radius:7px;color:var(--muted);font-size:13px;width:fit-content}
.history-timeline{display:grid;gap:18px;margin:6px 0 0 12px;padding-left:28px;border-left:2px solid color-mix(in srgb,var(--accent) 45%,var(--border))}
.history-release{position:relative;padding:24px;display:grid;gap:13px;min-width:0}
.history-release:before{content:'';position:absolute;left:-30px;transform:translateX(-50%);top:31px;width:14px;height:14px;border:2px solid var(--accent);background:var(--panel);border-radius:50%}
.history-release.current:before{background:var(--accent);box-shadow:0 0 0 0 color-mix(in srgb,var(--accent) 40%,transparent);animation:history-pulse 2s ease-out infinite}
@keyframes history-pulse{0%{box-shadow:0 0 0 0 color-mix(in srgb,var(--accent) 42%,transparent)}75%,100%{box-shadow:0 0 0 9px transparent}}
@media(prefers-reduced-motion:reduce){.history-release.current:before{animation:none;box-shadow:0 0 0 4px color-mix(in srgb,var(--accent) 18%,transparent)}}
.history-badges{display:flex;align-items:center;gap:8px;flex-wrap:wrap}
.history-version,.history-current,.history-kind{padding:5px 10px;border:1px solid var(--border);border-radius:20px;font-size:12px;font-weight:600;white-space:nowrap;color:var(--muted);background:var(--surface)}
.history-version,.history-current{color:var(--accent);background:color-mix(in srgb,var(--accent) 9%,var(--panel));border-color:color-mix(in srgb,var(--accent) 32%,var(--border))}
.history-current{display:flex;gap:6px;align-items:center}
.history-release h2{margin:0;font-size:18px;line-height:1.4}
.history-item{display:grid;grid-template-columns:112px minmax(0,1fr);align-items:start;gap:12px;font-size:13px;line-height:1.55}
.history-kind{text-align:center;padding:3px 8px}
.history-kind[data-kind="Исправление"]{color:var(--dub-c-e9bc75);background:color-mix(in srgb,var(--dub-c-e9bc75) 9%,var(--panel))}
.history-kind[data-kind="Новое"]{color:var(--accent);background:color-mix(in srgb,var(--accent) 9%,var(--panel))}
.history-kind[data-kind="Улучшение"]{color:var(--dub-c-82b5e9)}
</style>
