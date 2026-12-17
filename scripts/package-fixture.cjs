// Local-only package generation; no registry writes.
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const { execFileSync } = require('node:child_process');
const os = require('node:os');
const binary = process.argv[2];
if (!binary) throw Error('Usage: node scripts/package-fixture.cjs <fixture binary>');
const root = fs.mkdtempSync(path.join(os.tmpdir(),'crabpot-fixture-'));
try {
const suffix = process.platform + '-' + process.arch;
const name = '@crabpot-fixture/cli-' + suffix;
const version = '0.0.0';
const platform = path.join(root,'platform'), launcher = path.join(root,'launcher');
fs.mkdirSync(path.join(platform,'bin'),{recursive:true});
fs.mkdirSync(launcher);
const exe = path.join(platform,'bin',process.platform === 'win32' ? 'crabpot.exe' : 'crabpot');
fs.copyFileSync(binary,exe); fs.chmodSync(exe,0o755);
const json = (dir,obj) => fs.writeFileSync(path.join(dir,'package.json'),JSON.stringify(obj,null,2));
json(platform,{name,version,private:true,os:[process.platform],cpu:[process.arch],files:['bin']});
fs.copyFileSync(path.join(__dirname,'../packages/npm/launcher.cjs'),path.join(launcher,'launcher.cjs'));
json(launcher,{name:'crabpot-fixture',version,private:true,bin:{'crabpot-fixture':'launcher.cjs'},optionalDependencies:{[name]:version}});
const npm = process.platform === 'win32' ? 'npm.cmd' : 'npm';
const run = (args,cwd) => execFileSync(npm,args,{cwd,stdio:'inherit',shell:process.platform==='win32'});
run(['pack','--ignore-scripts','--offline'],platform); run(['pack','--ignore-scripts','--offline'],launcher);
const consumer = path.join(root,'consumer'); fs.mkdirSync(consumer);
json(consumer,{name:'fixture-consumer',version,private:true});
const tar = dir => path.join(dir,fs.readdirSync(dir).find(n=>n.endsWith('.tgz')));
run(['install','--offline','--ignore-scripts','--no-audit','--no-fund',tar(platform),tar(launcher)],consumer);
const output = execFileSync(process.execPath,[path.join(consumer,'node_modules/crabpot-fixture/launcher.cjs'),'--version'],{encoding:'utf8'});
if(output.trim() !== 'fixture-only 0.0.0') throw Error('Unexpected fixture output: '+output);
const shim = path.join(consumer,'node_modules','.bin',process.platform==='win32'?'crabpot-fixture.cmd':'crabpot-fixture');
const cli = execFileSync(shim,['--version'],{encoding:'utf8',shell:process.platform==='win32'});
if(cli.trim() !== 'fixture-only 0.0.0') throw Error('Installed CLI failed');
console.log('Fixture smoke test passed');
} finally { fs.rmSync(root,{recursive:true,force:true}); }

