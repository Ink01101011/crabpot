'use strict';
// The tarballs in a folder are still the ones verify-tarballs.cjs wrote there, all of them and nothing beside them.
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),assert=require('node:assert/strict');
const COUNT=require('../config/platforms.json').length+1;
function verify(dir){
 const m=JSON.parse(fs.readFileSync(path.join(dir,'verified-tarballs.json')));
 if(!m.partial)assert.equal(m.packages.length,COUNT);
 const names=new Set(),files=new Set();
 for(const p of m.packages){
  assert.equal(p.version,m.version);
  assert.ok(typeof p.name==='string' && !names.has(p.name)); names.add(p.name);
  assert.match(p.file,/^[a-zA-Z0-9._-]+\.tgz$/);
  assert.ok(!files.has(p.file.toLowerCase())); files.add(p.file.toLowerCase());
  const file=path.join(dir,p.file);
  assert.ok(fs.lstatSync(file).isFile());
  const b=fs.readFileSync(file);
  assert.equal(crypto.createHash('sha256').update(b).digest('hex'),p.sha256,'Changed since it was verified: '+p.file);
  assert.equal('sha512-'+crypto.createHash('sha512').update(b).digest('base64'),p.integrity);
 }
 assert.deepEqual(fs.readdirSync(dir).sort(),['verified-tarballs.json',...m.packages.map(p=>p.file)].sort(),'Another file is in the tarball folder');
 return m;
}
module.exports=verify;
if(require.main===module){if(!process.argv[2])throw Error('Usage: revalidate-tarballs.cjs TARBALL_DIR');verify(process.argv[2]);console.log('The tarballs are the ones that were verified.');}
