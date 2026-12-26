// J105-PT111: every kind of operand that binds loosely in Python, in every place an operand is written into a larger
// expression. `tests/operand_positions.rs`; `operand_positions.node.txt` is what Node v26.13.0 answered.
const id = (v: any): any => v;
const later = async (v: any): Promise<any> => v;
class Box { v: any; constructor(v: any) { this.v = v; } }
const show = (v: any): any => typeof v === 'function' ? 'f' + show(v()) : Object.is(v, -0) ? '-0' : Array.isArray(v) ? '[' + v.map(show).join() + ']' : v !== null && typeof v === 'object' ? '{' + Object.keys(v).map((k) => k + show(v[k])).join() + '}' : typeof v === 'string' ? '"' + v : String(v);
const lines: string[] = [];
function cond(a: any, b: any, c: number, p: boolean, q: boolean): string {
  let r = ''; let n = 0; let z: any = 0; const o: any = { k: 0 }; const xs: any[] = [3, 0, 'x'];
  const t = (v: any): void => { r += show(v) + ' '; };
  t(c ? a : b);
  t(a && (c ? a : b));
  t((c ? a : b) && b);
  t(a || (c ? a : b));
  t((c ? a : b) || b);
  t(a ?? (c ? a : b));
  t((c ? a : b) ?? b);
  t(p && (c ? a : b));
  t(p || (c ? a : b));
  t((a && (c ? a : b)) || b);
  t((c || (c ? a : b)) && b);
  t(a && (c ? (c ? a : b) : b));
  t((c ? a : b) ? 1 : 2);
  t(c ? (c ? a : b) : 9);
  t(c ? 9 : (c ? a : b));
  t(c ? (a ? (c ? a : b) : 1) : 2);
  t(!(c ? a : b));
  t(typeof (c ? a : b));
  t(void (c ? a : b));
  t(-((c ? a : b) as any));
  t(((c ? a : b) as any) + 1);
  t(1 + ((c ? a : b) as any));
  t(9 - ((c ? a : b) as any));
  t(((c ? a : b) as any) - 1);
  t(2 * ((c ? a : b) as any));
  t(((c ? a : b) as any) % 4);
  t(((c ? a : b) as any) ** 2);
  t(((c ? a : b) as any) | 1);
  t((c ? a : b) === a);
  t(a !== (c ? a : b));
  t((c ? a : b) == null);
  t(((c ? a : b) as any) < 3);
  t(`[${c ? a : b}]`);
  t('<' + (c ? a : b) + '>');
  t([(c ? a : b), 1]);
  t([...[(c ? a : b)], 2]);
  t(({ k: (c ? a : b), j: 1 }));
  t(({ [String(c ? a : b)]: 1 }));
  t(id(c ? a : b));
  t((n++, (c ? a : b)));
  t((z = (c ? a : b)));
  t((z ||= (c ? a : b)));
  t((z &&= (c ? a : b)));
  t((z ??= (c ? a : b)));
  t((z += ((c ? a : b) as any)));
  t((o.k ||= (c ? a : b)));
  t((o.k = (c ? a : b)));
  t(xs[(c ? a : b) as any]);
  t(((c ? a : b) as any)?.length);
  t(String(c ? a : b).length);
  t(Math.max(1, (c ? a : b) as any));
  t(new Box(c ? a : b).v);
  t((() => (c ? a : b))());
  t(((v: any = (c ? a : b)) => v)());
  t(xs.map((x) => (c ? a : b)));
  t(xs.filter((x) => (c ? a : b)));
  t(xs.some((x) => (c ? a : b)));
  t(xs.every((x) => x === 9 || (c ? a : b)));
  if (c ? a : b) t(1); else t(2);
  if (p) t(1); else if (c ? a : b) t(2); else t(3);
  for (let g = 0; g < 2 && (c ? a : b); g++) t(g);
  switch (a as any) { case (c ? a : b): t(1); break; default: t(2); }
  switch ((c ? a : b) as any) { case a: t(1); break; default: t(2); }
  for (const x of [(c ? a : b), 1]) t(x);
  { const [y = (c ? a : b)] = [] as any[]; t(y); }
  { const y = (c ? a : b); t(y); }
  try { throw [(c ? a : b), 1]; } catch (e) { t(e); }
  return r + n + show(z) + show(o);
}
function condSet(a: any, b: any, c: number, p: boolean, q: boolean): string {
  let r = ''; let n = 0; let z: any = 0; const o: any = { k: 0 }; const xs: any[] = [3, 0, 'x'];
  const t = (v: any): void => { r += show(v) + ' '; };
  t(c ? n++ : 5);
  t(a && (c ? n++ : 5));
  t((c ? n++ : 5) && b);
  t(a || (c ? n++ : 5));
  t((c ? n++ : 5) || b);
  t(a ?? (c ? n++ : 5));
  t((c ? n++ : 5) ?? b);
  t(p && (c ? n++ : 5));
  t(p || (c ? n++ : 5));
  t((a && (c ? n++ : 5)) || b);
  t((c || (c ? n++ : 5)) && b);
  t(a && (c ? (c ? n++ : 5) : b));
  t((c ? n++ : 5) ? 1 : 2);
  t(c ? (c ? n++ : 5) : 9);
  t(c ? 9 : (c ? n++ : 5));
  t(c ? (a ? (c ? n++ : 5) : 1) : 2);
  t(!(c ? n++ : 5));
  t(typeof (c ? n++ : 5));
  t(void (c ? n++ : 5));
  t(-((c ? n++ : 5) as any));
  t(((c ? n++ : 5) as any) + 1);
  t(1 + ((c ? n++ : 5) as any));
  t(9 - ((c ? n++ : 5) as any));
  t(((c ? n++ : 5) as any) - 1);
  t(2 * ((c ? n++ : 5) as any));
  t(((c ? n++ : 5) as any) % 4);
  t(((c ? n++ : 5) as any) ** 2);
  t(((c ? n++ : 5) as any) | 1);
  t((c ? n++ : 5) === a);
  t(a !== (c ? n++ : 5));
  t((c ? n++ : 5) == null);
  t(((c ? n++ : 5) as any) < 3);
  t(`[${c ? n++ : 5}]`);
  t('<' + (c ? n++ : 5) + '>');
  t([(c ? n++ : 5), 1]);
  t([...[(c ? n++ : 5)], 2]);
  t(({ k: (c ? n++ : 5), j: 1 }));
  t(({ [String(c ? n++ : 5)]: 1 }));
  t(id(c ? n++ : 5));
  t((n++, (c ? n++ : 5)));
  t((z = (c ? n++ : 5)));
  t((z ||= (c ? n++ : 5)));
  t((z &&= (c ? n++ : 5)));
  t((z ??= (c ? n++ : 5)));
  t((z += ((c ? n++ : 5) as any)));
  t((o.k ||= (c ? n++ : 5)));
  t((o.k = (c ? n++ : 5)));
  t(xs[(c ? n++ : 5) as any]);
  t(((c ? n++ : 5) as any)?.length);
  t(String(c ? n++ : 5).length);
  t(Math.max(1, (c ? n++ : 5) as any));
  t(new Box(c ? n++ : 5).v);
  if (c ? n++ : 5) t(1); else t(2);
  if (p) t(1); else if (c ? n++ : 5) t(2); else t(3);
  for (let g = 0; g < 2 && (c ? n++ : 5); g++) t(g);
  switch (a as any) { case (c ? n++ : 5): t(1); break; default: t(2); }
  switch ((c ? n++ : 5) as any) { case a: t(1); break; default: t(2); }
  for (const x of [(c ? n++ : 5), 1]) t(x);
  { const [y = (c ? n++ : 5)] = [] as any[]; t(y); }
  { const y = (c ? n++ : 5); t(y); }
  try { throw [(c ? n++ : 5), 1]; } catch (e) { t(e); }
  return r + n + show(z) + show(o);
}
function condBool(a: any, b: any, c: number, p: boolean, q: boolean): string {
  let r = ''; let n = 0; let z: any = 0; const o: any = { k: 0 }; const xs: any[] = [3, 0, 'x'];
  const t = (v: any): void => { r += show(v) + ' '; };
  t(c ? p : q);
  t(a && (c ? p : q));
  t((c ? p : q) && b);
  t(a || (c ? p : q));
  t((c ? p : q) || b);
  t(a ?? (c ? p : q));
  t((c ? p : q) ?? b);
  t(p && (c ? p : q));
  t(p || (c ? p : q));
  t((a && (c ? p : q)) || b);
  t((c || (c ? p : q)) && b);
  t(a && (c ? (c ? p : q) : b));
  t((c ? p : q) ? 1 : 2);
  t(c ? (c ? p : q) : 9);
  t(c ? 9 : (c ? p : q));
  t(c ? (a ? (c ? p : q) : 1) : 2);
  t(!(c ? p : q));
  t(typeof (c ? p : q));
  t(void (c ? p : q));
  t(-((c ? p : q) as any));
  t(((c ? p : q) as any) + 1);
  t(1 + ((c ? p : q) as any));
  t(9 - ((c ? p : q) as any));
  t(((c ? p : q) as any) - 1);
  t(2 * ((c ? p : q) as any));
  t(((c ? p : q) as any) % 4);
  t(((c ? p : q) as any) ** 2);
  t(((c ? p : q) as any) | 1);
  t((c ? p : q) === a);
  t(a !== (c ? p : q));
  t((c ? p : q) == null);
  t(((c ? p : q) as any) < 3);
  t(`[${c ? p : q}]`);
  t('<' + (c ? p : q) + '>');
  t([(c ? p : q), 1]);
  t([...[(c ? p : q)], 2]);
  t(({ k: (c ? p : q), j: 1 }));
  t(({ [String(c ? p : q)]: 1 }));
  t(id(c ? p : q));
  t((n++, (c ? p : q)));
  t((z = (c ? p : q)));
  t((z ||= (c ? p : q)));
  t((z &&= (c ? p : q)));
  t((z ??= (c ? p : q)));
  t((z += ((c ? p : q) as any)));
  t((o.k ||= (c ? p : q)));
  t((o.k = (c ? p : q)));
  t(xs[(c ? p : q) as any]);
  t(((c ? p : q) as any)?.length);
  t(String(c ? p : q).length);
  t(Math.max(1, (c ? p : q) as any));
  t(new Box(c ? p : q).v);
  t((() => (c ? p : q))());
  t(((v: any = (c ? p : q)) => v)());
  t(xs.map((x) => (c ? p : q)));
  t(xs.filter((x) => (c ? p : q)));
  t(xs.some((x) => (c ? p : q)));
  t(xs.every((x) => x === 9 || (c ? p : q)));
  if (c ? p : q) t(1); else t(2);
  if (p) t(1); else if (c ? p : q) t(2); else t(3);
  for (let g = 0; g < 2 && (c ? p : q); g++) t(g);
  switch (a as any) { case (c ? p : q): t(1); break; default: t(2); }
  switch ((c ? p : q) as any) { case a: t(1); break; default: t(2); }
  for (const x of [(c ? p : q), 1]) t(x);
  { const [y = (c ? p : q)] = [] as any[]; t(y); }
  { const y = (c ? p : q); t(y); }
  try { throw [(c ? p : q), 1]; } catch (e) { t(e); }
  return r + n + show(z) + show(o);
}
function and(a: any, b: any, c: number, p: boolean, q: boolean): string {
  let r = ''; let n = 0; let z: any = 0; const o: any = { k: 0 }; const xs: any[] = [3, 0, 'x'];
  const t = (v: any): void => { r += show(v) + ' '; };
  t(a && b);
  t(a && (a && b));
  t((a && b) && b);
  t(a || (a && b));
  t((a && b) || b);
  t(a ?? (a && b));
  t((a && b) ?? b);
  t(p && (a && b));
  t(p || (a && b));
  t((a && (a && b)) || b);
  t((c || (a && b)) && b);
  t(a && (c ? (a && b) : b));
  t((a && b) ? 1 : 2);
  t(c ? (a && b) : 9);
  t(c ? 9 : (a && b));
  t(c ? (a ? (a && b) : 1) : 2);
  t(!(a && b));
  t(typeof (a && b));
  t(void (a && b));
  t(-((a && b) as any));
  t(((a && b) as any) + 1);
  t(1 + ((a && b) as any));
  t(9 - ((a && b) as any));
  t(((a && b) as any) - 1);
  t(2 * ((a && b) as any));
  t(((a && b) as any) % 4);
  t(((a && b) as any) ** 2);
  t(((a && b) as any) | 1);
  t((a && b) === a);
  t(a !== (a && b));
  t((a && b) == null);
  t(((a && b) as any) < 3);
  t(`[${a && b}]`);
  t('<' + (a && b) + '>');
  t([(a && b), 1]);
  t([...[(a && b)], 2]);
  t(({ k: (a && b), j: 1 }));
  t(({ [String(a && b)]: 1 }));
  t(id(a && b));
  t((n++, (a && b)));
  t((z = (a && b)));
  t((z ||= (a && b)));
  t((z &&= (a && b)));
  t((z ??= (a && b)));
  t((z += ((a && b) as any)));
  t((o.k ||= (a && b)));
  t((o.k = (a && b)));
  t(xs[(a && b) as any]);
  t(((a && b) as any)?.length);
  t(String(a && b).length);
  t(Math.max(1, (a && b) as any));
  t(new Box(a && b).v);
  t((() => (a && b))());
  t(((v: any = (a && b)) => v)());
  t(xs.map((x) => (a && b)));
  t(xs.filter((x) => (a && b)));
  t(xs.some((x) => (a && b)));
  t(xs.every((x) => x === 9 || (a && b)));
  if (a && b) t(1); else t(2);
  if (p) t(1); else if (a && b) t(2); else t(3);
  for (let g = 0; g < 2 && (a && b); g++) t(g);
  switch (a as any) { case (a && b): t(1); break; default: t(2); }
  switch ((a && b) as any) { case a: t(1); break; default: t(2); }
  for (const x of [(a && b), 1]) t(x);
  { const [y = (a && b)] = [] as any[]; t(y); }
  { const y = (a && b); t(y); }
  try { throw [(a && b), 1]; } catch (e) { t(e); }
  return r + n + show(z) + show(o);
}
function or(a: any, b: any, c: number, p: boolean, q: boolean): string {
  let r = ''; let n = 0; let z: any = 0; const o: any = { k: 0 }; const xs: any[] = [3, 0, 'x'];
  const t = (v: any): void => { r += show(v) + ' '; };
  t(a || b);
  t(a && (a || b));
  t((a || b) && b);
  t(a || (a || b));
  t((a || b) || b);
  t(a ?? (a || b));
  t((a || b) ?? b);
  t(p && (a || b));
  t(p || (a || b));
  t((a && (a || b)) || b);
  t((c || (a || b)) && b);
  t(a && (c ? (a || b) : b));
  t((a || b) ? 1 : 2);
  t(c ? (a || b) : 9);
  t(c ? 9 : (a || b));
  t(c ? (a ? (a || b) : 1) : 2);
  t(!(a || b));
  t(typeof (a || b));
  t(void (a || b));
  t(-((a || b) as any));
  t(((a || b) as any) + 1);
  t(1 + ((a || b) as any));
  t(9 - ((a || b) as any));
  t(((a || b) as any) - 1);
  t(2 * ((a || b) as any));
  t(((a || b) as any) % 4);
  t(((a || b) as any) ** 2);
  t(((a || b) as any) | 1);
  t((a || b) === a);
  t(a !== (a || b));
  t((a || b) == null);
  t(((a || b) as any) < 3);
  t(`[${a || b}]`);
  t('<' + (a || b) + '>');
  t([(a || b), 1]);
  t([...[(a || b)], 2]);
  t(({ k: (a || b), j: 1 }));
  t(({ [String(a || b)]: 1 }));
  t(id(a || b));
  t((n++, (a || b)));
  t((z = (a || b)));
  t((z ||= (a || b)));
  t((z &&= (a || b)));
  t((z ??= (a || b)));
  t((z += ((a || b) as any)));
  t((o.k ||= (a || b)));
  t((o.k = (a || b)));
  t(xs[(a || b) as any]);
  t(((a || b) as any)?.length);
  t(String(a || b).length);
  t(Math.max(1, (a || b) as any));
  t(new Box(a || b).v);
  t((() => (a || b))());
  t(((v: any = (a || b)) => v)());
  t(xs.map((x) => (a || b)));
  t(xs.filter((x) => (a || b)));
  t(xs.some((x) => (a || b)));
  t(xs.every((x) => x === 9 || (a || b)));
  if (a || b) t(1); else t(2);
  if (p) t(1); else if (a || b) t(2); else t(3);
  for (let g = 0; g < 2 && (a || b); g++) t(g);
  switch (a as any) { case (a || b): t(1); break; default: t(2); }
  switch ((a || b) as any) { case a: t(1); break; default: t(2); }
  for (const x of [(a || b), 1]) t(x);
  { const [y = (a || b)] = [] as any[]; t(y); }
  { const y = (a || b); t(y); }
  try { throw [(a || b), 1]; } catch (e) { t(e); }
  return r + n + show(z) + show(o);
}
function bools(a: any, b: any, c: number, p: boolean, q: boolean): string {
  let r = ''; let n = 0; let z: any = 0; const o: any = { k: 0 }; const xs: any[] = [3, 0, 'x'];
  const t = (v: any): void => { r += show(v) + ' '; };
  t(p || q);
  t(a && (p || q));
  t((p || q) && b);
  t(a || (p || q));
  t((p || q) || b);
  t(a ?? (p || q));
  t((p || q) ?? b);
  t(p && (p || q));
  t(p || (p || q));
  t((a && (p || q)) || b);
  t((c || (p || q)) && b);
  t(a && (c ? (p || q) : b));
  t((p || q) ? 1 : 2);
  t(c ? (p || q) : 9);
  t(c ? 9 : (p || q));
  t(c ? (a ? (p || q) : 1) : 2);
  t(!(p || q));
  t(typeof (p || q));
  t(void (p || q));
  t(-((p || q) as any));
  t(((p || q) as any) + 1);
  t(1 + ((p || q) as any));
  t(9 - ((p || q) as any));
  t(((p || q) as any) - 1);
  t(2 * ((p || q) as any));
  t(((p || q) as any) % 4);
  t(((p || q) as any) ** 2);
  t(((p || q) as any) | 1);
  t((p || q) === a);
  t(a !== (p || q));
  t((p || q) == null);
  t(((p || q) as any) < 3);
  t(`[${p || q}]`);
  t('<' + (p || q) + '>');
  t([(p || q), 1]);
  t([...[(p || q)], 2]);
  t(({ k: (p || q), j: 1 }));
  t(({ [String(p || q)]: 1 }));
  t(id(p || q));
  t((n++, (p || q)));
  t((z = (p || q)));
  t((z ||= (p || q)));
  t((z &&= (p || q)));
  t((z ??= (p || q)));
  t((z += ((p || q) as any)));
  t((o.k ||= (p || q)));
  t((o.k = (p || q)));
  t(xs[(p || q) as any]);
  t(((p || q) as any)?.length);
  t(String(p || q).length);
  t(Math.max(1, (p || q) as any));
  t(new Box(p || q).v);
  t((() => (p || q))());
  t(((v: any = (p || q)) => v)());
  t(xs.map((x) => (p || q)));
  t(xs.filter((x) => (p || q)));
  t(xs.some((x) => (p || q)));
  t(xs.every((x) => x === 9 || (p || q)));
  if (p || q) t(1); else t(2);
  if (p) t(1); else if (p || q) t(2); else t(3);
  for (let g = 0; g < 2 && (p || q); g++) t(g);
  switch (a as any) { case (p || q): t(1); break; default: t(2); }
  switch ((p || q) as any) { case a: t(1); break; default: t(2); }
  for (const x of [(p || q), 1]) t(x);
  { const [y = (p || q)] = [] as any[]; t(y); }
  { const y = (p || q); t(y); }
  try { throw [(p || q), 1]; } catch (e) { t(e); }
  return r + n + show(z) + show(o);
}
function andSet(a: any, b: any, c: number, p: boolean, q: boolean): string {
  let r = ''; let n = 0; let z: any = 0; const o: any = { k: 0 }; const xs: any[] = [3, 0, 'x'];
  const t = (v: any): void => { r += show(v) + ' '; };
  t(a && (n += 1));
  t(a && (a && (n += 1)));
  t((a && (n += 1)) && b);
  t(a || (a && (n += 1)));
  t((a && (n += 1)) || b);
  t(a ?? (a && (n += 1)));
  t((a && (n += 1)) ?? b);
  t(p && (a && (n += 1)));
  t(p || (a && (n += 1)));
  t((a && (a && (n += 1))) || b);
  t((c || (a && (n += 1))) && b);
  t(a && (c ? (a && (n += 1)) : b));
  t((a && (n += 1)) ? 1 : 2);
  t(c ? (a && (n += 1)) : 9);
  t(c ? 9 : (a && (n += 1)));
  t(c ? (a ? (a && (n += 1)) : 1) : 2);
  t(!(a && (n += 1)));
  t(typeof (a && (n += 1)));
  t(void (a && (n += 1)));
  t(-((a && (n += 1)) as any));
  t(((a && (n += 1)) as any) + 1);
  t(1 + ((a && (n += 1)) as any));
  t(9 - ((a && (n += 1)) as any));
  t(((a && (n += 1)) as any) - 1);
  t(2 * ((a && (n += 1)) as any));
  t(((a && (n += 1)) as any) % 4);
  t(((a && (n += 1)) as any) ** 2);
  t(((a && (n += 1)) as any) | 1);
  t((a && (n += 1)) === a);
  t(a !== (a && (n += 1)));
  t((a && (n += 1)) == null);
  t(((a && (n += 1)) as any) < 3);
  t(`[${a && (n += 1)}]`);
  t('<' + (a && (n += 1)) + '>');
  t([(a && (n += 1)), 1]);
  t([...[(a && (n += 1))], 2]);
  t(({ k: (a && (n += 1)), j: 1 }));
  t(({ [String(a && (n += 1))]: 1 }));
  t(id(a && (n += 1)));
  t((n++, (a && (n += 1))));
  t((z = (a && (n += 1))));
  t((z ||= (a && (n += 1))));
  t((z &&= (a && (n += 1))));
  t((z ??= (a && (n += 1))));
  t((z += ((a && (n += 1)) as any)));
  t((o.k ||= (a && (n += 1))));
  t((o.k = (a && (n += 1))));
  t(xs[(a && (n += 1)) as any]);
  t(((a && (n += 1)) as any)?.length);
  t(String(a && (n += 1)).length);
  t(Math.max(1, (a && (n += 1)) as any));
  t(new Box(a && (n += 1)).v);
  if (a && (n += 1)) t(1); else t(2);
  if (p) t(1); else if (a && (n += 1)) t(2); else t(3);
  for (let g = 0; g < 2 && (a && (n += 1)); g++) t(g);
  switch (a as any) { case (a && (n += 1)): t(1); break; default: t(2); }
  switch ((a && (n += 1)) as any) { case a: t(1); break; default: t(2); }
  for (const x of [(a && (n += 1)), 1]) t(x);
  { const [y = (a && (n += 1))] = [] as any[]; t(y); }
  { const y = (a && (n += 1)); t(y); }
  try { throw [(a && (n += 1)), 1]; } catch (e) { t(e); }
  return r + n + show(z) + show(o);
}
function coalesce(a: any, b: any, c: number, p: boolean, q: boolean): string {
  let r = ''; let n = 0; let z: any = 0; const o: any = { k: 0 }; const xs: any[] = [3, 0, 'x'];
  const t = (v: any): void => { r += show(v) + ' '; };
  t(a ?? (n += 1));
  t(a && (a ?? (n += 1)));
  t((a ?? (n += 1)) && b);
  t(a || (a ?? (n += 1)));
  t((a ?? (n += 1)) || b);
  t(a ?? (a ?? (n += 1)));
  t((a ?? (n += 1)) ?? b);
  t(p && (a ?? (n += 1)));
  t(p || (a ?? (n += 1)));
  t((a && (a ?? (n += 1))) || b);
  t((c || (a ?? (n += 1))) && b);
  t(a && (c ? (a ?? (n += 1)) : b));
  t((a ?? (n += 1)) ? 1 : 2);
  t(c ? (a ?? (n += 1)) : 9);
  t(c ? 9 : (a ?? (n += 1)));
  t(c ? (a ? (a ?? (n += 1)) : 1) : 2);
  t(!(a ?? (n += 1)));
  t(typeof (a ?? (n += 1)));
  t(void (a ?? (n += 1)));
  t(-((a ?? (n += 1)) as any));
  t(((a ?? (n += 1)) as any) + 1);
  t(1 + ((a ?? (n += 1)) as any));
  t(9 - ((a ?? (n += 1)) as any));
  t(((a ?? (n += 1)) as any) - 1);
  t(2 * ((a ?? (n += 1)) as any));
  t(((a ?? (n += 1)) as any) % 4);
  t(((a ?? (n += 1)) as any) ** 2);
  t(((a ?? (n += 1)) as any) | 1);
  t((a ?? (n += 1)) === a);
  t(a !== (a ?? (n += 1)));
  t((a ?? (n += 1)) == null);
  t(((a ?? (n += 1)) as any) < 3);
  t(`[${a ?? (n += 1)}]`);
  t('<' + (a ?? (n += 1)) + '>');
  t([(a ?? (n += 1)), 1]);
  t([...[(a ?? (n += 1))], 2]);
  t(({ k: (a ?? (n += 1)), j: 1 }));
  t(({ [String(a ?? (n += 1))]: 1 }));
  t(id(a ?? (n += 1)));
  t((n++, (a ?? (n += 1))));
  t((z = (a ?? (n += 1))));
  t((z ||= (a ?? (n += 1))));
  t((z &&= (a ?? (n += 1))));
  t((z ??= (a ?? (n += 1))));
  t((z += ((a ?? (n += 1)) as any)));
  t((o.k ||= (a ?? (n += 1))));
  t((o.k = (a ?? (n += 1))));
  t(xs[(a ?? (n += 1)) as any]);
  t(((a ?? (n += 1)) as any)?.length);
  t(String(a ?? (n += 1)).length);
  t(Math.max(1, (a ?? (n += 1)) as any));
  t(new Box(a ?? (n += 1)).v);
  if (a ?? (n += 1)) t(1); else t(2);
  if (p) t(1); else if (a ?? (n += 1)) t(2); else t(3);
  for (let g = 0; g < 2 && (a ?? (n += 1)); g++) t(g);
  switch (a as any) { case (a ?? (n += 1)): t(1); break; default: t(2); }
  switch ((a ?? (n += 1)) as any) { case a: t(1); break; default: t(2); }
  for (const x of [(a ?? (n += 1)), 1]) t(x);
  { const [y = (a ?? (n += 1))] = [] as any[]; t(y); }
  { const y = (a ?? (n += 1)); t(y); }
  try { throw [(a ?? (n += 1)), 1]; } catch (e) { t(e); }
  return r + n + show(z) + show(o);
}
function not(a: any, b: any, c: number, p: boolean, q: boolean): string {
  let r = ''; let n = 0; let z: any = 0; const o: any = { k: 0 }; const xs: any[] = [3, 0, 'x'];
  const t = (v: any): void => { r += show(v) + ' '; };
  t(!a);
  t(a && (!a));
  t((!a) && b);
  t(a || (!a));
  t((!a) || b);
  t(a ?? (!a));
  t((!a) ?? b);
  t(p && (!a));
  t(p || (!a));
  t((a && (!a)) || b);
  t((c || (!a)) && b);
  t(a && (c ? (!a) : b));
  t((!a) ? 1 : 2);
  t(c ? (!a) : 9);
  t(c ? 9 : (!a));
  t(c ? (a ? (!a) : 1) : 2);
  t(!(!a));
  t(typeof (!a));
  t(void (!a));
  t(-((!a) as any));
  t(((!a) as any) + 1);
  t(1 + ((!a) as any));
  t(9 - ((!a) as any));
  t(((!a) as any) - 1);
  t(2 * ((!a) as any));
  t(((!a) as any) % 4);
  t(((!a) as any) ** 2);
  t(((!a) as any) | 1);
  t((!a) === a);
  t(a !== (!a));
  t((!a) == null);
  t(((!a) as any) < 3);
  t(`[${!a}]`);
  t('<' + (!a) + '>');
  t([(!a), 1]);
  t([...[(!a)], 2]);
  t(({ k: (!a), j: 1 }));
  t(({ [String(!a)]: 1 }));
  t(id(!a));
  t((n++, (!a)));
  t((z = (!a)));
  t((z ||= (!a)));
  t((z &&= (!a)));
  t((z ??= (!a)));
  t((z += ((!a) as any)));
  t((o.k ||= (!a)));
  t((o.k = (!a)));
  t(xs[(!a) as any]);
  t(((!a) as any)?.length);
  t(String(!a).length);
  t(Math.max(1, (!a) as any));
  t(new Box(!a).v);
  t((() => (!a))());
  t(((v: any = (!a)) => v)());
  t(xs.map((x) => (!a)));
  t(xs.filter((x) => (!a)));
  t(xs.some((x) => (!a)));
  t(xs.every((x) => x === 9 || (!a)));
  if (!a) t(1); else t(2);
  if (p) t(1); else if (!a) t(2); else t(3);
  for (let g = 0; g < 2 && (!a); g++) t(g);
  switch (a as any) { case (!a): t(1); break; default: t(2); }
  switch ((!a) as any) { case a: t(1); break; default: t(2); }
  for (const x of [(!a), 1]) t(x);
  { const [y = (!a)] = [] as any[]; t(y); }
  { const y = (!a); t(y); }
  try { throw [(!a), 1]; } catch (e) { t(e); }
  return r + n + show(z) + show(o);
}
function compare(a: any, b: any, c: number, p: boolean, q: boolean): string {
  let r = ''; let n = 0; let z: any = 0; const o: any = { k: 0 }; const xs: any[] = [3, 0, 'x'];
  const t = (v: any): void => { r += show(v) + ' '; };
  t(a === b);
  t(a && (a === b));
  t((a === b) && b);
  t(a || (a === b));
  t((a === b) || b);
  t(a ?? (a === b));
  t((a === b) ?? b);
  t(p && (a === b));
  t(p || (a === b));
  t((a && (a === b)) || b);
  t((c || (a === b)) && b);
  t(a && (c ? (a === b) : b));
  t((a === b) ? 1 : 2);
  t(c ? (a === b) : 9);
  t(c ? 9 : (a === b));
  t(c ? (a ? (a === b) : 1) : 2);
  t(!(a === b));
  t(typeof (a === b));
  t(void (a === b));
  t(-((a === b) as any));
  t(((a === b) as any) + 1);
  t(1 + ((a === b) as any));
  t(9 - ((a === b) as any));
  t(((a === b) as any) - 1);
  t(2 * ((a === b) as any));
  t(((a === b) as any) % 4);
  t(((a === b) as any) ** 2);
  t(((a === b) as any) | 1);
  t((a === b) === a);
  t(a !== (a === b));
  t((a === b) == null);
  t(((a === b) as any) < 3);
  t(`[${a === b}]`);
  t('<' + (a === b) + '>');
  t([(a === b), 1]);
  t([...[(a === b)], 2]);
  t(({ k: (a === b), j: 1 }));
  t(({ [String(a === b)]: 1 }));
  t(id(a === b));
  t((n++, (a === b)));
  t((z = (a === b)));
  t((z ||= (a === b)));
  t((z &&= (a === b)));
  t((z ??= (a === b)));
  t((z += ((a === b) as any)));
  t((o.k ||= (a === b)));
  t((o.k = (a === b)));
  t(xs[(a === b) as any]);
  t(((a === b) as any)?.length);
  t(String(a === b).length);
  t(Math.max(1, (a === b) as any));
  t(new Box(a === b).v);
  t((() => (a === b))());
  t(((v: any = (a === b)) => v)());
  t(xs.map((x) => (a === b)));
  t(xs.filter((x) => (a === b)));
  t(xs.some((x) => (a === b)));
  t(xs.every((x) => x === 9 || (a === b)));
  if (a === b) t(1); else t(2);
  if (p) t(1); else if (a === b) t(2); else t(3);
  for (let g = 0; g < 2 && (a === b); g++) t(g);
  switch (a as any) { case (a === b): t(1); break; default: t(2); }
  switch ((a === b) as any) { case a: t(1); break; default: t(2); }
  for (const x of [(a === b), 1]) t(x);
  { const [y = (a === b)] = [] as any[]; t(y); }
  { const y = (a === b); t(y); }
  try { throw [(a === b), 1]; } catch (e) { t(e); }
  return r + n + show(z) + show(o);
}
function arrow(a: any, b: any, c: number, p: boolean, q: boolean): string {
  let r = ''; let n = 0; let z: any = 0; const o: any = { k: 0 }; const xs: any[] = [3, 0, 'x'];
  const t = (v: any): void => { r += show(v) + ' '; };
  t(() => a);
  t(a && (() => a));
  t((() => a) && b);
  t(a || (() => a));
  t((() => a) || b);
  t(a ?? (() => a));
  t((() => a) ?? b);
  t(p && (() => a));
  t(p || (() => a));
  t((a && (() => a)) || b);
  t((c || (() => a)) && b);
  t(a && (c ? (() => a) : b));
  t((() => a) ? 1 : 2);
  t(c ? (() => a) : 9);
  t(c ? 9 : (() => a));
  t(c ? (a ? (() => a) : 1) : 2);
  t(!(() => a));
  t(typeof (() => a));
  t(void (() => a));
  t(-((() => a) as any));
  t(((() => a) as any) + 1);
  t(1 + ((() => a) as any));
  t(9 - ((() => a) as any));
  t(((() => a) as any) - 1);
  t(2 * ((() => a) as any));
  t(((() => a) as any) % 4);
  t(((() => a) as any) ** 2);
  t(((() => a) as any) | 1);
  t((() => a) === a);
  t(a !== (() => a));
  t((() => a) == null);
  t(((() => a) as any) < 3);
  t(`[${() => a}]`);
  t('<' + (() => a) + '>');
  t([(() => a), 1]);
  t([...[(() => a)], 2]);
  t(({ k: (() => a), j: 1 }));
  t(({ [String(() => a)]: 1 }));
  t(id(() => a));
  t((n++, (() => a)));
  t((z = (() => a)));
  t((z ||= (() => a)));
  t((z &&= (() => a)));
  t((z ??= (() => a)));
  t((z += ((() => a) as any)));
  t((o.k ||= (() => a)));
  t((o.k = (() => a)));
  t(xs[(() => a) as any]);
  t(((() => a) as any)?.length);
  t(String(() => a).length);
  t(Math.max(1, (() => a) as any));
  t(new Box(() => a).v);
  t((() => (() => a))());
  t(((v: any = (() => a)) => v)());
  t(xs.map((x) => (() => a)));
  t(xs.filter((x) => (() => a)));
  t(xs.some((x) => (() => a)));
  t(xs.every((x) => x === 9 || (() => a)));
  if (() => a) t(1); else t(2);
  if (p) t(1); else if (() => a) t(2); else t(3);
  for (let g = 0; g < 2 && (() => a); g++) t(g);
  switch (a as any) { case (() => a): t(1); break; default: t(2); }
  switch ((() => a) as any) { case a: t(1); break; default: t(2); }
  for (const x of [(() => a), 1]) t(x);
  { const [y = (() => a)] = [] as any[]; t(y); }
  { const y = (() => a); t(y); }
  try { throw [(() => a), 1]; } catch (e) { t(e); }
  return r + n + show(z) + show(o);
}
function set(a: any, b: any, c: number, p: boolean, q: boolean): string {
  let r = ''; let n = 0; let z: any = 0; const o: any = { k: 0 }; const xs: any[] = [3, 0, 'x'];
  const t = (v: any): void => { r += show(v) + ' '; };
  t(n = c + 7);
  t(a && (n = c + 7));
  t((n = c + 7) && b);
  t(a || (n = c + 7));
  t((n = c + 7) || b);
  t(a ?? (n = c + 7));
  t((n = c + 7) ?? b);
  t(p && (n = c + 7));
  t(p || (n = c + 7));
  t((a && (n = c + 7)) || b);
  t((c || (n = c + 7)) && b);
  t(a && (c ? (n = c + 7) : b));
  t((n = c + 7) ? 1 : 2);
  t(c ? (n = c + 7) : 9);
  t(c ? 9 : (n = c + 7));
  t(c ? (a ? (n = c + 7) : 1) : 2);
  t(!(n = c + 7));
  t(typeof (n = c + 7));
  t(void (n = c + 7));
  t(-((n = c + 7) as any));
  t(((n = c + 7) as any) + 1);
  t(1 + ((n = c + 7) as any));
  t(9 - ((n = c + 7) as any));
  t(((n = c + 7) as any) - 1);
  t(2 * ((n = c + 7) as any));
  t(((n = c + 7) as any) % 4);
  t(((n = c + 7) as any) ** 2);
  t(((n = c + 7) as any) | 1);
  t((n = c + 7) === a);
  t(a !== (n = c + 7));
  t((n = c + 7) == null);
  t(((n = c + 7) as any) < 3);
  t(`[${n = c + 7}]`);
  t('<' + (n = c + 7) + '>');
  t([(n = c + 7), 1]);
  t([...[(n = c + 7)], 2]);
  t(({ k: (n = c + 7), j: 1 }));
  t(({ [String(n = c + 7)]: 1 }));
  t(id(n = c + 7));
  t((n++, (n = c + 7)));
  t((z = (n = c + 7)));
  t((z ||= (n = c + 7)));
  t((z &&= (n = c + 7)));
  t((z ??= (n = c + 7)));
  t((z += ((n = c + 7) as any)));
  t((o.k ||= (n = c + 7)));
  t((o.k = (n = c + 7)));
  t(xs[(n = c + 7) as any]);
  t(((n = c + 7) as any)?.length);
  t(String(n = c + 7).length);
  t(Math.max(1, (n = c + 7) as any));
  t(new Box(n = c + 7).v);
  if (n = c + 7) t(1); else t(2);
  if (p) t(1); else if (n = c + 7) t(2); else t(3);
  for (let g = 0; g < 2 && (n = c + 7); g++) t(g);
  switch (a as any) { case (n = c + 7): t(1); break; default: t(2); }
  switch ((n = c + 7) as any) { case a: t(1); break; default: t(2); }
  for (const x of [(n = c + 7), 1]) t(x);
  { const [y = (n = c + 7)] = [] as any[]; t(y); }
  { const y = (n = c + 7); t(y); }
  try { throw [(n = c + 7), 1]; } catch (e) { t(e); }
  return r + n + show(z) + show(o);
}
function sum(a: any, b: any, c: number, p: boolean, q: boolean): string {
  let r = ''; let n = 0; let z: any = 0; const o: any = { k: 0 }; const xs: any[] = [3, 0, 'x'];
  const t = (v: any): void => { r += show(v) + ' '; };
  t(n + 1);
  t(a && (n + 1));
  t((n + 1) && b);
  t(a || (n + 1));
  t((n + 1) || b);
  t(a ?? (n + 1));
  t((n + 1) ?? b);
  t(p && (n + 1));
  t(p || (n + 1));
  t((a && (n + 1)) || b);
  t((c || (n + 1)) && b);
  t(a && (c ? (n + 1) : b));
  t((n + 1) ? 1 : 2);
  t(c ? (n + 1) : 9);
  t(c ? 9 : (n + 1));
  t(c ? (a ? (n + 1) : 1) : 2);
  t(!(n + 1));
  t(typeof (n + 1));
  t(void (n + 1));
  t(-((n + 1) as any));
  t(((n + 1) as any) + 1);
  t(1 + ((n + 1) as any));
  t(9 - ((n + 1) as any));
  t(((n + 1) as any) - 1);
  t(2 * ((n + 1) as any));
  t(((n + 1) as any) % 4);
  t(((n + 1) as any) ** 2);
  t(((n + 1) as any) | 1);
  t((n + 1) === a);
  t(a !== (n + 1));
  t((n + 1) == null);
  t(((n + 1) as any) < 3);
  t(`[${n + 1}]`);
  t('<' + (n + 1) + '>');
  t([(n + 1), 1]);
  t([...[(n + 1)], 2]);
  t(({ k: (n + 1), j: 1 }));
  t(({ [String(n + 1)]: 1 }));
  t(id(n + 1));
  t((n++, (n + 1)));
  t((z = (n + 1)));
  t((z ||= (n + 1)));
  t((z &&= (n + 1)));
  t((z ??= (n + 1)));
  t((z += ((n + 1) as any)));
  t((o.k ||= (n + 1)));
  t((o.k = (n + 1)));
  t(xs[(n + 1) as any]);
  t(((n + 1) as any)?.length);
  t(String(n + 1).length);
  t(Math.max(1, (n + 1) as any));
  t(new Box(n + 1).v);
  t((() => (n + 1))());
  t(((v: any = (n + 1)) => v)());
  t(xs.map((x) => (n + 1)));
  t(xs.filter((x) => (n + 1)));
  t(xs.some((x) => (n + 1)));
  t(xs.every((x) => x === 9 || (n + 1)));
  if (n + 1) t(1); else t(2);
  if (p) t(1); else if (n + 1) t(2); else t(3);
  for (let g = 0; g < 2 && (n + 1); g++) t(g);
  switch (a as any) { case (n + 1): t(1); break; default: t(2); }
  switch ((n + 1) as any) { case a: t(1); break; default: t(2); }
  for (const x of [(n + 1), 1]) t(x);
  { const [y = (n + 1)] = [] as any[]; t(y); }
  { const y = (n + 1); t(y); }
  try { throw [(n + 1), 1]; } catch (e) { t(e); }
  return r + n + show(z) + show(o);
}
function comma(a: any, b: any, c: number, p: boolean, q: boolean): string {
  let r = ''; let n = 0; let z: any = 0; const o: any = { k: 0 }; const xs: any[] = [3, 0, 'x'];
  const t = (v: any): void => { r += show(v) + ' '; };
  t((n++, a));
  t(a && ((n++, a)));
  t(((n++, a)) && b);
  t(a || ((n++, a)));
  t(((n++, a)) || b);
  t(a ?? ((n++, a)));
  t(((n++, a)) ?? b);
  t(p && ((n++, a)));
  t(p || ((n++, a)));
  t((a && ((n++, a))) || b);
  t((c || ((n++, a))) && b);
  t(a && (c ? ((n++, a)) : b));
  t(((n++, a)) ? 1 : 2);
  t(c ? ((n++, a)) : 9);
  t(c ? 9 : ((n++, a)));
  t(c ? (a ? ((n++, a)) : 1) : 2);
  t(!((n++, a)));
  t(typeof ((n++, a)));
  t(void ((n++, a)));
  t(-(((n++, a)) as any));
  t((((n++, a)) as any) + 1);
  t(1 + (((n++, a)) as any));
  t(9 - (((n++, a)) as any));
  t((((n++, a)) as any) - 1);
  t(2 * (((n++, a)) as any));
  t((((n++, a)) as any) % 4);
  t((((n++, a)) as any) ** 2);
  t((((n++, a)) as any) | 1);
  t(((n++, a)) === a);
  t(a !== ((n++, a)));
  t(((n++, a)) == null);
  t((((n++, a)) as any) < 3);
  t(`[${(n++, a)}]`);
  t('<' + ((n++, a)) + '>');
  t([((n++, a)), 1]);
  t([...[((n++, a))], 2]);
  t(({ k: ((n++, a)), j: 1 }));
  t(({ [String((n++, a))]: 1 }));
  t(id((n++, a)));
  t((n++, ((n++, a))));
  t((z = ((n++, a))));
  t((z ||= ((n++, a))));
  t((z &&= ((n++, a))));
  t((z ??= ((n++, a))));
  t((z += (((n++, a)) as any)));
  t((o.k ||= ((n++, a))));
  t((o.k = ((n++, a))));
  t(xs[((n++, a)) as any]);
  t((((n++, a)) as any)?.length);
  t(String((n++, a)).length);
  t(Math.max(1, ((n++, a)) as any));
  t(new Box((n++, a)).v);
  if ((n++, a)) t(1); else t(2);
  if (p) t(1); else if ((n++, a)) t(2); else t(3);
  for (let g = 0; g < 2 && ((n++, a)); g++) t(g);
  switch (a as any) { case ((n++, a)): t(1); break; default: t(2); }
  switch (((n++, a)) as any) { case a: t(1); break; default: t(2); }
  for (const x of [((n++, a)), 1]) t(x);
  { const [y = ((n++, a))] = [] as any[]; t(y); }
  { const y = ((n++, a)); t(y); }
  try { throw [((n++, a)), 1]; } catch (e) { t(e); }
  return r + n + show(z) + show(o);
}
async function awaited(a: any, b: any, c: number, p: boolean, q: boolean): Promise<string> {
  let r = ''; let n = 0; let z: any = 0; const o: any = { k: 0 }; const xs: any[] = [3, 0, 'x'];
  const t = (v: any): void => { r += show(v) + ' '; };
  t(await later(a));
  t(a && (await later(a)));
  t((await later(a)) && b);
  t(a || (await later(a)));
  t((await later(a)) || b);
  t(a ?? (await later(a)));
  t((await later(a)) ?? b);
  t(p && (await later(a)));
  t(p || (await later(a)));
  t((a && (await later(a))) || b);
  t((c || (await later(a))) && b);
  t(a && (c ? (await later(a)) : b));
  t((await later(a)) ? 1 : 2);
  t(c ? (await later(a)) : 9);
  t(c ? 9 : (await later(a)));
  t(c ? (a ? (await later(a)) : 1) : 2);
  t(!(await later(a)));
  t(typeof (await later(a)));
  t(void (await later(a)));
  t(-((await later(a)) as any));
  t(((await later(a)) as any) + 1);
  t(1 + ((await later(a)) as any));
  t(9 - ((await later(a)) as any));
  t(((await later(a)) as any) - 1);
  t(2 * ((await later(a)) as any));
  t(((await later(a)) as any) % 4);
  t(((await later(a)) as any) ** 2);
  t(((await later(a)) as any) | 1);
  t((await later(a)) === a);
  t(a !== (await later(a)));
  t((await later(a)) == null);
  t(((await later(a)) as any) < 3);
  t(`[${await later(a)}]`);
  t('<' + (await later(a)) + '>');
  t([(await later(a)), 1]);
  t([...[(await later(a))], 2]);
  t(({ k: (await later(a)), j: 1 }));
  t(({ [String(await later(a))]: 1 }));
  t(id(await later(a)));
  t((n++, (await later(a))));
  t((z = (await later(a))));
  t((z ||= (await later(a))));
  t((z &&= (await later(a))));
  t((z ??= (await later(a))));
  t((z += ((await later(a)) as any)));
  t((o.k ||= (await later(a))));
  t((o.k = (await later(a))));
  t(xs[(await later(a)) as any]);
  t(((await later(a)) as any)?.length);
  t(String(await later(a)).length);
  t(Math.max(1, (await later(a)) as any));
  t(new Box(await later(a)).v);
  if (await later(a)) t(1); else t(2);
  if (p) t(1); else if (await later(a)) t(2); else t(3);
  for (let g = 0; g < 2 && (await later(a)); g++) t(g);
  switch (a as any) { case (await later(a)): t(1); break; default: t(2); }
  switch ((await later(a)) as any) { case a: t(1); break; default: t(2); }
  for (const x of [(await later(a)), 1]) t(x);
  { const [y = (await later(a))] = [] as any[]; t(y); }
  { const y = (await later(a)); t(y); }
  try { throw [(await later(a)), 1]; } catch (e) { t(e); }
  return r + n + show(z) + show(o);
}
async function condAwait(a: any, b: any, c: number, p: boolean, q: boolean): Promise<string> {
  let r = ''; let n = 0; let z: any = 0; const o: any = { k: 0 }; const xs: any[] = [3, 0, 'x'];
  const t = (v: any): void => { r += show(v) + ' '; };
  t(c ? await later(b) : a);
  t(a && (c ? await later(b) : a));
  t((c ? await later(b) : a) && b);
  t(a || (c ? await later(b) : a));
  t((c ? await later(b) : a) || b);
  t(a ?? (c ? await later(b) : a));
  t((c ? await later(b) : a) ?? b);
  t(p && (c ? await later(b) : a));
  t(p || (c ? await later(b) : a));
  t((a && (c ? await later(b) : a)) || b);
  t((c || (c ? await later(b) : a)) && b);
  t(a && (c ? (c ? await later(b) : a) : b));
  t((c ? await later(b) : a) ? 1 : 2);
  t(c ? (c ? await later(b) : a) : 9);
  t(c ? 9 : (c ? await later(b) : a));
  t(c ? (a ? (c ? await later(b) : a) : 1) : 2);
  t(!(c ? await later(b) : a));
  t(typeof (c ? await later(b) : a));
  t(void (c ? await later(b) : a));
  t(-((c ? await later(b) : a) as any));
  t(((c ? await later(b) : a) as any) + 1);
  t(1 + ((c ? await later(b) : a) as any));
  t(9 - ((c ? await later(b) : a) as any));
  t(((c ? await later(b) : a) as any) - 1);
  t(2 * ((c ? await later(b) : a) as any));
  t(((c ? await later(b) : a) as any) % 4);
  t(((c ? await later(b) : a) as any) ** 2);
  t(((c ? await later(b) : a) as any) | 1);
  t((c ? await later(b) : a) === a);
  t(a !== (c ? await later(b) : a));
  t((c ? await later(b) : a) == null);
  t(((c ? await later(b) : a) as any) < 3);
  t(`[${c ? await later(b) : a}]`);
  t('<' + (c ? await later(b) : a) + '>');
  t([(c ? await later(b) : a), 1]);
  t([...[(c ? await later(b) : a)], 2]);
  t(({ k: (c ? await later(b) : a), j: 1 }));
  t(({ [String(c ? await later(b) : a)]: 1 }));
  t(id(c ? await later(b) : a));
  t((n++, (c ? await later(b) : a)));
  t((z = (c ? await later(b) : a)));
  t((z ||= (c ? await later(b) : a)));
  t((z &&= (c ? await later(b) : a)));
  t((z ??= (c ? await later(b) : a)));
  t((z += ((c ? await later(b) : a) as any)));
  t((o.k ||= (c ? await later(b) : a)));
  t((o.k = (c ? await later(b) : a)));
  t(xs[(c ? await later(b) : a) as any]);
  t(((c ? await later(b) : a) as any)?.length);
  t(String(c ? await later(b) : a).length);
  t(Math.max(1, (c ? await later(b) : a) as any));
  t(new Box(c ? await later(b) : a).v);
  if (c ? await later(b) : a) t(1); else t(2);
  if (p) t(1); else if (c ? await later(b) : a) t(2); else t(3);
  for (let g = 0; g < 2 && (c ? await later(b) : a); g++) t(g);
  switch (a as any) { case (c ? await later(b) : a): t(1); break; default: t(2); }
  switch ((c ? await later(b) : a) as any) { case a: t(1); break; default: t(2); }
  for (const x of [(c ? await later(b) : a), 1]) t(x);
  { const [y = (c ? await later(b) : a)] = [] as any[]; t(y); }
  { const y = (c ? await later(b) : a); t(y); }
  try { throw [(c ? await later(b) : a), 1]; } catch (e) { t(e); }
  return r + n + show(z) + show(o);
}
async function awaitCond(a: any, b: any, c: number, p: boolean, q: boolean): Promise<string> {
  let r = ''; let n = 0; let z: any = 0; const o: any = { k: 0 }; const xs: any[] = [3, 0, 'x'];
  const t = (v: any): void => { r += show(v) + ' '; };
  t(await (c ? later(a) : later(b)));
  t(a && (await (c ? later(a) : later(b))));
  t((await (c ? later(a) : later(b))) && b);
  t(a || (await (c ? later(a) : later(b))));
  t((await (c ? later(a) : later(b))) || b);
  t(a ?? (await (c ? later(a) : later(b))));
  t((await (c ? later(a) : later(b))) ?? b);
  t(p && (await (c ? later(a) : later(b))));
  t(p || (await (c ? later(a) : later(b))));
  t((a && (await (c ? later(a) : later(b)))) || b);
  t((c || (await (c ? later(a) : later(b)))) && b);
  t(a && (c ? (await (c ? later(a) : later(b))) : b));
  t((await (c ? later(a) : later(b))) ? 1 : 2);
  t(c ? (await (c ? later(a) : later(b))) : 9);
  t(c ? 9 : (await (c ? later(a) : later(b))));
  t(c ? (a ? (await (c ? later(a) : later(b))) : 1) : 2);
  t(!(await (c ? later(a) : later(b))));
  t(typeof (await (c ? later(a) : later(b))));
  t(void (await (c ? later(a) : later(b))));
  t(-((await (c ? later(a) : later(b))) as any));
  t(((await (c ? later(a) : later(b))) as any) + 1);
  t(1 + ((await (c ? later(a) : later(b))) as any));
  t(9 - ((await (c ? later(a) : later(b))) as any));
  t(((await (c ? later(a) : later(b))) as any) - 1);
  t(2 * ((await (c ? later(a) : later(b))) as any));
  t(((await (c ? later(a) : later(b))) as any) % 4);
  t(((await (c ? later(a) : later(b))) as any) ** 2);
  t(((await (c ? later(a) : later(b))) as any) | 1);
  t((await (c ? later(a) : later(b))) === a);
  t(a !== (await (c ? later(a) : later(b))));
  t((await (c ? later(a) : later(b))) == null);
  t(((await (c ? later(a) : later(b))) as any) < 3);
  t(`[${await (c ? later(a) : later(b))}]`);
  t('<' + (await (c ? later(a) : later(b))) + '>');
  t([(await (c ? later(a) : later(b))), 1]);
  t([...[(await (c ? later(a) : later(b)))], 2]);
  t(({ k: (await (c ? later(a) : later(b))), j: 1 }));
  t(({ [String(await (c ? later(a) : later(b)))]: 1 }));
  t(id(await (c ? later(a) : later(b))));
  t((n++, (await (c ? later(a) : later(b)))));
  t((z = (await (c ? later(a) : later(b)))));
  t((z ||= (await (c ? later(a) : later(b)))));
  t((z &&= (await (c ? later(a) : later(b)))));
  t((z ??= (await (c ? later(a) : later(b)))));
  t((z += ((await (c ? later(a) : later(b))) as any)));
  t((o.k ||= (await (c ? later(a) : later(b)))));
  t((o.k = (await (c ? later(a) : later(b)))));
  t(xs[(await (c ? later(a) : later(b))) as any]);
  t(((await (c ? later(a) : later(b))) as any)?.length);
  t(String(await (c ? later(a) : later(b))).length);
  t(Math.max(1, (await (c ? later(a) : later(b))) as any));
  t(new Box(await (c ? later(a) : later(b))).v);
  if (await (c ? later(a) : later(b))) t(1); else t(2);
  if (p) t(1); else if (await (c ? later(a) : later(b))) t(2); else t(3);
  for (let g = 0; g < 2 && (await (c ? later(a) : later(b))); g++) t(g);
  switch (a as any) { case (await (c ? later(a) : later(b))): t(1); break; default: t(2); }
  switch ((await (c ? later(a) : later(b))) as any) { case a: t(1); break; default: t(2); }
  for (const x of [(await (c ? later(a) : later(b))), 1]) t(x);
  { const [y = (await (c ? later(a) : later(b)))] = [] as any[]; t(y); }
  { const y = (await (c ? later(a) : later(b))); t(y); }
  try { throw [(await (c ? later(a) : later(b))), 1]; } catch (e) { t(e); }
  return r + n + show(z) + show(o);
}
async function andAwait(a: any, b: any, c: number, p: boolean, q: boolean): Promise<string> {
  let r = ''; let n = 0; let z: any = 0; const o: any = { k: 0 }; const xs: any[] = [3, 0, 'x'];
  const t = (v: any): void => { r += show(v) + ' '; };
  t(a && (await later(b)));
  t(a && (a && (await later(b))));
  t((a && (await later(b))) && b);
  t(a || (a && (await later(b))));
  t((a && (await later(b))) || b);
  t(a ?? (a && (await later(b))));
  t((a && (await later(b))) ?? b);
  t(p && (a && (await later(b))));
  t(p || (a && (await later(b))));
  t((a && (a && (await later(b)))) || b);
  t((c || (a && (await later(b)))) && b);
  t(a && (c ? (a && (await later(b))) : b));
  t((a && (await later(b))) ? 1 : 2);
  t(c ? (a && (await later(b))) : 9);
  t(c ? 9 : (a && (await later(b))));
  t(c ? (a ? (a && (await later(b))) : 1) : 2);
  t(!(a && (await later(b))));
  t(typeof (a && (await later(b))));
  t(void (a && (await later(b))));
  t(-((a && (await later(b))) as any));
  t(((a && (await later(b))) as any) + 1);
  t(1 + ((a && (await later(b))) as any));
  t(9 - ((a && (await later(b))) as any));
  t(((a && (await later(b))) as any) - 1);
  t(2 * ((a && (await later(b))) as any));
  t(((a && (await later(b))) as any) % 4);
  t(((a && (await later(b))) as any) ** 2);
  t(((a && (await later(b))) as any) | 1);
  t((a && (await later(b))) === a);
  t(a !== (a && (await later(b))));
  t((a && (await later(b))) == null);
  t(((a && (await later(b))) as any) < 3);
  t(`[${a && (await later(b))}]`);
  t('<' + (a && (await later(b))) + '>');
  t([(a && (await later(b))), 1]);
  t([...[(a && (await later(b)))], 2]);
  t(({ k: (a && (await later(b))), j: 1 }));
  t(({ [String(a && (await later(b)))]: 1 }));
  t(id(a && (await later(b))));
  t((n++, (a && (await later(b)))));
  t((z = (a && (await later(b)))));
  t((z ||= (a && (await later(b)))));
  t((z &&= (a && (await later(b)))));
  t((z ??= (a && (await later(b)))));
  t((z += ((a && (await later(b))) as any)));
  t((o.k ||= (a && (await later(b)))));
  t((o.k = (a && (await later(b)))));
  t(xs[(a && (await later(b))) as any]);
  t(((a && (await later(b))) as any)?.length);
  t(String(a && (await later(b))).length);
  t(Math.max(1, (a && (await later(b))) as any));
  t(new Box(a && (await later(b))).v);
  if (a && (await later(b))) t(1); else t(2);
  if (p) t(1); else if (a && (await later(b))) t(2); else t(3);
  for (let g = 0; g < 2 && (a && (await later(b))); g++) t(g);
  switch (a as any) { case (a && (await later(b))): t(1); break; default: t(2); }
  switch ((a && (await later(b))) as any) { case a: t(1); break; default: t(2); }
  for (const x of [(a && (await later(b))), 1]) t(x);
  { const [y = (a && (await later(b)))] = [] as any[]; t(y); }
  { const y = (a && (await later(b))); t(y); }
  try { throw [(a && (await later(b))), 1]; } catch (e) { t(e); }
  return r + n + show(z) + show(o);
}
function* yielded(a: any, b: any, c: number, p: boolean, q: boolean): any {
  let n = 0;
  yield (c ? a : b);
  yield (c ? n++ : 5);
  yield (c ? p : q);
  yield (a && b);
  yield (a || b);
  yield (p || q);
  yield (a && (n += 1));
  yield (a ?? (n += 1));
  yield (!a);
  yield (a === b);
  yield () => a;
  yield (n = c + 7);
  yield (n + 1);
  yield (n++, a);
}
const VALUES: [any, any, number, boolean, boolean][] = [[0, 'b', 1, false, true], [1, 0, 0, true, false], ['', null, 1, true, true], [undefined, 5, 0, false, false]];
export async function probe(): Promise<string> {
  for (const [a, b, c, p, q] of VALUES) {
    lines.push('cond ' + cond(a, b, c, p, q));
    lines.push('condSet ' + condSet(a, b, c, p, q));
    lines.push('condBool ' + condBool(a, b, c, p, q));
    lines.push('and ' + and(a, b, c, p, q));
    lines.push('or ' + or(a, b, c, p, q));
    lines.push('bools ' + bools(a, b, c, p, q));
    lines.push('andSet ' + andSet(a, b, c, p, q));
    lines.push('coalesce ' + coalesce(a, b, c, p, q));
    lines.push('not ' + not(a, b, c, p, q));
    lines.push('compare ' + compare(a, b, c, p, q));
    lines.push('arrow ' + arrow(a, b, c, p, q));
    lines.push('set ' + set(a, b, c, p, q));
    lines.push('sum ' + sum(a, b, c, p, q));
    lines.push('comma ' + comma(a, b, c, p, q));
    lines.push('awaited ' + (await awaited(a, b, c, p, q)));
    lines.push('condAwait ' + (await condAwait(a, b, c, p, q)));
    lines.push('awaitCond ' + (await awaitCond(a, b, c, p, q)));
    lines.push('andAwait ' + (await andAwait(a, b, c, p, q)));
    lines.push('yielded ' + [...yielded(a, b, c, p, q)].map(show).join(' '));
  }
  return lines.join('\n');
}
