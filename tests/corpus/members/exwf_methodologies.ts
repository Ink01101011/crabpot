// G7b methodology driver (J105-CG3). Test-only and generic, like tests/fixtures/b3_closure/driver.ts: it builds a
// workflow with ex-workflow's own `init`, replays a list of steps through the library's public functions and prints
// what they answer as one JSON line per scenario. It reimplements nothing and holds no domain logic.
//
// The scenarios (exwf_methodologies_data.ts) are taken from ex-workflow's own tests at 96f2ac0: each one names the test
// file and lines it comes from (`src`). A step is `{op, ...}` with the operations below; `expect` (optional) is the value
// the test asserts for that step (`expectCode`: the error code it asserts; `expectFix`: a pattern the error's `fix` matches; `expectItem`: an id its `items` include): the driver prints `ok: true|false` beside the answer, so a scenario whose Node answer
// is not what the test asserts shows up as a data defect, never as parity.
//
// Run on Node (strip-only TypeScript, scripts/corpus/node_hooks.mjs) and, once the closure compiles, as the compiled
// Python module `ex_workflow.corpus_methodologies` (same text). An exception never escapes a scenario: a step that throws
// prints {"error": [name, code, message, rule, fix, items]} as its answer and the state stays as it was.
import { init, validateAction, changeConfig } from "./core/methodology.ts";
import { addItem, editItem } from "./core/items/record.ts";
import { moveItem } from "./core/items/move.ts";
import { next, synthesizeBrief } from "./core/brief.ts";
import { complete } from "./core/complete.ts";
import { WorkflowError } from "./core/errors.ts";
import { getItem } from "./core/items/record.ts";
import { addEvidence } from "./core/items/evidence.ts";
import { decide } from "./core/gates.ts";
import { phasesOf, withPhases } from "./methodologies/waterfall/phases.ts";
import { DEFAULT_COLUMNS } from "./methodologies/kanban/config.ts";
import { scrum } from "./methodologies/scrum/index.ts";
import { kanban, kanbanStages, validateKanbanConfig } from "./methodologies/kanban/index.ts";
import { raiseBlocker } from "./core/items/blockers.ts";
import { waterfall } from "./methodologies/waterfall/index.ts";
import { investigation } from "./methodologies/investigation/index.ts";
import { experimentation } from "./methodologies/experimentation/index.ts";
import { SCENARIOS } from "./corpus_methodologies_data.ts";

const T0 = "2026-10-19T00:00:00.000Z";

// The kanban fairness board's clock (fairness.test.ts:11-12, :50-52): T(n) is n minutes after 2026-10-22, every
// `replenish` takes two ticks and every `round` one; `tickN` restarts at 0 for each scenario.
const TICK0 = Date.parse("2026-10-22T00:00:00.000Z");
let tickN = 0;
function tick(): string {
  tickN += 1;
  return new Date(TICK0 + tickN * 60000).toISOString();
}
const FAIR_ACTOR = "service-request-manager"; // fairness.test.ts:14

function methodologyOf(name: string): any {
  if (name === "scrum") return scrum();
  if (name === "kanban") return kanban();
  if (name === "waterfall") return waterfall();
  if (name === "investigation") return investigation();
  if (name === "experimentation") return experimentation();
  throw new Error("unknown methodology " + name);
}

function describe(e: unknown): unknown[] {
  if (e instanceof WorkflowError) {
    // [name, code, message, rule, fix, items]: `rule` and `items` are absent on most errors and print as null (J105-CH1 added fix and items)
    const x: any = e;
    return [e.name, e.code, e.message, x.rule === undefined ? null : x.rule, x.fix, x.items === undefined ? null : x.items];
  }
  if (e instanceof Error) return [e.name, null, e.message];
  return ["non-error", null, String(e)];
}

function violations(list: any[]): string[] {
  return list.map((v: any) => v.severity + ":" + v.rule);
}

// Marks (`mark` / `unchanged` / `stateIsMark`): the tests' `JSON.stringify(state) === snapshot` checks. A mark keeps the
// state object and its JSON text, so `unchanged` can tell that a later call did not mutate the object it was given.
let marks: any = {};
const INV_NOW = "2026-01-01T00:00:00.000Z"; // the investigation tests pass no `now`; the driver fixes one
const EXP_NOW = "2026-10-28T00:00:00Z"; // experimentation index.test.ts:36

// investigation index.test.ts:77-186 `harness()`: the last round's item and its role, `finish` and `run`
function invLast(state: any): any {
  const rounds = state.investigation.rounds;
  return rounds[rounds.length - 1];
}
function invCall(m: any, state: any, name: string, input: any, by: string): any {
  return m.ceremonies[name](state, { by, now: INV_NOW, ...input }).state;
}
function invComplete(m: any, state: any, verdict: string, acc: any, output: string): any {
  const item = invLast(state).item;
  const role = state.items[item].role;
  const handoff: any = {
    item, role, verdict, produced: output === "" ? [] : [{ kind: "experiment-output", ref: output }], notes: "execution",
    do_not: [], open_questions: [],
  };
  const accounting: any = {
    item, role, model: "test", tokensIn: 1, tokensOut: 1, durationMs: 1, startedAt: "2026-01-01T00:00:00Z",
    endedAt: "2026-01-01T00:00:01Z", ...acc,
  };
  return complete(state, m, handoff, accounting, INV_NOW).state;
}
function invRun(m: any, state: any, s: any): any {
  const id = s.id;
  const valid = s.valid === undefined ? true : s.valid;
  const experiment: any = {
    id, procedureRef: "proc",
    predictions: [{ hypothesis: "a", prediction: "yes" }, { hypothesis: "b", prediction: "no" }],
  };
  if (s.replayOf !== undefined) experiment.replayOf = s.replayOf;
  let st = invCall(m, state, "preregister", { experiment }, "investigator");
  st = next(st, m, { now: INV_NOW }).state;
  const item = invLast(st).item;
  const role = st.items[item].role;
  st = complete(
    st, m,
    { item, role, produced: [{ kind: "experiment-output", ref: "log-" + id }], notes: "execution", do_not: [], open_questions: [] },
    { item, role, model: "test", tokensIn: 1, tokensOut: 1, durationMs: 1, startedAt: "2026-01-01T00:00:00Z", endedAt: "2026-01-01T00:00:01Z" },
    INV_NOW,
  ).state;
  st = invCall(m, st, "observe", { experiment: id, result: { id: "r-" + id, valid, summary: "observed", provenanceRefs: ["log-" + id] } }, "investigator");
  return invCall(m, st, "update-belief", {
    result: "r-" + id,
    assessments: [
      { hypothesis: "a", assessment: valid ? "supported" : "uncertain", reason: "matches prediction" },
      { hypothesis: "b", assessment: valid ? "refuted" : "uncertain", reason: "differs" },
    ],
    next: s.next === undefined ? "conclusion" : s.next,
  }, "investigator");
}

// experimentation index.test.ts:18-37 `call()`: the same defaults, taken from the state
function expCall(m: any, state: any, name: string, input0: any, by: string): any {
  let input: any = input0 === undefined ? {} : input0;
  const e: any = state.experimentation;
  if (["validate", "integrate", "validate-integration", "stop", "terminate"].includes(name)) {
    input = { spent: { tokens: 0, turns: 0, wallclockMs: 0 }, log: "failure-log", ...input };
  }
  if (name === "provision") input = { baseSha: e === undefined ? undefined : e.baseSha, isolated: true, ...input };
  if (name === "submit") {
    const cand: any = e === undefined ? undefined : e.candidates[String(input.candidate)];
    input = {
      baseSha: e === undefined ? undefined : e.baseSha, harness: e === undefined ? undefined : e.harness,
      workspace: cand === undefined ? undefined : cand.workspace, ...input,
    };
    input = { command: "benchmark --frozen", log: "benchmark-log", ...input };
  }
  return m.ceremonies[name](state, { by, now: EXP_NOW, ...input }).state;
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
  if (s.op === "get") {
    // the value at a dotted path of the state; a negative index counts from the end (the test's `lastEvent`)
    let at: any = state;
    for (const k of s.path.split(".")) {
      if (k === "$phases") at = phasesOf(state); // waterfall: state.phases, or the configured phases as pending
      else at = at[Number(k) < 0 ? at.length + Number(k) : k];
    }
    if (at !== undefined && s.pick !== undefined) at = at.map((x: any) => x[s.pick]); // the field of each element
    if (at !== undefined && s.keys === true) at = Object.keys(at);
    if (at !== undefined && s.count === true) at = at.length;
    return [state, at === undefined ? null : at];
  }
  if (s.op === "replenish") {
    // fairness.test.ts:53-69 Board.replenish: add one card, then pull it into the commitment column
    const item: any = { id: s.id, title: s.id, acceptance: ["ok"], classOfService: s.cos === undefined ? "standard" : s.cos };
    if (s.priority !== undefined) item.priority = s.priority;
    if (s.deadline !== undefined) item.deadline = s.deadline;
    const added = addItem(state, item, FAIR_ACTOR, tick());
    return [m.ceremonies["replenishment"](added, { by: FAIR_ACTOR, now: tick(), items: [s.id] }).state, "ok"];
  }
  if (s.op === "round") {
    // fairness.test.ts:70-87 Board.round: one next(); finish what it dispatched; answer the ids that went to dev
    const r = next(state, m, { now: tick() });
    let st: any = r.state;
    const dev = r.briefs.filter((b: any) => b.item.stage === "dev").map((b: any) => b.item.id);
    const at = new Date(TICK0 + tickN * 60000).toISOString();
    for (const b of r.briefs) {
      const role = getItem(st, b.item.id).role;
      const handoff: any = { item: b.item.id, role, produced: [{ kind: "test-output", ref: "ci/" + b.item.id }], notes: "ok", do_not: [], open_questions: [] };
      if (b.item.stage !== "dev") handoff.produced = [];
      const accounting = { item: b.item.id, role, model: "small", tokensIn: 1, tokensOut: 1, durationMs: 1, startedAt: at, endedAt: at };
      st = complete(st, m, handoff, accounting, at).state;
    }
    return [st, dev];
  }
  if (s.op === "nextIds") {
    // the ids next() dispatched, in the order it answered (sorted when the test compares a set); `reason`: its reason
    const r = next(state, m, s.options);
    if (s.count === true) return [r.state, r.briefs.length];
    if (s.brief !== undefined) return [r.state, r.briefs[0][s.brief]]; // the first brief's field
    if (s.reason === true) return [r.state, r.reason === undefined ? null : r.reason];
    const ids = r.briefs.map((b: any) => b.item.id);
    return [r.state, s.sorted === true ? ids.slice().sort() : ids];
  }
  if (s.op === "candidates") return [state, m.candidates(state).map((i: any) => i.id).sort()];
  if (s.op === "invariants") return [state, synthesizeBrief(state, m, getItem(state, s.id)).invariants];
  if (s.op === "nextDev") {
    const r = next(state, m, s.options);
    return [r.state, r.briefs.filter((b: any) => b.item.stage === "dev").map((b: any) => b.item.id)];
  }
  if (s.op === "eventsOf") {
    // the events of one type (the test's `s.events.filter(e => e.type === ...)`): their count, or `field` of each payload
    const found = state.events.filter((e: any) => e.type === s.type);
    return [state, s.count === true ? found.length : found.map((e: any) => e.payload[s.field])];
  }
  if (s.op === "delete") {
    // remove the key at a dotted path (the test builds the state with that entry filtered out)
    const copy: any = JSON.parse(JSON.stringify(state));
    const path = s.path.split(".");
    let at: any = copy;
    for (let i = 0; i < path.length - 1; i++) at = at[path[i]];
    delete at[path[path.length - 1]];
    return [copy, "ok"];
  }
  if (s.op === "mark") {
    marks[s.name] = { ref: state, text: JSON.stringify(state) };
    return [state, "ok"];
  }
  if (s.op === "unchanged") return [state, JSON.stringify(marks[s.name].ref) === marks[s.name].text]; // the marked object itself
  if (s.op === "stateIsMark") return [state, JSON.stringify(state) === marks[s.name].text];
  if (s.op === "invRun") return [invRun(m, state, s), "ok"];
  if (s.op === "invFinish") return [invComplete(m, state, s.verdict === undefined ? "done" : s.verdict, s.acc === undefined ? {} : s.acc, s.output === undefined ? "actual" : s.output), "ok"];
  if (s.op === "invCall") return [invCall(m, state, s.name, s.input === undefined ? {} : s.input, s.by === undefined ? "investigator" : s.by), "ok"];
  if (s.op === "expCall") return [expCall(m, state, s.name, s.input, s.by === undefined ? "coordinator" : s.by), "ok"];
  if (s.op === "report" || s.op === "metrics") {
    // m.report(state)[field] / m.metrics(state)[field]; `field` is a dotted path
    let at: any = s.op === "report" ? m.report(state) : m.metrics(state);
    for (const k of s.field.split(".")) at = at[k];
    return [state, at];
  }
  if (s.op === "violationRules") {
    // the rule ids (or the items, with `field: "item"`) of every violation of an action across all rules; `by` lists actors
    const out: any[] = [];
    for (const by of s.by) for (const r of m.rules) for (const v of r.check(state, { ...s.action, by })) out.push(s.field === "item" ? v.item : v.rule);
    return [state, out];
  }
  if (s.op === "ruleIds") return [state, m.rules.map((r: any) => r.id)];
  if (s.op === "rule") {
    // one rule's check (rules.test.ts `rules[id].check`): the `field` (default message) of each violation
    const rule = m.rules.find((r: any) => r.id === s.id);
    return [state, rule.check(state, s.action).map((v: any) => v[s.field === undefined ? "message" : s.field])];
  }
  if (s.op === "evidence") return [addEvidence(state, s.id, s.evidence, now), "ok"];
  if (s.op === "decide") return [decide(state, s.pending, s.decision, s.by, s.note, now, m), "ok"];
  if (s.op === "phaseStatus") {
    // rules.test.ts:15-23 setStatus: set one phase's status directly
    return [withPhases(state, phasesOf(state).map((p: any) => (p.id === s.phase ? { ...p, status: s.status } : p))), "ok"];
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
  tickN = 0;
  marks = {};
  const input: any = { methodology: m, config: sc.config, now: T0 };
  if (sc.devLimit !== undefined) {
    // fairness.test.ts:42-48: the default columns with the dev WIP limit changed, and the fairness setting if given
    const columns = DEFAULT_COLUMNS.map((c: any) => (c.id === "dev" ? { ...c, wipLimit: sc.devLimit } : c));
    input.config = sc.fairness ? { columns, fairness: sc.fairness } : { columns };
    input.now = new Date(TICK0).toISOString();
  }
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
    // every `expect*` the step carries must hold (the test's own assertion for this step)
    const err: any = answer !== null && typeof answer === "object" ? (answer as any).error : undefined;
    const at: any = s.at === undefined ? 0 : s.at;
    const target: string = err !== undefined ? String(err[2]) : Array.isArray(answer) ? String(answer[at]) : String(answer);
    const checks: boolean[] = [];
    if (s.expectCode !== undefined) checks.push(err !== undefined && err[1] === s.expectCode);
    if (s.expectRule !== undefined) checks.push(err !== undefined && err[3] === s.expectRule);
    if (s.expectMessage !== undefined) checks.push(err !== undefined && String(err[2]).includes(s.expectMessage));
    if (s.expectMatch !== undefined) checks.push(new RegExp(s.expectMatch).test(target));
    if (s.expectFix !== undefined) checks.push(err !== undefined && new RegExp(s.expectFix).test(String(err[4])));
    if (s.expectItem !== undefined) checks.push(err !== undefined && Array.isArray(err[5]) && err[5].includes(s.expectItem));
    if (s.expectNoMatch !== undefined) checks.push(!new RegExp(s.expectNoMatch).test(target));
    if (s.expectError === true) checks.push(err !== undefined);
    if (s.expectDistinct === true) checks.push(Array.isArray(answer) && answer[0] !== answer[1]);
    if (s.expectIncludes !== undefined) checks.push(Array.isArray(answer) && answer.includes(s.expectIncludes));
    if (s.expectExcludes !== undefined) checks.push(Array.isArray(answer) && !answer.includes(s.expectExcludes));
    if (s.expect !== undefined) checks.push(JSON.stringify(answer) === JSON.stringify(s.expect));
    if (checks.length > 0) answers.push({ op: s.op, answer, ok: checks.every((c) => c) });
    else answers.push({ op: s.op, answer });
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
