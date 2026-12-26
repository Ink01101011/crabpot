'use strict';
// Is this folder of tarballs the release of the commit that is checked out? The gate answers that and nothing else: it
// publishes nothing and approves nothing. Usage: release-gate.cjs STAGING_DIR TARBALL_DIR
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict');
const {validate,requireVersion,requireNoHomePath,runVersion,checkout,crateVersion,sha256}=require('./validate-native.cjs');
const {readTargets,readLicences}=require('./package-release.cjs');
const {expectedPackages,compareTarball}=require('./verify-tarballs.cjs');
const revalidate=require('./revalidate-tarballs.cjs');
const ROOT=path.resolve(__dirname,'..');
const blocked=check=>{try{return check();}catch(e){throw Error('Release blocked: '+e.message,{cause:e});}};
// `name: value`, a line in the head of the licence file (scripts/bundle-notices.cjs writes it).
const line=(text,name)=>text.split('\n').find(l=>l.startsWith(name+': '))?.slice(name.length+2);

// The source: committed, unchanged, with its lock file and the licence texts of that lock file.
function requireReleaseReady(root=ROOT){
 return blocked(()=>{
  assert.ok(fs.existsSync(path.join(root,'Cargo.lock')),'Cargo.lock is missing');
  const licences=readLicences(root).toString();
  assert.equal(line(licences,'Cargo.lock sha256'),sha256(fs.readFileSync(path.join(root,'Cargo.lock'))),'The licence file is of another Cargo.lock');
  const {commit,changes}=checkout(root);
  assert.equal(changes,'','The working tree is not clean:\n'+changes);
  return {commit,version:crateVersion(root),rust:line(licences,'Rust')};
 });
}
// The staged binaries: every target once, each of its target, of this version and of this commit, each with its recorded hash.
function checkStaging(dir,{root=ROOT,run=runVersion}={}){
 const {commit,version,rust}=requireReleaseReady(root);
 return blocked(()=>{
  const m=JSON.parse(fs.readFileSync(path.join(dir,'manifest.json')));
  assert.ok(!m.partial,'The staging folder was made with --only');
  assert.equal(m.commit,commit,'The binaries were built from commit '+m.commit+' and '+commit+' is checked out');
  assert.equal(m.version,version,'The staging folder is of version '+m.version+' and Cargo.toml says '+version);
  const targets=readTargets(root);
  assert.deepEqual(m.artifacts.map(a=>a.target).sort(),targets.map(([,target])=>target).sort(),'The staging folder does not hold every target once');
  const notRun=[];
  for(const [suffix,target] of targets){
   const a=m.artifacts.find(a=>a.target===target),file=path.join(dir,suffix,'bin/crabpot');
   assert.equal(a.file,suffix+'/bin/crabpot');
   assert.ok(fs.lstatSync(file).isFile());
   const bytes=fs.readFileSync(file);
   assert.equal(sha256(bytes),a.sha256,'The staged binary is not the one of the manifest: '+a.file);
   assert.equal(String(a.rustc).split(' ')[1],rust,'The licence file is of Rust '+rust+' and '+target+' was built with '+a.rustc);
   validate(target,bytes);requireVersion(bytes,version);requireNoHomePath(bytes);
   if(!run(target,file,version))notRun.push(target);
  }
  return {manifest:m,notRun};
 });
}
function checkRelease(staging,tarballs,options={}){
 const root=options.root||ROOT,{manifest,notRun}=checkStaging(staging,options);
 return blocked(()=>{
  const v=revalidate(tarballs),expected=expectedPackages(root,staging,manifest);
  assert.ok(!v.partial,'The tarballs were packed from a folder made with --only');
  assert.deepEqual(v.packages.map(p=>p.name),expected.map(p=>p.name),'The tarballs are not of the listed packages');
  assert.equal(v.version,manifest.version);
  v.packages.forEach((p,i)=>compareTarball(path.join(tarballs,p.file),expected[i]));
  return {manifest,notRun,packages:v.packages};
 });
}
module.exports={requireReleaseReady,checkStaging,checkRelease};
if(require.main===module){
 const [staging,tarballs]=process.argv.slice(2);
 if(!staging||!tarballs)throw Error('Usage: release-gate.cjs STAGING_DIR TARBALL_DIR');
 const {manifest:m,notRun,packages}=checkRelease(staging,tarballs);
 console.log('The tarballs are version '+m.version+' of commit '+m.commit+'.');
 for(const a of m.artifacts)console.log('  '+a.target+' '+a.sha256+' built by '+a.builder+(notRun.includes(a.target)?' (cannot run on this machine)':' (ran here)'));
 console.log('Nothing is published. The order, one at a time (docs/release/distribution.md):');
 const tag=m.version.includes('-')?'next':'latest';
 for(const p of packages)console.log('  npm publish '+path.join(path.resolve(tarballs),p.file)+' --access public --tag '+tag
  +'\n    then: npm view '+p.name+'@'+p.version+' dist.integrity\n    says: '+p.integrity);
}
