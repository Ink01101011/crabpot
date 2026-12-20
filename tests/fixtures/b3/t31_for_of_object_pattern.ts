// J105-MA2 (C09): a for-of whose binding is an object pattern (renamed properties, defaults, a
// rest, a closure per item), and the TypeError of an item that is `undefined` or `null`.

interface Edit { id: string; patch?: { w: number }; tag?: string }

function apply(items: Edit[]): string[] {
  const out: string[] = [];
  for (const { id, patch } of items) out.push(id + ":" + (patch === undefined ? "-" : patch.w));
  return out;
}

function renamed(items: Edit[]): string[] {
  const out: string[] = [];
  for (const { id: key, tag = "none", ...rest } of items) out.push(key + "/" + tag + "/" + Object.keys(rest).join("+"));
  return out;
}

function closures(items: Edit[]): string[] {
  const fs: Array<() => string> = [];
  for (const { id } of items) fs.push(() => id.toUpperCase());
  return fs.map((f) => f());
}

function bad(items: unknown[]): string {
  try {
    for (const { id } of items as Edit[]) if (id === "") return "empty";
    return "ok";
  } catch (e) {
    return (e as Error).constructor.name + ": " + (e as Error).message;
  }
}

function badDefault(items: unknown[]): string {
  try {
    for (const { id = "z" } of items as Edit[]) if (id === "") return "empty";
    return "ok";
  } catch (e) {
    return (e as Error).constructor.name + ": " + (e as Error).message;
  }
}

export function probe(): string {
  const items: Edit[] = [{ id: "a", patch: { w: 3 } }, { id: "b" }, { id: "c", tag: "t", patch: { w: 1 } }];
  return JSON.stringify([apply(items), renamed(items), closures(items), bad([{ id: "x" }, undefined]), bad([null]), badDefault([{}, undefined])]);
}
