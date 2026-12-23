class Array2 { w = 'w'; } class Map { get() { return 'cls'; } }
function run(): any { const out: any[] = []; { const M = Map; out.push(new M().get(), new M() instanceof M); } { const M = Set; out.push(new M([1, 1]).size, new M() instanceof M); } { const M = Array2; out.push(new M().w, [] instanceof M); } return out; }
export function probe(): string {
  return JSON.stringify(run());
}
