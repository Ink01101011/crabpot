#!/usr/bin/env node
'use strict';
const { spawnSync } = require('node:child_process');
const path = require('node:path');
const { optionalDependencies } = require('./package.json');
const suffix = process.platform + '-' + process.arch;
const name = Object.keys(optionalDependencies || {}).find(n => n.endsWith('/cli-' + suffix));
if (!name) { console.error('crabpot: unsupported platform ' + suffix); process.exit(1); }
if (process.platform === 'linux' && !process.report.getReport().header.glibcVersionRuntime) {
  console.error('crabpot: Linux musl is not supported by this package'); process.exit(1);
}
let binary;
try { binary = path.join(path.dirname(require.resolve(name + '/package.json')), 'bin', process.platform === 'win32' ? 'crabpot.exe' : 'crabpot'); }
catch { console.error('crabpot: missing platform package ' + name); process.exit(1); }
const result = spawnSync(binary, process.argv.slice(2), {stdio:'inherit'});
if (result.error) { console.error(result.error.message); process.exit(1); }
if (result.signal) { process.kill(process.pid, result.signal); }
else process.exit(result.status ?? 1);
