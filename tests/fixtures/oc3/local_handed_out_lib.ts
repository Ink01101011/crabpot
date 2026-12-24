export function mk(k: number) { class W { find(v: any) { return [k, v]; } join() { return "J" + k; } } return W; }
export function mk2(k: number) { class Q { reduce(v: any) { return [k, v]; } } return new Q(); }
