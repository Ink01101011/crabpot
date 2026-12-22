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
const compiler=fs.existsSync('Cargo.toml');
if(!compiler || !fs.existsSync('Cargo.lock')) throw Error('Root compiler manifest and lockfile required');
{
 run('cargo',['fmt','--all','--','--check']);
 if(mode!=='quick'){
 run('cargo',['clippy','--locked','--all-targets','--all-features','--','-D','warnings']);
 // tests/dr_unidata.rs checks the Unicode 17.0 tables against a Python 3.15 and FAILS without one (J105-PYX):
 // CRABPOT_B3_PYTHON, default python3.15 on PATH. tests/dr_core_unicode.rs holds the core to Node on the floor of
 // Requires-Python too and FAILS without one (J105-PY2): CRABPOT_FLOOR_PYTHON, default python3.11 on PATH.
 run('cargo',['test','--locked','--all-features'],{env:{...process.env,CRABPOT_B3_PYTHON:process.env.CRABPOT_B3_PYTHON||'python3.15',CRABPOT_FLOOR_PYTHON:process.env.CRABPOT_FLOOR_PYTHON||'python3.11'}});
 }
}
if(mode!=='quick'){
 // The corpus gate (J105-CG3, docs/corpus/README.md): the per-PR rows G1-G7b against tests/corpus/baseline.json.
 // Members need clones: CRABPOT_CORPUS_REPOS=bantamkit=PATH,ex-workflow=PATH,ex-flow=PATH,exsorted=PATH (a member without
 // a clone is skipped with a warning here; the CI job requires them). CRABPOT_PYTHON is the gate Python (3.12.13);
 // CRABPOT_B3_PYTHON (default python3.15 on PATH) runs scripts/adlc-b3-closure.py, which insists on 3.15.
 run('cargo',['build','--locked','--bin','crabpot']);
 const corpusTmp=fs.mkdtempSync(path.join(os.tmpdir(),'crabpot-corpus-'));
 try{
 const gateArgs=['-I','scripts/corpus/gate.py','--crabpot',path.resolve('target','debug',process.platform==='win32'?'crabpot.exe':'crabpot'),'--work',path.join(corpusTmp,'work'),'--members','auto'];
 if(process.env.CRABPOT_PYTHON) gateArgs.push('--python',process.env.CRABPOT_PYTHON);
 run(python,gateArgs);
 } finally {fs.rmSync(corpusTmp,{recursive:true,force:true});}
}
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
