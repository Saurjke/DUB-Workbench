/** Metadata mappings affect execution, not file discovery. */
export type MetadataInputState = 'missing' | 'invalid' | 'valid';
export function metadataInputState(kind:string,text:string,defaults:string):MetadataInputState {
  if(kind!=='rename'&&kind!=='flags')return 'valid';
  const lines=(kind==='rename'?text:defaults).split(/\r?\n/).filter(line=>line.trim());
  if(!lines.length)return 'missing';
  const seen=new Set<number>();
  for(const line of lines){
    const equals=line.indexOf('=');
    if(equals<0)return 'invalid';
    const raw=line.slice(0,equals).trim(),value=line.slice(equals+1).trim();
    if(!/^\+?\d+$/.test(raw)||!value)return 'invalid';
    const id=Number(raw);
    if(!Number.isInteger(id)||id>0xffffffff||seen.has(id))return 'invalid';
    if(kind==='flags'&&value!=='0'&&value!=='1')return 'invalid';
    seen.add(id);
  }
  return 'valid';
}
export function metadataPreviewRequest<T extends {kind:string;text:string;defaults:string}>(request:T):T{
  return request.kind==='rename'||request.kind==='flags'
    ? {...request,text:'',defaults:''}
    : request;
}


/** Keep the results of previous batches until the metadata queue is cleared. */
export function isMetadataQueue(kind:string):boolean {
  return kind==='rename'||kind==='flags';
}
export function prepareBatchJobs<T extends {status:string}>(jobs:Record<string,T>,selected:readonly string[],preserve:boolean):Record<string,T>{
  if(!preserve)return {};
  const next={...jobs};
  for(const id of selected)delete next[id];
  return next;
}
export function batchResult<T extends {status:string}>(jobs:Record<string,T>,selected:readonly string[]){
  return {completed:selected.filter(id=>jobs[id]?.status==='done').length,
          failed:selected.some(id=>jobs[id]?.status==='failed')};
}
