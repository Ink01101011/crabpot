console.log("a");
const v = await Promise.resolve(1);
console.log("b", v);
await new Promise(r => setTimeout(r, 2));
console.log("c");
