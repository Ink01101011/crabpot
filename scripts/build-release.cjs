'use strict';
// Build the release binary of one target into a new folder: the one way, for the Delivery workflow and by hand.
// Usage: build-release.cjs TARGET NEW_DIR
// Paths of the builder (home, cargo's sources, the checkout) are replaced, so no user name gets into a public binary.
const fs=require('node:fs'),os=require('node:os'),path=require('node:path'),{execFileSync}=require('node:child_process');
const ROOT=path.resolve(__dirname,'..');
const [target,output]=process.argv.slice(2);
if(!target||!output)throw Error('Usage: build-release.cjs TARGET NEW_DIR');
if(!require('../config/platforms.json').some(([,t])=>t===target))throw Error('Unsupported target '+target);
const home=os.homedir(),cargoHome=process.env.CARGO_HOME||path.join(home,'.cargo');
// The last one that fits wins.
const flags=[[home,'/build'],[cargoHome,'/cargo'],[ROOT,'/crabpot']].map(([from,to])=>'--remap-path-prefix='+from+'='+to);
const env={...process.env,CARGO_ENCODED_RUSTFLAGS:flags.join('\x1f')};
execFileSync('cargo',['build','--locked','--release','--target',target,'--bin','crabpot'],{cwd:ROOT,env,stdio:'inherit'});
fs.mkdirSync(output,{recursive:true});
fs.copyFileSync(path.join(path.resolve(ROOT,process.env.CARGO_TARGET_DIR||'target'),target,'release/crabpot'),path.join(output,'crabpot'),fs.constants.COPYFILE_EXCL);
