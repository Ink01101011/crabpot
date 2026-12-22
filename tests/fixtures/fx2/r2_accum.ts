export function dot(n: number): number {
  const a = new Float64Array(n);
  const b = new Float64Array(n);
  for (let i = 0; i < n; i++) {
    a[i] = i * 0.5;
    b[i] = i * 0.25;
  }
  let s = 0;
  for (let r = 0; r < 20; r++) {
    for (let i = 0; i < n; i++) {
      s += a[i] * b[i];
    }
  }
  return s;
}
export function scalar(n: number): number {
  let s = 0;
  for (let i = 0; i < n; i++) {
    s += i * 0.5;
  }
  return s;
}
function half(x: number): number {
  return x * 0.5;
}
export function helper(n: number): number {
  let s = 0;
  for (let i = 0; i < n; i++) {
    s += half(i);
  }
  return s;
}
export function fraction(n: number): number {
  let s = 0;
  for (let i = 0; i < n; i++) {
    s += 0.25;
  }
  return s;
}
