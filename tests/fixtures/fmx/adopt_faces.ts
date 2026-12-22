const log: string[] = [];
async function f(t: any): Promise<number> {
  log.push('a');
  const v = await t;
  log.push('b');
  return v;
}
export async function probe(): Promise<string> {
  const t: any = {
    then(res: any, rej: any) {
      log.push(typeof res + ':' + res.length + ':' + JSON.stringify(res.name) + ':' + rej.length + ':' + (this === t));
      res(1); res(2); rej(3);
    },
  };
  const v = await f(t);
  const plain = await f({ x: 1 });
  const n = await f(5);
  const nested = await f({ then(r: any) { r({ then(r2: any) { r2(7); } }); } });
  let err = '';
  try { await f({ then(_r: any, j: any) { j(new Error('no')); } }); } catch (e) { err = (e as Error).message; }
  return [v, JSON.stringify(plain), n, nested, err, log.join(',')].join('|');
}
