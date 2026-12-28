// Episode numbers refer to the current one-based video list, not filenames.
export type EpisodeRange = {ok:true;indices:number[]} | {ok:false;error:string};
export function parseEpisodeRange(text:string,count:number):EpisodeRange {
 if(!count)return {ok:false,error:'Сначала добавьте видео.'};
 if(!text.trim())return {ok:false,error:'Укажите номера серий, например 1-5, 7, 9.'};
 const indices=new Set<number>();
 for(const token of text.split(',')){
  const match=token.trim().match(/^(\d+)\s*(?:[-–]\s*(\d+))?$/);
  if(!match)return {ok:false,error:'Используйте номера и диапазоны через запятую: 1-5, 7, 9.'};
  const start=Number(match[1]),end=Number(match[2]??match[1]);
  if(!Number.isSafeInteger(start)||!Number.isSafeInteger(end)||start<1||end<start||end>count)return {ok:false,error:'Номера должны быть от 1 до '+count+'; начало диапазона не больше конца.'};
  for(let i=start;i<=end;i++)indices.add(i-1);
 }
 return {ok:true,indices:[...indices].sort((a,b)=>a-b)};
}

// Build the exact existing Rust request shape without persisting stale episode mappings.
export function attachmentAssignment(files:readonly string[], scope:string, range:string, count:number) {
 const attachments:string[]=[], per_video_attachments=Array.from({length:count},()=>[] as string[]);
 if(!files.length)return {attachments,per_video_attachments};
 const unique=[...new Set(files)];
 if(scope==='all')attachments.push(...unique);
 else {
  const parsed=parseEpisodeRange(range,count);
  if(!parsed.ok)throw new Error(parsed.error);
  for(const i of parsed.indices)per_video_attachments[i]=[...unique];
 }
 return {attachments,per_video_attachments};
}
