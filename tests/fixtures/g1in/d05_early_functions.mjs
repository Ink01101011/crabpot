// A default whose function runs before a later parameter is bound: Node's ReferenceError at run time (J105-LMX2).
const lines = [];
const show = (name, f) => {
  try {
    lines.push(name + ' ' + typeof f());
  } catch (e) {
    lines.push(name + ' ' + e.name + ' ' + e.message);
  }
};
function p0(o = { f: b }, b = 2) {
  return o;
}
show('p0', p0);
function p1(o = { b, f: () => b }, b = 2) {
  return o;
}
show('p1', p1);
function p2(o = { [b]: () => 1 }, b = 2) {
  return o;
}
show('p2', p2);
function p3(o = { f: (() => b)() }, b = 2) {
  return o;
}
show('p3', p3);
function p4(o = [1].map(() => b), b = 2) {
  return o;
}
show('p4', p4);
function p5(o = { ...{ get v() { return b; } } }, b = 2) {
  return o;
}
show('p5', p5);
function p6(o = { f: () => b }, c = o.f(), b = 2) {
  return o;
}
show('p6', p6);
function p7(o = { get v() { return b; } }, c = o.v, b = 2) {
  return o;
}
show('p7', p7);
function p8(o = { toString: () => b }, c = `${o}`, b = 2) {
  return o;
}
show('p8', p8);
function p9(o = { f: () => b }, b = o.f()) {
  return o;
}
show('p9', p9);
function p10(o = { get v() { return b; } }, { v } = o, b = 2) {
  return o;
}
show('p10', p10);
export function probe() {
  return lines.join('\n');
}
