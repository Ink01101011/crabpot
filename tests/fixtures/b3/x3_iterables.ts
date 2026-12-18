function msg(f: () => unknown): string {
  try {
    const r = f();
    return "ok:" + JSON.stringify(r);
  } catch (e) {
    return (e as Error).message;
  }
}

function mkd(): any {
  return { a: 1 };
}
function mkn(): any {
  return 5;
}
function mkt(): any {
  return true;
}
function mknull(): any {
  return null;
}
function mkundef(): any {
  return undefined;
}
function mkbig(): any {
  return 1n;
}
function mkfn(): any {
  return () => 1;
}
function mkstr(): any {
  return "aab";
}
function mkset(): any {
  return new Set([[1, 2]]);
}
function mkbadset(): any {
  return new Set([1]);
}
function mkmap(): any {
  return new Map([[1, 2]]);
}
function mkents(): any {
  return [[1], [2, 3, 4]];
}

export function probe(): string {
  const out: unknown[] = [];
  // Set
  out.push(msg(() => [...new Set(mkd())]));
  out.push(msg(() => new Set(mkd()).size));
  out.push(msg(() => new Set(mkn())));
  out.push(msg(() => new Set(mkt())));
  out.push(msg(() => new Set(mkbig())));
  out.push(msg(() => new Set(mkfn())));
  out.push(msg(() => new Set(mknull()).size));
  out.push(msg(() => new Set(mkundef()).size));
  out.push(msg(() => new Set().size));
  out.push(msg(() => [...new Set(mkstr())]));
  out.push(msg(() => [...new Set(mkmap())]));
  out.push(msg(() => [...new Set([1, 1, 2])]));
  // Map
  out.push(msg(() => new Map(mkd())));
  out.push(msg(() => new Map(mkn())));
  out.push(msg(() => new Map(mkt())));
  out.push(msg(() => new Map(mkbig())));
  out.push(msg(() => new Map(mkfn())));
  out.push(msg(() => new Map(mknull()).size));
  out.push(msg(() => new Map(mkundef()).size));
  out.push(msg(() => new Map([1 as any])));
  out.push(msg(() => new Map(["ab" as any])));
  out.push(msg(() => new Map([null as any])));
  out.push(msg(() => new Map([undefined as any])));
  out.push(msg(() => new Map([true as any])));
  out.push(msg(() => [...new Map(mkents())]));
  out.push(msg(() => new Map(mkstr())));
  out.push(msg(() => [...new Map(mkset())]));
  out.push(msg(() => new Map(mkbadset())));
  out.push(msg(() => [...new Map(mkmap())]));
  // Object.fromEntries
  out.push(msg(() => Object.fromEntries(mkd())));
  out.push(msg(() => Object.fromEntries(mkn())));
  out.push(msg(() => Object.fromEntries(mkt())));
  out.push(msg(() => Object.fromEntries(mkstr())));
  out.push(msg(() => Object.fromEntries([1 as any])));
  out.push(msg(() => Object.fromEntries([null as any])));
  out.push(msg(() => Object.fromEntries([["a", 1]])));
  out.push(msg(() => Object.fromEntries(new Map([["a", 1]]))));
  out.push(msg(() => Object.fromEntries(new Set([["a", 1]]))));
  // Array.from
  out.push(msg(() => Array.from(mkd())));
  out.push(msg(() => Array.from(mknull())));
  out.push(msg(() => Array.from(mkstr())));
  return JSON.stringify(out);
}
