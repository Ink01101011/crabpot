process.nextTick((a: string, b: number) => console.log('tick', a, b), 'x', 2);
console.log('main');
