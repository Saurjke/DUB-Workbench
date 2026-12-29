<script setup lang="ts">
import {t as tr} from './i18n';

import {ref} from 'vue';
import {Download} from 'lucide-vue-next';
import {save} from '@tauri-apps/plugin-dialog';
import {invoke} from '@tauri-apps/api/core';
import {batFor} from './scriptTemplates';
const props=defineProps<{kind:string;disabled?:boolean}>();
const status=ref(''),busy=ref(false);
async function download(){
 if(busy.value)return;
 busy.value=true;status.value='';
 try{
  const path=await save({defaultPath:props.kind+'.bat',filters:[{name:'Windows Batch',extensions:['bat']}]});
  if(path){await invoke('save_reference',{path,content:batFor(props.kind)});status.value='BAT сохранён';}
 }catch(e){status.value=String(e)}finally{busy.value=false;}
}
</script>
<template><div class="script-action"><small v-if="status" role="status">{{tr(status)}}</small><button class="secondary" :disabled="disabled||busy" :data-tooltip="tr('Скачать справочный BAT с примером команд. Приложение запускает утилиты напрямую из Rust.')" @click="download"><Download :size="16"/> {{tr("Скачать BAT")}}</button></div></template>
