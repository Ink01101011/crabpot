'use strict';
const test=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto');
const {validate,requireVersion,glibcNeeded}=require('../../scripts/validate-native.cjs'),verify=require('../../scripts/revalidate-tarballs.cjs');
const {TARGETS,fakeBinary,tmp}=require('./helpers.cjs');
test('a header is accepted for its own target only',()=>{
 for(const [,built] of TARGETS)for(const [,target] of TARGETS){
  if(built===target)validate(target,fakeBinary(built));else assert.throws(()=>validate(target,fakeBinary(built)),/not of/,built+' as '+target);
 }
 assert.throws(()=>validate('x86_64-unknown-linux-gnu',fakeBinary('x86_64-unknown-linux-gnu').subarray(0,20)),/Truncated/);
 assert.throws(()=>validate('x86_64-pc-windows-msvc',fakeBinary('x86_64-apple-darwin')),/Unsupported target/);
});
test('a Linux binary names the glibc loader and needs no newer glibc than the builder has',()=>{
 const linux='aarch64-unknown-linux-gnu';
 assert.equal(glibcNeeded(fakeBinary(linux,{glibc:'2.9'})),'2.17');
 validate(linux,fakeBinary(linux,{glibc:'2.35'}));
 assert.throws(()=>validate(linux,fakeBinary(linux,{glibc:'2.36'})),/needs glibc 2\.36/);
 const musl=Buffer.from(fakeBinary(linux).toString('latin1').replace('ld-linux-aarch64','ld-musl-aarch64'),'latin1');
 assert.throws(()=>validate(linux,musl),/glibc loader/);
});
test('the version is read out of the binary, and only one is there',()=>{
 const b=fakeBinary('aarch64-apple-darwin',{version:'1.2.3'});
 requireVersion(b,'1.2.3');
 assert.throws(()=>requireVersion(b,'1.2.4'),/does not say/);
 assert.throws(()=>requireVersion(Buffer.concat([b,Buffer.from('crabpot 1.2.4\n')]),'1.2.3'),/does not say/);
});
test('tarball revalidation rejects tampering, traversal and a file beside them',t=>{
 const dir=tmp(t),b=Buffer.from('synthetic fixture');
 const packages=Array.from({length:TARGETS.length+1},(_,i)=>({name:'fixture-'+i,version:'0.0.0',file:i+'.tgz',sha256:crypto.createHash('sha256').update(b).digest('hex'),integrity:'sha512-'+crypto.createHash('sha512').update(b).digest('base64')}));
 const write=()=>fs.writeFileSync(path.join(dir,'verified-tarballs.json'),JSON.stringify({version:'0.0.0',packages}));
 for(const p of packages)fs.writeFileSync(path.join(dir,p.file),b);
 write();verify(dir);
 fs.writeFileSync(path.join(dir,'0.tgz'),'changed');assert.throws(()=>verify(dir),/Changed since/);
 fs.writeFileSync(path.join(dir,'0.tgz'),b);fs.writeFileSync(path.join(dir,'more.tgz'),b);assert.throws(()=>verify(dir),/Another file/);
 fs.rmSync(path.join(dir,'more.tgz'));verify(dir);
 packages[0].file='../0.tgz';write();assert.throws(()=>verify(dir));
});
