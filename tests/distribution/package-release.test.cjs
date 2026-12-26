'use strict';
const test=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),{execFileSync}=require('node:child_process');
const {stage}=require('../../scripts/package-release.cjs'),{sha256}=require('../../scripts/validate-native.cjs');
const h=require('./helpers.cjs');

function setup(t){
 const dir=h.tmp(t),root=h.fakeRepository(path.join(dir,'repo'));
 return {dir,root,input:h.writeInput(path.join(dir,'input'),root),output:path.join(dir,'output')};
}
test('stages one package per target and a launcher that names them at the exact version',t=>{
 const s=setup(t),manifest=stage(s),read=p=>JSON.parse(fs.readFileSync(path.join(s.output,p)));
 const launcher=read('launcher/package.json');
 assert.deepEqual(launcher.optionalDependencies,{'@crabpot/cli-darwin-arm64':h.VERSION,'@crabpot/cli-darwin-x64':h.VERSION,'@crabpot/cli-linux-arm64':h.VERSION,'@crabpot/cli-linux-x64':h.VERSION});
 assert.equal(launcher.name,'crabpot');assert.equal(launcher.dependencies,undefined);assert.equal(launcher.scripts,undefined);
 assert.deepEqual(manifest.artifacts.map(a=>a.target),h.TARGETS.map(([,target])=>target));
 for(const a of manifest.artifacts)assert.equal(a.sha256,sha256(fs.readFileSync(path.join(s.output,a.file))));
 for(const [suffix] of h.TARGETS){
  const p=read(suffix+'/package.json'),[os,cpu]=suffix.split('-');
  assert.deepEqual([p.os,p.cpu,p.libc,p.crabpot],[[os],[cpu],os==='linux'?['glibc']:undefined,os==='linux'?{glibc:'2.34'}:undefined]);
  assert.deepEqual(fs.readFileSync(path.join(s.output,suffix,'THIRD_PARTY_LICENSES.txt')),fs.readFileSync(path.join(s.root,'THIRD_PARTY_LICENSES.txt')));
  assert.equal(fs.statSync(path.join(s.output,suffix,'bin/crabpot')).mode&0o777,0o755);
 }
 assert.throws(()=>stage(s),/EEXIST/);
});
test('the scope is a setting',t=>{
 const s=setup(t);stage({...s,scope:'@another'});
 assert.equal(JSON.parse(fs.readFileSync(path.join(s.output,'linux-x64/package.json'))).name,'@another/cli-linux-x64');
 assert.throws(()=>stage({...s,scope:'another'}),/Bad scope/);
});
const refused={
 'without the licence file':[s=>fs.rmSync(path.join(s.root,'THIRD_PARTY_LICENSES.txt')),/Missing licence file/],
 'with an empty licence file':[s=>fs.writeFileSync(path.join(s.root,'THIRD_PARTY_LICENSES.txt'),''),/Missing licence file/],
 'without a binary':[s=>fs.rmSync(path.join(s.input,'x86_64-apple-darwin/crabpot')),/Missing binary/],
 'without a build record':[s=>fs.rmSync(path.join(s.input,'x86_64-apple-darwin/record.json')),/ENOENT/],
 'with the test fixture as a binary':[s=>fs.writeFileSync(path.join(s.input,'x86_64-apple-darwin/crabpot'),Buffer.concat([h.fakeBinary('x86_64-apple-darwin').subarray(0,64),Buffer.from('fixture-only 0.0.0\n')])),/does not say it is crabpot/],
 'with a binary that is not the recorded one':[s=>fs.appendFileSync(path.join(s.input,'x86_64-apple-darwin/crabpot'),'x'),/not of this binary/],
 'with a binary that holds a home folder':[s=>fs.appendFileSync(path.join(s.input,'x86_64-apple-darwin/crabpot'),'/Users/some.one/.cargo/x'),/home folder/],
 'with binaries of two commits':[s=>h.editJson(path.join(s.input,'x86_64-apple-darwin/record.json'),r=>{r.commit='0'.repeat(40);}),/different commits/],
};
for(const [name,[change,message]] of Object.entries(refused))test('packages nothing '+name,t=>{
 const s=setup(t);change(s);
 assert.throws(()=>stage(s),message);assert.ok(!fs.existsSync(s.output));
});
test('an archive carries the licence texts and stops without them',t=>{
 const dir=h.tmp(t),script=path.join(dir,'scripts/archive-artifact.py'),binary=path.join(dir,'crabpot');
 fs.mkdirSync(path.join(dir,'scripts'));fs.mkdirSync(path.join(dir,'config'));
 fs.copyFileSync(path.join(h.ROOT,'scripts/archive-artifact.py'),script);
 fs.copyFileSync(path.join(h.ROOT,'config/platforms.json'),path.join(dir,'config/platforms.json'));
 fs.writeFileSync(binary,'b');fs.writeFileSync(path.join(dir,'LICENSE'),'l');
 const run=()=>execFileSync('python3',[script,'x86_64-apple-darwin',binary,path.join(dir,'out')],{encoding:'utf8',stdio:'pipe'});
 assert.throws(run,/Missing licence file: THIRD_PARTY_LICENSES.txt/);
 fs.writeFileSync(path.join(dir,'THIRD_PARTY_LICENSES.txt'),'t');
 const listed=execFileSync('tar',['-tzf',run().trim()],{encoding:'utf8'}).trim().split('\n');
 assert.deepEqual(listed.sort(),['LICENSE','THIRD_PARTY_LICENSES.txt','crabpot']);
});
