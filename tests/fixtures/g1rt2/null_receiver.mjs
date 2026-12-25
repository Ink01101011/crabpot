// A builtin method's name called on null or undefined, caught by the program: Node's TypeError, and no argument ran.
class Known { zzz(x) { return x; } }
let runs = 0;
const hit = (x) => { runs += 1; return x; };
const said = (f) => {
  runs = 0;
  try { f(); return 'no error'; } catch (e) { return [e.message, e instanceof TypeError, e.name, e.constructor === TypeError, runs]; }
};
const id = (x) => x;
export function probe() {
  const out = [];
  for (const v of [null, undefined]) {
    out.push(said(() => v.toString()), said(() => v.toString(hit(16))), said(() => v.valueOf()), said(() => v.toFixed(hit(2))));
    out.push(said(() => v.slice(hit(1))), said(() => v.split(hit(','))), said(() => v.trim()), said(() => v.concat(hit('a'))));
    out.push(said(() => v.push(hit(1))), said(() => v.pop()), said(() => v.map(hit)), said(() => v.join(hit(','))));
    out.push(said(() => v.get(hit(1))), said(() => v.set(hit(1), hit(2))), said(() => v.has(hit(1))), said(() => v.delete(hit(1))), said(() => v.keys()));
    out.push(said(() => v.call(hit(1))), said(() => v.apply(hit(1))), said(() => v.bind(hit(1))), said(() => v.test(hit('a'))), said(() => v.then(hit)));
    out.push(said(() => v.zzz(hit(1))), said(() => v.hasOwnProperty(hit('a'))), said(() => v.constructor), said(() => v.constructor.name));
    out.push(said(() => id(v).includes(hit(1))), said(() => ({ v }).v.replace(hit('a'), hit('b'))), said(() => [v][0].at(hit(0))));
  }
  const loop = [];
  for (const v of ['abc', null, [1, 2], undefined]) {
    try { loop.push(v.slice(hit(1))); } catch (e) { loop.push(e.message); }
  }
  out.push(loop, new Known().zzz(3));
  return JSON.stringify(out);
}
