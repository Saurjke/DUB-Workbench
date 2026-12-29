<script setup lang="ts">
import {t as tr} from './i18n';

import {Info} from 'lucide-vue-next';
defineProps<{description:string;steps:string[]}>();
</script>
<template>
  <aside class="operation-help" :aria-label="tr('Как пользоваться инструментом')">
    <Info :size="20" class="help-icon" aria-hidden="true"/>
    <div class="help-copy">
      <h2>{{tr("Как пользоваться")}}</h2>
      <p>{{tr(description)}}</p>
      <ol><li v-for="step in steps" :key="step">{{tr(step)}}</li></ol>
    </div>
  </aside>
</template>
