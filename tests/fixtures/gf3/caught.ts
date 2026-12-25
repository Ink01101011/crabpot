import { K, fail, guard, isK } from './b.ts';

const S = Symbol('s');
const V = { n: 1 };
function raise(v: any): any {
  throw v;
}
function again(v: any): any {
  let n = 0;
  try {
    try {
      raise(v);
    } catch (e) {
      n += 1;
      throw e;
    } finally {
      n += 10;
    }
  } catch (e) {
    return [e === v || e !== e, n];
  }
}
for (const v of ['boom', '', 42, 0, NaN, false, undefined, 10n, S, V, [1, 2], new K(3), raise, new Map(), /a/, new Date(5), new Error('m')]) {
  console.log(typeof v, JSON.stringify(again(v)));
}
try {
  throw { status: 404, name: 'N', message: 'm' };
} catch (e: any) {
  console.log(e.status + 1, e.name + e.message, e instanceof Error, 'status' in e, JSON.stringify({ ...e, x: 1 }));
}
try {
  fail(7);
} catch (e: any) {
  console.log(e.v + 1, e instanceof K, isK(e));
}
console.log(guard(() => raise('s')), guard(() => raise(new Error('E'))), guard(() => raise(undefined)), guard(() => 1));

let total = 0;
for (let i = 0; i < 40; i++) {
  try {
    raise(V);
  } catch (e: any) {
    if (e !== V) break;
    e.n += 1;
    total += e.n;
    continue;
  }
}
console.log(total, V.n);

function fin(): string {
  try {
    throw 'a';
  } finally {
    return 'fin';
  }
}
console.log(fin() + 1);
let s = '';
try {
  try {
    throw 'a';
  } catch (e) {
    s += e;
    throw 'b';
  } finally {
    s += 'f';
  }
} catch (e) {
  s += e;
}
console.log(s);
try {
  throw 'x';
} catch (e: any) {
  e = { was: e };
  try {
    throw e;
  } catch (f: any) {
    console.log(f.was + '!', f === e);
  }
}
for (const v of [new Error('m'), 'str', { message: 'o' }, 5, undefined]) {
  try {
    raise(v);
  } catch (e) {
    console.log(e instanceof Error ? e.message : String(e), e ? 'y' : 'n');
  }
}
try {
  try {
    throw undefined;
  } catch (e: any) {
    console.log(e.message);
  }
} catch (e: any) {
  console.log(e instanceof TypeError, e.message);
}

const at: [string, () => any][] = [
  ['map', () => [1, 2].map((x) => (x === 2 ? raise({ at: x }) : x))],
  ['sort', () => [3, 1, 2].sort((a, b) => raise({ at: 2 }))],
  ['replace', () => 'abc'.replace(/b/, () => raise({ at: 2 }))],
  ['forEach', () => new Map([[1, 2]]).forEach((v) => raise({ at: v }))],
  ['from', () => Array.from([2], (x) => raise({ at: x }))],
  ['json', () => JSON.stringify({ toJSON: () => raise({ at: 2 }) })],
  ['toString', () => `${{ toString: () => raise({ at: 2 }) }}`],
];
for (const [name, f] of at) {
  try {
    f();
    console.log(name, 'none');
  } catch (e: any) {
    console.log(name, e.at + 1);
  }
}
function* gen(): Generator<number> {
  yield 1;
  throw { g: 'G' };
}
let seen = 0;
try {
  for (const x of gen()) seen += x;
} catch (e: any) {
  console.log(seen, e.g + '!');
}
