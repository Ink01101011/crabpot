import { Flow, FlowError, VERSION } from "./index";

export function probe(): string {
  const out: unknown[] = [new Flow(3).run(), VERSION];
  try {
    new Flow(-1).run();
  } catch (e) {
    out.push(e instanceof FlowError, e instanceof Error, (e as FlowError).code, (e as Error).message);
  }
  return JSON.stringify(out);
}
