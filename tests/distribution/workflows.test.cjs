'use strict';
const test=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
const {ROOT}=require('./helpers.cjs');
test('every action of the workflows is named by its commit, with its version beside it',()=>{
 const dir=path.join(ROOT,'.github/workflows');let n=0;
 for(const f of fs.readdirSync(dir))for(const line of fs.readFileSync(path.join(dir,f),'utf8').split('\n').filter(l=>/^\s*(- )?uses:/.test(l))){
  n++;assert.match(line,/uses: [\w-]+\/[\w./-]+@[0-9a-f]{40} # v\d+\.\d+\.\d+$/,f);
 }
 assert.ok(n>10);
});
