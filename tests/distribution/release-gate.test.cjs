'use strict';
const test=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),os=require('node:os'),path=require('node:path'),crypto=require('node:crypto');
const {execFileSync}=require('node:child_process'),bundle=require('../../scripts/bundle-notices.cjs');
// The conditions of the gate, each broken once: tarballs.test.cjs.
test('the release gate passes nothing without its folders',()=>{
 const run=(...args)=>execFileSync(process.execPath,[path.join(__dirname,'../../scripts/release-gate.cjs'),...args],{stdio:'pipe'});
 assert.throws(()=>run(),/Usage/);
 assert.throws(()=>run(path.join(os.tmpdir(),'no-such-folder'),path.join(os.tmpdir(),'no-such-folder')),/Release blocked/);
});
test('notice bundle rejects tampering and unsafe names',()=>{
 const d=fs.mkdtempSync(path.join(os.tmpdir(),'crabpot-notices-'));
 try{const b=Buffer.from('Synthetic license text');fs.writeFileSync(path.join(d,'example.txt'),b);
 const e={file:'example.txt',sha256:crypto.createHash('sha256').update(b).digest('hex')};
 const out=path.join(d,'out');bundle(d,out,[e]);assert.deepEqual(fs.readFileSync(path.join(out,e.file)),b);
 assert.throws(()=>bundle(d,out,[e]));
 assert.throws(()=>bundle(d,path.join(d,'bad'),[{...e,file:'CON.txt'}]));
 assert.throws(()=>bundle(d,path.join(d,'bad'),[e,{...e,file:'EXAMPLE.txt'}]));assert.throws(()=>bundle(d,path.join(d,'bad'),[{...e,file:'../example.txt'}]));
 assert.throws(()=>bundle(d,path.join(d,'bad'),[{...e,sha256:'0'.repeat(64)}]));
 }finally{fs.rmSync(d,{recursive:true,force:true});}
});
const root=path.resolve(__dirname,'../..'),text=f=>fs.readFileSync(path.join(root,f),'utf8').replace(/\r\n/g,'\n');
test('third-party licences match Cargo.lock and leave no crate out',()=>{
 const file=text(bundle.OUTPUT),again='run `node scripts/bundle-notices.cjs licenses`';
 assert.equal(file.match(/^Cargo\.lock sha256: (\w+)$/m)[1],crypto.createHash('sha256').update(text('Cargo.lock')).digest('hex'),`Cargo.lock changed: ${again}`);
 // Every locked crate is listed, with a text or as not linked.
 const listed=title=>file.split(new RegExp(`^${title}.*\\n=+$`,'m'))[1].split(/^=+$/m)[0];
 const linked=listed('Linked crates'),rest=listed('In Cargo\\.lock and not linked').split('\n');
 for(const c of bundle.lockedCrates(root)){
  const id=`${c.name} ${c.version}`,row=linked.split('\n\n').find(r=>r.trim().startsWith(id+'\n'));
  if(row) assert.match(row,/^ {2}text: T\d+/m,id); else assert.ok(rest.includes(id),`${id} is missing: ${again}`);
 }
 for(const id of new Set(file.match(/(?<=^ {2}text: .*)T\d+/gm))) assert.ok(file.includes(`\n---- ${id}: `),`${id} has no text`);
 for(const s of bundle.vendored(root)) assert.ok(file.includes(s.text),`${s.file} is not in the file: ${again}`);
 assert.ok(file.includes(bundle.runtimeNotices(root)),`THIRD_PARTY_NOTICES.md changed: ${again}`);
 // The committed standard library texts are those of the toolchain CI builds with.
 for(const [file,pin] of [['ci.yml',/rustup toolchain install (\S+)/g],['delivery.yml',/RUSTUP_TOOLCHAIN: '(.+)'/g],['native-matrix-fixture.yml',/RUSTUP_TOOLCHAIN: '(.+)'/g]]){
  const pins=[...text('.github/workflows/'+file).matchAll(pin)];assert.ok(pins.length,file+' names no toolchain');
  for(const m of pins) assert.equal(m[1],bundle.RUST,`${file}: the Rust toolchain changed: fetch its standard library texts again`);
 }
});
test('third-party licences are what the generator writes',t=>{
 let fresh;
 try{fresh=bundle.render(root);}
 catch(e){if(e.code!=='NO_CRATE_SOURCES') throw e;return t.skip('crate sources are not fetched (`cargo fetch --locked`)');}
 assert.ok(text(bundle.OUTPUT)===fresh,'stale: run `node scripts/bundle-notices.cjs licenses`');
});
