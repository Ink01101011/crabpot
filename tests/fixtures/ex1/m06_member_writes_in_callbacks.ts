// J105-EX1 row 2: compound and logical member assignments used as values inside callbacks (lambdas,
// where no temporary can be held): the receiver and the key evaluated once, the member read once,
// the right side after the read and, for a logical form, only where JS writes.
class Tally {
  seen: any = undefined;
  hits = 0;
  run(xs: string[]) {
    return xs.map((x) => (this.seen ??= x) + (this.hits += 1));
  }
}
export function probe(): string {
  const log: string[] = [];
  const counts: any = { a: 0 };
  const box = () => {
    log.push("box");
    return counts;
  };
  const key = (k: string) => {
    log.push("key:" + k);
    return k;
  };
  const side = (v: any) => {
    log.push("side:" + v);
    return v;
  };
  const xs = ["a", "b", "a"];
  const r1 = xs.map((x) => (box()[key(x)] += side(1)));
  const firsts: any = {};
  const r2 = xs.map((x) => (firsts[x] ??= side(x.toUpperCase())));
  const flags: any = { a: 0, b: 1 };
  const r3 = ["a", "b"].map((x) => (flags[x] ||= side("set")));
  const r4 = ["a", "b"].map((x) => (flags[x] &&= side("and")));
  const t = new Tally();
  const r5 = t.run(["p", "q"]);
  return [r1.join("/"), r2.join("/"), r3.join("/"), r4.join("/"), r5.join("/"), JSON.stringify(counts), log.join(">")].join(" ");
}
