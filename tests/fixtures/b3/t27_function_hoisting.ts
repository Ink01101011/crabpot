// J105-MA2 (#52): JS binds every function declaration of a module before any statement runs, so a
// module-level `const` may read a function declared below it.

export const early = later;
export const table = { k: later, twice: double };
const called = double(21);
const bang = (): string => later() + "!";
const viaArrow = bang();
const list = [double, later];

class Box {
  get(): number {
    return deep() + 1;
  }
}
const viaChain = chain();
const viaMethod = new Box().get();

export function later(): string {
  return "ok";
}

function double(n: number): number {
  return n * 2;
}

function chain(): number {
  return double(deep());
}

function deep(): number {
  return 100;
}

export function probe(): string {
  return JSON.stringify([
    early(),
    table.k(),
    table.twice(4),
    called,
    viaArrow,
    list.length,
    viaChain,
    viaMethod,
  ]);
}
