// `x.split(sep).length` where `x` may be no string: an own, inherited or computed `split` is called, and its list counted.
function count(x: any, sep: any): any {
  try {
    return x.split(sep).length;
  } catch (e) {
    return (e as Error).name;
  }
}

export function probe(): string {
  const seen: any[] = [];
  const own: any = {
    split(sep: any): any {
      seen.push(sep);
      return ['a', sep, 'b', 'c'];
    },
  };
  const getter: any = {
    get split(): any {
      seen.push('read');
      return () => [1, 2];
    },
  };
  return JSON.stringify([
    count(own, ','),
    count(Object.create(own), ';'),
    count(getter, ','),
    count({ split: () => [] }, ','),
    count('a,b,c', ','),
    count('a\u{1F600}b', ''),
    count('a,b', undefined),
    count(null, ','),
    count(undefined, ','),
    seen,
  ]);
}
