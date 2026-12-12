'use strict';
// Intentionally fail closed until real compiler release evidence is integrated.
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),assert=require('node:assert/strict');
const validate=require('./validate-native.cjs'),revalidate=require('./revalidate-tarballs.cjs');
const root=path.resolve(__dirname,'..');
function checkStaging(dir){
 const m=JSON.parse(fs.readFileSync(path.join(dir,'manifest.json')));
 const targets=require('../config/platforms.json');
 assert.equal(m.artifacts.length,targets.length);
 for(const [suffix,target] of targets){
  const matches=m.artifacts.filter(a=>a.target===target);assert.equal(matches.length,1);
  const a=matches[0],file=suffix+'/bin/crabpot'+(suffix.startsWith('win32')?'.exe':'');
  assert.equal(a.file,file);
  const p=path.join(dir,file);assert.ok(fs.lstatSync(p).isFile());
  const bytes=fs.readFileSync(p);validate(target,bytes);
  assert.equal(crypto.createHash('sha256').update(bytes).digest('hex'),a.sha256);
 }
}
function checkApprovedManifest(dir,expected){
 assert.match(expected||'',/^[a-f0-9]{64}$/);
 const bytes=fs.readFileSync(path.join(dir,'verified-tarballs.json'));
 assert.equal(crypto.createHash('sha256').update(bytes).digest('hex'),expected);
 return revalidate(dir);
}
function requireReleaseReady(){
 if(!fs.existsSync(path.join(root,'Cargo.toml'))||!fs.existsSync(path.join(root,'Cargo.lock'))) throw Error('Release blocked: standalone compiler and lockfile required');
 throw Error('Release blocked: authenticated build provenance, audited license inventory and release approval integration are not implemented');
}
module.exports={checkStaging,checkApprovedManifest,requireReleaseReady};
if(require.main===module) requireReleaseReady();
