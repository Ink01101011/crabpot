// J105-MA2: a closure over a block's `let` whose name the function declares again later (a case
// block, an `if` block, a bare block; a later plain `let` or a `for` head). Node: the closure keeps
// its own block's binding. Each block declaration is its own Python local.
function c1(): string {
  const o: string[] = [];
  let f: () => string = () => 'none';
  switch (o.length) { case 0: { let y = 'a'; f = () => y; break; } case 1: { o.push('t'); break; } }
  let y = 'later';
  o.push(y);
  o.push(f());
  return JSON.stringify(o);
}
function c5(): string {
  const o: string[] = [];
  let f: () => string = () => 'none';
  switch (o.length) { case 0: { let y = 'a'; f = () => y; break; } case 1: { o.push('t'); break; } }
  for (let y = 0; y < 1; y++) { o.push('loop' + y); }
  o.push(f());
  return JSON.stringify(o);
}
function d1(): string {
  const o: string[] = [];
  let f: () => string = () => 'none';
  if (o.length === 0) { let y = 'a'; f = () => y; }
  let y = 'later';
  o.push(y);
  o.push(f());
  return JSON.stringify(o);
}
function d2(): string {
  const o: string[] = [];
  let f: () => string = () => 'none';
  { let y = 'a'; f = () => y; }
  let y = 'later';
  o.push(y);
  o.push(f());
  return JSON.stringify(o);
}
export function probe(): string {
  return JSON.stringify([c1(), c5(), d1(), d2()]);
}
