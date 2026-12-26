'use strict';
const test=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),os=require('node:os'),path=require('node:path');
const {stage}=require('../../scripts/package-release.cjs'),{pack,readTar}=require('../../scripts/verify-tarballs.cjs'),{checkRelease}=require('../../scripts/release-gate.cjs');
const {sha256}=require('../../scripts/validate-native.cjs');
const h=require('./helpers.cjs');
const run=()=>true;// the synthetic binaries cannot run

// One release that passes; every case below copies it and breaks one thing.
let made;
test.before(()=>{
 made=fs.mkdtempSync(path.join(os.tmpdir(),'crabpot-release-'));
 const root=h.fakeRepository(path.join(made,'repo')),input=h.writeInput(path.join(made,'input'),root),staging=path.join(made,'staging');
 stage({root,input,output:staging});pack({root,staging,output:path.join(made,'tarballs')});
});
test.after(()=>fs.rmSync(made,{recursive:true,force:true}));
function release(t){
 const copy=path.join(h.tmp(t),'r');fs.cpSync(made,copy,{recursive:true});
 return {root:path.join(copy,'repo'),staging:path.join(copy,'staging'),tarballs:path.join(copy,'tarballs')};
}
const gate=(r,options)=>checkRelease(r.staging,r.tarballs,{root:r.root,run,...options});
const X64='x86_64-unknown-linux-gnu';
// Rewrites a tarball and the record of it, so that only a look inside can tell.
function repack(r,change){
 const file='crabpot-cli-linux-x64-'+h.VERSION+'.tgz',at=path.join(r.tarballs,file);
 const entries=[...readTar(at)].map(([name,{bytes,mode}])=>['package/'+name,bytes,mode]);
 h.writeTar(at,change(entries)||entries);
 h.editJson(path.join(r.tarballs,'verified-tarballs.json'),v=>{
  const b=fs.readFileSync(at),p=v.packages.find(p=>p.file===file);
  p.sha256=sha256(b);p.integrity='sha512-'+require('node:crypto').createHash('sha512').update(b).digest('base64');
 });
}

test('the gate passes a complete release, the launcher last',t=>{
 const {packages}=gate(release(t));
 assert.deepEqual(packages.map(p=>p.name),[...h.TARGETS.map(([suffix])=>'@crabpot/cli-'+suffix),'crabpot']);
});
test('rewriting a tarball without a change is no difference',t=>{const r=release(t);repack(r,()=>{});gate(r);});
const broken={
 'a staged binary with other bytes':[r=>fs.appendFileSync(path.join(r.staging,'linux-x64/bin/crabpot'),'x'),/not the one of the manifest/],
 'a binary of another target':[r=>{
  const b=h.fakeBinary('aarch64-unknown-linux-gnu');fs.writeFileSync(path.join(r.staging,'linux-x64/bin/crabpot'),b);
  h.editJson(path.join(r.staging,'manifest.json'),m=>{m.artifacts.find(a=>a.target===X64).sha256=sha256(b);});},/not of x86_64-unknown-linux-gnu/],
 'a binary of another version':[r=>{
  const b=h.fakeBinary(X64,{version:'3.4.4'});fs.writeFileSync(path.join(r.staging,'linux-x64/bin/crabpot'),b);
  h.editJson(path.join(r.staging,'manifest.json'),m=>{m.artifacts.find(a=>a.target===X64).sha256=sha256(b);});},/does not say it is crabpot 3\.4\.5/],
 'a binary with a home folder in it':[r=>{
  const b=Buffer.concat([h.fakeBinary(X64),Buffer.from('/home/someone/.cargo/registry')]);fs.writeFileSync(path.join(r.staging,'linux-x64/bin/crabpot'),b);
  h.editJson(path.join(r.staging,'manifest.json'),m=>{m.artifacts.find(a=>a.target===X64).sha256=sha256(b);});},/home folder it was built in \(\/home\/someone\/\)/],
 'a missing target':[r=>h.editJson(path.join(r.staging,'manifest.json'),m=>{m.artifacts.pop();}),/every target once/],
 'a target twice':[r=>h.editJson(path.join(r.staging,'manifest.json'),m=>{m.artifacts[1]=m.artifacts[0];}),/every target once/],
 'a folder made with --only':[r=>h.editJson(path.join(r.staging,'manifest.json'),m=>{m.partial=true;}),/--only/],
 'a manifest without a commit':[r=>h.editJson(path.join(r.staging,'manifest.json'),m=>{delete m.commit;}),/commit undefined/],
 'another commit checked out':[r=>{fs.writeFileSync(path.join(r.root,'more'),'');h.commit(r.root);},/is checked out/],
 'a changed file':[r=>fs.appendFileSync(path.join(r.root,'LICENSE'),'x'),/not clean/],
 'an untracked file':[r=>fs.writeFileSync(path.join(r.root,'more'),''),/not clean/],
 'no licence file':[r=>fs.rmSync(path.join(r.root,'THIRD_PARTY_LICENSES.txt')),/Missing licence file/],
 'a licence file of another Cargo.lock':[r=>fs.appendFileSync(path.join(r.root,'Cargo.lock'),'x'),/another Cargo\.lock/],
 'a binary of another Rust':[r=>h.editJson(path.join(r.staging,'manifest.json'),m=>{m.artifacts[0].rustc='rustc 1.2.4 (x)';}),/of Rust 1\.2\.3/],
 'a changed tarball':[r=>fs.appendFileSync(path.join(r.tarballs,'crabpot-'+h.VERSION+'.tgz'),'x'),/Changed since/],
 'a tarball too many':[r=>fs.writeFileSync(path.join(r.tarballs,'more.tgz'),''),/Another file/],
 'a tarball with a file more':[r=>repack(r,e=>{e.push(['package/more.txt',Buffer.from('x')]);}),/not the listed ones/],
 'a tarball without the licence texts':[r=>repack(r,e=>e.filter(([name])=>!name.includes('THIRD_PARTY'))),/not the listed ones/],
 'a tarball with another binary':[r=>repack(r,e=>e.map(([n,b,m])=>[n,n.endsWith('bin/crabpot')?Buffer.concat([b,b]):b,m])),/holds another bin\/crabpot/],
 'a tarball with an install script':[r=>repack(r,e=>e.map(([n,b,m])=>[n,n.endsWith('package.json')?Buffer.from(JSON.stringify({...JSON.parse(b),scripts:{postinstall:'x'}})):b,m])),/holds another package\.json/],
 'a tarball whose binary cannot be started':[r=>repack(r,e=>e.map(([n,b])=>[n,b,0o644])),/another mode/],
 'a tarball with a link':[r=>repack(r,e=>{e.push(['package/more',Buffer.alloc(0),0o644,'2']);}),/Not a plain file/],
};
for(const [name,[change,message]] of Object.entries(broken))test('the gate stops at '+name,t=>{
 const r=release(t);change(r);
 assert.throws(()=>gate(r),e=>{assert.match(e.message,/^Release blocked: /);assert.match(e.message,message);return true;});
});
test('the gate runs the binary of this machine',{skip:!h.TARGETS.some(([s])=>s===process.platform+'-'+process.arch)},t=>{
 assert.throws(()=>gate(release(t),{run:undefined}),/Release blocked: (spawn|Running the binary)/);
});
