// ADLC B3 (#27) parity driver. Test-only and generic: it builds inputs, calls the closure's public functions
// (ex-flow's ExFlow and error classes; ex-workflow's core planner, brief, state, items and errors) and prints
// what they answer as one JSON line per scenario. It reimplements nothing. An exception never escapes a
// scenario: it prints {"scenario": ..., "error": [name, code, message]} instead.
import { ExFlow, ExFlowRuntimeError, EXFLOW_ERROR, getExFlowPreset } from "ex-flow";
import { serializeExFlowError, toDatadogLogFields, toOpenTelemetryAttributes } from "ex-flow";
import { WorkflowError, fail } from "./core/errors.ts";
import { createState, appendEvent } from "./core/state.ts";
import { addItem, editItem } from "./core/items/record.ts";
import { moveItem } from "./core/items/move.ts";
import { plan } from "./core/planner.ts";
import { next, synthesizeBrief } from "./core/brief.ts";
import type { Methodology, PlannerOptions, Role, Stage } from "./core/types.ts";

const T0 = "2026-10-19T00:00:00.000Z";
const STAMP = "2026-12-18T00:00:00.000Z";

type Data = { label: string };
type Spec = {
  id: string;
  dependsOn?: string[];
  priority?: number;
  deadline?: number;
  weight?: number;
  resourceClass?: string;
};

function node(spec: Spec) {
  const n: {
    id: string;
    data: Data;
    dependsOn: string[];
    priority?: number;
    deadline?: number;
    weight?: number;
    resourceClass?: string;
  } = { id: spec.id, data: { label: "n-" + spec.id }, dependsOn: spec.dependsOn ?? [] };
  if (spec.priority !== undefined) n.priority = spec.priority;
  if (spec.deadline !== undefined) n.deadline = spec.deadline;
  if (spec.weight !== undefined) n.weight = spec.weight;
  if (spec.resourceClass !== undefined) n.resourceClass = spec.resourceClass;
  return n;
}

function details(options: Record<string, unknown>, specs: Spec[]) {
  const flow = new ExFlow<Data>(options);
  for (const s of specs) flow.addEntity(node(s));
  const result = flow.resolveExecutionDetails();
  return {
    batches: result.plan.batches.map((b) => b.map((r) => r.label + ":" + String(r.exFlowPriority))),
    sequence: result.plan.fullSequence.map((r) => r.label),
    metrics: result.metrics,
    last: flow.getLastMetrics(),
  };
}

const ties: Spec[] = [
  { id: "t1", priority: 1 },
  { id: "t2", priority: 1 },
  { id: "t3", priority: 1 },
  { id: "t4", priority: 2 },
  { id: "t5", priority: 2 },
  { id: "t6", priority: 1 },
  { id: "t7" },
  { id: "t8" },
];
const scored: Spec[] = [
  { id: "s1", priority: 1, deadline: 300, weight: 5 },
  { id: "s2", priority: 1, deadline: 100, weight: 5 },
  { id: "s3", priority: 1, weight: 9 },
  { id: "s4", priority: 1, deadline: 100 },
  { id: "s5", priority: 1, deadline: 200, weight: 1 },
  { id: "s6", priority: 1, deadline: 200, weight: 7 },
  { id: "s7", priority: 2 },
  { id: "s8", priority: 1 },
];
const capped: Spec[] = [
  { id: "c1", priority: 5, resourceClass: "gpu" },
  { id: "c2", priority: 4, resourceClass: "gpu" },
  { id: "c3", priority: 3, resourceClass: "gpu" },
  { id: "c4", priority: 3, resourceClass: "cpu" },
  { id: "c5", priority: 2, resourceClass: "cpu" },
  { id: "c6", priority: 1 },
  { id: "c7", priority: 1, dependsOn: ["c1"], resourceClass: "gpu" },
  { id: "c8", priority: 9, dependsOn: ["c2", "c4"], resourceClass: "cpu" },
  { id: "c9", priority: 0, dependsOn: ["c8"] },
];

// R3.a: scheduler tie-breaks.
function priorityDescending() {
  return details({}, ties);
}
function priorityAscending() {
  return details({ priorityAscending: true }, ties);
}
function deadlineEarliest() {
  return details({ deadlineStrategy: "earliest-first" }, scored);
}
function deadlineLatest() {
  return details({ deadlineStrategy: "latest-first", priorityAscending: true }, scored);
}
function weightHigher() {
  return details({ weightStrategy: "higher-first" }, scored);
}
function weightLower() {
  return details({ weightStrategy: "lower-first" }, scored);
}
function deadlineThenWeight() {
  return details({ deadlineStrategy: "earliest-first", weightStrategy: "higher-first" }, scored);
}
function customTieBreaker() {
  return details(
    { tieBreaker: (a: { id: string }, b: { id: string }) => b.id.length - a.id.length || (a.id < b.id ? 1 : a.id > b.id ? -1 : 0) },
    [
      { id: "aa", priority: 1 },
      { id: "b", priority: 1 },
      { id: "cccc", priority: 1 },
      { id: "ddd", priority: 1 },
      { id: "ee", priority: 2 },
    ],
  );
}
function fallbackInsertion() {
  return details({ tieFallbackPolicy: "insertion" }, ties.slice().reverse());
}
function fallbackIdAsc() {
  return details({ tieFallbackPolicy: "id-asc" }, ties.slice().reverse());
}
function fallbackIdDesc() {
  return details({ tieFallbackPolicy: "id-desc" }, ties);
}
function fallbackMixedAscii() {
  return details(
    { tieFallbackPolicy: "id-asc" },
    ["b", "B", "a", "A", "a-1", "a_1", "a1", "a.1", "10", "9", "x y", "xy"].map((id) => ({ id, priority: 1 })),
  );
}
function levelCaps() {
  return details({ schedulerMode: "level", concurrencyCap: 2, resourceCaps: { gpu: 1, cpu: 2 } }, capped);
}
function levelResourceOnly() {
  return details({ schedulerMode: "level", resourceCaps: { gpu: 2 } }, capped);
}
function throughputCaps() {
  return details({ schedulerMode: "throughput", concurrencyCap: 2, resourceCaps: { gpu: 1, cpu: 2 } }, capped);
}
function throughputAging() {
  return details(
    { schedulerMode: "throughput", concurrencyCap: 2, fairnessPolicy: "aging", maxDeferralRounds: 2, resourceCaps: { gpu: 1 } },
    capped,
  );
}
function throughputAgingAsc() {
  return details(
    { schedulerMode: "throughput", concurrencyCap: 1, fairnessPolicy: "aging", priorityAscending: true },
    ties,
  );
}
function requireCaps() {
  return details({ requireResourceCapForAllClasses: true, resourceCaps: { gpu: 1, cpu: 1 } }, capped);
}
function presets() {
  const names = ["stable-enterprise", "high-throughput", "strict-fairness"];
  return names.map((name) => ({
    name,
    preset: getExFlowPreset(name as "stable-enterprise"),
    plan: details({ presetName: name, concurrencyCap: 3 }, ties),
  }));
}
function cloneModes() {
  const flow = (mode: string, extra: Record<string, unknown>) => {
    const f = new ExFlow<{ label: string; tags: string[] }>({ cloneMode: mode, ...extra });
    f.addEntity({ id: "m1", data: { label: "one", tags: ["x"] }, dependsOn: [], priority: 1 });
    f.addEntity({ id: "m2", data: { label: "two", tags: [] }, dependsOn: ["m1"] });
    return f.resolveExecutionPlan().fullSequence;
  };
  return {
    shallow: flow("shallow", {}),
    deep: flow("deep", {}),
    custom: flow("custom", { cloneFn: (d: { label: string; tags: string[] }) => ({ label: d.label + "!", tags: d.tags }) }),
  };
}

// R3.a, planner side: ex-workflow's plan() and next() over a methodology the driver supplies as input.
const stages: Stage[] = [
  { id: "todo", name: "To do", entryPolicy: [], exitPolicy: [] },
  { id: "done", name: "Done", entryPolicy: [], exitPolicy: [] },
];
const role = (id: string, capabilities: Role["capabilities"], extra: Partial<Role>): Role => ({
  id,
  name: id,
  modelTier: "small",
  capabilities,
  canApprove: [],
  inputs: ["spec"],
  outputs: ["code"],
  do_not: ["no force-push"],
  ...extra,
});
const dev = role("dev", ["deliver"], { maxConcurrent: 2 });
const reviewer = role("reviewer", ["review"], {});

function methodology(planner: PlannerOptions): Methodology {
  return {
    name: "kanban",
    vocabulary: {} as Methodology["vocabulary"],
    validateConfig: (c) => c,
    defaultStages: () => stages,
    defaultRoles: () => [dev],
    requiredCapabilities: ["deliver"],
    exclusiveCapabilities: [],
    plannerOptions: () => planner,
    candidates: (s) => Object.values(s.items).filter((i) => i.status === "todo" || i.status === "review"),
    invariants: (_s, i) => ["finish " + i.id + " within budget"],
    ceremonies: {},
    rules: [],
    metrics: () => ({}),
    humanDefaults: { gates: "none" },
  };
}

function seed() {
  let s = createState({ methodology: "kanban", config: {}, stages, roles: [dev, reviewer], now: T0 });
  s = addItem(s, { id: "A", title: "a", priority: 1, weight: 1 }, "po", T0);
  s = addItem(s, { id: "B", title: "b", dependsOn: ["A"], priority: 5, weight: 1 }, "po", T0);
  s = addItem(s, { id: "C", title: "c", priority: 3, weight: 2, deadline: "2026-11-01T00:00:00.000Z" }, "po", T0);
  s = addItem(s, { id: "D", title: "d", priority: 3, weight: 4, deadline: "2026-10-25T00:00:00.000Z" }, "po", T0);
  s = addItem(s, { id: "E", title: "e", priority: 2 }, "po", T0);
  return s;
}

function planSummary(planner: PlannerOptions, opts: { max?: number; now?: string }) {
  const res = plan(seed(), methodology(planner), opts);
  return {
    dispatched: res.dispatched.map((i) => [i.id, i.status, i.role]),
    skipped: res.skipped,
    reason: res.reason,
    events: res.state.events,
  };
}
function planThroughput() {
  return planSummary({ schedulerMode: "throughput", concurrencyCap: 10 }, { now: T0 });
}
function planLevel() {
  return planSummary({ schedulerMode: "level" }, { now: T0 });
}
function planDeadlineWeight() {
  return planSummary(
    { schedulerMode: "throughput", deadlineStrategy: "earliest-first", weightStrategy: "higher-first" },
    { now: T0 },
  );
}
function planDeadlineLatest() {
  return planSummary({ schedulerMode: "throughput", deadlineStrategy: "latest-first", weightStrategy: "lower-first" }, { now: T0 });
}
function planCustomTie() {
  return planSummary(
    {
      schedulerMode: "throughput",
      priorityOf: (i) => (i.id === "E" ? 3 : i.priority),
      tieBreaker: (a, b) => (a.weight ?? 0) - (b.weight ?? 0),
    },
    { now: T0 },
  );
}
function planCapped() {
  return planSummary({ schedulerMode: "throughput", concurrencyCap: 1 }, { now: T0 });
}
function planMax() {
  return planSummary({ schedulerMode: "throughput", fairnessPolicy: "aging", maxDeferralRounds: 1 }, { max: 3, now: T0 });
}
function planIdFallback() {
  return planSummary({ schedulerMode: "throughput", tieFallbackPolicy: "id-desc" }, { now: T0 });
}
function planBriefs() {
  const res = next(seed(), methodology({ schedulerMode: "throughput" }), { now: T0 });
  return { briefs: res.briefs, skipped: res.skipped, reason: res.reason };
}
function planBriefDirect() {
  let s = seed();
  s = moveItem(s, "A", { status: "in_progress" }, "dev", T0);
  s = editItem(s, "A", { role: "dev" }, "po", T0);
  s = appendEvent(s, "note", "po", { text: "x", extra: undefined, list: [1, undefined, 3] }, T0);
  const m = methodology({ schedulerMode: "level" });
  return synthesizeBrief(s, m, s.items["A"]!);
}

// R3.b: negative cases.
function cycle() {
  return details({}, [
    { id: "x", dependsOn: ["z"] },
    { id: "y", dependsOn: ["x"] },
    { id: "z", dependsOn: ["y"] },
    { id: "free" },
  ]);
}
function selfCycle() {
  return details({ schedulerMode: "throughput" }, [{ id: "solo", dependsOn: ["solo"] }, { id: "ok" }]);
}
function missingDependency() {
  return details({}, [{ id: "a" }, { id: "b", dependsOn: ["ghost"] }]);
}
function duplicateId() {
  return details({}, [{ id: "a" }, { id: "a" }]);
}
function invalidConcurrency() {
  return details({ concurrencyCap: 0 }, ties);
}
function invalidConcurrencyFraction() {
  return details({ concurrencyCap: 1.5 }, ties);
}
function invalidDeferral() {
  return details({ maxDeferralRounds: -1 }, ties);
}
function invalidResourceCap() {
  return details({ resourceCaps: { gpu: 0 } }, capped);
}
function missingResourceCap() {
  return details({ requireResourceCapForAllClasses: true, resourceCaps: { gpu: 1 } }, capped);
}
function reservedField() {
  const flow = new ExFlow<Record<string, unknown>>({});
  flow.addEntity({ id: "r", data: { exFlowPriority: 3 }, dependsOn: [] });
  return "unreachable";
}
function customCloneMissing() {
  const flow = new ExFlow<Data>({ cloneMode: "custom" });
  flow.addEntity(node({ id: "a" }));
  return flow.resolveExecutionPlan();
}
function plannerWrapsCycle() {
  let s = seed();
  s = editItem(s, "A", { dependsOn: ["B"] }, "po", T0);
  return plan(s, methodology({ schedulerMode: "throughput" }), { now: T0 }).dispatched;
}
function plannerNoDeliver() {
  const s = createState({ methodology: "kanban", config: {}, stages, roles: [reviewer], now: T0 });
  const t = addItem(s, { id: "Q", title: "q" }, "po", T0);
  return plan(t, methodology({ schedulerMode: "level" }), { now: T0 }).dispatched;
}
function duplicateItem() {
  return addItem(seed(), { id: "A", title: "again" }, "po", T0);
}
function invalidItemId() {
  return addItem(seed(), { id: "con.txt", title: "device" }, "po", T0);
}
function unknownDependencyItem() {
  return addItem(seed(), { id: "Z", title: "z", dependsOn: ["nope"] }, "po", T0);
}

// R3.c: sorting reached through the closure.
function stableEqualKeys() {
  const specs: Spec[] = [];
  for (let i = 0; i < 40; i++) specs.push({ id: "k" + String(i), priority: i % 3 });
  return {
    radix: details({}, specs).sequence,
    radixAscending: details({ priorityAscending: true }, specs).sequence,
    merge: details({ tieFallbackPolicy: "insertion", weightStrategy: "higher-first" }, specs).sequence,
  };
}
// A sub-run inside one scenario: its answer or its error, so each key's path is compared on its own.
function subrun(build: () => unknown): unknown {
  try {
    return { result: build() };
  } catch (e) {
    return { error: describe(e) };
  }
}
function oddPriorities() {
  const specs: Spec[] = [
    { id: "p1", priority: -0 },
    { id: "p2", priority: 0 },
    { id: "p3", priority: -1 },
    { id: "p4", priority: 2.5 },
    { id: "p5", priority: -2.5 },
    { id: "p6", priority: 1e21 },
    { id: "p7", priority: Infinity },
    { id: "p8", priority: -Infinity },
  ];
  const integral = specs.slice(0, 3);
  return {
    radixIntegral: subrun(() => details({}, integral).batches),
    radixIntegralAscending: subrun(() => details({ priorityAscending: true }, integral).batches),
    radix: subrun(() => details({}, specs).batches),
    radixAscending: subrun(() => details({ priorityAscending: true }, specs).batches),
    merge: subrun(() => details({ tieFallbackPolicy: "id-asc" }, specs).batches),
    mergeAscending: subrun(() => details({ tieFallbackPolicy: "id-desc", priorityAscending: true }, specs).batches),
  };
}
function nanPriorities() {
  const specs: Spec[] = [
    { id: "n1", priority: NaN },
    { id: "n2", priority: 1 },
    { id: "n3", priority: NaN },
    { id: "n4", priority: 1 },
  ];
  return {
    radix: subrun(() => details({}, specs).batches),
    merge: subrun(() => details({ tieFallbackPolicy: "id-asc" }, specs).batches),
    weights: subrun(() =>
      details({ weightStrategy: "higher-first" }, [
        { id: "w1", weight: NaN },
        { id: "w2", weight: 1 },
        { id: "w3", weight: -0 },
        { id: "w4", weight: 0 },
      ]).batches,
    ),
  };
}
function negativeZeroKeys() {
  const specs: Spec[] = [
    { id: "z1", priority: -0, deadline: -0 },
    { id: "z2", priority: 0, deadline: 0 },
    { id: "z3", priority: -0, deadline: 0 },
    { id: "z4", priority: 0, deadline: -0 },
  ];
  return {
    plain: subrun(() => details({}, specs).batches),
    deadlines: subrun(() => details({ deadlineStrategy: "earliest-first" }, specs).batches),
    asJson: JSON.stringify(specs.map((s) => s.priority)),
  };
}

// R3.d: error classes.
function describeError(e: unknown) {
  return {
    isError: e instanceof Error,
    isWorkflow: e instanceof WorkflowError,
    isExFlow: e instanceof ExFlowRuntimeError,
    name: (e as Error).name,
    message: (e as Error).message,
    code: (e as { code?: string }).code,
    string: String(e),
  };
}
function workflowErrors() {
  const out: unknown[] = [];
  const attempts: Array<() => never> = [
    () => fail("no-op", "nothing to do", "do something"),
    () => fail("rule-violation", "rule broke", "obey", { items: ["A", "B"], rule: "wip" }),
    () => fail("invalid-input", "no items", "pass some", { items: [] }),
    () => fail("config-invalid", "empty fix", "  "),
  ];
  for (const attempt of attempts) {
    try {
      attempt();
    } catch (e) {
      const w = e as WorkflowError;
      out.push({ ...describeError(e), json: w instanceof WorkflowError ? w.toJSON() : null, fix: w.fix });
    }
  }
  return out;
}
function exflowErrors() {
  const out: unknown[] = [];
  const attempts: Array<() => unknown> = [
    () => details({}, [{ id: "a", dependsOn: ["b"] }, { id: "b", dependsOn: ["a"] }]),
    () => details({}, [{ id: "a" }, { id: "a" }]),
    () => details({ concurrencyCap: 0 }, [{ id: "a" }]),
    () => details({}, [{ id: "a", dependsOn: ["q"] }]),
  ];
  for (const attempt of attempts) {
    try {
      attempt();
    } catch (e) {
      const x = e as ExFlowRuntimeError;
      out.push({ ...describeError(e), diagnostics: x.diagnostics, keys: Object.keys(x.diagnostics ?? {}) });
    }
  }
  const direct = new ExFlowRuntimeError("CUSTOM", "hand built", { details: "d", cyclePath: undefined });
  out.push({ ...describeError(direct), diagnostics: direct.diagnostics, codes: EXFLOW_ERROR });
  const bare = new ExFlowRuntimeError("BARE", "no diagnostics");
  out.push({ ...describeError(bare), diagnostics: bare.diagnostics });
  return out;
}
function observability() {
  const events = [
    serializeExFlowError(new ExFlowRuntimeError("E1", "first", { cyclePath: ["a", "b", "a"], unresolvedNodeIds: ["a", "b"], invalidOptionValue: 3 }), STAMP),
    serializeExFlowError(new ExFlowRuntimeError("E2", "second"), STAMP),
    serializeExFlowError(new Error("plain"), STAMP),
    serializeExFlowError("a string", STAMP),
    serializeExFlowError(42, STAMP),
    serializeExFlowError(undefined, STAMP),
  ];
  return events.map((e) => ({
    event: e,
    otel: toOpenTelemetryAttributes(e),
    datadog: toDatadogLogFields(e),
  }));
}

// R3.e: JSON and undefined.
function undefinedFields() {
  const flow = new ExFlow<{ a?: number; b: string | undefined; list: Array<number | undefined> }>({});
  flow.addEntity({ id: "u1", data: { a: undefined, b: undefined, list: [1, undefined, 3] }, dependsOn: [], priority: 2 });
  flow.addEntity({ id: "u2", data: { b: "x", list: [] }, dependsOn: ["u1"] });
  const result = flow.resolveExecutionDetails();
  return {
    json: JSON.stringify(result),
    fields: result.plan.fullSequence.map((r) => Object.keys(r)),
    undefinedKept: result.plan.fullSequence.map((r) => "a" in r),
  };
}
function sparseSlots() {
  const slots = [1, undefined, undefined, 4];
  const nested = { arr: [undefined, null, 1], slots, fn: undefined, deep: { x: undefined, y: [undefined] } };
  return { text: JSON.stringify(nested), length: slots.length, plan: JSON.stringify(plan(seed(), methodology({ schedulerMode: "level" }), { now: T0 })) };
}
function undefinedInErrors() {
  const e = new ExFlowRuntimeError("U", "undef", { details: undefined, cyclePath: ["a"], invalidOptionValue: undefined });
  const w = new WorkflowError("no-op", "m", "f", { items: undefined, rule: undefined });
  return { exflow: JSON.stringify(e.diagnostics), workflow: JSON.stringify(w.toJSON()) };
}
function briefJson() {
  const res = next(seed(), methodology({ schedulerMode: "throughput" }), { now: T0 });
  return JSON.stringify(res.briefs);
}
function numbersInJson() {
  return JSON.stringify({ a: 1e21, b: 1.5e-7, c: -0, d: 0.1 + 0.2, e: 123456789012345680000, f: [NaN, Infinity, -Infinity], g: 2 ** 53 });
}

// R3.f: Unicode.
const unicodeSpecs: Spec[] = [
  { id: "\u00e9a", priority: 1 },
  { id: "plain", priority: 1 },
  { id: "\u65e5\u672c", priority: 1 },
  { id: "\ud83d\ude00face", priority: 1 },
  { id: "Z\u0301", priority: 2 },
  { id: "\u00dfeta", priority: 1 },
];
function unicodeInsertion() {
  const d = details({}, unicodeSpecs);
  return { batches: d.batches, json: JSON.stringify(d), dependsOn: details({}, [{ id: "\ud83d\ude00", priority: 1 }, { id: "\u00e9", dependsOn: ["\ud83d\ude00"] }]).sequence };
}
function unicodeErrors() {
  try {
    details({}, [{ id: "\u00e9", dependsOn: ["\ud83d\ude00\u65e5"] }]);
  } catch (e) {
    return describeError(e);
  }
  return null;
}
function unicodeThroughput() {
  return details({ schedulerMode: "throughput", concurrencyCap: 2 }, unicodeSpecs);
}
// Python-only (not a parity line): non-ASCII ids under id-asc raise TypeError mentioning localeCompare.
export function idAscNonAscii() {
  return details({ tieFallbackPolicy: "id-asc" }, unicodeSpecs);
}

function describe(e: unknown): unknown[] {
  if (e instanceof WorkflowError) return [e.name, e.code, e.message];
  if (e instanceof ExFlowRuntimeError) return [e.name, e.code, e.message];
  if (e instanceof Error) return [e.name, null, e.message];
  return ["non-error", null, String(e)];
}

function line(scenario: string, build: () => unknown): string {
  try {
    return JSON.stringify({ scenario, result: build() });
  } catch (e) {
    return JSON.stringify({ scenario, error: describe(e) });
  }
}

export function main(): string {
  const lines: string[] = [];
  lines.push(line("a.priority-descending", priorityDescending));
  lines.push(line("a.priority-ascending", priorityAscending));
  lines.push(line("a.deadline-earliest", deadlineEarliest));
  lines.push(line("a.deadline-latest", deadlineLatest));
  lines.push(line("a.weight-higher", weightHigher));
  lines.push(line("a.weight-lower", weightLower));
  lines.push(line("a.deadline-then-weight", deadlineThenWeight));
  lines.push(line("a.custom-tie-breaker", customTieBreaker));
  lines.push(line("a.fallback-insertion", fallbackInsertion));
  lines.push(line("a.fallback-id-asc", fallbackIdAsc));
  lines.push(line("a.fallback-id-desc", fallbackIdDesc));
  lines.push(line("a.fallback-mixed-ascii", fallbackMixedAscii));
  lines.push(line("a.level-caps", levelCaps));
  lines.push(line("a.level-resource-only", levelResourceOnly));
  lines.push(line("a.throughput-caps", throughputCaps));
  lines.push(line("a.throughput-aging", throughputAging));
  lines.push(line("a.throughput-aging-ascending", throughputAgingAsc));
  lines.push(line("a.require-caps", requireCaps));
  lines.push(line("a.presets", presets));
  lines.push(line("a.clone-modes", cloneModes));
  lines.push(line("a.plan-throughput", planThroughput));
  lines.push(line("a.plan-level", planLevel));
  lines.push(line("a.plan-deadline-weight", planDeadlineWeight));
  lines.push(line("a.plan-deadline-latest", planDeadlineLatest));
  lines.push(line("a.plan-custom-tie", planCustomTie));
  lines.push(line("a.plan-capped", planCapped));
  lines.push(line("a.plan-max-aging", planMax));
  lines.push(line("a.plan-id-fallback", planIdFallback));
  lines.push(line("a.plan-briefs", planBriefs));
  lines.push(line("a.brief-direct", planBriefDirect));
  lines.push(line("b.cycle", cycle));
  lines.push(line("b.self-cycle", selfCycle));
  lines.push(line("b.missing-dependency", missingDependency));
  lines.push(line("b.duplicate-id", duplicateId));
  lines.push(line("b.invalid-concurrency", invalidConcurrency));
  lines.push(line("b.invalid-concurrency-fraction", invalidConcurrencyFraction));
  lines.push(line("b.invalid-deferral", invalidDeferral));
  lines.push(line("b.invalid-resource-cap", invalidResourceCap));
  lines.push(line("b.missing-resource-cap", missingResourceCap));
  lines.push(line("b.reserved-field", reservedField));
  lines.push(line("b.custom-clone-missing", customCloneMissing));
  lines.push(line("b.planner-wraps-cycle", plannerWrapsCycle));
  lines.push(line("b.planner-no-deliver", plannerNoDeliver));
  lines.push(line("b.duplicate-item", duplicateItem));
  lines.push(line("b.invalid-item-id", invalidItemId));
  lines.push(line("b.unknown-dependency-item", unknownDependencyItem));
  lines.push(line("c.stable-equal-keys", stableEqualKeys));
  lines.push(line("c.odd-priorities", oddPriorities));
  lines.push(line("c.nan-priorities", nanPriorities));
  lines.push(line("c.negative-zero-keys", negativeZeroKeys));
  lines.push(line("d.workflow-errors", workflowErrors));
  lines.push(line("d.exflow-errors", exflowErrors));
  lines.push(line("d.observability", observability));
  lines.push(line("e.undefined-fields", undefinedFields));
  lines.push(line("e.sparse-slots", sparseSlots));
  lines.push(line("e.undefined-in-errors", undefinedInErrors));
  lines.push(line("e.brief-json", briefJson));
  lines.push(line("e.numbers-in-json", numbersInJson));
  lines.push(line("f.unicode-insertion", unicodeInsertion));
  lines.push(line("f.unicode-errors", unicodeErrors));
  lines.push(line("f.unicode-throughput", unicodeThroughput));
  return lines.join("\n") + "\n";
}
