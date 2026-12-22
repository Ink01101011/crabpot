console.log("a");
await Promise.reject(new Error("tla-rej"));
console.log("never");
