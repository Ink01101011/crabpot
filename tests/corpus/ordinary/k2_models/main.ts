import { User, Admin } from './models/user.ts';
import { report, isAdmin, count } from './services/report.ts';
export async function probe() {
  const made = ['ann', 'bo', 'cy'].map((n, i) => (i % 2 ? new Admin(i, n) : new User(i, n, 'user')).save());
  const out: unknown[] = [count(), made.map(isAdmin), await report(), Admin.table, made[1].roles.has('admin'), made[0].id + made[2].id];
  made[0].name = 'renamed';
  out.push(await report(), Object.keys(made[1]), JSON.stringify(made[0]));
  return JSON.stringify(out);
}
