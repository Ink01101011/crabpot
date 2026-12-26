'use strict';
// The packages installed by the package managers of this machine from a registry on loopback, as a user gets them.
const test=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),http=require('node:http'),path=require('node:path'),crypto=require('node:crypto'),{spawn,spawnSync}=require('node:child_process');
const {describePackages,writePackages}=require('../../scripts/package-release.cjs');
const {ROOT,TARGETS,VERSION,tmp,writeTar}=require('./helpers.cjs');
const HERE=process.platform+'-'+process.arch,OTHER=HERE==='linux-x64'?'darwin-arm64':'linux-x64';
const options={skip:!TARGETS.some(([suffix])=>suffix===HERE)&&'no package for this system'};

// Every "compiler" is a script that says which package it came from.
async function registry(t,dir){
 const binaries=Object.fromEntries(TARGETS.map(([suffix])=>[suffix,Buffer.from('#!/bin/sh\necho '+suffix+' "$@"\n')]));
 const packages=describePackages({root:ROOT,name:'crabpot',scope:'@crabpot',version:VERSION,binaries,licences:Buffer.from('x')});
 const files=new Map(),documents=new Map(),server=http.createServer((q,r)=>{
  const name=decodeURIComponent(q.url.slice(1)),body=files.get(name)||(documents.has(name)&&JSON.stringify(documents.get(name)));
  r.statusCode=body?200:404;r.end(body||'{}');
 });
 await new Promise(done=>server.listen(0,'127.0.0.1',done));t.after(()=>server.close());
 const url='http://127.0.0.1:'+server.address().port+'/';
 for(const p of packages){
  const file=path.join(dir,p.dir+'.tgz');
  writeTar(file,Object.entries(p.files).map(([name,{bytes,mode}])=>['package/'+name,bytes,mode]));
  const bytes=fs.readFileSync(file),integrity='sha512-'+crypto.createHash('sha512').update(bytes).digest('base64');
  files.set(p.dir+'.tgz',bytes);
  documents.set(p.name,{name:p.name,'dist-tags':{latest:VERSION},versions:{[VERSION]:{...JSON.parse(p.files['package.json'].bytes),dist:{tarball:url+p.dir+'.tgz',integrity}}}});
 }
 return url;
}
async function setup(t){
 const dir=tmp(t),url=await registry(t,dir);
 const env={...process.env,HOME:dir,npm_config_registry:url,npm_config_cache:path.join(dir,'cache'),npm_config_userconfig:path.join(dir,'npmrc'),npm_config_update_notifier:'false',npm_config_audit:'false',npm_config_fund:'false',npm_config_store_dir:path.join(dir,'store'),npm_config_fetch_retries:'0'};
 const project=name=>{const d=path.join(dir,name);fs.mkdirSync(d);fs.writeFileSync(path.join(d,'package.json'),'{"name":"consumer","version":"1.0.0","private":true}');return d;};
 // Not the synchronous form: the registry answers from this process.
 const run=(cwd,command,...args)=>new Promise((done,fail)=>{
  const c=spawn(command,args,{cwd,env,stdio:['ignore','pipe','pipe']});let out='',err='';
  c.stdout.on('data',d=>{out+=d;});c.stderr.on('data',d=>{err+=d;});c.on('error',fail);c.on('close',status=>done({status,out,err}));
 });
 const ok=async(...a)=>{const r=await run(...a);assert.equal(r.status,0,r.out+r.err);return r.out;};
 const installed=d=>fs.existsSync(path.join(d,'node_modules/@crabpot'))?fs.readdirSync(path.join(d,'node_modules/@crabpot')):[];
 return {project,run,ok,installed};
}
test('npm installs the package of this system only, and .bin, npx and npm exec start it',options,async t=>{
 const {project,ok,installed}=await setup(t),d=project('a project');
 await ok(d,'npm','install','crabpot');
 assert.deepEqual(installed(d),['cli-'+HERE]);
 assert.equal(await ok(d,path.join(d,'node_modules/.bin/crabpot'),'x y'),HERE+' x y\n');
 assert.equal(await ok(d,'npx','--no','crabpot','x y'),HERE+' x y\n');
});
test('pnpm installs and starts it',{skip:options.skip||(spawnSync('pnpm',['--version']).status!==0&&'no pnpm here')},async t=>{
 const {project,ok}=await setup(t),d=project('a project');
 await ok(d,'pnpm','add','crabpot');
 assert.equal(await ok(d,'pnpm','exec','crabpot','x y'),HERE+' x y\n');
});
for(const [what,...args] of [['nested','--install-strategy=nested'],['linked','--install-strategy=linked']])test('npm installs and starts it, '+what,options,async t=>{
 const {project,ok}=await setup(t),d=project('a project');
 await ok(d,'npm','install',...args,'crabpot');
 assert.equal(await ok(d,path.join(d,'node_modules/.bin/crabpot'),'x y'),HERE+' x y\n');
});
test('npm installs and starts it for the whole system, and in a workspace',options,async t=>{
 const {project,ok}=await setup(t),d=project('a project'),prefix=path.join(d,'global');
 await ok(d,'npm','install','-g','--prefix',prefix,'crabpot');
 assert.equal(await ok(d,path.join(prefix,'bin/crabpot'),'x'),HERE+' x\n');
 const root=project('root');
 fs.mkdirSync(path.join(root,'packages/a'),{recursive:true});
 fs.writeFileSync(path.join(root,'package.json'),'{"name":"root","private":true,"workspaces":["packages/*"]}');
 fs.writeFileSync(path.join(root,'packages/a/package.json'),'{"name":"a","version":"1.0.0"}');
 await ok(root,'npm','install','-w','a','crabpot');
 assert.equal(await ok(path.join(root,'packages/a'),'npx','--no','crabpot','x'),HERE+' x\n');
});
test('pnpm installs and starts it with a flat node_modules',{skip:options.skip||(spawnSync('pnpm',['--version']).status!==0&&'no pnpm here')},async t=>{
 const {project,ok}=await setup(t),d=project('a project');
 await ok(d,'pnpm','add','--config.node-linker=hoisted','crabpot');
 assert.ok(!fs.lstatSync(path.join(d,'node_modules/crabpot')).isSymbolicLink());
 assert.equal(await ok(d,'pnpm','exec','crabpot','x y'),HERE+' x y\n');
});
test('npm install --omit=optional leaves the compiler out, and the launcher says what to do',options,async t=>{
 const {project,ok,run,installed}=await setup(t),d=project('p');
 await ok(d,'npm','install','--omit=optional','crabpot');
 assert.deepEqual(installed(d),[]);
 const r=await run(d,path.join(d,'node_modules/.bin/crabpot'));
 assert.equal(r.status,2);assert.match(r.err,/is not installed/);
 // What it says works.
 await ok(d,'npm','install','--include=optional');
 assert.equal(await ok(d,path.join(d,'node_modules/.bin/crabpot')),HERE+'\n');
});
test('a lock file made on another system installs the package of this one',options,async t=>{
 const {project,ok,installed}=await setup(t),there=project('there'),here=project('here'),[os,cpu]=OTHER.split('-');
 await ok(there,'npm','install','--os='+os,'--cpu='+cpu,...(os==='linux'?['--libc=glibc']:[]),'crabpot');
 assert.deepEqual(installed(there),['cli-'+OTHER]);
 for(const f of ['package.json','package-lock.json'])fs.copyFileSync(path.join(there,f),path.join(here,f));
 await ok(here,'npm','ci');
 assert.deepEqual(installed(here),['cli-'+HERE]);
});
test('node_modules copied from another system: the launcher says so, and its command repairs it',options,async t=>{
 const {project,ok,run}=await setup(t),d=project('p'),[os,cpu]=OTHER.split('-'),bin=path.join(d,'node_modules/.bin/crabpot');
 await ok(d,'npm','install','--os='+os,'--cpu='+cpu,...(os==='linux'?['--libc=glibc']:[]),'crabpot');
 const r=await run(d,bin);
 assert.equal(r.status,2);
 await ok(d,...r.err.trim().split('\n').at(-1).trim().split(' '));
 assert.equal(await ok(d,bin,'x'),HERE+' x\n');
});
