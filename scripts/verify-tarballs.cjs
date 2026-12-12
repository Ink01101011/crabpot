'use strict';
// Verify staged production package contents without registry access or publication.
const fs=require('node:fs'), path=require('node:path'), crypto=require('node:crypto'), os=require('node:os');
const {execFileSync}=require('node:child_process');
const assert=require('node:assert/strict');
const root=path.resolve(process.argv[2]||'');
if(!process.argv[2]) throw Error('Usage: verify-tarballs.cjs STAGING_DIR');
const manifest=JSON.parse(fs.readFileSync(path.join(root,'manifest.json')));
const launcher=JSON.parse(fs.readFileSync(path.join(root,'launcher/package.json')));
const targets=Object.fromEntries(require('../config/platforms.json').map(([suffix,target])=>[target,suffix]));
assert.equal(manifest.artifacts.length,5);
assert.equal(new Set(manifest.artifacts.map(a=>a.target)).size,5);
assert.equal(launcher.version,manifest.version);
assert.equal(Object.keys(launcher.optionalDependencies).length,5);
const output=process.argv[3] && path.resolve(process.argv[3]);
const tmp=output || fs.mkdtempSync(path.join(os.tmpdir(),'crabpot-tarballs-'));
if(output) fs.mkdirSync(output);
const verified=[];
const packedNames=new Set(), packedFiles=new Set();
let success=false;
const npm=process.platform==='win32'?'npm.cmd':'npm';
const hash=b=>crypto.createHash('sha256').update(b).digest('hex');
try {
 const pack=(dir,expected)=>{
  const result=JSON.parse(execFileSync(npm,['pack','--json','--offline','--ignore-scripts','--pack-destination',tmp],{cwd:dir,encoding:'utf8',shell:process.platform==='win32'}))[0];
  assert.deepEqual(result.files.map(f=>f.path).sort(),expected.sort());
  assert.match(result.filename,/^[a-zA-Z0-9._-]+\.tgz$/);
  assert.ok(!packedNames.has(result.name)&&!packedFiles.has(result.filename),'Duplicate package identity');
  packedNames.add(result.name);packedFiles.add(result.filename);
  const bytes=fs.readFileSync(path.join(tmp,result.filename));
  assert.equal(result.integrity,'sha512-'+crypto.createHash('sha512').update(bytes).digest('base64'));
  verified.push({name:result.name,version:result.version,file:result.filename,sha256:hash(bytes),integrity:result.integrity});
  return path.join(tmp,result.filename);
 };
 const read=(tar,file)=>execFileSync(process.platform==='win32'?'python':'python3',['-c','import sys,tarfile; t=tarfile.open(sys.argv[1]); sys.stdout.buffer.write(t.extractfile("package/"+sys.argv[2]).read())',tar,file],{maxBuffer:128*1024*1024});
 const license=fs.readFileSync(path.join(__dirname,'../LICENSE'));
 for(const a of manifest.artifacts){
  assert.ok(Object.hasOwn(targets,a.target)); const suffix=targets[a.target];
  const [platform,cpu]=suffix.split('-');
  const exe='bin/crabpot'+(platform==='win32'?'.exe':'');
  assert.equal(a.file,suffix+'/'+exe);
  const dir=path.join(root,suffix);
  const pkg=JSON.parse(fs.readFileSync(path.join(dir,'package.json')));
  assert.equal(pkg.version,manifest.version);
  assert.equal(launcher.optionalDependencies[pkg.name],manifest.version);
  assert.deepEqual(pkg.os,[platform]); assert.deepEqual(pkg.cpu,[cpu]);
  if(platform==='linux') assert.deepEqual(pkg.libc,['glibc']);
  const tar=pack(dir,['package.json','LICENSE',exe]);
  assert.equal(hash(read(tar,exe)),a.sha256);
  assert.deepEqual(JSON.parse(read(tar,'package.json')),pkg);
  assert.deepEqual(read(tar,'LICENSE'),license);
 }
 const tar=pack(path.join(root,'launcher'),['package.json','LICENSE','launcher.cjs']);
 assert.deepEqual(JSON.parse(read(tar,'package.json')),launcher);
 assert.deepEqual(read(tar,'LICENSE'),license);
 assert.deepEqual(read(tar,'launcher.cjs'),fs.readFileSync(path.join(__dirname,'../packages/npm/launcher.cjs')));
 if(output) fs.writeFileSync(path.join(output,'verified-tarballs.json'),JSON.stringify({version:manifest.version,packages:verified},null,2)+'\n',{flag:'wx'});
 success=true;
 console.log('Verified six npm tarballs');
} finally {if(!output || !success) fs.rmSync(tmp,{recursive:true,force:true});}
