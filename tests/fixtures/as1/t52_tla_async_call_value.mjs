async function f() { await null; return 1; }
if ((await f()) === 1) console.log("one"); else console.log("not-one");
