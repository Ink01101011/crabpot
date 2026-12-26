'use strict';
// What a compiler binary says about itself: its target, the glibc it needs, its version.
// Usage: validate-native.cjs TARGET FILE [NEW_RECORD.json]
// With a record path it also runs the binary and writes the build record that package-release.cjs asks for; run it
// straight after the build, on the machine that built.
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),assert=require('node:assert/strict');
const {spawnSync,execFileSync}=require('node:child_process');
// The builders are Ubuntu 22.04 (glibc 2.35), so a binary that asks for more was not built there.
const NEWEST_GLIBC=[2,35];
const LOADERS={x86_64:'/lib64/ld-linux-x86-64.so.2\0',aarch64:'/lib/ld-linux-aarch64.so.1\0'};
const sha256=b=>crypto.createHash('sha256').update(b).digest('hex');

// The newest glibc symbol version the binary names, or null.
function glibcNeeded(b){
 let top=null;
 for(const m of b.toString('latin1').matchAll(/GLIBC_(\d+)\.(\d+)(?:\.\d+)?\0/g)){
  const v=[Number(m[1]),Number(m[2])];
  if(!top||v[0]>top[0]||(v[0]===top[0]&&v[1]>top[1]))top=v;
 }
 return top&&top.join('.');
}
function validate(target,b){
 assert.ok(Buffer.isBuffer(b)&&b.length>=64,'Truncated binary');
 const cpu=target.split('-')[0],arm=cpu==='aarch64',wrong='The binary is not of '+target;
 if(target.endsWith('-unknown-linux-gnu')){
  assert.equal(b.subarray(0,4).toString('hex'),'7f454c46',wrong);
  assert.equal(b[4],2,wrong);assert.equal(b[5],1,wrong);assert.equal(b[6],1,wrong);
  assert.ok([2,3].includes(b.readUInt16LE(16)),wrong);
  assert.equal(b.readUInt16LE(18),arm?183:62,wrong);
  assert.ok(b.includes(LOADERS[cpu]),wrong+': it does not name the glibc loader');
  const needs=glibcNeeded(b);
  assert.ok(needs,wrong+': it names no glibc version');
  const [major,minor]=needs.split('.').map(Number);
  assert.ok(major===NEWEST_GLIBC[0]&&minor<=NEWEST_GLIBC[1],'The binary needs glibc '+needs+', newer than '+NEWEST_GLIBC.join('.'));
 }else if(target.endsWith('-apple-darwin')){
  assert.equal(b.readUInt32LE(0),0xfeedfacf,wrong);
  assert.equal(b.readUInt32LE(4),arm?0x0100000c:0x01000007,wrong);
  assert.equal(b.readUInt32LE(12),2,wrong);
 }else throw Error('Unsupported target '+target);
}
// The text `--version` prints is one constant of the binary, so it can be read without running a foreign one.
function requireVersion(b,version){
 const said=new Set([...b.toString('latin1').matchAll(/crabpot (\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?)\n/g)].map(m=>m[1]));
 assert.deepEqual([...said],[version],'The binary does not say it is crabpot '+version);
}
// A path below a home folder names a person or a machine; build-release.cjs keeps them out.
function requireNoHomePath(b){
 const found=b.toString('latin1').match(/\/(?:Users|home)\/[A-Za-z0-9._-]+\//);
 assert.ok(!found,'The binary holds a path of the home folder it was built in ('+found+'); build it with scripts/build-release.cjs');
}
// Runs `--version` where this machine can. False: it cannot run that target.
function runVersion(target,file,version){
 const [cpu,,system]=target.split('-');
 const here=system===process.platform&&cpu===({arm64:'aarch64',x64:'x86_64'})[process.arch];
 const rosetta=target==='x86_64-apple-darwin'&&process.platform==='darwin'&&process.arch==='arm64';
 if(!here&&!rosetta)return false;
 const r=spawnSync(path.resolve(file),['--version'],{encoding:'utf8'});
 if(r.error&&!here)return false;
 if(r.error)throw r.error;
 assert.equal(r.stdout,'crabpot '+version+'\n','Running the binary does not print crabpot '+version);
 assert.equal(r.status,0);
 return true;
}
// Git of ROOT only: inside a hook, GIT_DIR and GIT_INDEX_FILE name another repository.
function git(root,...args){
 const env=Object.fromEntries(Object.entries(process.env).filter(([k])=>!k.startsWith('GIT_')));
 return execFileSync('git',['-C',root,...args],{encoding:'utf8',env}).trimEnd();
}
function checkout(root){return {commit:git(root,'rev-parse','HEAD'),changes:git(root,'status','--porcelain','--untracked-files=all')};}
function crateVersion(root){
 const section=fs.readFileSync(path.join(root,'Cargo.toml'),'utf8').split(/^\[/m).find(s=>s.startsWith('package]'));
 const version=section&&section.match(/^version\s*=\s*"([^"]+)"/m);
 if(!version)throw Error('Cargo.toml has no package version');
 return version[1];
}
function record(root,target,file){
 const bytes=fs.readFileSync(file),version=crateVersion(root),{commit,changes}=checkout(root);
 validate(target,bytes);requireVersion(bytes,version);requireNoHomePath(bytes);
 assert.equal(changes,'','The working tree is not clean');
 assert.ok(runVersion(target,file,version),'A record is written on a machine that can run '+target);
 const {GITHUB_SERVER_URL:server,GITHUB_REPOSITORY:repository,GITHUB_RUN_ID:run}=process.env;
 return {schemaVersion:1,commit,target,version,sha256:sha256(bytes),
  rustc:execFileSync('rustc',['--version'],{encoding:'utf8'}).trim(),
  builder:run?server+'/'+repository+'/actions/runs/'+run:'local'};
}
module.exports={validate,requireVersion,requireNoHomePath,runVersion,glibcNeeded,checkout,crateVersion,sha256,record};
if(require.main===module){
 const [target,file,out]=process.argv.slice(2);
 if(!target||!file)throw Error('Usage: validate-native.cjs TARGET FILE [NEW_RECORD.json]');
 const bytes=fs.readFileSync(file);validate(target,bytes);
 if(out)fs.writeFileSync(out,JSON.stringify(record(path.resolve(__dirname,'..'),target,file),null,2)+'\n',{flag:'wx'});
 console.log('Native header matches '+target+(target.includes('linux')?'; needs glibc '+glibcNeeded(bytes):''));
}
