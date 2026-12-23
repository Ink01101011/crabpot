export function probe(): string {
  let made = 0;
  const lazy: any = {
    get value() {
      made++;
      Object.defineProperty(this, 'value', { value: 'computed', writable: false, enumerable: true });
      return 'computed';
    },
  };
  return JSON.stringify([lazy.value, lazy.value, made, Object.getOwnPropertyDescriptor(lazy, 'value')!.writable]);
}
