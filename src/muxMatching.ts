// Positional matches: deleting an actual entry shifts all later entries and
// their individual settings. Empty padding at the end never creates a job.
export function trimPadding<T>(files:(string|null)[],overrides?: (T|null)[]){
 while(files.length && !files[files.length-1])files.pop();
 if(overrides && overrides.length>files.length)overrides.length=files.length;
}
export function removeMatchAt<T>(files:(string|null)[],index:number,overrides?: (T|null)[]){
 files.splice(index,1);
 overrides?.splice(index,1);
 trimPadding(files,overrides);
}
