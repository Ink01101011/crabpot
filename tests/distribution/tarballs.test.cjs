'use strict';
const test=require('node:test'),fs=require('node:fs'),os=require('node:os'),path=require('node:path'),assert=require('node:assert/strict');
const {execFileSync}=require('node:child_process');
test('verify six staged tarballs and reject tampered binary',()=>{
 const root=fs.mkdtempSync(path.join(os.tmpdir(),'crabpot-verify-'));
 try{
 const input=path.join(root,'input'),output=path.join(root,'output');
 for(const target of ['aarch64-apple-darwin','x86_64-apple-darwin','x86_64-unknown-linux-gnu','aarch64-unknown-linux-gnu','x86_64-pc-windows-msvc']){
 const dir=path.join(input,target);fs.mkdirSync(dir,{recursive:true});fs.writeFileSync(path.join(dir,target.includes('windows')?'crabpot.exe':'crabpot'),target);
 }
 const scripts=path.join(__dirname,'../../scripts');
 execFileSync(process.execPath,[path.join(scripts,'package-release.cjs'),'0.1.0-alpha.1','crabpot-test','@crabpot-test',input,output]);
 const verified=path.join(root,'verified');
 execFileSync(process.execPath,[path.join(scripts,'verify-tarballs.cjs'),output,verified]);
 const manifest=JSON.parse(fs.readFileSync(path.join(verified,'verified-tarballs.json')));
 assert.equal(manifest.packages.length,6);
 for(const p of manifest.packages) assert.equal(require('node:crypto').createHash('sha256').update(fs.readFileSync(path.join(verified,p.file))).digest('hex'),p.sha256);
 assert.throws(()=>execFileSync(process.execPath,[path.join(scripts,'verify-tarballs.cjs'),output,verified],{stdio:'pipe'}));
 const verify=()=>execFileSync(process.execPath,[path.join(scripts,'verify-tarballs.cjs'),output],{stdio:'pipe'});
 assert.match(verify().toString(),/Verified six npm tarballs/);
 fs.appendFileSync(path.join(output,'linux-x64/bin/crabpot'),'tampered');
 assert.throws(verify);
 }finally{fs.rmSync(root,{recursive:true,force:true});}
});
