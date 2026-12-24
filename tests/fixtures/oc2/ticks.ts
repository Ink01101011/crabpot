Promise.resolve().then(() => { console.log('promise'); process.nextTick(() => console.log('tick from promise')); }).then(() => console.log('promise 2'));
process.nextTick((...r: number[]) => { console.log('tick', r); Promise.resolve().then(() => console.log('promise from tick')); process.nextTick(console.log, 'nested', 1); }, 1, 2);
setTimeout(() => { process.nextTick(() => console.log('tick from timer')); console.log('timer'); }, 0);
setImmediate(() => console.log('immediate'));
console.log('sync', process.nextTick(() => {}));
const asParameter = (process: { nextTick: (n: number) => string }) => process.nextTick(1);
console.log(asParameter({ nextTick: (n) => `mine ${n}` }));
