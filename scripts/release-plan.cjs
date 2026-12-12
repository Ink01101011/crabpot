'use strict';
// Local package preflight. Never publishes.
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict');
const {execFileSync}=require('node:child_process');
const [dir,version,name,scope,output]=process.argv.slice(2);
assert.ok(dir&&name&&scope&&output&&/^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/.test(version||''),'Usage: release-plan.cjs STAGING VERSION NAME @SCOPE NEW_VERIFIED_DIR');
assert.match(name,/^[a-z0-9][a-z0-9-]*$/);assert.match(scope,/^@[a-z0-9][a-z0-9-]*$/);
assert.ok(!/fixture|test/.test(name+' '+scope)&&version!=='0.0.0','Fixture/test names forbidden');
const gate=require('./release-gate.cjs');
gate.requireReleaseReady();
gate.checkStaging(dir);
const suffixes=require('../config/platforms.json').map(([suffix])=>suffix);
const entries=suffixes.map(s=>({dir:s,name:scope+'/cli-'+s})).concat({dir:'launcher',name});
for(const e of entries){
 const p=JSON.parse(fs.readFileSync(path.join(dir,e.dir,'package.json')));
 assert.equal(p.name,e.name);assert.equal(p.version,version);assert.equal(p.private,undefined);
 assert.equal(p.publishConfig?.access,'public');
}
execFileSync(process.execPath,[path.join(__dirname,'verify-tarballs.cjs'),dir,output],{stdio:'inherit'});
const verified=JSON.parse(fs.readFileSync(path.join(output,'verified-tarballs.json')));
for(const e of entries){const p=verified.packages.find(p=>p.name===e.name&&p.version===version);assert.ok(p);Object.assign(e,p);}
console.log(JSON.stringify({version,tag:version.includes('-')?'next':'latest',registry:'https://registry.npmjs.org/',publishOrder:entries},null,2));
