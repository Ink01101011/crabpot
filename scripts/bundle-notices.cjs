'use strict';
// Prepare a deterministic notice bundle from explicitly inventoried files.
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),assert=require('node:assert/strict');
function bundle(source,output,entries){
 assert.ok(Array.isArray(entries)&&entries.length>0);
 const names=new Set();
 const files=entries.map(e=>{
  assert.match(e.file,/^[A-Za-z0-9][A-Za-z0-9._-]*\.txt$/);
  assert.ok(!names.has(e.file.toLowerCase()));names.add(e.file.toLowerCase());
  assert.ok(!/^(con|prn|aux|nul|com[1-9]|lpt[1-9])\./i.test(e.file),'Reserved Windows filename');
  assert.match(e.sha256,/^[a-f0-9]{64}$/);
  const p=path.join(source,e.file);assert.ok(fs.lstatSync(p).isFile());
  const bytes=fs.readFileSync(p);assert.ok(bytes.length);
  assert.equal(crypto.createHash('sha256').update(bytes).digest('hex'),e.sha256);
  return {name:e.file,bytes};
 }).sort((a,b)=>a.name.localeCompare(b.name,'en'));
 fs.mkdirSync(output);
 try{for(const f of files)fs.writeFileSync(path.join(output,f.name),f.bytes,{flag:'wx'});}
 catch(e){fs.rmSync(output,{recursive:true,force:true});throw e;}
}
module.exports=bundle;
if(require.main===module){const [source,output,inventory]=process.argv.slice(2);bundle(source,output,JSON.parse(fs.readFileSync(inventory)));}
