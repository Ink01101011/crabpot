export async function probe() {
  const o = { then(res) { res(42); } };
  const v = await o;
  const nested = await { then(res) { res({ then(r2) { r2('deep'); } }); } };
  let rej;
  try { await { then(_res, bad) { bad(new Error('no')); } }; } catch (e) { rej = e.message; }
  const twice = await { then(res, bad) { res(1); res(2); bad(new Error('x')); } };
  return [typeof v, v, nested, rej, twice].join(',');
}
