import assert from 'node:assert/strict';
import path from 'node:path';
import test from 'node:test';
import { selectCommand } from '../bin/codex-manager-cli.js';

test('release binary is used when it exists', () => {
  // 公開後はGitHub Releaseから取得したバイナリを優先して起動する。
  const selected = selectCommand({
    packageRoot: '/repo',
    args: ['--once'],
    exists: (candidate) => candidate === path.join('/repo', 'target/release/codex-manager-cli'),
  });

  assert.equal(selected.command, path.join('/repo', 'target/release/codex-manager-cli'));
  assert.deepEqual(selected.args, ['--once']);
});

test('platform binary is preferred for packaged npx distribution', () => {
  // npx配布時は、OSとCPUに合う同梱バイナリを最優先で探す。
  const selected = selectCommand({
    packageRoot: '/repo',
    args: ['--once'],
    platform: 'darwin',
    arch: 'arm64',
    exists: (candidate) => candidate === path.join('/repo', 'bin', 'codex-manager-cli-darwin-arm64'),
  });

  assert.equal(selected.command, path.join('/repo', 'bin', 'codex-manager-cli-darwin-arm64'));
  assert.deepEqual(selected.args, ['--once']);
});

test('cargo run is used as local development fallback', () => {
  // 開発中はビルド済みバイナリがなくても、同じ引数をCargoへ透過する。
  const selected = selectCommand({
    packageRoot: '/repo',
    args: ['--once', '--env=localdev'],
    exists: () => false,
  });

  assert.equal(selected.command, 'cargo');
  assert.deepEqual(selected.args, ['run', '--quiet', '--', '--once', '--env=localdev']);
});

test('binary lookup uses package root instead of caller directory', () => {
  // npx利用時の作業ディレクトリは利用者のプロジェクトなので、パッケージ側を基準に探す。
  const selected = selectCommand({
    cwd: '/workspace/other-project',
    packageRoot: '/installed/codex-manager-cli',
    args: ['--once'],
    exists: (candidate) =>
      candidate === path.join('/installed/codex-manager-cli', 'target/release/codex-manager-cli'),
  });

  assert.equal(
    selected.command,
    path.join('/installed/codex-manager-cli', 'target/release/codex-manager-cli'),
  );
});
