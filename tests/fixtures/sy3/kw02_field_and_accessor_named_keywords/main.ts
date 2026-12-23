class Tag {
  is = 'x';
  private _cls = 'a';
  get class(): string { return this._cls; }
  set class(v: string) { this._cls = v + '!'; }
  None = 0;
}
export function probe(): string {
  const t = new Tag();
  t.class = 'b';
  t.is = 'y';
  t.None += 2;
  const any: any = t;
  return JSON.stringify([t.class, t.is, t.None, any['class'], Object.keys(t), JSON.stringify(t), 'class' in t]);
}
