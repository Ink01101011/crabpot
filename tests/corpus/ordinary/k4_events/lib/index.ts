import { Bus, global_bus } from './events.ts';
const seen: string[] = [];
global_bus.on((s) => { seen.push('lib:' + s); });
export { Bus, global_bus, seen };
