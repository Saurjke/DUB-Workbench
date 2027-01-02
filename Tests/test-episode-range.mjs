import assert from 'node:assert/strict';
import {parseEpisodeRange, attachmentAssignment} from '../src/episodeRange.ts';
for (const [range,count,expected] of [
  ['1-5', 7, [0,1,2,3,4]],
  ['1,2,3,4', 5, [0,1,2,3]],
  [' 2 – 4, 1, 3, 7 ', 7, [0,1,2,3,6]],
  ['3,3,2-3', 3, [1,2]],
  ['1', 1, [0]],
]) assert.deepEqual(parseEpisodeRange(range,count),{ok:true,indices:expected});
for (const [range,count] of [
  ['',5], ['0',5], ['6',5], ['3-1',5], ['1-',5], ['1,,2',5],
  ['1.5',5], ['-1',5], ['1e2',5], ['99999999999999999999',5],
  ['1-99999999999999',5], ['1',0], ['abc',5],
]) assert.equal(parseEpisodeRange(range,count).ok,false,range);
const files=['font-a.ttf','font-b.otf','font-a.ttf'];
assert.deepEqual(attachmentAssignment(files,'all','',3),{attachments:['font-a.ttf','font-b.otf'],per_video_attachments:[[],[],[]]});
assert.deepEqual(attachmentAssignment(files,'selected','1,3',3),{attachments:[],per_video_attachments:[['font-a.ttf','font-b.otf'],[],['font-a.ttf','font-b.otf']]});
assert.deepEqual(attachmentAssignment([],'selected','invalid',3),{attachments:[],per_video_attachments:[[],[],[]]});
assert.throws(()=>attachmentAssignment(files,'selected','4',3));
const result=attachmentAssignment(files,'selected','1-3',3);
result.per_video_attachments[0].pop();
assert.equal(result.per_video_attachments[1].length,2);
console.log('PASS: 23 cases for episode ranges and attachment assignment');
