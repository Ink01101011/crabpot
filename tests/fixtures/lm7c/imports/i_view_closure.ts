import { n } from './own.ts';
function run(): any { const f = () => n.length; const g = (n: string) => n.length + n[0]; return [f(), g('xy'), f()]; }
export function probe(): string {
  return JSON.stringify(run());
}
