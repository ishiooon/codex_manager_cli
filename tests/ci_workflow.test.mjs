import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

test('github actions ci runs the local verification commands', () => {
  // PR上でもローカルと同じ検証が走るように、CIの実行内容を明示的に固定する。
  const workflow = readFileSync('.github/workflows/ci.yml', 'utf8');

  assert.match(workflow, /cargo fmt --check/);
  assert.match(workflow, /cargo clippy --all-targets -- -D warnings/);
  assert.match(workflow, /npm test -- --env=localdev/);
});
