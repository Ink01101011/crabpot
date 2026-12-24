const wait = (): Promise<any> => new Promise((r) => setTimeout(() => r(0), 1));
async function fail(v: any): Promise<any> {
  await wait();
  throw v;
}
async function* items(): AsyncGenerator<number> {
  yield 1;
  throw { w: 'W' };
}
async function main(): Promise<void> {
  for (const v of ['boom', 0, undefined, { status: 404 }, new Error('m')]) {
    try {
      await fail(v);
    } catch (e: any) {
      console.log('await', typeof e, e === v);
    }
    try {
      try {
        await Promise.reject(v);
      } catch (e) {
        throw e;
      }
    } catch (e) {
      console.log('reject', e === v);
    }
    try {
      throw v;
    } catch (e) {
      console.log('own', e === v);
    }
  }
  try {
    await Promise.all([1, fail({ k: 1 })]);
  } catch (e: any) {
    console.log(e.k + 1);
  }
  try {
    await Promise.any([fail('a'), fail({ b: 2 })]);
  } catch (e: any) {
    console.log(e.constructor.name, e.errors[0], e.errors[1].b);
  }
  const r: any = await Promise.allSettled([fail(3), 4]);
  console.log(r[0].status, r[0].reason + 1, r[1].value);
  console.log(await Promise.resolve(1).then(() => { throw { q: 5 }; }).catch((e: any) => e.q + 1));
  console.log(await fail(null).catch((e: any) => e === null));
  let s = '';
  try {
    for await (const x of items()) s += x;
  } catch (e: any) {
    s += e.w;
  }
  console.log(s);
  try {
    await { then: (_: any, no: any) => no({ t: 7 }) };
  } catch (e: any) {
    console.log('then', e.t + 1);
  }
}
await main();
