'use strict';
const test=require('node:test'), assert=require('node:assert/strict'), fs=require('node:fs'), os=require('node:os'), path=require('node:path'), crypto=require('node:crypto'), {execFileSync}=require('node:child_process');
test('stage five targets and exact dependency versions',()=>{
 const root=fs.mkdtempSync(path.join(os.tmpdir(),'crabpot-stage-'));
 try {
 const input=path.join(root,'input'), output=path.join(root,'output');
 for(const target of ['aarch64-apple-darwin','x86_64-apple-darwin','x86_64-unknown-linux-gnu','aarch64-unknown-linux-gnu','x86_64-pc-windows-msvc']){
 const dir=path.join(input,target); fs.mkdirSync(dir,{recursive:true}); fs.writeFileSync(path.join(dir,target.includes('windows')?'crabpot.exe':'crabpot'),target);
 }
 const script=path.join(__dirname,'../../scripts/package-release.cjs');
 execFileSync(process.execPath,[script,'0.1.0-alpha.1','crabpot-test','@crabpot-test',input,output]);
 const read=p=>JSON.parse(fs.readFileSync(path.join(output,p),'utf8'));
 const launcher=read('launcher/package.json'), manifest=read('manifest.json');
 assert.equal(Object.keys(launcher.optionalDependencies).length,5);
 assert.ok(Object.values(launcher.optionalDependencies).every(v=>v==='0.1.0-alpha.1'));
 assert.equal(manifest.artifacts.length,5);
 for(const a of manifest.artifacts) assert.equal(a.sha256,crypto.createHash('sha256').update(fs.readFileSync(path.join(output,a.file))).digest('hex'));
 assert.deepEqual(read('linux-x64/package.json').libc,['glibc']);
 assert.throws(()=>execFileSync(process.execPath,[script,'0.1.0','crabpot-test','@crabpot-test',input,output],{stdio:'pipe'}));
 } finally {fs.rmSync(root,{recursive:true,force:true});}
});
