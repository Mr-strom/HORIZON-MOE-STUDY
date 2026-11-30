import test from 'node:test';
import assert from 'node:assert/strict';
import { restoredBackend } from '../src/backendSelection.ts';
test('backend selection restores only the registered approved CPU model', () => {
  const cpu = 'qwen25-coder-1.5b-cpu';
  assert.equal(restoredBackend(cpu, ['mock', cpu]), cpu);
  for (const saved of [null, 'mock', 'untrusted', cpu]) {
    assert.equal(restoredBackend(saved, ['mock']), 'mock');
  }
});
