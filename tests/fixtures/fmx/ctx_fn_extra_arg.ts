interface Methodology { name: string; roles: (ctx?: unknown) => string[] }
function scrumRoles(): string[] { return ['po', 'sm', 'dev']; }
const methodologies: Methodology[] = [{ name: 'scrum', roles: scrumRoles }];
export function probe(): string {
  const ctx = { team: 3 };
  let r: string;
  try { r = methodologies.map((m) => m.name + ':' + m.roles(ctx).join('/')).join(','); } catch (e) { r = 'E:' + (e as Error).message; }
  return r;
}
