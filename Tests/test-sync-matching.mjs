import assert from 'node:assert/strict';
import fs from 'node:fs';
import ts from 'typescript';
const source=fs.readFileSync(new URL('../src/syncMatching.ts',import.meta.url),'utf8');
const code=ts.transpileModule(source,{compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022}}).outputText;
const {proposeMatches,episodeIdentity}=await import('data:text/javascript;base64,'+Buffer.from(code).toString('base64'));
assert.deepEqual(episodeIdentity('D:/[Reference] Demo Series - 25 [BD 1080p].flac'),{episode:25,season:null});
assert.deepEqual(episodeIdentity('D:/Example.S02E04.1080p.mkv'),{episode:4,season:2});
assert.deepEqual(episodeIdentity('D:/Show.2x04.mkv'),{episode:4,season:2});
assert.deepEqual(proposeMatches(['a/Show S01E01.wav','a/Show S01E02.wav','a/Show S01E05.wav'],['b/Show S01E05.flac','b/Show S01E01.flac']),{'a/Show S01E01.wav':'b/Show S01E01.flac','a/Show S01E05.wav':'b/Show S01E05.flac'});
assert.deepEqual(proposeMatches(['a/Show S01E02.wav'],['b/Show S02E02.flac']),{});
assert.deepEqual(proposeMatches(['a/Show 02.wav'],['b/Show S01E02.flac','b/Show S02E02.flac']),{});
assert.deepEqual(proposeMatches(['a/Show 02.wav','a/Other 02.wav'],['b/Show 02.flac']),{});
assert.deepEqual(proposeMatches(['a/Show 02.wav'],['b/Show 05.flac']),{});
console.log('PASS: episode matching, missing series, season conflicts, ambiguous duplicate numbers');

// Both Subtitle Sync and Chapter Sync use the same episode-delay assignment.
const matcherSource=fs.readFileSync(new URL('../src/subtitleMatching.ts',import.meta.url),'utf8');
const matchingModule='data:text/javascript;base64,'+Buffer.from(code).toString('base64');
const matcherCode=ts.transpileModule(matcherSource,{compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022}}).outputText.replace("'./syncMatching'",JSON.stringify(matchingModule));
const {subtitleDelay,matchSubtitle}=await import('data:text/javascript;base64,'+Buffer.from(matcherCode).toString('base64'));
const delays=[
 subtitleDelay('E:/audio/Demo Series 01.mka','D:/original/Demo Series 01.flac',{status:'constant',delay_ms:-990}),
 subtitleDelay('E:/audio/Demo Series 02.mka','D:/original/Demo Series 02.flac',{status:'uncertain',provisional_delay_ms:-569}),
 subtitleDelay('E:/audio/Demo Series 03.mka','D:/original/Demo Series 03.flac',{status:'drift',delay_ms:50}),
];
assert.equal(matchSubtitle('F:/chapters/Demo Series S01E01 [Release]_chapters.xml',delays)?.delay,-990);
assert.equal(matchSubtitle('F:/chapters/Demo Series S01E02 [Release]_chapters.xml',delays)?.quality,'preliminary');
assert.equal(matchSubtitle('F:/chapters/Demo Series S01E03 [Release]_chapters.xml',delays)?.delay,null);
assert.equal(matchSubtitle('F:/chapters/Demo Series S01E04 [Release]_chapters.xml',delays),undefined);
assert.equal(matchSubtitle('F:/chapters/Demo Series S01E01 [Release]_chapters.xml',[...delays,delays[0]]),undefined);
console.log('PASS: chapter episode assignment, signed delays, preliminary and unavailable results');
