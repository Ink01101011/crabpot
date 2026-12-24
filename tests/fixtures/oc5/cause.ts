// J105-OC5 item 1: an Error's `cause`. Each line is one form; `cause.out` is what Node v26.13.0 prints.
const show = (name: string, ...values: unknown[]) => console.log(name + ' ' + JSON.stringify(values));

class HttpError extends Error {
  status: number;
  constructor(message: string, status: number, options?: { cause?: unknown }) {
    super(message, options);
    this.status = status;
  }
  root(): unknown {
    let at: any = this;
    while (at instanceof Error && 'cause' in at) at = at.cause;
    return at;
  }
}
class NotFound extends HttpError {
  constructor(what: string, cause?: unknown) { super(`${what} not found`, 404, { cause }); }
}
class Declared extends Error {
  cause: any;
  constructor(message: string, options?: any) { super(message, options); }
}
class Assigned extends Error {
  constructor(message: string, cause: any) { super(message); this.cause = cause; }
}
class Accessor extends Error {
  kept: any;
  get cause(): any { return 'getter'; }
  set cause(value: any) { this.kept = value; }
  constructor(message: string, options?: any) { super(message, options); }
}

function own() {
  const cause = { a: 1 };
  const e: any = new Error('m', { cause });
  show('own', e.cause === cause, 'cause' in e, Object.hasOwn(e, 'cause'), Object.keys(e), e, { ...e });
  show('names', Object.getOwnPropertyNames(e), Object.getOwnPropertyDescriptor(e, 'cause'));
  show('enumerable', Object.prototype.propertyIsEnumerable.call(e, 'cause'));
  const none: any = new Error('m');
  show('none', none.cause === undefined, 'cause' in none, Object.hasOwn(none, 'cause'));
  const undef: any = new Error('m', { cause: undefined });
  show('undefined', undef.cause === undefined, 'cause' in undef, Object.hasOwn(undef, 'cause'));
}

function natives() {
  for (const C of [Error, TypeError, RangeError, SyntaxError, EvalError, ReferenceError, URIError]) {
    const e: any = new C('m', { cause: 'why' });
    show(e.name, e.cause, String(e), Object.keys(e), e instanceof C);
  }
  show('call', (Error('m', { cause: 1 }) as any).cause, (TypeError('m', { cause: 2 }) as any).cause);
  const a: any = new AggregateError([1], 'm', { cause: 'why' });
  a.code = 1;
  show('aggregate', a.cause, a.errors, a, Object.keys(a), Object.getOwnPropertyNames(a));
}

function options() {
  const inherited = Object.create({ cause: 'inherited' });
  const fn: any = () => 1;
  fn.cause = 'function';
  show('objects', (new Error('m', inherited) as any).cause, (new Error('m', fn) as any).cause);
  for (const o of [undefined, null, 5, 'cause', Symbol('cause'), [1], {}, new Error('no cause')] as any[])
    show('no cause', 'cause' in new Error('m', o));
  const log: string[] = [];
  const message: any = { toString() { log.push('message'); return 'm'; } };
  new Error(message, { get cause() { log.push('cause'); return 1; } });
  try { new AggregateError(5 as any, message, { get cause() { log.push('cause'); return 1; } }); } catch (e: any) { log.push(e.name); }
  try { new Error('m', { get cause() { throw new RangeError('getter'); } }); } catch (e: any) { log.push(e.message); }
  show('order', log);
}

function subclasses() {
  const e: any = new NotFound('leaf', new HttpError('low', 500, { cause: 'bottom' }));
  show('super', e.root(), e.cause.message, Object.keys(e), e.status);
  const f: any = new NotFound('leaf'), g: any = new HttpError('g', 1);
  show('given or not', 'cause' in f, f.cause === undefined, 'cause' in g, g.root() === g);
  show('declared', Object.keys(new Declared('d', { cause: 1 })), String(new Declared('d', { cause: 1 }).cause));
  const a: any = new Assigned('a', 2);
  show('assigned', a.cause, Object.keys(a), Object.hasOwn(a, 'cause'), Object.prototype.propertyIsEnumerable.call(a, 'cause'));
  const x: any = new Accessor('x', { cause: 1 }), y: any = new Accessor('y');
  x.cause = 2;
  y.cause = 3;
  show('accessor', x.cause, x.kept === undefined, y.cause, y.kept);
}

function changes() {
  const e: any = new Error('m', { cause: 1 });
  e.cause = 2;
  e.z = 3;
  show('written', e.cause, Object.keys(e), Object.assign({}, e));
  Object.defineProperty(e, 'cause', { enumerable: true });
  show('redefined', e.cause, Object.keys(e).sort());
  const frozen: any = Object.freeze(new Error('m', { cause: 1 }));
  try { frozen.cause = 2; } catch (x: any) { show('frozen', x.message, frozen.cause); }
}

async function wrapped() {
  const low = async () => { throw new Error('low'); };
  const high = async () => { try { await low(); } catch (e) { throw new TypeError('high', { cause: e }); } };
  try { await high(); } catch (e: any) { show('wrapped', e.message, e.cause.message, e.cause instanceof Error); }
}

own();
natives();
options();
subclasses();
changes();
wrapped();
export {};
