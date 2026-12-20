// A single class member whose spelling Python's NFKC changes: its key is visible.
class Tag {
  ﬁle = "a";
}
export function probe(): string {
  const t = new Tag();
  const any = t as any;
  return JSON.stringify([t.ﬁle, Object.keys(t), any["ﬁle"], "ﬁle" in t, "file" in t, any["file"] ?? null, { ...t }]);
}
