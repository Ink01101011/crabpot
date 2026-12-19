function loop(r: RegExp, s: string): unknown {
  const out: unknown[] = [];
  let m: RegExpExecArray | null;
  while ((m = r.exec(s)) !== null) {
    out.push([m[0], m.index, r.lastIndex]);
    if (m[0] === "") r.lastIndex++;
  }
  return out;
}

function props(r: RegExp): unknown {
  return [r.source, r.flags, r.global, r.ignoreCase, r.multiline, r.sticky, r.unicode, r.dotAll, r.hasIndices, r.lastIndex];
}

export function probe(): string {
  const g = /x/g;
  const gi = /X/gi;
  const plain = /x/;
  const s = "axbxXc";
  const out: unknown[] = [];
  out.push(/x/g.test(s), g.test(s), g.lastIndex, g.test(s), g.test(s), g.test(s), g.lastIndex);
  out.push(gi.test(s), gi.exec(s)?.index, gi.lastIndex, plain.test(s), plain.exec(s)?.index, plain.lastIndex);
  out.push(loop(/x/gi, s), loop(/(?:)/g, "ab"), loop(/a/y, "aab"));
  out.push(s.replaceAll(/x/g, "-"), s.replaceAll(/X/gi, "+"));
  out.push(props(/a\/b/dgimsuy), props(/(?:)/), props(g));
  out.push(String(/x/g), `${/a\/b/i}`, /x/y.toString(), /x/gi + "", [/x/g].join(","));
  const copy = new RegExp(g);
  const flagged = new RegExp(g, "i");
  out.push(copy.source, copy.flags, copy === g, flagged.flags, new RegExp(/a/u).flags);
  out.push(JSON.stringify(/x/g), JSON.stringify({ r: /x/ }), Object.keys(/x/g), Object.entries(/x/g));
  const cl = structuredClone(g);
  out.push(cl.source, cl.flags, cl === g, cl.lastIndex);
  g.lastIndex = 3;
  const cl2 = structuredClone(g);
  out.push(cl2.lastIndex, typeof g, g instanceof RegExp, Array.isArray(g));
  return JSON.stringify(out);
}
