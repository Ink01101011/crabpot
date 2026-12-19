const A = /x/;
export const B = /x/;
export const C = /x/g;
const D = /x/g;
const T = [A, B];

function mk(): RegExp {
  return /x/;
}

function same(p: RegExp, q: RegExp): boolean {
  return p === q;
}

class K {
  re = /x/g;
}

function loops(): unknown {
  const l: RegExp[] = [];
  for (let i = 0; i < 3; i++) {
    l.push(/x/);
  }
  const m = [1, 2].map(() => /x/);
  return [l[0] === l[1], l[1] === l[2], m[0] === m[1], new Set(l).size, new Set(m).size];
}

export function probe(): string {
  const a = /x/g;
  const r = /x/g;
  let p = A;
  let q = B;
  const o = { a: /x/, b: /x/ };
  const mp = new Map<RegExp, number>();
  mp.set(/a/, 1);
  mp.set(/a/, 2);
  const keep = /a/;
  mp.set(keep, 3);
  return JSON.stringify([
    [/a/ === /a/, /a/g === /a/g, /a/ !== /a/, A === A, T[0] === T[1], A === B],
    [r === a, mk() === mk(), A === B, C === D, same(A, B), same(A, A), p === q],
    [new K().re === new K().re, o.a === o.b],
    loops(),
    [new Set([/a/, /a/]).size, [/a/, /a/].includes(/a/), Object.is(/a/, /a/), Object.is(A, A), mp.size, mp.get(keep), mp.get(/a/) === undefined],
    [[keep].includes(keep), [keep].indexOf(keep), [A].indexOf(/x/), [/x/].indexOf(A)],
    "xay".replace(/a/g, "-"),
  ]);
}
