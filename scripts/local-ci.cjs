'use strict';
const fs=require('node:fs'), path=require('node:path'), os=require('node:os');
const {spawnSync}=require('node:child_process');
process.chdir(path.resolve(__dirname,'..'));
const mode=process.argv[2];
if(!['quick','full','release'].includes(mode)) throw Error('Unknown mode');
const run=(cmd,args,opts={})=>{
 const r=spawnSync(cmd,args,{stdio:'inherit',...opts});
 if(r.error) throw r.error;
 if(r.status!==0) throw Error(cmd+' failed: '+r.status);
};
if(mode==='release') require('./release-gate.cjs').requireReleaseReady();
const python=process.platform==='win32'?'python':'python3';
for(const file of ['README.md','ROADMAP.md','LICENSE']) if(!fs.statSync(file).size) throw Error('Empty '+file);
run(python,['-c','import xml.etree.ElementTree as E; E.parse("assets/logo.svg")']);
run(process.execPath,['--test','tests/distribution/package-release.test.cjs']);
const compilerRoot=fs.existsSync('Cargo.toml')?'.':'prototype';
const compiler=fs.existsSync(path.join(compilerRoot,'Cargo.toml'));
if(compiler) {
 if(!fs.existsSync(path.join(compilerRoot,'Cargo.lock'))) throw Error('Cargo.lock required');
 run('cargo',['fmt','--all','--','--check'],{cwd:compilerRoot});
 if(mode!=='quick'){
 run('cargo',['clippy','--locked','--all-targets','--all-features','--','-D','warnings'],{cwd:compilerRoot});
 run('cargo',['test','--locked','--all-features'],{cwd:compilerRoot});
 }
} else console.log('Compiler not imported; compiler checks skipped.');
run(process.execPath,['--test','tests/distribution/provenance.test.cjs']);
run(process.execPath,['--test','tests/distribution/release-gate.test.cjs']);
if(mode==='quick') process.exit(0);
run(process.execPath,['--test','tests/distribution/tarballs.test.cjs']);
const host=spawnSync('rustc',['-vV'],{encoding:'utf8'});
if(host.error || host.status!==0) throw Error('rustc required');
const target=host.stdout.match(/^host: (.+)$/m)?.[1]?.trim();
if(!target) throw Error('Cannot determine Rust host');
const binary=process.platform==='win32'?'crabpot.exe':'crabpot';
if(mode==='release'){
 if(!compiler) throw Error('Compiler not imported; release blocked');
 run('cargo',['build','--locked','--release','--target',target,'--bin','crabpot']);
 const exe=path.resolve('target',target,'release',binary);
 run(exe,['--version']);
 run(python,['scripts/archive-artifact.py',target,exe,'dist']);
} else {
 const tmp=fs.mkdtempSync(path.join(os.tmpdir(),'crabpot-local-'));
 try{
 const exe=path.join(tmp,binary);
 run('rustc',['tests/distribution/fixture.rs','-o',exe]);
 const result=spawnSync(exe,['--version'],{encoding:'utf8'});
 if(result.status!==0 || result.stdout.trim()!=='fixture-only 0.0.0') throw Error('Fixture execution failed');
 run(process.execPath,['scripts/package-fixture.cjs',exe]);
 run(python,['scripts/archive-artifact.py',target,exe,path.join(tmp,'dist')]);
 } finally {fs.rmSync(tmp,{recursive:true,force:true});}
}
