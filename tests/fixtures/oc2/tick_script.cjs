Promise.resolve('job').then((v) => console.log(v));
process.nextTick(() => console.log('tick'));
console.log('main');
