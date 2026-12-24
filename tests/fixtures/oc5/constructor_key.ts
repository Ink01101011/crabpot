// J105-OC5 item 3: `constructor` as a key of the program's own data. `constructor_key.out` is Node v26.13.0's.
type Table = Record<string, any>;

function ini(text: string): Table {
  const out: Table = Object.create(null);
  let section = out;
  for (const line of text.split('\n')) {
    const head = /^\[(.+)\]$/.exec(line);
    if (head) {
      section = out;
      for (const part of head[1].split('.')) section = section[part] ??= Object.create(null);
      continue;
    }
    const at = line.indexOf('=');
    section[line.slice(0, at)] = line.slice(at + 1);
  }
  return out;
}

function main(): void {
  const key = ['constructor'].join();
  const written: Table = {};
  written[key] = { value: 1 };
  written[key].value += 1;
  console.log(written.constructor.value, written['constructor'] === written[key], Object.keys(written), JSON.stringify(written));

  const literal: Table = { constructor: 'text', toString: 1 };
  const { constructor: taken, ...others } = literal;
  console.log(taken, others, literal[key].length, key in literal, Object.hasOwn(literal, key), typeof literal.toString);

  const parsed: Table = JSON.parse('{"constructor":{"prototype":{"x":1}},"__proto__":5}');
  console.log(parsed[key].prototype.x, Object.keys(parsed), JSON.stringify({ ...parsed }));

  const table = ini('a=1\n[constructor]\nvalue=2\n[constructor.inner]\nvalue=3');
  console.log(JSON.stringify(table), table[key].inner.value, table.constructor.value);

  const counts: Table = {};
  for (const word of ['constructor', 'x', 'constructor']) counts[word] = (Object.hasOwn(counts, word) ? counts[word] : 0) + 1;
  delete counts.x;
  console.log(counts[key] + 1, JSON.stringify(counts), Object.entries(counts));

  const empty: Table = {};
  console.log(empty[key] === Object, typeof empty.constructor, Object.hasOwn(empty, key));
}

main();
export {};
