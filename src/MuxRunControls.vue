<script setup lang="ts">
import {computed} from 'vue';
import {Pause,Square,ChevronRight,LoaderCircle} from 'lucide-vue-next';
import {t as tr} from './i18n';
const props=defineProps<{busy:boolean;loading:boolean;paused:boolean;stopping:boolean;pausePending:boolean;canStart:boolean;header?:boolean}>();
const emit=defineEmits<{pause:[];stop:[];start:[]}>();
const label=computed(()=>props.stopping?'Остановка…':props.paused?'Приостановлено':props.busy?'Обработка…':props.loading?'Подготовка…':'Запустить');
</script>
<template>
 <div class="mux-run-controls">
  <button v-if="busy" class="secondary" :disabled="stopping||pausePending" :data-tooltip="tr(paused?'Продолжить':'Пауза после текущего файла')" @click="emit('pause')"><ChevronRight v-if="paused" :size="16"/><Pause v-else :size="16"/> {{tr(paused?'Продолжить':'Пауза')}}</button>
  <button v-if="busy" class="secondary queue-stop" :disabled="stopping" @click="emit('stop')"><Square :size="16"/> {{tr(stopping?'Остановка…':'Остановить')}}</button>
  <span v-if="busy&&header" class="mux-control-divider" role="separator" aria-orientation="vertical"/>
  <slot/>
  <button class="mux-start queue-run" :class="busy||(!loading&&canStart)?'primary':'secondary'" :data-processing="busy?'true':undefined" :disabled="busy||loading||!canStart" @click="emit('start')"><LoaderCircle v-if="(busy&&(!paused||stopping))||loading" class="spinning" :size="16"/><Pause v-else-if="busy&&paused" :size="16"/><ChevronRight v-else :size="16"/> {{tr(label)}}</button>
 </div>
</template>
