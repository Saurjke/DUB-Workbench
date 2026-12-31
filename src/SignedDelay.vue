<script setup lang="ts">
import {t as tr} from './i18n';

import {computed,ref,watch} from 'vue';
import {Plus,Minus} from 'lucide-vue-next';
const props=defineProps<{modelValue:number|null;edit?:boolean;sync?:boolean;compact?:boolean}>();
const emit=defineEmits<{'update:modelValue':[number|null]}>();
const negative=ref((props.modelValue??0)<0);
watch(()=>props.modelValue,v=>{if(v!==null&&v!==0)negative.value=v<0});
const magnitude=computed(()=>props.modelValue===null?'':Math.abs(props.modelValue));
function setDirection(value:boolean){
 negative.value=value;
 if(props.modelValue!==null)emit('update:modelValue',Math.abs(props.modelValue)*(value?-1:1));
}
function setMagnitude(event:Event){
 const input=event.target as HTMLInputElement;
 const n=input.valueAsNumber;
 emit('update:modelValue',Number.isFinite(n)?Math.abs(n)*(negative.value?-1:1):null);
}
</script>
<template>
 <div class="signed-delay">
  <div class="delay-direction-field"><span class="field-label">{{tr("Знак")}}</span>
  <div class="delay-directions" role="group" :aria-label="tr('Направление задержки')">
   <button type="button" :class="negative?'secondary':'primary'" :aria-pressed="!negative" :data-tooltip="tr(edit?'Вставить':'Добавить')" :aria-label="tr(edit?'Вставить':'Добавить')" @click="setDirection(false)"><Plus :size="19"/></button>
   <button type="button" :class="negative?'primary':'secondary'" :aria-pressed="negative" :data-tooltip="tr(edit?'Вырезать':'Убрать')" :aria-label="tr(edit?'Вырезать':'Убрать')" @click="setDirection(true)"><Minus :size="19"/></button>
  </div></div>
  <label class="delay-value"><span>{{tr("Задержка / Ускорение, мс")}}</span><div class="signed-input"><span class="delay-sign" :class="{negative}" aria-hidden="true"><Minus v-if="negative" :size="17" :stroke-width="2.5"/><Plus v-else :size="17" :stroke-width="2.5"/></span><input type="number" placeholder="0" min="0" max="3600000" step="1" :value="magnitude" @input="setMagnitude" :aria-label="tr('Величина задержки в миллисекундах')"/></div></label>
  <div v-if="!compact" class="form-informer">{{tr(sync?(negative?'Сместить таймкоды дорожки назад.':'Сместить таймкоды дорожки вперёд.'):edit?(negative?'Вырезать фрагмент в указанной позиции.':'Вставить время в указанной позиции.'):(negative?'Убрать время в начале аудио.':'Добавить время в начале аудио.'))}}</div>
 </div>
</template>
