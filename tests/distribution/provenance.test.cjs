'use strict';
const test=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),os=require('node:os'),path=require('node:path'),crypto=require('node:crypto');
const validate=require('../../scripts/validate-native.cjs'),verify=require('../../scripts/revalidate-tarballs.cjs');
test('ELF header rejects wrong architecture and truncation',()=>{
 const b=Buffer.alloc(64);b.set([127,69,76,70,2,1,1]);b.writeUInt16LE(2,16);b.writeUInt16LE(62,18);
 validate('x86_64-unknown-linux-gnu',b);
 assert.throws(()=>validate('aarch64-unknown-linux-gnu',b));
 assert.throws(()=>validate('x86_64-unknown-linux-gnu',b.subarray(0,20)));
});
test('tarball revalidation rejects tampering and traversal',()=>{
 const dir=fs.mkdtempSync(path.join(os.tmpdir(),'crabpot-integrity-'));
 try{
 const b=Buffer.from('synthetic fixture');const packages=Array.from({length:6},(_,i)=>({name:'fixture-'+i,version:'0.0.0',file:i+'.tgz',sha256:crypto.createHash('sha256').update(b).digest('hex'),integrity:'sha512-'+crypto.createHash('sha512').update(b).digest('base64')}));
 const m={version:'0.0.0',packages};const write=()=>fs.writeFileSync(path.join(dir,'verified-tarballs.json'),JSON.stringify(m));
 for(const p of packages)fs.writeFileSync(path.join(dir,p.file),b);write();verify(dir);
 fs.writeFileSync(path.join(dir,'0.tgz'),'changed');assert.throws(()=>verify(dir));
 fs.writeFileSync(path.join(dir,'0.tgz'),b);packages[0].file='../0.tgz';write();assert.throws(()=>verify(dir));
 }finally{fs.rmSync(dir,{recursive:true,force:true});}
});
