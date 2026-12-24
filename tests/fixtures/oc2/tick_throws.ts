process.nextTick(() => { console.log('about to throw'); throw new RangeError('from a tick'); });
process.nextTick(() => console.log('never'));
console.log('main');
