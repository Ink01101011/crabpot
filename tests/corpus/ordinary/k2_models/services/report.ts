import { Model } from '../models/base.ts';
import { User, Admin } from '../models/user.ts';
import * as users from '../models/user.ts';
export async function report(): Promise<string[]> {
  const out: string[] = [];
  for (const [table, rows] of Model.rows) out.push(table + ': ' + rows.map((r) => r.describe()).join('; '));
  out.push(Object.keys(users).join(','));
  return out;
}
export const isAdmin = (m: unknown): m is Admin => m instanceof Admin;
export const count = () => Model.rows.get(User.table)?.length ?? 0;
