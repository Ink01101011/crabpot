// G7b methodology driver (J105-CG3). Test-only and generic, like tests/fixtures/b3_closure/driver.ts: it builds a
// workflow with ex-workflow's own `init`, replays a list of steps through the library's public functions and prints
// what they answer as one JSON line per scenario. It reimplements nothing and holds no domain logic.
//
// The scenarios (exwf_methodologies_data.ts) are taken from ex-workflow's own tests at 96f2ac0: each one names the test
// file and lines it comes from (`src`). A step is `{op, ...}` with the operations below; `expect` (optional) is the value
// the test asserts for that step (`expectCode`: the error code it asserts): the driver prints `ok: true|false` beside the answer, so a scenario whose Node answer
// is not what the test asserts shows up as a data defect, never as parity.
//
// Run on Node (strip-only TypeScript, scripts/corpus/node_hooks.mjs) and, once the closure compiles, as the compiled
// Python module `ex_workflow.corpus_methodologies` (same text). An exception never escapes a scenario: a step that throws
// prints {"error": [name, code, message]} as its answer and the state stays as it was.
import { init, validateAction, changeConfig } from "./core/methodology.ts";
import { addItem, editItem } from "./core/items/record.ts";
import { moveItem } from "./core/items/move.ts";
import { next } from "./core/brief.ts";
import { complete } from "./core/complete.ts";
import { WorkflowError } from "./core/errors.ts";
import { scrum } from "./methodologies/scrum/index.ts";
import { kanban, kanbanStages, validateKanbanConfig } from "./methodologies/kanban/index.ts";
import { raiseBlocker } from "./core/items/blockers.ts";
import { waterfall } from "./methodologies/waterfall/index.ts";
import { investigation } from "./methodologies/investigation/index.ts";
import { experimentation } from "./methodologies/experimentation/index.ts";
import { SCENARIOS } from "./corpus_methodologies_data.ts";

const T0 = "2026-10-19T00:00:00.000Z";

function methodologyOf(name: string): any {
  if (name === "scrum") return scrum();
  if (name === "kanban") return kanban();
  if (name === "waterfall") return waterfall();
  if (name === "investigation") return investigation();
  if (name === "experimentation") return experimentation();
  throw new Error("unknown methodology " + name);
}

function describe(e: unknown): unknown[] {
  if (e instanceof WorkflowError) return [e.name, e.code, e.message, (e as any).rule === undefined ? null : (e as any).rule];
  if (e instanceof Error) return [e.name, null, e.message];
  return ["non-error", null, String(e)];
}

function violations(list: any[]): string[] {
  return list.map((v: any) => v.severity + ":" + v.rule);
}

function setPath(state: any, path: string[], value: unknown): any {
  const copy: any = JSON.parse(JSON.stringify(state));
  let at: any = copy;
  for (let i = 0; i < path.length - 1; i++) at = at[path[i]];
  at[path[path.length - 1]] = value;
  return copy;
}

// One step: returns the new state and the step's answer.
function run(state: any, m: any, s: any): any[] {
  const now = s.now === undefined ? T0 : s.now;
  if (s.op === "add") return [addItem(state, s.item, s.by, now), "ok"];
  if (s.op === "edit") return [editItem(state, s.id, s.patch, s.by, now), "ok"];
  if (s.op === "move") return [moveItem(state, s.id, s.to, s.by, now), "ok"];
  if (s.op === "set") return [setPath(state, s.path.split("."), s.value), "ok"];
  if (s.op === "raiseBlocker") return [raiseBlocker(state, s.item, s.reason, s.owner, s.by, now), "ok"];
  if (s.op === "config") return [{ ...state, config: { ...state.config, ...s.patch } }, "ok"];
  if (s.op === "changeConfig") {
    const r = changeConfig(state, m, s.patch, s.by, now);
    return [r.state, violations(r.warnings)];
  }
  if (s.op === "ceremony") {
    const r = m.ceremonies[s.name](state, s.input);
    return [r.state, violations(r.warnings)];
  }
  if (s.op === "rules") return [state, violations(m.rules.flatMap((r: any) => r.check(state, s.action)))];
  if (s.op === "validate") return [state, violations(validateAction(state, m, s.action))];
  if (s.op === "validateConfig") return [state, m.validateConfig(s.config)];
  if (s.op === "next") {
    const r = next(state, m, s.options);
    return [r.state, { dispatched: r.briefs.map((b: any) => b.item), reason: r.reason === undefined ? null : r.reason }];
  }
  if (s.op === "complete") {
    const r = complete(state, m, s.handoff, s.accounting, now);
    return [r.state, violations(r.warnings)];
  }
  throw new Error("unknown step op " + s.op);
}

function scenario(sc: any): unknown {
  const m = methodologyOf(sc.methodology);
  const input: any = { methodology: m, config: sc.config, now: T0 };
  if (sc.stages !== undefined) input.stages = sc.stages;
  if (sc.roles !== undefined) input.roles = sc.roles;
  if (sc.columns !== undefined) input.stages = kanbanStages(validateKanbanConfig({ columns: sc.columns }));
  let state: any;
  try {
    state = init(input).state;
  } catch (e) {
    // an init that throws is an answer too (`expectInit`: the code, and optionally the rule and a message fragment)
    const err: any = describe(e);
    const want: any = sc.expectInit;
    const ok = want !== undefined && err[1] === want.code && (want.rule === undefined || err[3] === want.rule) &&
      (want.message === undefined || String(err[2]).includes(want.message));
    return { init: { error: err }, initOk: ok, steps: [], state: null };
  }
  const answers: unknown[] = [];
  for (const s of sc.steps) {
    let answer: unknown;
    try {
      const r = run(state, m, s);
      state = r[0];
      answer = r[1];
    } catch (e) {
      answer = { error: describe(e) };
    }
    if (s.expectCode !== undefined) {
      const err: any = (answer as any).error;
      answers.push({ op: s.op, answer, ok: err !== undefined && err[1] === s.expectCode });
    } else if (s.expect !== undefined) {
      answers.push({ op: s.op, answer, ok: JSON.stringify(answer) === JSON.stringify(s.expect) });
    } else answers.push({ op: s.op, answer });
  }
  return { steps: answers, state };
}

function line(sc: any): string {
  try {
    return JSON.stringify({ scenario: sc.id, result: scenario(sc) });
  } catch (e) {
    return JSON.stringify({ scenario: sc.id, error: describe(e) });
  }
}

export function main(): string {
  const lines: string[] = [];
  for (const sc of SCENARIOS) lines.push(line(sc));
  return lines.join("\n") + "\n";
}
