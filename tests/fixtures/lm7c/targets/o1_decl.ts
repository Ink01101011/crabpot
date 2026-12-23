function run(): any { const [w] = [['kk']]; const [v] = ['kk']; const [z] = 'mn'; let [y] = [[1, 2]]; return [w, v, z, y]; }
export function probe(): string {
  return JSON.stringify(run());
}
