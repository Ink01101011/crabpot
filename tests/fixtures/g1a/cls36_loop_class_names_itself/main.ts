export function probe(): string {
  const arr: any[] = [];
  for (let i = 0; i < 2; i++) {
    class K { me() { return K; } }
    arr.push(new K());
  }
  return [arr[0].me() === arr[1].me(), arr[0] instanceof arr[0].me(), arr[0] instanceof arr[1].me()].join(",");
}
