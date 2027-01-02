import assert from 'node:assert/strict';
import fs from 'node:fs';
import ts from 'typescript';
const directory=new URL('../src/bat/',import.meta.url);
const assets=Object.fromEntries(fs.readdirSync(directory).filter(n=>n.endsWith('.bat')).map(n=>['./bat/'+n,'data:application/octet-stream;base64,'+fs.readFileSync(new URL(n,directory)).toString('base64')]));
let source=fs.readFileSync(new URL('../src/scriptTemplates.ts',import.meta.url),'utf8').replace(/^const assets=.*$/m,'const assets=Object.fromEntries(Object.entries('+JSON.stringify(assets)+').map(([k,v])=>[k,()=>Promise.resolve(v)]));');
const compiled=ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText;
const {originalBats,originalBatBytes}=await import('data:text/javascript;base64,'+Buffer.from(compiled).toString('base64'));
const filenames=new Set();
for(const kind of ['manual_delay','edit','folders','collect','fps','tags','clear_tags','attachments','crc','rename','flags','tracks','import','encode','remove_audio']){
 const [script]=originalBats(kind);assert.ok(script,kind); filenames.add(script.filename);
 assert.equal(originalBats(kind).length,1);assert.deepEqual(Buffer.from(await originalBatBytes(script)),fs.readFileSync(new URL(script.filename,directory)));
}
for(const mode of ['lossless','native','packet','recode','qaac','ac3']){
 const [script]=originalBats('delay_'+mode);filenames.add(script.filename);
 const original=fs.readFileSync(new URL(script.filename,directory),'utf8');
 const exported=Buffer.from(await originalBatBytes(script)).toString('utf8');
 assert.equal(exported,original.replace("$defaultMode = 'lossless'","$defaultMode = '"+mode+"'"));
}
for(const mode of ['mkv','mka','mp4','aac','ac3','qaac']){
 const [script]=originalBats('convert',mode); filenames.add(script.filename);
 const original=fs.readFileSync(new URL(script.filename,directory),'utf8');
 const exported=Buffer.from(await originalBatBytes(script)).toString('utf8');
 assert.equal(exported,original.replace(/\$defaultMode = '[a-z]+'/,"$defaultMode = '"+mode+"'"));
}
assert.equal(filenames.size,18);assert.equal(filenames.size,Object.keys(assets).length);
assert.deepEqual(originalBats('unsupported'),[]);
console.log('PASS: 18 unique BATs, all supported export modes, exact bytes and correct default mode');
