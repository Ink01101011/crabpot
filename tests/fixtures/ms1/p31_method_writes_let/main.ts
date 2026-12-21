// Object-literal methods at module level assign module `let`s.
let handoff: string | undefined;
let broke = false;

const memo = {
  take(): string {
    const got = handoff;
    handoff = undefined;
    return String(got);
  },
  mark(): void {
    broke = true;
  },
};

export function probe(): string {
  handoff = "h";
  const a = memo.take();
  const b = memo.take();
  const before = broke;
  memo.mark();
  return JSON.stringify([a, b, before, broke]);
}
