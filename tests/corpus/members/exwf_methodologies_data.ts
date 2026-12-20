// G7b methodology scenarios (J105-CG3), taken from ex-workflow's OWN tests at 96f2ac00efe69dba6c8cf75c3538933f2ebe0f1f.
// Every scenario names the test it comes from (`src`: file:line of the `test(` call) and replays that test's setup and
// the values its assertions pass in. `expect` / `expectCode` are what the test asserts, so Node's answer is checked
// against the test and not only against itself. Nothing here is invented: a test whose setup or assertions need
// something a JSON step cannot say (a function argument, a closure, a loop over computed values) is not in this file.
// The driver is exwf_methodologies.ts; the answers are printed one JSON line per scenario.
const T0 = "2026-10-19T00:00:00.000Z";
const T1 = "2026-10-19T01:00:00.000Z";

// ---------------------------------------------------------------------------------------------------- scrum
const SCRUM_RULES = "src/methodologies/scrum/rules.test.ts";
const SC_CFG = { sprintBudget: { tokens: 1000 }, productGoal: "ship", definitionOfDone: [] }; // rules.test.ts:12
// rules.test.ts:20-35 withBacklog()
const SC_BACKLOG = [
  { op: "add", item: { id: "A", title: "a", weight: 1, acceptance: ["ok"] }, by: "product-owner" },
  { op: "add", item: { id: "B", title: "b", weight: 1, acceptance: ["ok"] }, by: "product-owner" },
];
// rules.test.ts:38-43 plan sprint 1 with A
const SC_PLANNED = [
  ...SC_BACKLOG,
  { op: "ceremony", name: "plan", input: { by: "scrum-master", now: T0, goal: "g", items: ["A"] } },
];
const planAction = (payload: unknown) => ({ type: "ceremony.plan", by: "scrum-master", payload });
const commitAction = (by: string, goalImpact: string) => ({
  type: "ceremony.commit",
  by,
  payload: { items: ["B"], goalImpact },
});

export const SCRUM_SCENARIOS = [
  {
    id: "scrum.rules.one-open-sprint-and-budget-fixed",
    src: SCRUM_RULES + ":37-85",
    methodology: "scrum",
    config: SC_CFG,
    steps: [
      ...SC_PLANNED,
      { op: "rules", action: planAction({ goal: "g2", items: ["B"] }), expect: ["error:one-open-sprint"] },
      {
        op: "ceremony",
        name: "plan",
        input: { by: "scrum-master", now: T1, goal: "g2", items: ["B"] },
        expectCode: "rule-violation",
      },
      { op: "ceremony", name: "review", input: { by: "human", now: T1, accepted: true, goalMet: true } },
      { op: "ceremony", name: "retro", input: { by: "scrum-master", now: T1, lessons: [] } },
      {
        op: "rules",
        action: planAction({ goal: "g2", items: ["B"], budget: { tokens: 5000 } }),
        expect: ["error:sprint-budget-fixed"],
      },
      { op: "rules", action: planAction({ goal: "g2", items: ["B"], budget: { tokens: 1000 } }), expect: [] },
    ],
  },
  {
    id: "scrum.rules.retro-before-plan",
    src: SCRUM_RULES + ":87-124",
    methodology: "scrum",
    config: SC_CFG,
    steps: [
      ...SC_PLANNED,
      { op: "ceremony", name: "review", input: { by: "human", now: T1, accepted: true, goalMet: false } },
      { op: "rules", action: planAction({ goal: "g2", items: ["B"] }), expect: ["error:retro-before-plan"] },
    ],
  },
  {
    id: "scrum.rules.retro-before-plan-after-cancel",
    src: SCRUM_RULES + ":87-124",
    methodology: "scrum",
    config: SC_CFG,
    steps: [
      ...SC_PLANNED,
      { op: "ceremony", name: "cancel", input: { by: "product-owner", now: T1, reason: "x" } },
      { op: "rules", action: planAction({ goal: "g2", items: ["B"] }), expect: ["warning:retro-before-plan"] },
      // the test asserts only warnings[0].rule === "retro-before-plan"
      { op: "ceremony", name: "plan", input: { by: "scrum-master", now: T1, goal: "g2", items: ["B"] } },
    ],
  },
  {
    id: "scrum.rules.scope-protects-goal",
    src: SCRUM_RULES + ":126-179",
    methodology: "scrum",
    config: SC_CFG,
    steps: [
      ...SC_PLANNED,
      { op: "rules", action: commitAction("developer", "none"), expect: ["error:scope-protects-goal"] },
      { op: "rules", action: commitAction("product-owner", "at-risk"), expect: ["error:scope-protects-goal"] },
      { op: "rules", action: commitAction("product-owner", "none"), expect: [] },
      { op: "rules", action: commitAction("human", "none"), expect: [] },
      { op: "config", patch: { allowMidSprintAdd: "never" } },
      { op: "rules", action: commitAction("product-owner", "none"), expect: ["error:scope-protects-goal"] },
      { op: "config", patch: { allowMidSprintAdd: "any" } },
      { op: "rules", action: commitAction("developer", "none"), expect: [] },
    ],
  },
  {
    id: "scrum.rules.po-orders-backlog",
    src: SCRUM_RULES + ":181-207",
    methodology: "scrum",
    config: SC_CFG,
    steps: [
      ...SC_BACKLOG,
      {
        op: "rules",
        action: { type: "ceremony.refine", by: "developer", payload: { items: [{ id: "A", patch: { priority: 9 } }] } },
        expect: ["error:po-orders-backlog"],
      },
      {
        op: "rules",
        action: { type: "ceremony.refine", by: "developer", payload: { items: [{ id: "A", patch: { weight: 2 } }] } },
        expect: [],
      },
      {
        op: "rules",
        action: {
          type: "ceremony.refine",
          by: "product-owner",
          payload: { items: [{ id: "A", patch: { priority: 9 } }] },
        },
        expect: [],
      },
    ],
  },
  {
    id: "scrum.rules.dod-not-weakened",
    src: SCRUM_RULES + ":209-228",
    methodology: "scrum",
    config: SC_CFG,
    steps: [
      ...SC_PLANNED,
      {
        op: "rules",
        action: { type: "ceremony.retro", by: "scrum-master", payload: { lessons: [], dodChanges: [] } },
        expect: ["error:dod-not-weakened"],
      },
      {
        op: "rules",
        action: { type: "ceremony.retro", by: "scrum-master", payload: { lessons: [] } },
        expect: [],
      },
    ],
  },
  {
    id: "scrum.rules.dod-not-weakened-between-sprints",
    src: SCRUM_RULES + ":230-283",
    methodology: "scrum",
    config: SC_CFG,
    steps: [
      ...SC_PLANNED,
      { op: "ceremony", name: "cancel", input: { by: "product-owner", now: T1, reason: "x" } },
      { op: "config", patch: { definitionOfDone: [{ kind: "evidence", evidenceKind: "test-output" }] } },
      // vs.length === 1 and its message / fix mention `evidence test-output` and `allowWeaken` (:254-256)
      {
        op: "rules",
        action: {
          type: "ceremony.retro",
          by: "scrum-master",
          payload: { dodChanges: [{ kind: "acceptance-written" }] },
        },
        expect: ["error:dod-not-weakened"],
      },
      {
        op: "rules",
        action: {
          type: "ceremony.retro",
          by: "scrum-master",
          payload: { dodChanges: [{ kind: "acceptance-written" }], allowWeaken: true },
        },
        expect: [],
      },
      {
        op: "rules",
        action: {
          type: "ceremony.retro",
          by: "scrum-master",
          payload: {
            dodChanges: [{ kind: "evidence", evidenceKind: "test-output" }, { kind: "acceptance-written" }],
          },
        },
        expect: [],
      },
      {
        op: "rules",
        action: {
          type: "ceremony.retro",
          by: "scrum-master",
          payload: { dodChanges: [{ evidenceKind: "test-output", kind: "evidence" }] },
        },
        expect: [],
      },
    ],
  },
  {
    id: "scrum.rules.carryover-reestimated",
    src: SCRUM_RULES + ":285-303",
    methodology: "scrum",
    config: SC_CFG,
    steps: [
      ...SC_PLANNED,
      { op: "ceremony", name: "cancel", input: { by: "product-owner", now: T1, reason: "x" } },
      { op: "ceremony", name: "retro", input: { by: "scrum-master", now: T1, lessons: [] } },
      { op: "rules", action: planAction({ goal: "g2", items: ["A"] }), expect: ["error:carryover-reestimated"] },
      { op: "edit", id: "A", patch: { weight: 2 }, by: "developer", now: T1 },
      { op: "rules", action: planAction({ goal: "g2", items: ["A"] }), expect: [] },
    ],
  },
  {
    id: "scrum.rules.sprint-closing",
    src: SCRUM_RULES + ":305-335",
    methodology: "scrum",
    config: SC_CFG,
    steps: [
      ...SC_PLANNED,
      { op: "rules", action: commitAction("product-owner", "none"), expect: [] },
      { op: "set", path: "iterations.0.closing", value: true },
      { op: "rules", action: commitAction("product-owner", "none"), expect: ["error:sprint-closing"] },
      {
        op: "rules",
        action: { type: "ceremony.uncommit", by: "product-owner", payload: { items: ["A"] } },
        expect: [],
      },
      {
        op: "ceremony",
        name: "commit",
        input: { by: "product-owner", now: T1, items: ["B"], goalImpact: "none" },
        expectCode: "rule-violation",
      },
    ],
  },
];

export const SCENARIOS = [...SCRUM_SCENARIOS];
