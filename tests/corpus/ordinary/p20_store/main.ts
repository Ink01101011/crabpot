type Action = { type: 'add'; text: string } | { type: 'toggle' | 'remove'; id: number } | { type: 'clear' };
type Todo = { id: number; text: string; done: boolean };
type State = { todos: Todo[]; nextId: number };
function reducer(state: State, action: Action): State {
  switch (action.type) {
    case 'add': return { todos: [...state.todos, { id: state.nextId, text: action.text, done: false }], nextId: state.nextId + 1 };
    case 'toggle': return { ...state, todos: state.todos.map((t) => (t.id === action.id ? { ...t, done: !t.done } : t)) };
    case 'remove': return { ...state, todos: state.todos.filter(({ id }) => id !== action.id) };
    default: return state;
  }
}
class Store<S, A> {
  #state: S; #subs = new Set<(s: S) => void>();
  reducer: (s: S, a: A) => S;
  constructor(reducer: (s: S, a: A) => S, initial: S) { this.reducer = reducer; this.#state = initial; }
  get state() { return this.#state; }
  dispatch = (action: A) => {
    const next = this.reducer(this.#state, action);
    if (next !== this.#state) { this.#state = next; for (const s of this.#subs) s(next); }
    return action;
  };
  subscribe(fn: (s: S) => void) { this.#subs.add(fn); return () => { this.#subs.delete(fn); }; }
}
const memoize = <S, R>(select: (s: S) => R) => {
  const cache = new WeakMap<object, R>();
  let calls = 0;
  const f = (s: S & object) => cache.get(s) ?? (cache.set(s, (calls++, select(s))), cache.get(s)!);
  return Object.assign(f, { calls: () => calls });
};
export function probe() {
  const store = new Store(reducer, { todos: [], nextId: 1 } as State);
  const renders: string[] = [];
  const open = memoize((s: State) => s.todos.filter((t) => !t.done).length);
  const off = store.subscribe((s) => renders.push(s.todos.map((t) => `${t.done ? '✓' : ' '}${t.text}`).join(',')));
  const first = store.state;
  const { dispatch } = store;
  ['a', 'b', 'c'].forEach((text) => dispatch({ type: 'add', text }));
  const mid = store.state;
  dispatch({ type: 'toggle', id: 2 });
  dispatch({ type: 'clear' });
  dispatch({ type: 'remove', id: 1 });
  const out: unknown[] = [renders, first, mid.todos[1], store.state, mid.todos[1] === store.state.todos[0], mid.todos[2] === store.state.todos[1]];
  out.push(open(mid), open(mid), open(store.state), open.calls(), open(first), open(first), open.calls());
  off();
  dispatch({ type: 'add', text: 'd' });
  const { todos: [head, ...rest], ...meta } = store.state;
  out.push(renders.length, head, rest.length, meta, Object.entries(store.state.todos.at(-1)!));
  return JSON.stringify(out);
}
