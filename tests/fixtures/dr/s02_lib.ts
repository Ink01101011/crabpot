// DR20 (#48): a module the conversion probe imports from. Its functions answer through its own sidecar.
export function libFn<T>(a: T, b?: number): T {
  return a;
}

export const libArrow = (n: number): number => n * 2;
