'use strict';
// Stage production packages locally. Never publishes.
const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const [version, name, scope, input, output] = process.argv.slice(2);
if (!/^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/.test(version || '') || !/^[a-z0-9][a-z0-9-]*$/.test(name || '') || !/^@[a-z0-9][a-z0-9-]*$/.test(scope || '') || !input || !output) throw Error('Usage: package-release.cjs VERSION NAME @SCOPE INPUT_DIR NEW_OUTPUT_DIR');
const targets = [
 ['darwin-arm64','aarch64-apple-darwin'], ['darwin-x64','x86_64-apple-darwin'],
 ['linux-x64','x86_64-unknown-linux-gnu'], ['linux-arm64','aarch64-unknown-linux-gnu'],
 ['win32-x64','x86_64-pc-windows-msvc']
];
const entries = targets.map(([suffix,target]) => {
 const [os,cpu] = suffix.split('-');
 const exe = os === 'win32' ? 'crabpot.exe' : 'crabpot';
 const source = path.join(input,target,exe);
 if (!fs.statSync(source).isFile() || !fs.statSync(source).size) throw Error('Invalid artifact: '+source);
 return {suffix,target,os,cpu,exe,source,packageName:scope+'/cli-'+suffix};
});
fs.mkdirSync(output);
const license = path.join(__dirname,'../LICENSE');
const write = (dir,obj) => {
 fs.writeFileSync(path.join(dir,'package.json'),JSON.stringify(obj,null,2)+'\n');
 fs.copyFileSync(license,path.join(dir,'LICENSE'));
};
const manifest = [];
const optionalDependencies = {};
for (const e of entries) {
 const dir = path.join(output,e.suffix);
 fs.mkdirSync(path.join(dir,'bin'),{recursive:true});
 const dest = path.join(dir,'bin',e.exe);
 fs.copyFileSync(e.source,dest); fs.chmodSync(dest,0o755);
 write(dir,{name:e.packageName,version,license:'MIT',os:[e.os],cpu:[e.cpu],...(e.os==='linux'?{libc:['glibc']}:{}),files:['bin','LICENSE'],publishConfig:{access:'public'}});
 optionalDependencies[e.packageName]=version;
 manifest.push({target:e.target,file:e.suffix+'/bin/'+e.exe,sha256:crypto.createHash('sha256').update(fs.readFileSync(dest)).digest('hex')});
}
const launcher=path.join(output,'launcher'); fs.mkdirSync(launcher);
fs.copyFileSync(path.join(__dirname,'../packages/npm/launcher.cjs'),path.join(launcher,'launcher.cjs'));
fs.chmodSync(path.join(launcher,'launcher.cjs'),0o755);
write(launcher,{name,version,license:'MIT',engines:{node:'>=20'},bin:{crabpot:'launcher.cjs'},files:['launcher.cjs','LICENSE'],optionalDependencies,publishConfig:{access:'public'}});
fs.writeFileSync(path.join(output,'manifest.json'),JSON.stringify({version,artifacts:manifest},null,2)+'\n');
