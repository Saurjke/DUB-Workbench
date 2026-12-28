<script setup lang="ts">
import {Info} from 'lucide-vue-next';
defineProps<{description:string;steps:string[]}>();
</script>
<template>
  <aside class="operation-help" aria-label="Как пользоваться инструментом">
    <Info :size="20" class="help-icon" aria-hidden="true"/>
    <div class="help-copy">
      <h2>Как пользоваться</h2>
      <p>{{description}}</p>
      <ol><li v-for="step in steps" :key="step">{{step}}</li></ol>
    </div>
  </aside>
</template>
