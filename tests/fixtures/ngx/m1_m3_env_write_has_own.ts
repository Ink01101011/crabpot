// env: NGX_SET=1
// J105-NGX (NGR m1, m3): process.env stores ToString of any value (no warning); a Symbol throws ToString's
// TypeError. Object.hasOwn / hasOwnProperty.call answer the environment's own names, never Object.prototype's.
export function probe(): void {
  const env = process.env as any;
  env.NGX_N = -0;
  env.NGX_F = 1e21;
  env.NGX_G = 0.1;
  env.NGX_U = undefined;
  env.NGX_L = null;
  env.NGX_O = { a: 1 };
  env.NGX_A = [1, 2];
  env.NGX_B = false;
  console.log(env.NGX_N, env.NGX_F, env.NGX_G, env.NGX_U, env.NGX_L, env.NGX_O, env.NGX_A, env.NGX_B);
  console.log(typeof env.NGX_U, 'NGX_U' in env);
  try {
    env.NGX_S = Symbol('s');
    console.log('stored');
  } catch (e) {
    console.log('threw', (e as Error).name, (e as Error).message, 'NGX_S' in env);
  }
  console.log(
    Object.prototype.hasOwnProperty.call(process.env, 'NGX_SET'),
    Object.prototype.hasOwnProperty.call(process.env, 'NGX_NOPE'),
    Object.hasOwn(process.env, 'NGX_SET'),
    Object.hasOwn(process.env, 'toString'),
    Object.hasOwn(process.env, 'NGX_U'),
  );
}
