<script setup lang="ts">
import {AlertCircle,Settings} from 'lucide-vue-next';
import {t as tr} from './i18n';
import {toolList} from './toolAvailability';
import type {ToolName} from './setupState';
defineProps<{missing:ToolName[];partial?:boolean}>();
const emit=defineEmits<{settings:[]}>();
</script>
<template>
 <div v-if="missing.length" class="form-informer tool-health" role="status">
  <AlertCircle :size="19"/>
  <div><strong>{{tr(partial?'Часть операций недоступна':'Операция недоступна')}}</strong><p>{{tr('Установите утилиты или проверьте пути в настройках:')}} <b>{{toolList(missing)}}</b>.</p><small>{{tr(partial?'Доступные операции можно выполнять как обычно.':'Запуск станет доступен после настройки необходимых утилит.')}}</small></div>
  <button class="secondary" @click="emit('settings')"><Settings :size="16"/> {{tr('Настроить утилиты')}}</button>
 </div>
</template>
