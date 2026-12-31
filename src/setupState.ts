import type {Appearance} from './themes';
import type {Locale} from './i18n';
import type {MotionMode} from './tabMotion';
export type Settings={tools:{eac3to:string;ffmpeg:string;qaac:string;mkvmerge:string;mkvpropedit:string};qaac_quality:number;keep_dialnorm:boolean;qaac_encoder_quality:number;mp3_quality:number;vorbis_quality:number;eac3to_normalize:boolean;eac3to_true_peak:number|null;eac3to_loudness:boolean;eac3to_allow_drc:boolean;eac3to_apply_dialnorm:boolean;ffmpeg_bitrate:number;ffmpeg_aac_quality:number};
export const toolNames=['eac3to','ffmpeg','qaac','mkvmerge','mkvpropedit'] as const;
export type ToolName=typeof toolNames[number];
export type SetupDraft={settings:Settings;appearance:Appearance;locale:Locale;motion:MotionMode;accent:string;expert:boolean};
export const setupKey='dub-setup-state';
/** Older versions already persisted at least an appearance/theme preference at startup. */
export function shouldOfferSetup(storage:Pick<Storage,'getItem'|'setItem'>):boolean{
 const state=storage.getItem(setupKey);
 if(state!==null)return state==='pending';
 const existing=['dub-appearance','dub-theme','dub-theme-dark','dub-theme-light','dub-language','dub-expert-mode','dub-tab-motion'].some(key=>storage.getItem(key)!==null);
 storage.setItem(setupKey,existing?'existing':'pending');
 return !existing;
}
export function cloneSetup(draft:SetupDraft):SetupDraft{
 return {...draft,settings:{...draft.settings,tools:{...draft.settings.tools}}};
}
export function checkMatches(paths:string[],current:Settings):boolean{
 return paths.length===toolNames.length&&toolNames.every((name,i)=>paths[i]===current.tools[name]);
}
