<script setup lang="ts">
import {CheckCircle2,Info,AlertCircle,AlertTriangle,X} from 'lucide-vue-next';
import {notification,dismissNotification} from './notifications';
import {t as tr} from './i18n';
const icons={success:CheckCircle2,info:Info,warning:AlertTriangle,error:AlertCircle};
</script>
<template>
 <Teleport to="body">
  <Transition name="toast" mode="out-in">
   <div v-if="notification" :key="notification.id" class="app-toast" :class="'toast-'+notification.tone" :role="notification.tone==='error'?'alert':'status'">
    <component :is="icons[notification.tone]" :size="18"/>
    <span class="toast-message">{{tr(notification.message)}}<small v-if="notification.detail" class="toast-detail">{{notification.detail}}</small></span>
    <button class="ghost" :aria-label="tr('Закрыть уведомление')" @click="dismissNotification"><X :size="16"/></button>
   </div>
  </Transition>
 </Teleport>
</template>
