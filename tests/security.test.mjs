import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
const read = path => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');
test('production CSP restricts external connections and executable content', () => {
  const config = JSON.parse(read('src-tauri/tauri.conf.json'));
  const csp = config.app.security.csp;
  assert.match(csp,/connect-src ipc: http:\/\/ipc.localhost;/);
  assert.match(csp,/object-src 'none'/);
  assert.doesNotMatch(csp,/unsafe-eval|https:/);
});
test('renderer has no raw HTML, network fetch, or process execution path', () => {
  for (const file of readdirSync(new URL('../src',import.meta.url)).filter(f => /\.(ts|tsx)$/.test(f))) {
    assert.doesNotMatch(read(`src/${file}`), /dangerouslySetInnerHTML|\beval\(|\bfetch\(|\bXMLHttpRequest\b|node:child_process/);
  }
});
test('mock disclosure and unavailable telemetry are present in UI source', () => {
  const source = read('src/App.tsx');
  assert.match(source,/DEMO \/ MOCK BACKEND/); assert.match(source,/no language model is running/);
  assert.match(source,/not an enforced cap/); assert.match(source,/Unavailable/);
});
