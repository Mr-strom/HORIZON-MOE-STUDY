import test from 'node:test';
import assert from 'node:assert/strict';
import {completionLabel} from '../src/completionLabel.ts';
test('length, ambiguous stop, legacy unknown, errors and cancellation remain distinct',()=>{
  const m={status:'complete',completion:{finish_reason:'length',output_limit:128,output_tokens:128}};
  assert.match(completionLabel(m),/Incomplete.*128/);
  assert.match(completionLabel({...m,completion:{...m.completion,finish_reason:'stop'}}),/end-of-generation or stop sequence/);
  assert.match(completionLabel({status:'complete'}),/unavailable/);
  assert.match(completionLabel({...m,status:'cancelled'}),/^Stopped/);
  assert.match(completionLabel({...m,status:'error'}),/^Response failed/);
});
