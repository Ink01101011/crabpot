// Merge of main 747a7a4 (BI): console.log of a BigInt past CPython's str(int) digit cap prints all its digits, as Node.
export function probe(): void {
  const big = 10n ** 5000n;
  console.log(1, big % 1000n, String(big).length);
  console.log([big].length, 'x', big > 0n);
  const s = `${big}`;
  console.log(s.length);
  console.log(1, 'y', big);
}
