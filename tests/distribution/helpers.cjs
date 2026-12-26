'use strict';
// What the packaging tests share. The binaries here are synthetic: the right header and texts and nothing that runs.
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),zlib=require('node:zlib'),{execFileSync}=require('node:child_process');
const {sha256,checkout}=require('../../scripts/validate-native.cjs');
const ROOT=path.resolve(__dirname,'../..');
const TARGETS=require('../../config/platforms.json');
const VERSION='3.4.5',RUST='1.2.3';

function tmp(t){
 const dir=fs.mkdtempSync(path.join(os.tmpdir(),'crabpot dist-'));
 t.after(()=>fs.rmSync(dir,{recursive:true,force:true}));
 return dir;
}
function fakeBinary(target,{version=VERSION,glibc='2.34'}={}){
 const head=Buffer.alloc(64),arm=target.startsWith('aarch64');
 let texts='\0crabpot '+version+'\n';
 if(target.includes('linux')){
  head.set([127,69,76,70,2,1,1]);head.writeUInt16LE(3,16);head.writeUInt16LE(arm?183:62,18);
  texts+=(arm?'/lib/ld-linux-aarch64.so.1':'/lib64/ld-linux-x86-64.so.2')+'\0GLIBC_2.17\0GLIBC_'+glibc+'\0';
 }else{head.writeUInt32LE(0xfeedfacf,0);head.writeUInt32LE(arm?0x0100000c:0x01000007,4);head.writeUInt32LE(2,12);}
 return Buffer.concat([head,Buffer.from(texts)]);
}
function git(root,...args){
 const env=Object.fromEntries(Object.entries(process.env).filter(([k])=>!k.startsWith('GIT_')));
 return execFileSync('git',['-C',root,'-c','user.name=t','-c','user.email=t@example.com','-c','commit.gpgsign=false','-c','core.hooksPath=/dev/null',...args],{encoding:'utf8',env,stdio:['ignore','pipe','pipe']});
}
function commit(root){git(root,'add','-A');git(root,'commit','-qm','x');}
// A small repository with the files the packaging reads.
function fakeRepository(dir){
 for(const f of ['config/platforms.json','packages/npm/launcher.cjs','packages/npm/README.md','LICENSE']){
  fs.mkdirSync(path.join(dir,path.dirname(f)),{recursive:true});fs.copyFileSync(path.join(ROOT,f),path.join(dir,f));
 }
 fs.writeFileSync(path.join(dir,'Cargo.toml'),'[package]\nname = "crabpot"\nversion = "'+VERSION+'"\n\n[dependencies]\nx = { version = "9.9.9" }\n');
 fs.writeFileSync(path.join(dir,'Cargo.lock'),'lock\n');
 fs.writeFileSync(path.join(dir,'THIRD_PARTY_LICENSES.txt'),'Licences\n\nCargo.lock sha256: '+sha256(Buffer.from('lock\n'))+'\nRust: '+RUST+'\n');
 git(dir,'init','-q');commit(dir);
 return dir;
}
function writeInput(dir,root,targets=TARGETS.map(([,target])=>target)){
 for(const target of targets){
  const bytes=fakeBinary(target);
  fs.mkdirSync(path.join(dir,target),{recursive:true});
  fs.writeFileSync(path.join(dir,target,'crabpot'),bytes);
  fs.writeFileSync(path.join(dir,target,'record.json'),JSON.stringify({schemaVersion:1,commit:checkout(root).commit,target,version:VERSION,sha256:sha256(bytes),rustc:'rustc '+RUST+' (x)',builder:'test'}));
 }
 return dir;
}
const editJson=(file,change)=>{const o=JSON.parse(fs.readFileSync(file));change(o);fs.writeFileSync(file,JSON.stringify(o));};
// A tarball with exactly these entries: [name, bytes, mode, type].
function writeTar(file,entries){
 const blocks=entries.flatMap(([name,bytes,mode=0o644,type='0'])=>{
  const h=Buffer.alloc(512);
  h.write(name,0);h.write(mode.toString(8).padStart(7,'0'),100);h.write(bytes.length.toString(8).padStart(11,'0'),124);h.write(type,156);h.write('ustar\x0000',257);
  h.fill(' ',148,156);h.write(h.reduce((a,b)=>a+b,0).toString(8).padStart(6,'0')+'\0 ',148);
  return [h,bytes,Buffer.alloc((512-bytes.length%512)%512)];
 });
 fs.writeFileSync(file,zlib.gzipSync(Buffer.concat([...blocks,Buffer.alloc(1024)])));
}
module.exports={ROOT,TARGETS,VERSION,RUST,tmp,fakeBinary,fakeRepository,writeInput,editJson,writeTar,commit};
