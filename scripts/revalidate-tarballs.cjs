'use strict';
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),assert=require('node:assert/strict');
function verify(dir){
 const m=JSON.parse(fs.readFileSync(path.join(dir,'verified-tarballs.json')));
 assert.equal(m.packages.length,6);
 const names=new Set(),files=new Set();
 for(const p of m.packages){
  assert.equal(p.version,m.version);
  assert.ok(typeof p.name==='string' && !names.has(p.name)); names.add(p.name);
  assert.match(p.file,/^[a-zA-Z0-9._-]+\.tgz$/);
  assert.ok(!files.has(p.file.toLowerCase())); files.add(p.file.toLowerCase());
  const file=path.join(dir,p.file);
  assert.ok(fs.lstatSync(file).isFile());
  const b=fs.readFileSync(file);
  assert.equal(crypto.createHash('sha256').update(b).digest('hex'),p.sha256);
  assert.equal('sha512-'+crypto.createHash('sha512').update(b).digest('base64'),p.integrity);
 }
 return m;
}
module.exports=verify;
if(require.main===module){if(!process.argv[2])throw Error('Usage: revalidate-tarballs.cjs VERIFIED_DIR');verify(process.argv[2]);console.log('Tarball hashes match local manifest; provenance and publication approval are separate gates.');}
