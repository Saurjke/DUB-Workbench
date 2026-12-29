export type SelectOption={value:string;label:string};
export const extensions:Record<string,SelectOption[]>=Object.fromEntries(Object.entries({
 video:'avi mkv mp4 m4v mov mpeg mpg ts m2ts ogg ogm h264 h265 hevc webm wmv',
 audio:'aac ac3 flac eac3 mka m4a mp3 dts dtsma dtshd thd truehd wav w64 ogg opus',
 subtitles:'ass srt ssa sup pgs mks vtt',
 chapters:'xml txt'
}).map(([key,list])=>[key,list.split(' ').map(value=>({value,label:value.toUpperCase()}))]));
export const languages:SelectOption[]=[
 ['und','Не определён'],['rus','Русский'],['eng','Английский'],['jpn','Японский'],['ukr','Украинский'],['deu','Немецкий'],['fra','Французский'],['spa','Испанский'],['ita','Итальянский'],['por','Португальский'],['zho','Китайский'],['kor','Корейский'],['pol','Польский'],['ces','Чешский'],['tur','Турецкий'],['ara','Арабский'],['hin','Хинди'],['bel','Белорусский'],['kaz','Казахский'],['fin','Финский'],['swe','Шведский'],['nld','Нидерландский'],['vie','Вьетнамский'],['tha','Тайский'],['mul','Несколько языков']
].map(([value,label])=>({value:value!,label:label!}));
export const fpsOptions=[{value:'',label:'Как в источнике'},...['24000/1001p','24p','25p','30000/1001p','30p','48p','50i','50p','60000/1001i','60i','60000/1001p','60p','120p'].map(value=>({value,label:({'24000/1001p':'23.976p','30000/1001p':'29.970p','60000/1001i':'59.940i','60000/1001p':'59.940p'} as Record<string,string>)[value]??value}))];
export const compressions=[{value:'none',label:'Без сжатия'},{value:'default',label:'По умолчанию'},{value:'zlib',label:'Zlib'}];
export const kinds=[['video','Видео'],['audio','Аудио'],['subtitles','Субтитры'],['chapters','Главы'],['attachment','Вложения'],['destination','Результат']] as const;
export type Profile={name:string;dirs:Record<string,string>;formats:Record<string,string>;audioLanguages:string;subtitleLanguages:string;audioLanguage:string;subtitleLanguage:string;compression:string;noDate:boolean;toolMode:string;mkvmerge:string};
export type MuxPreferences={profiles:Profile[];defaultIndex:number;ask:boolean};
export function newProfile(name='Основной'):Profile{return {name,dirs:Object.fromEntries(kinds.map(([k])=>[k,''])),formats:{video:'',audio:'',subtitles:'',chapters:''},audioLanguages:'rus,eng,jpn,und',subtitleLanguages:'rus,eng,jpn,und',audioLanguage:'rus',subtitleLanguage:'rus',compression:'none',noDate:false,toolMode:'shared',mkvmerge:''};}
export function readPreferences():MuxPreferences {
 try{const saved=JSON.parse(localStorage.getItem('dub-mux-settings-v1')??'null');if(saved?.profiles?.length&&saved.profiles[saved.defaultIndex])return saved;
 const prior=JSON.parse(localStorage.getItem('dub-mux-defaults')??'null'),profile=newProfile();
 if(prior){Object.assign(profile.dirs,prior.source,{destination:prior.destination??''});Object.assign(profile.formats,prior.filters);}
 return {profiles:[profile],defaultIndex:0,ask:false};}catch{return {profiles:[newProfile()],defaultIndex:0,ask:false};}
}
export function favoriteOptions(csv:string){return [...languages].sort((a,b)=>Number(csv.split(',').includes(b.value))-Number(csv.split(',').includes(a.value)));}
