export function probe() {
  const orig = console.log;
  const seen = [];
  console.log = function () { seen.push(arguments.length); return typeof orig; };
  const r1 = console.log('a', 'b');
  const back = (console.log = orig) === orig;
  console.log = function (x) { seen.push('2:' + x); };
  console.log('l');
  const replaced = console.log !== orig;
  console.log = orig;
  return JSON.stringify([seen, r1, back, replaced, console.log === orig]);
}
