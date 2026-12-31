<script setup lang="ts">
import {t as tr} from './i18n';

import {useId} from 'vue';
defineProps<{modelValue:boolean;label:string;description:string;disabled?:boolean}>();
const emit=defineEmits<{'update:modelValue':[boolean]}>();
const descriptionId=useId();
</script>
<template>
 <div class="preference-switch-row" :class="{disabled}">
  <div class="switch-copy">
   <span class="switch-label">{{tr(label)}}</span>
   <small :id="descriptionId" class="switch-description">{{tr(description)}}</small>
  </div>
  <button type="button" class="preference-switch" role="switch" :aria-label="tr(label)" :aria-describedby="descriptionId" :aria-checked="!!modelValue" :disabled="disabled" @click="emit('update:modelValue',!modelValue)">
   <span class="switch-track" aria-hidden="true"><span class="switch-thumb"/></span>
  </button>
 </div>
</template>
<style scoped>
.preference-switch-row{display:flex;align-items:center;justify-content:space-between;gap:20px;min-width:0;width:100%;user-select:none;-webkit-user-select:none}
.switch-copy{min-width:0;flex:1;display:grid;gap:7px}
.switch-label{font-size:14px;font-weight:550;line-height:1.35;color:var(--dub-c-e5e8ea)}
.switch-description{font-size:12px;line-height:1.5;color:var(--muted)}
.preference-switch{display:grid;place-items:center;flex:0 0 44px;width:44px;min-width:44px;height:32px;padding:0;border:0;border-radius:999px;background:transparent;color:inherit;cursor:pointer;user-select:none;-webkit-tap-highlight-color:transparent}
.switch-track{box-sizing:border-box;display:flex;align-items:center;flex:0 0 44px;width:44px;min-width:44px;max-width:44px;height:24px;min-height:24px;max-height:24px;padding:2px;border:1px solid var(--dub-c-4c555c);border-radius:999px;background:color-mix(in srgb,var(--muted) 28%,var(--surface));overflow:hidden;transition:background .16s ease,border-color .16s ease}
.switch-thumb{display:block;flex:0 0 18px;width:18px;height:18px;border-radius:50%;background:var(--dub-c-e5e8ea);transform:translateX(0);transition:transform .16s ease,background .16s ease;pointer-events:none}
.preference-switch[aria-checked="true"] .switch-track{background:var(--accent);border-color:var(--accent)}
.preference-switch[aria-checked="true"] .switch-thumb{background:var(--accent-text);transform:translateX(20px)}
.preference-switch:hover:not(:disabled) .switch-track{border-color:var(--accent)}
.preference-switch:focus{outline:none;box-shadow:none}
.preference-switch:focus-visible .switch-track{outline:2px solid var(--accent);outline-offset:3px}
.preference-switch:disabled{cursor:not-allowed;opacity:var(--disabled-opacity)}
.preference-switch-row.disabled .switch-copy{opacity:var(--disabled-opacity)}
@media(prefers-reduced-motion:reduce){.switch-track,.switch-thumb{transition:none}}
</style>
