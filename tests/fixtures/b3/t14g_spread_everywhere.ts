function msg(f: () => unknown): string {
  try {
    f();
    return "no error";
  } catch (e) {
    return (e as Error).message;
  }
}

function collect(...xs: unknown[]): unknown[] {
  return xs;
}

function* gen(): Generator<number> {
  yield 1;
  yield 2;
}

export function probe(): string {
  const out: unknown[] = [];
  const nul = null as any;
  const und = undefined as any;
  const num = 5 as any;
  const flag = true as any;
  const dict = { a: 1 } as any;
  const gn = (): any => null;
  const gu = (): any => undefined;
  const gd = (): any => ({ a: 1 });
  const gnum = (): any => 5;
  const o = { gn, gu, x: null as any, y: undefined as any };
  const a: unknown[] = [];

  // call operands of a non-last spread: V8 words them by the callee
  out.push(msg(() => collect(...gn(), 1)), msg(() => collect(...gu(), 1)), msg(() => collect(...gnum(), 1)));
  out.push(msg(() => collect(...gd(), 1)), msg(() => collect(...o.gn(), 1)), msg(() => collect(1, ...o.gu(), 2)));
  out.push(msg(() => collect(...gu())), msg(() => collect(...gnum())));

  // push
  out.push(msg(() => a.push(...dict)), msg(() => a.push(...num)), msg(() => a.push(...nul)));
  out.push(msg(() => a.push(...o.y)), msg(() => a.push(...gn())), msg(() => a.push(...o.x, 1)));
  out.push(msg(() => a.push(...gn(), 1)), msg(() => a.push(...flag)), a.length);

  // array literals
  out.push(msg(() => [...dict]), msg(() => [...nul]), msg(() => [...und]), msg(() => [...o.x]));
  out.push(msg(() => [...num]), msg(() => [...flag]), msg(() => [...o.y, 1]), msg(() => [1, ...dict]));
  out.push(msg(() => [...gu()]), msg(() => [...gn(), 1]), msg(() => [...o.gn()]));

  // what iterates still does, in every form
  const anyMap = new Map([[1, "x"]]) as any;
  const anySet = new Set([1, 1, 2]) as any;
  const anyStr = "a😀b" as any;
  out.push([...anyMap], [...anySet], [...anyStr], [...gen()], [...(anyMap as any), 3]);
  a.push(...anyMap, ...anySet, ...anyStr, ...gen());
  out.push(a);
  out.push(collect(...anyStr, ...anyMap));
  const nums = [1, 2, 3];
  nums.splice(1, 1, ...nums);
  out.push(nums, [...nums], [..."x😀"]);
  return JSON.stringify(out);
}
