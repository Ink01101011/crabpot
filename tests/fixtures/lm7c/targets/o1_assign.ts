function run(): any { let w: any, v: any; [w] = [['kk']]; [v] = ['kk']; const a = [w, v]; [w] = [v]; [v] = 'zz'; return [a, w, v]; }
export function probe(): string {
  return JSON.stringify(run());
}
