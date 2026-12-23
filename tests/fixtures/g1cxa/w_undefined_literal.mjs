export function probe() {
  const r = [];
  r.push(undefined === 1, 1 !== undefined, 'a' === undefined, null !== 'a', 1.5 === null, undefined === 1 + 1, typeof 1 === 'undefined', typeof 'a' !== 'undefined');
  let k = 0; if (undefined === 1) k = 1; switch (1) { case undefined: k = 2; break; default: k += 3; }
  const pick = undefined === 1 ? 0 : 'kept'; r.push(k, pick);
  return JSON.stringify(r);
}
