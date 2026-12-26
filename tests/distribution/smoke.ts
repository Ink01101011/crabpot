// The smoke test of a built binary: Node runs this file as it is, crabpot compiles it, and both must print the same.
class Counter {
  private counts = new Map<string, number>();
  add(word: string): void {
    this.counts.set(word, (this.counts.get(word) ?? 0) + 1);
  }
  top(): string[] {
    return [...this.counts.entries()].sort((a, b) => b[1] - a[1]).map(([word, n]) => `${word}=${n}`);
  }
}

const counter = new Counter();
for (const word of 'to be or not to be, that is the question: to compile'.split(/[ ,:]+/)) counter.add(word);
console.log(counter.top().join(' '));
console.log([0.1 + 0.2, 1e21, -0, 7 % -3, 2 ** 53 + 1].join(' '), 'ปู'.length, '🦀'.length);
console.log(JSON.stringify({ a: [1, undefined, null], b: undefined, c: 'x' }));
