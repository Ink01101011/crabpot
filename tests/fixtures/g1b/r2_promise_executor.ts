function once(v: number): Promise<unknown> {
  return new Promise(function (resolve, reject) {
    function resolver() {
      if (typeof resolve === 'function') resolve(arguments.length + ':' + arguments[0]);
    }
    if (v < 0) { reject(new Error('neg')); return; }
    resolver(v, v + 1);
  });
}
export async function probe(): Promise<string> {
  const a = await once(3);
  let b = '';
  try { await once(-1); } catch (e: any) { b = e.message; }
  return JSON.stringify(a) + ' | ' + b;
}
