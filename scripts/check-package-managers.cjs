'use strict';
// Local compatibility harness; no registry publication.
const fs=require('node:fs'),path=require('node:path'),os=require('node:os'),assert=require('node:assert/strict');
const {execFileSync}=require('node:child_process');
const root=fs.mkdtempSync(path.join(os.tmpdir(),'crabpot-managers-'));
const windows=process.platform==='win32';
const managers=process.argv.slice(2);
if(!managers.length) managers.push('npm','pnpm','yarn');
const run=(cmd,args,cwd,env=process.env)=>execFileSync(windows&&['npm','pnpm','yarn'].includes(cmd)?cmd+'.cmd':cmd,args,{cwd,env,encoding:'utf8',shell:windows&&['npm','pnpm','yarn'].includes(cmd),stdio:['ignore','pipe','inherit']});
const json=(dir,obj)=>fs.writeFileSync(path.join(dir,'package.json'),JSON.stringify(obj,null,2));
try {
 const suffix=process.platform+'-'+process.arch;
 assert.ok(['linux-x64','linux-arm64','darwin-x64','darwin-arm64','win32-x64'].includes(suffix),'Unsupported host');
 const platform=path.join(root,'platform'),launcher=path.join(root,'launcher');
 fs.mkdirSync(path.join(platform,'bin'),{recursive:true});fs.mkdirSync(launcher);
 const exe=path.join(platform,'bin',windows?'crabpot.exe':'crabpot');
 run('rustc',[path.resolve(__dirname,'../tests/distribution/fixture.rs'),'-o',exe],root);
 const name='@crabpot-fixture/cli-'+suffix,version='0.0.0';
 json(platform,{name,version,private:true,os:[process.platform],cpu:[process.arch],files:['bin']});
 fs.copyFileSync(path.join(__dirname,'../packages/npm/launcher.cjs'),path.join(launcher,'launcher.cjs'));
 json(launcher,{name:'crabpot-fixture',version,private:true,bin:{'crabpot-fixture':'launcher.cjs'},files:['launcher.cjs'],optionalDependencies:{[name]:version}});
 const pack=dir=>{const r=JSON.parse(run('npm',['pack','--json','--offline','--ignore-scripts'],dir))[0];return path.join(dir,r.filename);};
 const nativeTar=pack(platform),launcherTar=pack(launcher);
 for(const manager of managers){
  assert.ok(['npm','pnpm','yarn'].includes(manager),'Unknown manager');
  const dir=path.join(root,manager);fs.mkdirSync(dir);
  fs.copyFileSync(nativeTar,path.join(dir,'native.tgz'));fs.copyFileSync(launcherTar,path.join(dir,'launcher.tgz'));
  const ver=run(manager,['--version'],dir).trim();
  const major=Number(ver.split('.')[0]);
  assert.ok(manager!=='yarn'||major===1||major>=4,'Yarn 1 or 4+ required');
  const modern=manager==='yarn'&&major>=4;
  const deps={[name]:'file:./native.tgz','crabpot-fixture':'file:./launcher.tgz'};
  json(dir,{name:'fixture-consumer',version,private:true,dependencies:deps,scripts:{smoke:'crabpot-fixture --version'},...(manager==='yarn'?{resolutions:{[name]:'file:./native.tgz'}}:{}),...(manager==='pnpm'?{pnpm:{overrides:{[name]:'file:./native.tgz'}}}:{}),...(manager==='npm'?{overrides:{[name]:'$'+name}}:{})});
  if(modern)fs.writeFileSync(path.join(dir,'.yarnrc.yml'),'nodeLinker: node-modules\nenableScripts: false\nenableNetwork: false\nenableImmutableInstalls: false\n');
  const env={...process.env,npm_config_offline:'true',npm_config_ignore_scripts:'true',YARN_ENABLE_NETWORK:'0',COREPACK_ENABLE_NETWORK:'0'};
  const args=manager==='npm'?['install','--offline','--ignore-scripts','--no-audit','--no-fund']:manager==='pnpm'?['install','--offline','--ignore-scripts']:modern?['install']:['install','--offline','--ignore-scripts','--non-interactive'];
  run(manager,args,dir,env);
  const output=run(manager,['run','smoke'],dir,env);
  assert.ok(output.split(/\r?\n/).some(line=>line.trim()==='fixture-only 0.0.0'),manager+' CLI failed');
  console.log(manager+' '+ver+': installed CLI passed');
 }
}finally{fs.rmSync(root,{recursive:true,force:true});}
