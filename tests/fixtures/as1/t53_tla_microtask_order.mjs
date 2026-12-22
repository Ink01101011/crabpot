Promise.resolve().then(() => console.log("micro"));
await null;
console.log("after");
