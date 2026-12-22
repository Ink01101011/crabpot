setTimeout(() => console.log("timer"), 0);
await new Promise(r => setTimeout(r, 10));
console.log("after-await");
