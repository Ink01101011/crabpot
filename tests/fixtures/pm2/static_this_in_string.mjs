export class R { static say(n) { return 'this pass ' + n + ` and this ${n}`; } }
export function probe() { const f = R.say; return [R.say(1), f(2)].join('|'); }
