import {episodeIdentity,fileName} from './syncMatching';
import type {Report} from './audioSyncTypes';
export type SubtitleDelay={target:string;reference:string;delay:number|null;quality:'confirmed'|'preliminary'|'unavailable'};
export type SubtitleTransfer={mode:'simple'|'batch';items:SubtitleDelay[]};
export function subtitleDelay(target:string,reference:string,report:Report|null):SubtitleDelay {
 const confirmed=report?.status==='constant'&&report.delay_ms!==null;
 const preliminary=report?.status==='uncertain'&&report.provisional_delay_ms!=null;
 return {target,reference,delay:confirmed?report!.delay_ms:preliminary?report!.provisional_delay_ms!:null,quality:confirmed?'confirmed':preliminary?'preliminary':'unavailable'};
}
export function matchSubtitle(path:string,items:SubtitleDelay[]):SubtitleDelay|undefined{
 const stem=(p:string)=>fileName(p).replace(/\.[^.]+$/,'').normalize('NFKC').toLowerCase();
 const exact=items.filter(i=>stem(i.target)===stem(path));
 if(exact.length===1)return exact[0];
 if(exact.length>1)return undefined;
 const own=episodeIdentity(path);if(!own)return undefined;
 const candidates=items.filter(i=>{
   const other=episodeIdentity(i.target)||episodeIdentity(i.reference);
   return other&&own.episode===other.episode&&(own.season===null||other.season===null||own.season===other.season);
 });
 return candidates.length===1?candidates[0]:undefined;
}
