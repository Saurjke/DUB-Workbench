<script setup lang="ts">
import {notify} from './notifications';
import {t as tr} from './i18n';
import {computed,ref} from 'vue';
import {Download,RefreshCw} from 'lucide-vue-next';
import {dialogKey,saveRemembered} from './dialogPaths';
import {invoke} from '@tauri-apps/api/core';
import {originalBats,originalBatBytes} from './scriptTemplates';
const props=defineProps<{kind:string;format?:string;disabled?:boolean}>();
const busy=ref(false);
const script=computed(()=>originalBats(props.kind,props.format)[0]);
const warning='Самостоятельный BAT. Выберите режим и параметры при запуске. BAT использует Windows PowerShell и внешние утилиты; некоторые дополнительные возможности DUB Workbench недоступны.';
async function download(){
 const current=script.value;
 if(!current||busy.value||props.disabled)return;
 busy.value=true;
 try{
  const path=await saveRemembered(dialogKey('script.'+props.kind),{defaultPath:current.filename,filters:[{name:'Windows Batch',extensions:['bat']}]});
  if(path){await invoke('save_original_bat',{path,bytes:await originalBatBytes(current)});notify('BAT сохранён');}
 }catch(e){notify(String(e),'error');}finally{busy.value=false;}
}
</script>
<template>
 <div class="script-action" :data-tooltip="tr(script?warning:'BAT для этой операции пока не добавлен.')">
  <button class="secondary" :disabled="disabled||busy||!script" @click="download"><RefreshCw v-if="busy" class="spinning" :size="16"/><Download v-else :size="16"/> {{tr('Скачать BAT')}}</button>
 </div>
</template>
