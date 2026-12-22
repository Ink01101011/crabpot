const log = [];
Promise.resolve().then(() => log.push("m"));
for (const x of [1, 2]) { await null; log.push("x" + x); }
console.log(log.join(","));
