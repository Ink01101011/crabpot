// J105-EXX (EXR M2, m1): V8's TypeError when a nested object pattern meets null / undefined,
// worded by its place: the assignment's own pattern, a property of it (by the key: a name, an
// index, computed), deeper or in an array pattern, a rest only, an empty pattern, a default (its
// text, applied or not), a first property with its own default, number keys, and an object
// literal source (`{(intermediate value)}`). Each answer is Node v26.13.0's. A source V8 prints
// in a way the subset does not model (`get(...)`, `(o.p ?? box)`, `[null]`) is a run-time refusal
// (`d15_v8_unmodelled_texts`).
const box: any = { a: null };
const deep: any = { a: { c: null } };
const obj: any = { x: 1 };
const n: any = null;
const u: any = undefined;
export function probe(): string {
  const t = (f: () => void) => {
    try {
      f();
      return "ok";
    } catch (e: any) {
      return e.constructor.name + ": " + e.message;
    }
  };
  let b: any;
  let r: any;
  let q: any;
  const k = "x";
  return [
    t(() => ({ a: { [k]: b } } = box)),
    t(() => ({ a: { [k]: b } } = { a: u })),
    t(() => ({ a: { ["lit"]: b } } = box)),
    t(() => ({ a: { ...r } } = box)),
    t(() => ({ a: { ...r } } = { a: u })),
    t(() => ({ a: {} } = box)),
    t(() => ({ a: { 0: b } } = box)),
    t(() => ({ a: { 1.5: b } } = box)),
    t(() => ([{ [k]: b }] = [n])),
    t(() => ([{ ...r }] = [n])),
    t(() => ({ [k]: b } = n)),
    t(() => ({ [k]: b = 1 } = n)),
    t(() => ({ ...r } = n)),
    t(() => ({ ...r } = box.a)),
    t(() => ({ a: { c: { [k]: b } } } = deep)),
    t(() => ({ a: { [k]: b } = null } = {})),
    t(() => ({ q, a: { [k]: b } } = box)),
    t(() => ({ [k]: { [k]: b } } = { x: null })),
    t(() => ({ "a b": { [k]: b } } = { "a b": null })),
    t(() => ({ a: { ...r } } = deep.a)),
    t(() => ({ c: { [k]: b } } = deep.a)),
    t(() => ({ [k]: { [k]: b } } = box)),
    t(() => ({ 1.5: { [k]: b } } = { "1.5": null })),
    t(() => ({ a: { [k]: b } = n } = {})),
    t(() => ({ a: { [k]: b } = u } = {})),
    t(() => ({ a: { [k]: b } = box.a } = {})),
    t(() => ({ a: { ...r } = null } = {})),
    t(() => ({ a: {} = null } = {})),
    t(() => ({ a: { [k]: b } = null } = box)),
    t(() => ({ a: { c: { [k]: b } = null } } = { a: {} })),
    t(() => ([{ [k]: b } = null] = [])),
    t(() => ({ a: { x: b } } = { a: null })),
    t(() => ({ a: { [k]: b } = obj } = box)),
    t(() => ({ a: { x: b } = null } = {})),
    t(() => ({ a: { x: b } = obj } = box)),
    t(() => ({ a: { ...r } = obj } = box)),
    t(() => ({ a: { x: b = 1 } = null } = {})),
    t(() => ({ [k]: { x: b } } = { x: null })),
    t(() => ({ a: { x: b } = n } = { a: undefined })),
    t(() => ([{ x: b } = n] = [])),
    t(() => ({ a: [b] = n } = {})),
    t(() => ({ a: [b] = 3 } = {})),
    t(() => ({ a: [b] = obj } = { a: 5 })),
    t(() => ({ a: [b] = 3 } = box)),
    t(() => ([[b] = obj] = [])),
    t(() => ({ 0: b } = n)),
    t(() => ({ "0": b } = n)),
    t(() => ({ 1.5: b } = n)),
    t(() => ({ a: { "0": b } } = box)),
    t(() => ({ [k]: { ...r } } = { x: null })),
    t(() => ({ a: { "x y": b } } = box)),
    t(() => ({ a: {} } = { a: undefined })),
    t(() => ({ a: [b] } = { a: null })),
    t(() => ({ a: [b] } = { a: 5 })),
    t(() => ({} = n)),
    t(() => ({ a: { c: {} } } = deep)),
  ].join("\n");
}
