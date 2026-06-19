import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const packageJson = JSON.parse(readFileSync('package.json', 'utf8'));

test('package metadata supports github and npx distribution', () => {
  // npm利用者がリポジトリと実行ファイルをたどれる最低限の情報を公開する。
  assert.equal(packageJson.bin['codex-manager-cli'], 'bin/codex-manager-cli.js');
  assert.match(packageJson.repository.url, /github\.com\/ishiooon\/codex_manager_cli/);
  assert.ok(packageJson.files.includes('bin'));
});

test('package scripts verify before packing', () => {
  // 公開前にRustビルドとローカル検証が走るよう、npmスクリプトを固定する。
  assert.match(packageJson.scripts.build, /cargo build --release/);
  assert.match(packageJson.scripts.prepack, /npm test -- --env=localdev/);
  assert.match(packageJson.scripts.prepack, /npm run build/);
});
