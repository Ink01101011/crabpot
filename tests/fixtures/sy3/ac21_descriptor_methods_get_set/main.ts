class Err { issues: string[]; constructor(issues: string[]) { this.issues = issues; } }
function failureFactory(): (issues: string[]) => any {
  let made = 0;
  const errorDesc: PropertyDescriptor = {
    enumerable: true,
    configurable: true,
    get(this: { issues: string[]; error: Err }) {
      made++;
      const error = new Err(this.issues);
      this.error = error;
      return error;
    },
    set(this: object, value: Err) {
      Object.defineProperty(this, 'error', { value, writable: true, enumerable: true, configurable: true });
    },
  };
  return (issues: string[]) => {
    const r: any = { success: false };
    Object.defineProperty(r, 'issues', { value: issues, writable: true, configurable: true });
    Object.defineProperty(r, 'error', errorDesc);
    r.made = () => made;
    return r;
  };
}
export function probe(): string {
  const fail = failureFactory();
  const r = fail(['bad']);
  const e1 = r.error;
  const e2 = r.error;
  return JSON.stringify([e1 === e2, e1.issues, r.made(), Object.keys(r), Object.getOwnPropertyDescriptor(r, 'error')!.writable]);
}
