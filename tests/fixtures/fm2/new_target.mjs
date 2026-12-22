function plain() { return new.target === undefined; }
export function probe() {
  const f = function () { return typeof new.target; };
  function inner() { return String(new.target); }
  return [plain(), f(), inner(), [1].map(function () { return new.target; })[0]].join(',');
}
