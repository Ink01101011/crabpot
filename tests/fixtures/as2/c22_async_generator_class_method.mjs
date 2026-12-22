class Bag {
  constructor() { this.items = [1, 2]; }
  async *each() { for (const x of this.items) { await null; yield x * 10; } }
  async *empty() { return 'r'; }
}
async function main() {
  const b = new Bag();
  for await (const v of b.each()) console.log('bag', v);
  console.log(String(b.each()));
  console.log(JSON.stringify(await b.empty().next()));
}
main();
