<script setup lang="ts">
import {t as tr} from './i18n';
import {analysisMethods,type AnalysisMethod} from './audioSyncTypes';
const props=defineProps<{modelValue:AnalysisMethod;disabled?:boolean}>();
const emit=defineEmits<{'update:modelValue':[AnalysisMethod]}>();
const help=(method:AnalysisMethod)=>method==='auto'?'Спектральная перепроверка только неподтверждённых результатов.':method==='spectral'?'Сравнение изменений спектра; при необходимости поиск вокруг найденного общего сдвига.':'Только стандартный анализ, включая определение скорости.';
</script>
<template>
 <div class="sync-method-inline">
  <div class="sync-segments sync-method-options" role="group" :aria-label="tr('Метод анализа')">
   <button v-for="option in analysisMethods" :key="option.value" type="button" :aria-pressed="modelValue===option.value" :data-tooltip="tr(help(option.value))" :data-tooltip-sections="JSON.stringify([{heading:tr(option.label),text:tr(help(option.value))}])" :disabled="disabled" @click="emit('update:modelValue',option.value)">{{tr(option.label)}}</button>
  </div>
 </div>
</template>
<style scoped>
.sync-method-inline{display:flex;align-items:center;gap:12px;flex-wrap:wrap;min-width:0}
.sync-method-options{flex:none;white-space:nowrap;max-width:100%}
.sync-method-options button[aria-pressed="true"]{color:var(--accent);background:var(--surface);border-color:var(--border)}
@media(max-width:600px){.sync-method-options{flex-wrap:wrap;white-space:normal}}
</style>
