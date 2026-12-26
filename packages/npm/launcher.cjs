#!/usr/bin/env node
'use strict';
// Starts the compiler of this machine's platform package. No shell, no download, nothing written.
const { spawn } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { version, optionalDependencies } = require('./package.json');

const BUILD_IT = 'build the compiler with Rust instead:\n'
  + '  cargo install --locked --git https://github.com/Ink01101011/crabpot --tag v' + version + ' crabpot';

// Exit 2 is the compiler's own status for "could not work" (docs/compiler/cli.md); 1 would read as "the source was refused".
function refuse(message) {
  console.error('crabpot: ' + message);
  process.exit(2);
}

function glibcOfThisMachine() {
  process.report.excludeNetwork = true;
  return process.report.getReport().header.glibcVersionRuntime;
}

const older = (a, b) => {
  const [x, y] = [a, b].map(v => v.split('.').map(Number));
  return x[0] !== y[0] ? x[0] < y[0] : x[1] < y[1];
};

const suffix = process.platform + '-' + process.arch;
const names = Object.keys(optionalDependencies || {});
const name = names.find(n => n.endsWith('/cli-' + suffix));
if (!name) {
  const ready = names.map(n => n.slice(n.indexOf('/cli-') + 5)).join(', ');
  refuse('there is no ready-made compiler for ' + (process.platform === 'win32' ? 'Windows' : suffix)
    + ' (there is one for ' + ready + '); ' + BUILD_IT);
}
const glibc = process.platform === 'linux' ? glibcOfThisMachine() : undefined;
if (process.platform === 'linux' && !glibc) refuse('Linux with musl (Alpine) is not supported by this package, only glibc; ' + BUILD_IT);

// The platform package of this installation: inside the launcher's own package, beside it, or higher up in the same
// node_modules tree (`node_modules/a/node_modules/crabpot`). Node's own search would go on to the parent folders of the
// project, NODE_PATH and the home folder, which may be somebody else's. Yarn's Plug'n'Play has no such folders: there
// the project's own map answers.
function findManifest() {
  if (process.versions.pnp) {
    try { return require.resolve(name + '/package.json'); } catch { return undefined; }
  }
  const folders = [path.join(__dirname, 'node_modules')];
  let folder = path.dirname(__dirname);
  while (path.basename(folder) === 'node_modules') {
    folders.push(folder);
    const above = path.dirname(path.dirname(folder));
    folder = path.basename(above).startsWith('@') ? path.dirname(above) : above;
  }
  return folders.map(f => path.join(f, name, 'package.json')).find(f => fs.existsSync(f));
}
const manifest = findManifest();
if (!manifest) {
  refuse('the package ' + name + ' is not installed, and it holds the compiler for this machine. Optional dependencies were '
    + 'left out (--omit=optional, --no-optional), or the lock file or node_modules came from another system. Install again '
    + 'with optional dependencies; if that does not help, delete node_modules and the lock file first, or add it by name '
    + 'to the project that has crabpot:\n'
    + '  npm install ' + name + '@' + version);
}
const platform = require(manifest);
if (platform.version !== version) refuse(name + ' is version ' + platform.version + ' but crabpot is ' + version + '; install both at the same version');
const needs = platform.crabpot && platform.crabpot.glibc;
if (glibc && needs && older(glibc, needs)) refuse('the compiler needs glibc ' + needs + ' or newer and this system has ' + glibc + '; ' + BUILD_IT);

const binary = path.join(path.dirname(manifest), 'bin', 'crabpot');
const child = spawn(binary, process.argv.slice(2), { stdio: 'inherit' });

// A signal sent to this process alone goes on to the compiler. A Ctrl-C in a terminal reaches both by itself, so SIGINT and
// SIGQUIT are passed on only when the compiler is still there a moment later.
const handlers = {
  SIGTERM: () => child.kill('SIGTERM'),
  SIGHUP: () => child.kill('SIGHUP'),
  SIGINT: () => { setTimeout(() => child.kill('SIGINT'), 100); },
  SIGQUIT: () => { setTimeout(() => child.kill('SIGQUIT'), 100); },
};
for (const [signal, handler] of Object.entries(handlers)) process.on(signal, handler);

child.on('error', error => refuse('cannot start ' + binary + ': ' + error.message));
child.on('exit', (status, signal) => {
  if (!signal) process.exit(status);
  // End the way the compiler ended, so that a shell or a build tool sees the signal and not a status.
  for (const [each, handler] of Object.entries(handlers)) process.removeListener(each, handler);
  process.kill(process.pid, signal);
  setTimeout(() => process.exit(128 + os.constants.signals[signal]), 500);
});
