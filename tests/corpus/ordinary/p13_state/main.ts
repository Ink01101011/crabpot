const State = Object.freeze({ Idle: 'idle', Running: 'running', Done: 'done' } as const);
type S = (typeof State)[keyof typeof State];
const transitions: Record<S, Partial<Record<string, S>>> = {
  [State.Idle]: { start: State.Running },
  [State.Running]: { finish: State.Done, pause: State.Idle },
  [State.Done]: {},
};
class Machine {
  state: S = State.Idle;
  history: S[] = [];
  listeners: ((from: S, to: S) => void)[] = [];
  snapshot = () => ({ state: this.state, history: this.history });
  send(event: string): this {
    const next = transitions[this.state][event];
    if (next === undefined) throw new Error(`cannot ${event} from ${this.state}`);
    this.history.push(this.state);
    const prev = this.state;
    this.state = next;
    this.listeners.forEach((l) => l(prev, next));
    return this;
  }
  get done() { return this.state === State.Done; }
}
class Undo<T> {
  past: T[] = [];
  future: T[] = [];
  present: T;
  constructor(initial: T) { this.present = initial; }
  apply(f: (v: T) => T) { this.past.push(this.present); this.present = f(this.present); this.future.length = 0; }
  undo() { if (!this.past.length) return false; this.future.unshift(this.present); this.present = this.past.pop()!; return true; }
  redo() { if (!this.future.length) return false; this.past.push(this.present); this.present = this.future.shift()!; return true; }
}
export function probe() {
  const out: unknown[] = [];
  const m = new Machine();
  const snap = m.snapshot();
  const { send, snapshot } = m;
  m.listeners.push((a, b) => out.push(`${a}->${b}`));
  for (const ev of ['start', 'pause', 'start', 'start', 'finish', 'pause', 'toString']) {
    try { m.send(ev); } catch (e) { out.push((e as Error).message); }
  }
  out.push(snap, snapshot(), m.done, Object.values(State), Object.isFrozen(State), transitions.done);
  try { send('start'); } catch (e: any) { out.push(e.constructor.name); }
  type Doc = { title: string; tags: string[] };
  const u = new Undo<Doc>({ title: 'x', tags: [] });
  u.apply((d) => ({ ...d, title: 'y' }));
  u.apply((d) => { d.tags.push('shared'); return { ...d }; });
  const old = u.present;
  out.push(u.past, u.present);
  out.push(u.undo(), u.undo(), u.undo(), u.present, u.future);
  u.redo();
  u.apply(({ title, ...rest }) => ({ title: title + '!', ...rest }));
  out.push(u.redo(), u.present, old, u.past.length, u.future.length);
  return JSON.stringify(out);
}
