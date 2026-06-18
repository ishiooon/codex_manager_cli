import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

test('localdev test script uses cargo from environment path', () => {
  // CIと各開発端末で同じスクリプトを使えるように、特定ユーザーの絶対パスへ依存しない。
  const script = readFileSync('scripts/test-localdev.sh', 'utf8');

  assert.doesNotMatch(script, /\/Users\//);
  assert.match(script, /\$\{CARGO:-cargo\} test/);
});
