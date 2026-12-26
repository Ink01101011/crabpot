'use strict';
// Two jobs. `bundle`: copy explicitly inventoried notice files into a new folder. `licenses`: write
// THIRD_PARTY_LICENSES.txt, the licence texts a binary release must carry (docs/release/dependency-licences.md):
//   node scripts/bundle-notices.cjs licenses          (needs the crate sources: `cargo fetch --locked` once)
//   node scripts/bundle-notices.cjs licenses --check  (writes nothing; fails when the committed file is stale)
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),assert=require('node:assert/strict');
const {spawnSync}=require('node:child_process');
const sha256=b=>crypto.createHash('sha256').update(b).digest('hex');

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
  assert.equal(sha256(bytes),e.sha256);
  return {name:e.file,bytes};
 }).sort((a,b)=>a.name.localeCompare(b.name,'en'));
 fs.mkdirSync(output);
 try{for(const f of files)fs.writeFileSync(path.join(output,f.name),f.bytes,{flag:'wx'});}
 catch(e){fs.rmSync(output,{recursive:true,force:true});throw e;}
}

const ROOT=path.resolve(__dirname,'..');
const OUTPUT='THIRD_PARTY_LICENSES.txt';
const VENDOR='LICENSES/third-party';
const TARGETS=['aarch64-apple-darwin','x86_64-apple-darwin','aarch64-unknown-linux-gnu','x86_64-unknown-linux-gnu'];
// The toolchain whose standard library LICENSES/third-party/rust*/ describes.
const RUST='1.100.1';
// Declared expression -> the choice recorded here and the licence files it takes. A new expression is an error:
// somebody has to read it.
const MIT=[/^LICENSE[-.]MIT$/,/^LICENSE$/];
const CHOICES={
 'MIT':['MIT',[MIT]],
 'MIT OR Apache-2.0':['MIT',[MIT]],
 'Apache-2.0 OR MIT':['MIT',[MIT]],
 'Apache-2.0/MIT':['MIT',[MIT]],
 'MIT/Apache-2.0':['MIT',[MIT]],
 'Unlicense OR MIT':['MIT',[MIT]],
 'Unicode-3.0':['Unicode-3.0',[[/^LICENSE$/]]],
 '(MIT OR Apache-2.0) AND Unicode-3.0':['MIT AND Unicode-3.0',[MIT,[/^LICENSE-UNICODE$/]]],
 'Apache-2.0 WITH LLVM-exception OR BSL-1.0':['Apache-2.0 WITH LLVM-exception',[[/^LICENSE-Apache2-LLVM$/]]],
};

const read=(root,file)=>fs.readFileSync(path.join(root,file),'utf8').replace(/\r\n/g,'\n');
const clean=text=>text.replace(/^\uFEFF/,'').replace(/\r\n/g,'\n').replace(/[ \t]+$/gm,'').replace(/^\n+|\n+$/g,'');
const byName=(a,b)=>a.name<b.name?-1:a.name>b.name?1:a.version<b.version?-1:a.version>b.version?1:0;

// Cargo.lock's registry packages, without cargo.
function lockedCrates(root){
 return read(root,'Cargo.lock').split('[[package]]').slice(1).filter(b=>/^source = /m.test(b))
  .map(b=>({name:b.match(/^name = "(.+)"$/m)[1],version:b.match(/^version = "(.+)"$/m)[1]})).sort(byName);
}

// The runtime's own notices, without the section on the test corpus, which no artifact holds.
function runtimeNotices(root){
 const all=read(root,'THIRD_PARTY_NOTICES.md'),end=all.indexOf('\n## Test corpus (not distributed)');
 assert.ok(end>0,'THIRD_PARTY_NOTICES.md: the "Test corpus" section moved');
 return clean(all.slice(0,end));
}

// The committed texts that no crate package holds, each with the URL and commit it came from.
function vendored(root){
 return JSON.parse(read(root,VENDOR+'/sources.json')).map(s=>{
  const content=read(root,VENDOR+'/'+s.file);// read() undoes a CRLF checkout
  assert.equal(sha256(content),s.sha256,`${VENDOR}/${s.file} is not the file recorded in sources.json`);
  return {...s,text:clean(content)};
 });
}

function metadata(root,target){
 const r=spawnSync('cargo',['metadata','--locked','--offline','--format-version','1','--filter-platform',target],
  {cwd:root,encoding:'utf8',maxBuffer:64*1024*1024});
 if(r.error) throw r.error;
 if(r.status!==0){
  const e=Error(`cargo metadata --locked --offline (${target}) failed; run \`cargo fetch --locked\` once.\n${r.stderr}`);
  if(/no matching package named|failed to download|make an HTTP request/.test(r.stderr)) e.code='NO_CRATE_SOURCES';
  throw e;
 }
 return JSON.parse(r.stdout);
}

// What each shipped target links: normal dependencies only, so no build script's and no procedural macro's.
function linkedCrates(root){
 const linked=new Map();
 for(const target of TARGETS){
  const m=metadata(root,target),packages=new Map(m.packages.map(p=>[p.id,p])),nodes=new Map(m.resolve.nodes.map(n=>[n.id,n]));
  const seen=new Set(),todo=[m.resolve.root];
  while(todo.length){
   for(const d of nodes.get(todo.pop()).deps){
    const p=packages.get(d.pkg);
    if(seen.has(d.pkg)||!d.dep_kinds.some(k=>k.kind===null)||p.targets.some(t=>t.kind.includes('proc-macro'))) continue;
    seen.add(d.pkg);todo.push(d.pkg);linked.set(d.pkg,p);
   }
  }
 }
 return [...linked.values()].sort(byName);
}

function crateTexts(crate,extra){
 const id=`${crate.name} ${crate.version}`,choice=CHOICES[crate.license];
 assert.ok(choice,`${id}: no recorded choice for the licence "${crate.license}"`);
 const [chosen,wanted]=choice,dir=path.dirname(crate.manifest_path),files=fs.readdirSync(dir).sort();
 let picked=wanted.map(patterns=>patterns.map(p=>files.find(f=>p.test(f))).find(Boolean));
 let texts;
 if(picked.every(Boolean)){
  // A separate copyright statement goes with the licence text.
  picked=picked.concat(files.filter(f=>/^(COPYRIGHT|COPYING)$/.test(f)&&/^\s*copyright\s/im.test(read(dir,f))));
  texts=picked.map(f=>clean(read(dir,f)));
 } else {
  const use=crate.name==='oxc_index'?'oxc-index':crate.name.startsWith('oxc_')?'oxc':null;
  const sources=extra.filter(s=>s.use===use);
  assert.ok(sources.length,`${id}: no licence text, neither in the crate nor in ${VENDOR}`);
  const vcs=path.join(dir,'.cargo_vcs_info.json');
  assert.equal(JSON.parse(fs.readFileSync(vcs,'utf8')).git.sha1,sources[0].commit,
   `${id}: the texts in ${VENDOR} are from another commit than this version; fetch them again`);
  texts=sources.map(s=>s.text);
 }
 return {name:crate.name,version:crate.version,declared:crate.license,chosen,authors:crate.authors,texts};
}

function render(root){
 const extra=vendored(root),crates=linkedCrates(root).map(c=>crateTexts(c,extra));
 const texts=new Map();// text -> {id, users}
 const use=(text,user)=>{
  if(!texts.has(text)) texts.set(text,{id:`T${texts.size+1}`,users:[]});
  const t=texts.get(text);t.users.push(user);return t.id;
 };
 const rows=crates.map(c=>{
  const ids=c.texts.map(t=>use(t,`${c.name} ${c.version}`));
  return `${c.name} ${c.version}\n  licence: ${c.chosen}${c.chosen===c.declared?'':` (offered: ${c.declared})`}\n`+
   (c.authors.length?`  authors: ${c.authors.join(', ')}\n`:'')+`  text: ${ids.join(', ')}`;
 });
 const std=extra.filter(s=>s.use==='std'||s.use==='std-crate').map(s=>{
  const who=s.use==='std-crate'?`${s.name} ${s.version} (in the Rust standard library)`:`Rust standard library ${RUST}: ${path.basename(s.file,'.txt')}`;
  const id=use(s.text,who);
  return s.use==='std-crate'?`${s.name} ${s.version}\n  licence: ${s.licence}\n  text: ${id}`:`${path.basename(s.file,'.txt')}\n  text: ${id}`;
 });
 const here=new Set(crates.map(c=>`${c.name} ${c.version}`));
 const rest=lockedCrates(root).map(c=>`${c.name} ${c.version}`).filter(c=>!here.has(c));
 const section=(title,body)=>`${'='.repeat(78)}\n${title}\n${'='.repeat(78)}\n\n${body}\n`;
 return [
  'Third-party licences of the crabpot binary\n\n'+
  'Generated by `node scripts/bundle-notices.cjs licenses`; do not edit. A statement of what is linked and of the\n'+
  'texts that come with it, not legal advice. The T numbers point to the texts in the last section.\n\n'+
  `Cargo.lock sha256: ${sha256(read(root,'Cargo.lock'))}\nTargets: ${TARGETS.join(', ')}\nRust: ${RUST}\n`,
  section(`Linked crates (${crates.length})`,rows.join('\n\n')),
  section(`In Cargo.lock and not linked: build time only, or other targets (${rest.length})`,rest.join('\n')),
  section(`The Rust standard library ${RUST} (MIT OR Apache-2.0; taken here: MIT) and the crates it links`,std.join('\n\n')),
  section('Notices of the runtime, whose source the binary holds (THIRD_PARTY_NOTICES.md)',runtimeNotices(root)),
  section('Texts',[...texts].map(([text,t])=>`---- ${t.id}: ${t.users.join(', ')} ----\n\n${text}`).join('\n\n')),
 ].join('\n');
}

module.exports=bundle;
Object.assign(module.exports,{render,lockedCrates,runtimeNotices,vendored,TARGETS,RUST,OUTPUT});

if(require.main===module){
 const args=process.argv.slice(2);
 if(args[0]==='licenses'){
  const text=render(ROOT),file=path.join(ROOT,OUTPUT);
  if(args[1]==='--check') assert.ok(read(ROOT,OUTPUT)===text,`${OUTPUT} is stale: node scripts/bundle-notices.cjs licenses`);
  else {assert.equal(args.length,1);fs.writeFileSync(file,text);}
 } else {
  const [source,output,inventory]=args;bundle(source,output,JSON.parse(fs.readFileSync(inventory)));
 }
}
