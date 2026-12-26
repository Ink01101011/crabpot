'use strict';
// Stage the npm packages of a release locally: one per platform and the launcher. Never publishes.
const fs=require('node:fs'),path=require('node:path'),{parseArgs}=require('node:util'),assert=require('node:assert/strict');
const {validate,requireVersion,requireNoHomePath,glibcNeeded,crateVersion,sha256}=require('./validate-native.cjs');
const LICENCES='THIRD_PARTY_LICENSES.txt';
const REPOSITORY='https://github.com/Ink01101011/crabpot';
const SCOPE='@crabpot';

const readTargets=root=>JSON.parse(fs.readFileSync(path.join(root,'config/platforms.json')));
function readLicences(root,file=path.join(root,LICENCES)){
 if(!fs.existsSync(file)||!fs.lstatSync(file).isFile()||!fs.statSync(file).size)throw Error('Missing licence file: '+LICENCES+' (every package with a binary carries it)');
 return fs.readFileSync(file);
}
// The one description of what the packages are: for each its folder, its name and every file with its exact bytes and mode.
// `binaries` maps a platform (darwin-arm64) to its bytes. The launcher comes last, as it is published.
function describePackages({root,name,scope,version,binaries,licences}){
 assert.match(name||'',/^[a-z0-9][a-z0-9-]*$/,'Bad package name');
 assert.match(scope||'',/^@[a-z0-9][a-z0-9-]*$/,'Bad scope');
 const read=(file,mode=0o644)=>({bytes:fs.readFileSync(path.join(root,file)),mode});
 const common={version,license:'MIT',homepage:REPOSITORY+'#readme',repository:{type:'git',url:'git+'+REPOSITORY+'.git'}};
 const json=o=>({bytes:Buffer.from(JSON.stringify(o,null,2)+'\n'),mode:0o644});
 const packages=Object.entries(binaries).map(([suffix,bytes])=>{
  const [os,cpu]=suffix.split('-'),linux=os==='linux';
  const packageName=scope+'/cli-'+suffix;
  return {dir:suffix,name:packageName,files:{
   'package.json':json({name:packageName,description:'The crabpot compiler for '+suffix+'. Install the package `'+name+'`, not this one.',...common,
    os:[os],cpu:[cpu],...(linux?{libc:['glibc'],crabpot:{glibc:glibcNeeded(bytes)}}:{}),
    preferUnplugged:true,files:['bin',LICENCES],publishConfig:{access:'public'}}),
   'LICENSE':read('LICENSE'),[LICENCES]:{bytes:licences,mode:0o644},'bin/crabpot':{bytes,mode:0o755}}};
 });
 const optionalDependencies=Object.fromEntries(packages.map(p=>[p.name,version]));
 return [...packages,{dir:'launcher',name,files:{
  'package.json':json({name,description:'A TypeScript and JavaScript to Python compiler, built to keep Node\'s behaviour or to refuse.',
   keywords:['typescript','javascript','python','compiler','transpiler'],...common,engines:{node:'>=20'},bin:{crabpot:'launcher.cjs'},
   files:['launcher.cjs'],optionalDependencies,publishConfig:{access:'public'}}),
  'LICENSE':read('LICENSE'),'README.md':read('packages/npm/README.md'),'launcher.cjs':read('packages/npm/launcher.cjs',0o755)}}];
}
function writePackages(output,packages){
 for(const p of packages)for(const [file,{bytes,mode}] of Object.entries(p.files)){
  const dest=path.join(output,p.dir,file);
  fs.mkdirSync(path.dirname(dest),{recursive:true});fs.writeFileSync(dest,bytes,{flag:'wx'});fs.chmodSync(dest,mode);
 }
}
// INPUT holds one folder per target triple, each with `crabpot` and the `record.json` of its build.
function stage({root,name='crabpot',scope=SCOPE,input,output,licences,only}){
 const version=crateVersion(root),text=readLicences(root,licences),all=readTargets(root);
 for(const s of only||[])assert.ok(all.some(([suffix])=>suffix===s),'Unknown platform '+s);
 const targets=only?all.filter(([suffix])=>only.includes(suffix)):all;
 const binaries={},artifacts=[],commits=new Set();
 for(const [suffix,target] of targets){
  const file=path.join(input,target,'crabpot');
  if(!fs.existsSync(file)||!fs.lstatSync(file).isFile())throw Error('Missing binary: '+file);
  const bytes=fs.readFileSync(file),sha=sha256(bytes);
  validate(target,bytes);requireVersion(bytes,version);requireNoHomePath(bytes);
  const record=JSON.parse(fs.readFileSync(path.join(input,target,'record.json')));
  assert.equal(record.schemaVersion,1);
  assert.equal(record.target,target,'The build record is of another target than '+target);
  assert.equal(record.version,version,'The build record of '+target+' is of another version');
  assert.equal(record.sha256,sha,'The build record is not of this binary: '+file);
  assert.match(record.commit,/^[a-f0-9]{40}$/);commits.add(record.commit);
  binaries[suffix]=bytes;
  artifacts.push({target,file:suffix+'/bin/crabpot',sha256:sha,rustc:record.rustc,builder:record.builder});
 }
 assert.equal(commits.size,1,'The binaries were built from different commits: '+[...commits].join(', '));
 const packages=describePackages({root,name,scope,version,binaries,licences:text});
 fs.mkdirSync(output);
 writePackages(output,packages);
 const manifest={schemaVersion:1,name,scope,version,commit:[...commits][0],...(only?{partial:true}:{}),artifacts};
 fs.writeFileSync(path.join(output,'manifest.json'),JSON.stringify(manifest,null,2)+'\n');
 return manifest;
}
module.exports={stage,describePackages,writePackages,readTargets,readLicences,LICENCES};
if(require.main===module){
 const {values:v}=parseArgs({options:{scope:{type:'string'},input:{type:'string'},output:{type:'string'},name:{type:'string'},licences:{type:'string'},only:{type:'string'}}});
 if(!v.input||!v.output)throw Error('Usage: package-release.cjs --input DIR --output NEW_DIR [--scope '+SCOPE+'] [--name crabpot] [--licences FILE] [--only darwin-arm64,...]\n--only is for trying a package out: the release gate refuses such a folder.');
 const m=stage({root:path.resolve(__dirname,'..'),...v,only:v.only&&v.only.split(',')});
 console.log('Staged '+m.artifacts.length+' platform packages under '+m.scope+' and the launcher, version '+m.version+', commit '+m.commit);
}
