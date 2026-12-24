type Handler = (payload: any, meta: { at: number; n: number }) => void;
class Emitter {
  #handlers: Record<string, Set<Handler>> = {};
  #count = 0;
  on(name: string, fn: Handler): () => boolean {
    (this.#handlers[name] ||= new Set()).add(fn);
    return () => this.#handlers[name].delete(fn);
  }
  once(name: string, fn: Handler) {
    const off = this.on(name, (p, m) => { off(); fn(p, m); });
    return off;
  }
  emit(name: string, payload?: unknown) {
    const set = this.#handlers[name];
    if (!set?.size) return false;
    for (const fn of [...set]) fn(payload, { at: ++this.#count, n: set.size });
    return true;
  }
  get names() { return Object.keys(this.#handlers).sort(); }
}
class Queue<T> {
  items: { priority: number; seq: number; value: T }[] = [];
  seq = 0;
  push(value: T, priority = 0) {
    const entry = { priority, seq: this.seq++, value };
    const at = this.items.findIndex((e) => e.priority < priority);
    this.items.splice(at === -1 ? this.items.length : at, 0, entry);
  }
  pop(): T | undefined { return this.items.shift()?.value; }
  get empty() { return !this.items.length; }
}
class Job {
  static #next = 1;
  id = Job.#next++;
  log: string[] = [];
  name: string; priority: number;
  constructor(name: string, priority?: number) { this.name = name; this.priority = priority ?? 1; }
  toString() { return `#${this.id} ${this.name}(${this.priority})`; }
  toJSON() { return { id: this.id, name: this.name, log: this.log }; }
}
export async function probe() {
  const bus = new Emitter();
  const seen: string[] = [];
  const off = bus.on('done', (j: Job, { at, n }) => seen.push(`${at}/${n}:${j}`));
  bus.once('done', (j: Job) => seen.push('first ' + j.name));
  bus.on('fail', (e: Error) => seen.push(e.message));
  const q = new Queue<Job>();
  for (const [name, p] of [['a', 2], ['b'], ['c', 5], ['d', 2], ['e', 0]] as [string, number?][]) {
    const job = new Job(name, p);
    q.push(job, job.priority);
  }
  const kept: Job[] = [];
  while (!q.empty) {
    const job = q.pop()!;
    kept.push(job);
    await new Promise<void>((resolve) => setTimeout(resolve, 0));
    job.log.push('ran', ...job.name.repeat(2));
    if (job.priority) bus.emit('done', job);
    else bus.emit('fail', new RangeError(`no priority for ${job}`));
  }
  const removed = off();
  const last = kept.at(-1)!;
  last.log.push('after');
  return JSON.stringify([seen, removed, off(), bus.emit('done', last), bus.emit('nobody'), bus.names, kept, q.pop() === undefined]);
}
