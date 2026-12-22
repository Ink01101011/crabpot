const store = {
  items: [1, 2, 3],
  async *each() {
    for (const x of this.items) {
      await null;
      yield x;
    }
  },
};
const make = async function* (n) {
  for (let i = 0; i < n; i++) yield 'e' + i;
  return 'done';
};
const fetchTwice = async function twice(v) {
  await null;
  return v * 2;
};
async function main() {
  for await (const v of store.each()) console.log('obj', v);
  const g = make(2);
  console.log(JSON.stringify(await g.next()), JSON.stringify(await g.next()), JSON.stringify(await g.next()));
  console.log(String(make(1)), Object.prototype.toString.call(make));
  console.log(await fetchTwice(21));
  async function* inner() {
    yield 'in1';
    yield 'in2';
  }
  const seen = [];
  for await (const v of inner()) seen.push(v);
  console.log(seen.join(','));
  const lazy = { async *none() { return 7; } };
  console.log(JSON.stringify(await lazy.none().next()));
}
main();
Promise.resolve().then(() => console.log('tick'));
