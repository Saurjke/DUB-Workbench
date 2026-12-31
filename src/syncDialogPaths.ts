import {readDialogFolder,rememberDialogFolder} from './dialogPaths';
type Mode = 'simple' | 'batch';
export type SyncSide = 'reference' | 'target';
export const syncFolderKey = (mode: Mode, side: SyncSide) => `dub.sync.folder.${mode}.${side}`;
export function readSyncFolder(mode:Mode,side:SyncSide):string{return readDialogFolder(syncFolderKey(mode,side));}
export function rememberSyncFolder(mode:Mode,side:SyncSide,path:string):string{return rememberDialogFolder(syncFolderKey(mode,side),path);}
