const seen: string[] = [];
process.nextTick(() => { seen.push('first'); process.nextTick(() => console.log(seen.join(' '), 'nested')); });
process.nextTick(() => seen.push('second'));
seen.push('main');
