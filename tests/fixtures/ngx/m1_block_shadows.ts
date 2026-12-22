// J105-NGX (NGR M1): block-scoped bindings named like the globals J105-NG1 mapped are ordinary scoping, as they
// were before NG1 (J105-NGR's sh2 and more): a const in an if block, a for-of head, a catch parameter, sibling
// blocks, a closure inside the block, typeof of the binding, a `var`; another function reads the global itself.
function pick(x: number): string {
  if (x > 0) {
    const escape = 'e';
    return escape;
  }
  for (const self of ['s']) {
    return self;
  }
  return 'none';
}

function siblings(): string {
  let out = '';
  {
    const global = 'g1';
    out += global;
  }
  {
    const global = 'g2';
    const read = (): string => global + '!';
    out += read();
  }
  return out;
}

function caught(): string {
  try {
    throw new Error('boom');
  } catch (navigator) {
    return (navigator as Error).message;
  }
}

function typed(): string {
  {
    const unescape = 5;
    return typeof unescape;
  }
}

// Another function's read of the global is the global.
function encode(s: string): string {
  return escape(s) + ' ' + typeof navigator;
}

function late(): string {
  var global = 'v';
  return global;
}

export function probe(): void {
  console.log(pick(1), pick(0), siblings(), caught(), typed(), encode('a b'), late());
}
