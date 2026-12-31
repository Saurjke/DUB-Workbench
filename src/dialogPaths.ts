// Keep each dialog purpose independent, including its first use and after restart.
import {invoke} from '@tauri-apps/api/core';
import {open,save,type OpenDialogOptions,type SaveDialogOptions} from '@tauri-apps/plugin-dialog';

const session=new Map<string,string>();
export const dialogKey=(scope:string)=>'dub.dialog.folder.'+scope;
export function readDialogFolder(key:string):string {
 return session.get(key)??(()=>{try{return localStorage.getItem(key)??'';}catch{return '';}})();
}
export function rememberDialogFolder(key:string,path:string,isDirectory=false):string {
 const end=Math.max(path.lastIndexOf('/'),path.lastIndexOf('\\'));
 const folder=isDirectory?path:end>=0?path.slice(0,end+1):'';
 if(!folder)return readDialogFolder(key);
 session.set(key,folder);
 try{localStorage.setItem(key,folder);}catch{/* session memory remains available */}
 return folder;
}
async function startDirectory(key:string,suggested=''):Promise<string>{
 // The native side verifies existence; never let Windows use a different
 // dialog's global history when the remembered directory is empty or stale.
 return invoke<string>('dialog_start_directory',{candidates:[suggested,readDialogFolder(key)].filter(Boolean)});
}
export async function openRemembered(key:string,options:OpenDialogOptions,suggested=''){
 const result=await open({...options,defaultPath:await startDirectory(key,suggested)});
 const first=Array.isArray(result)?result[0]:result;
 if(first)rememberDialogFolder(key,first,!!options.directory);
 return result;
}
export async function saveRemembered(key:string,options:SaveDialogOptions){
 const dir=await startDirectory(key),name=options.defaultPath??'';
 const sep=dir.includes('\\')?'\\':'/';
 const result=await save({...options,defaultPath:dir+(dir.endsWith('/')||dir.endsWith('\\')?'':sep)+name});
 if(result)rememberDialogFolder(key,result);
 return result;
}
