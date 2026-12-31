import {ref} from 'vue';
import messages from './i18n-en.json';
export type Locale='ru'|'en';
const dictionary:Record<string,string>=messages;
export const locale=ref<Locale>(localStorage.getItem('dub-language')==='en'?'en':'ru');
document.documentElement.lang=locale.value;
export function setLocale(value:string){if(value!=='en'&&value!=='ru')return;locale.value=value;document.documentElement.lang=value;localStorage.setItem('dub-language',value);}
// Only known UI strings and explicitly structured messages are translated.
// Do not translate arbitrary fragments of paths, filenames, or shell commands.
const prefixKeys=['Некорректная задержка:','Нет согласованной модели:','Разброс модели до','Версия','Выбрано:','Выбрано серий:','Выбрать','Выбрать файл сопоставления','Удалить файл','Удалить индивидуальное вложение','Убрать из очереди','Посмотреть результат —','Проверить','Открыть:','Не удалось открыть руководство:','Не удалось проверить пути:','Не удалось сохранить настройки:','Путь к','Номера должны быть от 1 до','Недопустимый параметр:','Постоянный сдвиг подтверждён на','Проверка завершена: все','Найдено','Группа дорожек: (','Выбранные параметры требуют eac3to 4.0'].sort((a,b)=>b.length-a.length);
export function t<T>(value:T):T{
 if(locale.value!=='en'||typeof value!=='string')return value;
 const key=value.trim();
 if(Object.hasOwn(dictionary,key))return value.replace(key,()=>dictionary[key]) as T;
 let translated=key;
 for(const prefix of prefixKeys){
  if(dictionary[prefix]&&key.startsWith(prefix+' ')){translated=dictionary[prefix]+key.slice(prefix.length);break;}
 }
 if(/^(?:Нет согласованной модели:|Выбрано серий:|Постоянный сдвиг подтверждён на)/.test(key)){
  translated=translated.replace(/(\d+) из (\d+)/g,'$1 of $2').replace(/ подтверждено$/u,' confirmed');
 }
 if(key.startsWith('Выбранные параметры требуют eac3to 4.0'))translated=key.replace('Выбранные параметры требуют eac3to 4.0','The selected options require eac3to 4.0').replace('или новее. Сейчас установлена версия','or newer. Installed version:').replace('Обновите утилиту или отключите новые параметры.','Update the tool or disable the new options.');
 if(/^(?:Проверка завершена: все|Найдено)/.test(key))translated=translated.replace(/(\d+) из (\d+)/g,'$1 of $2').replace('Не найдены:','Missing:').replace('исполняемых файлов найдены.','executables found.');
 if(/(?:\d|\s) мс(?: точность)?$/.test(key))translated=translated.replace(/ мс( точность)?$/,' ms$1').replace(' ms точность',' ms precision');
 if(/\d кбит\/с$/.test(key))translated=translated.replace(/ кбит\/с$/,' kbps');
 return value.replace(key,()=>translated) as T;
}
