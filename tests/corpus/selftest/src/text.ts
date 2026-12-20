export function shout(s: string): string {
  return s.toUpperCase() + "!";
}

export function words(s: string): string[] {
  return s.split(" ");
}

export function repeatTo(s: string, n: number): string {
  let out = "";
  for (let i = 0; i < n; i++) out += s;
  return out;
}

export function firstUnit(s: string): number {
  return s.charCodeAt(0);
}

export function echo(s: string): string {
  return s;
}

export function describe(n: number): { id: number; tags: string[]; ok: boolean } {
  return { id: n, tags: ["a", "b"], ok: n > 0 };
}
