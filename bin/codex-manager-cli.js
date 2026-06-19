#!/usr/bin/env node
import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

export function selectCommand({
  packageRoot = process.cwd(),
  args,
  exists = existsSync,
  platform = process.platform,
  arch = process.arch,
}) {
  const packagedBinary = path.join(packageRoot, 'bin', platformBinaryName(platform, arch));
  const releaseBinary = path.join(packageRoot, 'target', 'release', binaryName());

  if (exists(packagedBinary)) {
    return { command: packagedBinary, args };
  }

  if (exists(releaseBinary)) {
    return { command: releaseBinary, args };
  }

  // 開発中はビルド済みバイナリが無くても、Rust本体へ同じ引数を渡して起動する。
  return { command: 'cargo', args: ['run', '--quiet', '--', ...args], cwd: packageRoot };
}

function main() {
  const selected = selectCommand({
    packageRoot: packageRootFromModule(),
    args: process.argv.slice(2),
  });
  const result = spawnSync(selected.command, selected.args, {
    cwd: selected.cwd ?? process.cwd(),
    stdio: 'inherit',
  });

  if (result.error) {
    console.error(result.error.message);
    process.exit(1);
  }

  process.exit(result.status ?? 1);
}

function binaryName() {
  return process.platform === 'win32' ? 'codex-manager-cli.exe' : 'codex-manager-cli';
}

function platformBinaryName(platform, arch) {
  const suffix = platform === 'win32' ? '.exe' : '';
  return `codex-manager-cli-${platform}-${arch}${suffix}`;
}

function packageRootFromModule() {
  return path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
}

function isDirectExecution() {
  return import.meta.url === pathToFileURL(fileURLToPath(import.meta.url)).href
    && process.argv[1] === fileURLToPath(import.meta.url);
}

if (isDirectExecution()) {
  main();
}
