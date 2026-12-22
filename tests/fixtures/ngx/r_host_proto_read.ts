// J105-NGR rule: reading an Object.prototype name off a host object is an inherited read: refused loudly.
export function probe(): void {
  console.log(typeof (navigator as any).toString);
}
