import {toolNames,type ToolName} from './setupState';
export const toolLabel:Record<ToolName,string>={eac3to:'eac3to',ffmpeg:'FFmpeg',qaac:'QAAC',mkvmerge:'mkvmerge',mkvpropedit:'mkvpropedit'};
export type ToolStatus='found'|'missing'|'unchecked';
type Statuses=readonly string[];
export const missingTools=(required:readonly ToolName[],statuses:Statuses)=>required.filter(name=>statuses[toolNames.indexOf(name)]!=='found');
export const toolList=(tools:readonly ToolName[])=>tools.map(name=>toolLabel[name]).join(', ');
export const distinctTools=(tools:readonly ToolName[])=>[...new Set(tools)];
export function engineTools(engine:string):ToolName[]{
 switch(engine){
  case 'eac3to':return ['eac3to'];
  case 'ffmpeg':case 'rawaac':case 'rawmp3':return ['ffmpeg'];
  case 'qaac':return ['ffmpeg','qaac'];
  default:return [];
 }
}
/** Mirrors model::engine_for for manual delay; a zero offset is always a copy. */
export function manualDelayTools(path:string,delay:number|null):ToolName[]{
 if(delay===0)return [];
 const ext=path.split('.').pop()?.toLowerCase();
 if(['wav','w64','flac','ac3','eac3','dts'].includes(ext??''))return ['eac3to'];
 if(ext==='m4a')return ['ffmpeg','qaac'];
 if(['mp3','ogg','opus','aac','mka'].includes(ext??''))return ['ffmpeg'];
 return [];
}
export function operationTools(kind:string,format:string):ToolName[]{
 switch(kind){
  case 'edit':case 'fps':return ['eac3to'];
  case 'rename':case 'flags':return ['mkvmerge','mkvpropedit'];
  case 'tags':return ['mkvpropedit'];
  case 'tracks':case 'import':case 'clear_tags':case 'attachments':return ['mkvmerge'];
  case 'encode':case 'remove_audio':case 'crc':return ['ffmpeg'];
  case 'convert':return format==='qaac'?['ffmpeg','qaac']:['mkv','mka'].includes(format)?['mkvmerge']:['ffmpeg'];
  default:return [];
 }
}
export function batchModeTools(mode:string):ToolName[]{
 switch(mode){
  case 'native':return ['eac3to'];
  case 'packet':case 'ac3':return ['ffmpeg'];
  case 'qaac':case 'recode':return ['ffmpeg','qaac'];
  default:return ['eac3to','ffmpeg'];
 }
}
// Each family contains alternatives, not simultaneous requirements.
const families:Record<string,ToolName[][]>={
 delay:[[],['eac3to'],['ffmpeg'],['ffmpeg','qaac']],
 delayExtra:[[],['eac3to']],
 fps:[['eac3to']],metadata:[['mkvpropedit'],['mkvmerge'],['ffmpeg']],
 rename:[['mkvmerge','mkvpropedit']],tracks:[['mkvmerge'],['mkvpropedit'],['ffmpeg']],
 convert:[['mkvmerge'],['ffmpeg'],['ffmpeg','qaac']],encode:[['ffmpeg']],
 sync:[['ffmpeg']],mux:[['mkvmerge']],subtitle:[[]],chapter:[[]]
};
export function pageAvailability(page:string,statuses:Statuses){
 const variants=families[page]??[[]];
 const missing=distinctTools(variants.flatMap(v=>missingTools(v,statuses)));
 return {missing,blocked:variants.every(v=>missingTools(v,statuses).length>0)};
}
