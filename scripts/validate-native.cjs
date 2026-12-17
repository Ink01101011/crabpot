'use strict';
const fs=require('node:fs'),assert=require('node:assert/strict');
function validate(target,b){
 assert.ok(Buffer.isBuffer(b)&&b.length>=64,'Truncated binary');
 const arm=target.startsWith('aarch64');
 if(target.endsWith('linux-gnu')){
  assert.equal(b.subarray(0,4).toString('hex'),'7f454c46');
  assert.equal(b[4],2);assert.equal(b[5],1);assert.equal(b[6],1);
  assert.ok([2,3].includes(b.readUInt16LE(16)));
  assert.equal(b.readUInt16LE(18),arm?183:62);
 }else if(target.endsWith('apple-darwin')){
  assert.equal(b.readUInt32LE(0),0xfeedfacf);
  assert.equal(b.readUInt32LE(4),arm?0x0100000c:0x01000007);
  assert.equal(b.readUInt32LE(12),2);
 }else if(target==='x86_64-pc-windows-msvc'){
  assert.equal(b.toString('ascii',0,2),'MZ');
  const off=b.readUInt32LE(60);assert.ok(off>=64&&off+26<=b.length);
  assert.equal(b.readUInt32LE(off),0x4550);assert.equal(b.readUInt16LE(off+4),0x8664);
  assert.equal(b.readUInt16LE(off+24),0x20b);
 }else throw Error('Unsupported target');
}
module.exports=validate;
if(require.main===module){const [target,file]=process.argv.slice(2);validate(target,fs.readFileSync(file));console.log('Native header matches target; not proof of executable behavior or provenance.');}
