const log = [];
async function* gen() { yield 1; yield 2; }
for await (const x of gen()) log.push("g" + x);
try { await Promise.reject(new Error("boom")); } catch (e) { log.push("caught " + e.message); }
if ((await Promise.resolve(3)) === 3) log.push("three");
let n = 0;
while ((await Promise.resolve(n)) < 2) n++;
log.push("n" + n);
console.log(log.join(","));
