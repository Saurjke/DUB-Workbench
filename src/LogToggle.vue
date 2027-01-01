<script setup lang="ts">
import {ChevronUp,ChevronDown} from 'lucide-vue-next';
import {t as tr} from './i18n';
defineProps<{modelValue:boolean}>();
const emit=defineEmits<{(event:'update:modelValue',value:boolean):void}>();
</script>
<template>
 <button type="button" class="secondary icon-button log-toggle" :aria-expanded="modelValue" :aria-label="tr(modelValue?'Свернуть журнал':'Развернуть журнал')" :data-tooltip="tr(modelValue?'Свернуть журнал':'Развернуть журнал')" @click="emit('update:modelValue',!modelValue)">
  <ChevronUp v-if="modelValue" :size="18"/><ChevronDown v-else :size="18"/>
 </button>
</template>
