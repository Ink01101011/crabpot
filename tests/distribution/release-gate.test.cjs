'use strict';
const test=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),os=require('node:os'),path=require('node:path'),crypto=require('node:crypto');
const gate=require('../../scripts/release-gate.cjs'),bundle=require('../../scripts/bundle-notices.cjs');
test('release fails closed',()=>assert.throws(()=>gate.requireReleaseReady(),/Release blocked/));
test('manifest approval rejects missing or wrong digest',()=>{
 const d=fs.mkdtempSync(path.join(os.tmpdir(),'crabpot-gate-'));
 try{fs.writeFileSync(path.join(d,'verified-tarballs.json'),'{}');assert.throws(()=>gate.checkApprovedManifest(d));assert.throws(()=>gate.checkApprovedManifest(d,'0'.repeat(64)));}finally{fs.rmSync(d,{recursive:true,force:true});}
});
test('notice bundle rejects tampering and unsafe names',()=>{
 const d=fs.mkdtempSync(path.join(os.tmpdir(),'crabpot-notices-'));
 try{const b=Buffer.from('Synthetic license text');fs.writeFileSync(path.join(d,'example.txt'),b);
 const e={file:'example.txt',sha256:crypto.createHash('sha256').update(b).digest('hex')};
 const out=path.join(d,'out');bundle(d,out,[e]);assert.deepEqual(fs.readFileSync(path.join(out,e.file)),b);
 assert.throws(()=>bundle(d,out,[e]));
 fs.writeFileSync(path.join(d,'CON.txt'),b);assert.throws(()=>bundle(d,path.join(d,'bad'),[{...e,file:'CON.txt'}]));
 assert.throws(()=>bundle(d,path.join(d,'bad'),[e,{...e,file:'EXAMPLE.txt'}]));assert.throws(()=>bundle(d,path.join(d,'bad'),[{...e,file:'../example.txt'}]));
 assert.throws(()=>bundle(d,path.join(d,'bad'),[{...e,sha256:'0'.repeat(64)}]));
 }finally{fs.rmSync(d,{recursive:true,force:true});}
});
