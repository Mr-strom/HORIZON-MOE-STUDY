import test from 'node:test';
import assert from 'node:assert/strict';
import {restoredSession} from '../src/sessionSelection.ts';
test('restart restores a valid selected chat and safely handles deletion/missing storage',()=>{
 assert.equal(restoredSession('older',['newer','older']),'older');
 assert.equal(restoredSession('deleted',['newer','older']),'newer');
 assert.equal(restoredSession(null,['newer']),'newer');
 assert.equal(restoredSession('anything',[]),null);
});
