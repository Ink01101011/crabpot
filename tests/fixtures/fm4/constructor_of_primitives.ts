export function probe(): string {
  const n: any = 5, s: any = 's', b: any = true;
  return [n.constructor === Number, s.constructor === String, b.constructor === Boolean, n.constructor === String, (1.5).constructor.name].join(',');
}
