export type Listener<T> = (e: T) => void;
export class Bus<T> {
  private ls: Listener<T>[] = [];
  on(l: Listener<T>) { this.ls.push(l); return () => { this.ls = this.ls.filter((x) => x !== l); }; }
  emit(e: T) { for (const l of this.ls) l(e); return this.ls.length; }
}
export const global_bus = new Bus<string>();
