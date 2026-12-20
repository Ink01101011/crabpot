// A closure reads a folded name from its enclosing function, and a module name folds into a local.
const ｃount = 100;
export function probe(): string {
  const count = 1;
  const read = () => ｃount + count;
  let ﬂag = 0;
  let flag = 0;
  const set = () => { ﬂag = 7; flag = 8; };
  set();
  return JSON.stringify([read(), ﬂag, flag]);
}
