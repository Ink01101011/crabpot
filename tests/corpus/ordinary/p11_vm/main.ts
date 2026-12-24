type Instr = [op: string, arg?: number | string];
class VM {
  stack: number[] = [];
  frames: Record<string, number>[] = [{}];
  out: string[] = [];
  steps = 0;
  static ops: { [k: string]: (vm: VM, arg: any) => void } = {
    push: (vm, a) => vm.stack.push(a),
    add: (vm) => vm.binary((a, b) => a + b),
    sub: (vm) => vm.binary((a, b) => a - b),
    mul: (vm) => vm.binary((a, b) => Math.imul(a, b)),
    dup: (vm) => vm.stack.push(vm.stack[vm.stack.length - 1]),
    store: (vm, n) => { vm.scope[n] = vm.stack.pop()!; },
    load: (vm, n) => vm.stack.push(vm.lookup(n)),
    print: (vm) => vm.out.push(`${vm.stack.at(-1)}`),
  };
  get scope() { return this.frames[this.frames.length - 1]; }
  binary(f: (a: number, b: number) => number) {
    const [a, b] = this.stack.splice(-2, 2);
    this.stack.push(f(a, b) | 0);
  }
  lookup(n: string): number {
    for (let i = this.frames.length - 1; i >= 0; i--) if (n in this.frames[i]) return this.frames[i][n];
    throw new ReferenceError(`${n} is not defined`);
  }
  *run(code: Instr[], fns: Map<string, Instr[]>): Generator<number, number | undefined> {
    for (let pc = 0; pc < code.length; pc++) {
      const [op, arg] = code[pc];
      if (++this.steps > 500) throw new Error('fuel');
      switch (op) {
        case 'jnz': if (this.stack.pop()) pc = (arg as number) - 1; break;
        case 'call':
          this.frames.push({});
          yield* this.run(fns.get(arg as string)!, fns);
          this.frames.pop();
          break;
        case 'yield': yield this.stack.at(-1)!; break;
        case 'ret': return this.stack.at(-1);
        default: {
          const f = VM.ops[op];
          if (!f) throw new TypeError('bad op ' + op);
          f(this, arg);
        }
      }
    }
  }
}
function asm(text: string): Instr[] {
  return text.trim().split(/\s*;\s*/).map((l) => {
    const [op, a] = l.split(' ');
    return a === undefined ? [op] : [op, /^-?\d+$/.test(a) ? Number(a) : a];
  });
}
export function probe() {
  const fns = new Map([
    ['square', asm('load x; dup; mul; print; ret')],
    ['loop', asm('load n; dup; store x; call square; store acc; load n; push 1; sub; store n; load n; yield; jnz 0')],
  ]);
  const vm = new VM();
  const gen = vm.run(asm('push 5; store n; call loop; push 70000; dup; mul; print'), fns);
  const yields: number[] = [];
  let step = gen.next();
  while (!step.done) { yields.push(step.value); step = gen.next(); }
  const out: unknown[] = [yields, vm.out, vm.stack, vm.frames, vm.steps];
  for (const bad of ['load zz', 'nop', 'constructor', 'push 1; jnz 0']) {
    const v = new VM();
    try { out.push([...v.run(asm(bad), fns)], v.stack); }
    catch (e: any) { out.push(`${e.name}: ${e.message}`); }
  }
  return JSON.stringify(out);
}
