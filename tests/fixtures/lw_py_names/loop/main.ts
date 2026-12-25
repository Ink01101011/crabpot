// Source names that spell the runtime's public ones: its event loop calls and catches its own.
export class JsRejected { v = 1; }
export class JsUnhandledRejection { v = 2; }
export class JsNeverSettles { v = 3; }
export function runLoop(a: string) { return a + '!'; }
async function f(n: number): Promise<number> { if (n > 1) throw new Error('no'); await null; return n; }
export async function main() { try { await f(2); } catch (e: any) { console.log(e.message); } console.log(await f(1), runLoop('x'), new JsRejected().v, JsNeverSettles.name); setTimeout(() => console.log('t'), 1); }
await main();
Promise.reject(new Error('late')).catch((e) => console.log(e.message));
