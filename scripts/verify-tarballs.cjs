'use strict';
// Pack a staging folder with `npm pack` and compare every file of every tarball with what it has to be. No registry.
// Usage: verify-tarballs.cjs STAGING_DIR [NEW_TARBALL_DIR] [LICENCE_FILE]. Without a tarball folder they are thrown away.
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),os=require('node:os'),zlib=require('node:zlib'),assert=require('node:assert/strict');
const {execFileSync}=require('node:child_process');
const {describePackages,readTargets,readLicences}=require('./package-release.cjs');
const {sha256}=require('./validate-native.cjs');
const ROOT=path.resolve(__dirname,'..');

// The files of an npm tarball. Anything but a plain file is an error: npm writes nothing else.
function readTar(file){
 const b=zlib.gunzipSync(fs.readFileSync(file)),files=new Map();
 const text=(at,n)=>b.toString('utf8',at,at+n).split('\0')[0];
 for(let at=0;at+512<=b.length&&b[at]!==0;){
  const name=(text(at+345,155)?text(at+345,155)+'/':'')+text(at,100),size=parseInt(text(at+124,12),8),type=String.fromCharCode(b[at+156]);
  assert.ok(type==='0'||type==='\0','Not a plain file in '+path.basename(file)+': '+name);
  assert.ok(name.startsWith('package/')&&!files.has(name.slice(8))&&at+512+size<=b.length,'Bad entry in '+path.basename(file)+': '+name);
  files.set(name.slice(8),{bytes:b.subarray(at+512,at+512+size),mode:parseInt(text(at+100,8),8)&0o777});
  at+=512+Math.ceil(size/512)*512;
 }
 return files;
}
// What the packages of a staging folder have to be: its binaries (they are the manifest's), everything else from ROOT.
function expectedPackages(root,staging,manifest,licences=readLicences(root)){
 const suffixes=Object.fromEntries(readTargets(root).map(([suffix,target])=>[target,suffix]));
 const binaries={};
 for(const a of manifest.artifacts){
  const suffix=Object.hasOwn(suffixes,a.target)&&suffixes[a.target];
  assert.ok(suffix&&!Object.hasOwn(binaries,suffix),'Unexpected target '+a.target);
  assert.equal(a.file,suffix+'/bin/crabpot');
  const file=path.join(staging,a.file);
  assert.ok(fs.lstatSync(file).isFile());
  binaries[suffix]=fs.readFileSync(file);
  assert.equal(sha256(binaries[suffix]),a.sha256,'The staged binary is not the one of the manifest: '+a.file);
 }
 return describePackages({root,...manifest,binaries,licences});
}
function compareTarball(file,expected){
 const files=readTar(file),label=path.basename(file);
 assert.deepEqual([...files.keys()].sort(),Object.keys(expected.files).sort(),'The files of '+label+' are not the listed ones');
 for(const [name,want] of Object.entries(expected.files)){
  assert.ok(files.get(name).bytes.equals(want.bytes),label+' holds another '+name);
  assert.equal(files.get(name).mode,want.mode,label+' has another mode on '+name);
 }
}
function pack({root=ROOT,staging,output,licences}){
 const manifest=JSON.parse(fs.readFileSync(path.join(staging,'manifest.json')));
 const packages=expectedPackages(root,staging,manifest,licences&&readLicences(root,licences));
 fs.mkdirSync(output);
 const list=packages.map(p=>{
  const said=JSON.parse(execFileSync('npm',['pack','--json','--offline','--ignore-scripts','--pack-destination',path.resolve(output)],{cwd:path.join(staging,p.dir),encoding:'utf8'}));
  const result=Object.values(said)[0];
  assert.equal(result.name,p.name);assert.equal(result.version,manifest.version);
  assert.match(result.filename,/^[a-zA-Z0-9._-]+\.tgz$/);
  const file=path.join(output,result.filename);
  compareTarball(file,p);
  const bytes=fs.readFileSync(file);
  return {name:p.name,version:manifest.version,file:result.filename,sha256:sha256(bytes),integrity:'sha512-'+crypto.createHash('sha512').update(bytes).digest('base64')};
 });
 const verified={version:manifest.version,commit:manifest.commit,...(manifest.partial?{partial:true}:{}),packages:list};
 fs.writeFileSync(path.join(output,'verified-tarballs.json'),JSON.stringify(verified,null,2)+'\n',{flag:'wx'});
 return verified;
}
module.exports={pack,readTar,compareTarball,expectedPackages};
if(require.main===module){
 const [staging,output,licences]=process.argv.slice(2);
 if(!staging)throw Error('Usage: verify-tarballs.cjs STAGING_DIR [NEW_TARBALL_DIR] [LICENCE_FILE]');
 const tmp=fs.mkdtempSync(path.join(os.tmpdir(),'crabpot-tarballs-'));
 try{
  const v=pack({staging,output:output||path.join(tmp,'out'),licences});
  console.log('Verified '+v.packages.length+' npm tarballs');
 }finally{fs.rmSync(tmp,{recursive:true,force:true});}
}
