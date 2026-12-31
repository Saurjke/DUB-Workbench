import {Clock, Timer, FolderPlus, Scissors, FolderInput, Gauge, FileText, Pencil, Tags, Paperclip, Hash, ListOrdered, Flag, FileAudio, VolumeX, ArrowLeftRight, Film} from 'lucide-vue-next';
import type {Component} from 'vue';

export const delayTabs:[string,string][]=[['delay','Пакетная задержка'],['manual_delay','Задержка вручную'],['folders','Создать папки из списка']];
export const operationIcons:Record<string,Component>={
 delay:Clock,manual_delay:Timer,folders:FolderPlus,edit:Scissors,collect:FolderInput,fps:Gauge,
 tags:FileText,rename:Pencil,clear_tags:Tags,attachments:Paperclip,crc:Hash,
 tracks:ListOrdered,flags:Flag,import:FileAudio,remove_audio:VolumeX,convert:ArrowLeftRight,encode:Film
};
