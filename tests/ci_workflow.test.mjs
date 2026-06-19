import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

test('github actions ci runs the local verification commands', () => {
  // PR上でもローカルと同じ検証が走るように、CIの実行内容を明示的に固定する。
  const workflow = readFileSync('.github/workflows/ci.yml', 'utf8');

  assert.match(workflow, /cargo fmt --check/);
  assert.match(workflow, /cargo clippy --all-targets -- -D warnings/);
  assert.match(workflow, /npm test -- --env=localdev/);
  assert.match(workflow, /cargo build --release/);
  assert.match(workflow, /npm pack --dry-run/);
});

test('github actions rustup installs rustfmt and clippy as separate components', () => {
  // rustupはコンポーネントごとに --component を指定しないとCI上で失敗する。
  const workflow = readFileSync('.github/workflows/ci.yml', 'utf8');

  assert.match(workflow, /--component rustfmt --component clippy/);
  assert.doesNotMatch(workflow, /--component rustfmt clippy/);
});
