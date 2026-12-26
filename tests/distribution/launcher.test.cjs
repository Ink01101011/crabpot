'use strict';
const test=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),{spawn,spawnSync}=require('node:child_process'),{once}=require('node:events');
const {ROOT,tmp}=require('./helpers.cjs');
const HERE=process.platform+'-'+process.arch;

// An installed launcher whose "compiler" is the given Node program.
function install(t,program,{version='1.0.0',platform={},suffix=HERE}={}){
 const modules=path.join(tmp(t),'node_modules'),launcher=path.join(modules,'crabpot'),cli=path.join(modules,'@crabpot/cli-'+suffix);
 fs.mkdirSync(launcher,{recursive:true});fs.mkdirSync(path.join(modules,'.bin'));
 fs.copyFileSync(path.join(ROOT,'packages/npm/launcher.cjs'),path.join(launcher,'launcher.cjs'));fs.chmodSync(path.join(launcher,'launcher.cjs'),0o755);
 const optionalDependencies=Object.fromEntries(['darwin-arm64','darwin-x64','linux-arm64','linux-x64'].map(s=>['@crabpot/cli-'+s,version]));
 fs.writeFileSync(path.join(launcher,'package.json'),JSON.stringify({name:'crabpot',version,optionalDependencies}));
 fs.symlinkSync('../crabpot/launcher.cjs',path.join(modules,'.bin/crabpot'));
 if(program!==null){
  fs.mkdirSync(path.join(cli,'bin'),{recursive:true});
  fs.writeFileSync(path.join(cli,'package.json'),JSON.stringify({version,...platform}));
  fs.writeFileSync(path.join(cli,'bin/crabpot'),'#!'+process.execPath+'\n'+program,{mode:0o755});
 }
 return path.join(modules,'.bin/crabpot');
}
// The launcher as if on another system: only what it reads of `process` is replaced.
function pretend(t,bin,platform,arch,glibc){
 const file=path.join(tmp(t),'pretend.cjs');
 fs.writeFileSync(file,`Object.defineProperty(process,'platform',{value:${JSON.stringify(platform)}});Object.defineProperty(process,'arch',{value:${JSON.stringify(arch)}});
Object.defineProperty(process,'report',{value:{getReport:()=>({header:{glibcVersionRuntime:${JSON.stringify(glibc)}}})}});`);
 return spawnSync(process.execPath,['-r',file,bin],{encoding:'utf8'});
}
test('arguments, stdin, stdout, stderr and the exit status pass through, from a path with a space, by a link',t=>{
 const bin=install(t,`process.stdout.write(JSON.stringify(process.argv.slice(2)));process.stderr.write('err');process.stdin.pipe(process.stdout);process.exitCode=7;`);
 assert.match(bin,/ /);
 const args=['a b','','$HOME','"q"',"it's",'*','--x=ปู','a\nb'];
 const r=spawnSync(bin,args,{input:'from stdin',encoding:'utf8'});
 assert.deepEqual([r.stdout,r.stderr,r.status,r.signal],[JSON.stringify(args)+'from stdin','err',7,null]);
});
const WAITS=`let n=0;for(const s of ['SIGTERM','SIGINT','SIGHUP'])process.on(s,()=>{n++;console.log(s);if(n===1)setTimeout(()=>process.exit(3),400);});setInterval(()=>{},1000);console.log('ready');`;
async function started(bin,options){
 const child=spawn(bin,[],{stdio:['ignore','pipe','inherit'],...options});let out='';
 child.stdout.setEncoding('utf8').on('data',d=>{out+=d;});
 while(!out.includes('ready\n'))await once(child.stdout,'data');
 return {child,end:async()=>{const [status,signal]=await once(child,'close');return [out.replace('ready\n',''),status,signal];}};
}
for(const signal of ['SIGTERM','SIGHUP','SIGINT'])test(signal+' to the launcher alone reaches the compiler, and its answer comes back',async t=>{
 const {child,end}=await started(install(t,WAITS));
 child.kill(signal);
 assert.deepEqual(await end(),[signal+'\n',3,null]);
});
test('Ctrl-C (SIGINT to the whole group) ends a compiler that does not handle it, and the launcher ends by the signal too',async t=>{
 const {child,end}=await started(install(t,`setInterval(()=>{},1000);console.log('ready');`),{detached:true});
 process.kill(-child.pid,'SIGINT');
 assert.deepEqual(await end(),['',null,'SIGINT']);
});
for(const signal of ['SIGTERM','SIGKILL','SIGPIPE'])test('a compiler that ends by '+signal+' ends the launcher the same way',t=>{
 const r=spawnSync(install(t,`process.on('SIGPIPE',()=>{});process.removeAllListeners('SIGPIPE');process.kill(process.pid,'${signal}');setTimeout(()=>{},5000);`));
 // Node ignores SIGPIPE for itself, so there the launcher answers as a shell does.
 assert.ok(r.signal===signal||(signal==='SIGPIPE'&&r.status===141),JSON.stringify([r.signal,r.status]));
});
test('a missing platform package: exit 2 and what to do',t=>{
 const r=spawnSync(install(t,null),['--version'],{encoding:'utf8'});
 assert.equal(r.status,2);
 assert.match(r.stderr,new RegExp('@crabpot/cli-'+HERE+' is not installed'));
 assert.match(r.stderr,/--omit=optional/);assert.match(r.stderr,/another system/);assert.ok(r.stderr.includes('npm install @crabpot/cli-'+HERE+'@1.0.0'));
});
test('a platform package of another version, or without its binary: exit 2',t=>{
 let r=spawnSync(install(t,'',{platform:{version:'0.9.0'}}),{encoding:'utf8'});
 assert.equal(r.status,2);assert.match(r.stderr,/is version 0\.9\.0 but crabpot is 1\.0\.0/);
 const bin=install(t,'');fs.rmSync(path.join(path.dirname(bin),'../@crabpot/cli-'+HERE,'bin/crabpot'));
 r=spawnSync(bin,{encoding:'utf8'});
 assert.equal(r.status,2);assert.match(r.stderr,/cannot start/);
});
test('Windows, musl, an old glibc and an unknown processor are refused in words',t=>{
 const bin=install(t,`console.log('ran')`,{suffix:'linux-x64',platform:{crabpot:{glibc:'2.34'}}});
 const refused=(r,message)=>{assert.equal(r.status,2);assert.match(r.stderr,message);assert.match(r.stderr,/cargo install --locked --git \S+ --tag v1\.0\.0 crabpot/);assert.equal(r.stdout,'');};
 refused(pretend(t,bin,'win32','x64'),/no ready-made compiler for Windows/);
 refused(pretend(t,bin,'freebsd','x64'),/no ready-made compiler for freebsd-x64/);
 refused(pretend(t,bin,'linux','x64',undefined),/musl/);
 refused(pretend(t,bin,'linux','x64','2.31'),/needs glibc 2\.34 or newer and this system has 2\.31/);
 for(const glibc of ['2.34','2.100','3.0'])assert.equal(pretend(t,bin,'linux','x64',glibc).stdout,'ran\n',glibc);
});
// A launcher in `at` (a path that ends in node_modules/crabpot) below a new folder, and a platform package, which says its folder, in each of `places`.
function layout(t,at,places){
 const dir=fs.realpathSync(tmp(t)),bin=path.join(dir,at,'launcher.cjs'),name='@crabpot/cli-'+HERE;
 fs.mkdirSync(path.join(dir,at),{recursive:true});fs.copyFileSync(path.join(ROOT,'packages/npm/launcher.cjs'),bin);
 fs.writeFileSync(path.join(dir,at,'package.json'),JSON.stringify({name:'crabpot',version:'1.0.0',optionalDependencies:{[name]:'1.0.0'}}));
 for(const place of places){
  const cli=path.join(dir,place,name);
  fs.mkdirSync(path.join(cli,'bin'),{recursive:true});fs.writeFileSync(path.join(cli,'package.json'),'{"version":"1.0.0"}');
  fs.writeFileSync(path.join(cli,'bin/crabpot'),'#!'+process.execPath+'\nconsole.log('+JSON.stringify(place)+')',{mode:0o755});
 }
 return {dir,run:(env={},...node)=>spawnSync(process.execPath,[...node,bin],{encoding:'utf8',cwd:dir,env:{...process.env,HOME:dir,...env}})};
}
for(const [what,at,place] of [
 ['beside the launcher (npm, yarn, pnpm hoisted)','p/node_modules/crabpot','p/node_modules'],
 ['inside the launcher (npm -g, nested)','lib/node_modules/crabpot','lib/node_modules/crabpot/node_modules'],
 ['in a store (pnpm)','p/node_modules/.pnpm/crabpot@1.0.0/node_modules/crabpot','p/node_modules/.pnpm/crabpot@1.0.0/node_modules'],
 ['above a nested launcher','p/node_modules/a/node_modules/crabpot','p/node_modules'],
 ['above a launcher nested in a scoped package','p/node_modules/@s/a/node_modules/crabpot','p/node_modules'],
])test('the platform package '+what+' is started, whatever lies further out',t=>{
 const {dir,run}=layout(t,at,[place,'node_modules','.node_modules','np']);
 const r=run({NODE_PATH:path.join(dir,'np')});
 assert.deepEqual([r.stdout,r.stderr,r.status],[place+'\n','',0]);
});
test('a platform package outside the installation is not started: a parent folder, NODE_PATH, the home folder',t=>{
 for(const at of ['p/node_modules/crabpot','p/node_modules/a/node_modules/crabpot','p/node_modules/.pnpm/crabpot@1.0.0/node_modules/crabpot','p/crabpot']){
  const {dir,run}=layout(t,at,['node_modules','.node_modules','.node_libraries','np',...(at==='p/crabpot'?['p']:[])]);
  const r=run({NODE_PATH:path.join(dir,'np')});
  assert.deepEqual([r.stdout,r.status],['',2],at);assert.match(r.stderr,/is not installed/);
 }
});
test('under Plug\'n\'Play the project\'s map answers, through require.resolve',t=>{
 const {dir,run}=layout(t,'cache/node_modules/crabpot',['unplugged']),map=path.join(dir,'pnp.cjs');
 // What .pnp.cjs does to Node, as far as the launcher sees it.
 fs.writeFileSync(map,`Object.defineProperty(process,'versions',{value:{...process.versions,pnp:'3'}});const M=require('module'),f=M._resolveFilename;
M._resolveFilename=function(q,...r){return q.startsWith('@crabpot/')?require('path').join(${JSON.stringify(path.join(dir,'unplugged'))},q):f.call(this,q,...r)};`);
 const r=run({},'-r',map);
 assert.deepEqual([r.stdout,r.stderr],['unplugged\n','']);
});
