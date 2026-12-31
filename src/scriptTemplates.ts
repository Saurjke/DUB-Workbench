// Standalone BAT exports; no original-script placeholders and no Rust execution changes.
const assets=import.meta.glob<string>('./bat/*.bat',{query:'?url&inline',import:'default'});
export type OriginalBat={filename:string;load:()=>Promise<string>;defaultMode?:string};
const operations:Record<string,string>={
 delay_lossless:'batch_delay.bat',delay_native:'batch_delay.bat',delay_packet:'batch_delay.bat',
 delay_recode:'batch_delay.bat',delay_qaac:'batch_delay.bat',delay_ac3:'batch_delay.bat',
 manual_delay:'manual_delay.bat',edit:'edit_audio.bat',folders:'folders.bat',collect:'collect_new.bat',
 fps:'change_fps.bat',tags:'add_metadata.bat',clear_tags:'clear_metadata.bat',attachments:'del_attachments.bat',
 crc:'remove_crc.bat',rename:'rename_tracks.bat',flags:'default_flags.bat',tracks:'order_tracks.bat',
 import:'import_audio.bat',encode:'encode_video.bat',remove_audio:'remove_audio.bat'
};
export function originalBats(kind:string,format?:string):OriginalBat[]{
 const filename=kind==='convert'?(['aac','ac3','qaac'].includes(format??'')?'convert_audio.bat':'remux_container.bat'):operations[kind];
 if(!filename)return [];
 const load=assets['./bat/'+filename];
 if(!load)throw new Error('Missing BAT: '+filename);
 const defaultMode=kind.startsWith('delay_')?kind.slice(6):kind==='convert'?(format==='copy_audio'?'m4a':format):undefined;
 return [{filename,load,defaultMode}];
}
export async function originalBatBytes(script:OriginalBat):Promise<number[]>{
 const dataUrl=await script.load();
 const prefix=dataUrl.indexOf(';base64,');
 if(prefix<0)throw new Error('Invalid BAT data');
 const bytes=Uint8Array.from(atob(dataUrl.slice(prefix+8)),c=>c.charCodeAt(0));
 // Same consolidated script, with the selected UI operation as its default prompt.
 const allowed=['lossless','native','packet','recode','qaac','ac3','aac','mkv','mka','mp4','m4a'];
 if(!script.defaultMode||!allowed.includes(script.defaultMode))return Array.from(bytes);
 const text=new TextDecoder('utf-8',{fatal:true}).decode(bytes);
 return Array.from(new TextEncoder().encode(text.replace(/^\$defaultMode = '[a-z]*'$/m,()=>"$defaultMode = '"+script.defaultMode+"'")));
}
