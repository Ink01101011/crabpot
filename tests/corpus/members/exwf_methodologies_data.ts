// G7b methodology scenarios (J105-CG3), taken from ex-workflow's OWN tests at 96f2ac00efe69dba6c8cf75c3538933f2ebe0f1f.
// Every scenario names the test it comes from (`src`: file:line of the `test(` call) and replays that test's setup and
// the values its assertions pass in. `expect` / `expectCode` are what the test asserts, so Node's answer is checked
// against the test and not only against itself. Nothing here is invented: a test whose setup or assertions need
// something a JSON step cannot say (a function argument, a closure, a loop over computed values) is not in this file.
// The driver is exwf_methodologies.ts; the answers are printed one JSON line per scenario.
const T0 = "2026-10-19T00:00:00.000Z";
const T1 = "2026-10-19T01:00:00.000Z";

// ---------------------------------------------------------------------------------------------------- scrum
const SCRUM_IDX = "src/methodologies/scrum/index.test.ts";
// index.test.ts:9-13
const SC_IDX_CFG = {
  sprintBudget: { tokens: 1000 },
  productGoal: "ship v1",
  definitionOfDone: [{ kind: "evidence", evidenceKind: "test-output" }],
};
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

// ceremonies.test.ts:16-75
const SCRUM_CER = "src/methodologies/scrum/ceremonies.test.ts";
const SC_CER_CFG = {
  sprintBudget: { tokens: 1000 },
  productGoal: "ship v1",
  definitionOfDone: [{ kind: "evidence", evidenceKind: "test-output" }],
};
const SC_CER_BACKLOG = [
  { op: "add", item: { id: "A", title: "a", weight: 1, priority: 3, acceptance: ["ok"] }, by: "product-owner" },
  { op: "add", item: { id: "B", title: "b", weight: 2, priority: 2, acceptance: ["ok"] }, by: "product-owner" },
  { op: "add", item: { id: "C", title: "c", weight: 5, priority: 1, acceptance: ["ok"] }, by: "product-owner" },
];
const scHandoff = (item: string) => ({
  item,
  role: "developer",
  produced: [{ kind: "test-output", ref: "ci" }],
  notes: "",
  do_not: [],
  open_questions: [],
});
const scAccounting = (item: string, tokens: number) => ({
  item,
  role: "developer",
  model: "haiku",
  tokensIn: tokens / 2,
  tokensOut: tokens / 2,
  durationMs: 10,
  startedAt: T0,
  endedAt: T0,
});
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
  // ---- ceremonies.test.ts
  {
    id: "scrum.ceremonies.refine-edits-and-splits",
    src: SCRUM_CER + ":77-106",
    methodology: "scrum",
    config: SC_CER_CFG,
    steps: [
      ...SC_CER_BACKLOG,
      {
        op: "ceremony",
        name: "refine",
        input: {
          by: "developer",
          now: T0,
          items: [{ id: "A", patch: { acceptance: ["ok", "fast"] } }],
          split: [
            {
              from: "C",
              into: [
                { id: "C1", title: "c1", weight: 2, acceptance: ["ok"] },
                { id: "C2", title: "c2", weight: 3, acceptance: ["ok"] },
              ],
            },
          ],
        },
      },
    ],
  },
  {
    id: "scrum.ceremonies.refine-needs-capability",
    src: SCRUM_CER + ":97-105",
    methodology: "scrum",
    config: SC_CER_CFG,
    steps: [
      ...SC_CER_BACKLOG,
      {
        op: "ceremony",
        name: "refine",
        input: { by: "scrum-master", now: T0, items: [{ id: "A", patch: { weight: 2 } }] },
        expectCode: "missing-capability",
      },
    ],
  },
  {
    id: "scrum.ceremonies.plan-auto-fills-the-budget",
    src: SCRUM_CER + ":108-149",
    methodology: "scrum",
    config: SC_CER_CFG,
    steps: [
      ...SC_CER_BACKLOG,
      // :111-130 a done item Z with 100 tokens of accounting seeds 100 tokens per weight
      {
        op: "set",
        path: "items.Z",
        value: {
          id: "Z", type: "task", title: "z", dependsOn: [], weight: 1, stage: "done", status: "done",
          acceptance: [], evidence: [], blockers: [], transitions: [],
        },
      },
      {
        op: "set",
        path: "accounting",
        value: [
          { item: "Z", role: "developer", model: "haiku", tokensIn: 50, tokensOut: 50, durationMs: 10, startedAt: T0, endedAt: T0 },
        ],
      },
      { op: "ceremony", name: "plan", input: { by: "scrum-master", now: T0, goal: "finish A and B", items: "auto" } },
    ],
  },
  {
    id: "scrum.ceremonies.plan-auto-tight-budget",
    src: SCRUM_CER + ":144-148",
    methodology: "scrum",
    config: SC_CER_CFG,
    steps: [
      ...SC_CER_BACKLOG,
      {
        op: "set",
        path: "items.Z",
        value: {
          id: "Z", type: "task", title: "z", dependsOn: [], weight: 1, stage: "done", status: "done",
          acceptance: [], evidence: [], blockers: [], transitions: [],
        },
      },
      {
        op: "set",
        path: "accounting",
        value: [
          { item: "Z", role: "developer", model: "haiku", tokensIn: 50, tokensOut: 50, durationMs: 10, startedAt: T0, endedAt: T0 },
        ],
      },
      { op: "set", path: "config", value: { ...SC_CER_CFG, sprintBudget: { tokens: 350 } } },
      { op: "ceremony", name: "plan", input: { by: "scrum-master", now: T0, goal: "g", items: "auto" } },
    ],
  },
  {
    id: "scrum.ceremonies.plan-validates",
    src: SCRUM_CER + ":151-166",
    methodology: "scrum",
    config: SC_CER_CFG,
    steps: [
      ...SC_CER_BACKLOG,
      {
        op: "ceremony",
        name: "plan",
        input: { by: "scrum-master", now: T0, goal: "", items: ["A"] },
        expectCode: "invalid-input",
      },
      {
        op: "ceremony",
        name: "plan",
        input: { by: "developer", now: T0, goal: "g", items: ["A"] },
        expectCode: "missing-capability",
      },
      { op: "add", item: { id: "D", title: "d", acceptance: ["ok"] }, by: "product-owner" },
      {
        op: "ceremony",
        name: "plan",
        input: { by: "scrum-master", now: T0, goal: "g", items: ["D"] },
        expectCode: "policy-unmet",
      },
    ],
  },
  {
    id: "scrum.ceremonies.review-needs-an-approver",
    src: SCRUM_CER + ":199-219",
    methodology: "scrum",
    config: SC_CER_CFG,
    steps: [
      ...SC_CER_BACKLOG,
      { op: "ceremony", name: "plan", input: { by: "scrum-master", now: T0, goal: "g", items: ["A"] } },
      { op: "next", options: { now: T0, fallbackTokensPerWeight: 10 } },
      { op: "complete", handoff: scHandoff("A"), accounting: scAccounting("A", 50) },
      { op: "next", options: { now: T0, fallbackTokensPerWeight: 10 } },
      {
        op: "ceremony",
        name: "review",
        input: { by: "scrum-master", now: T1, accepted: true, goalMet: true },
        expectCode: "gate-unmet",
      },
      {
        op: "ceremony",
        name: "review",
        input: {
          by: "human",
          now: T1,
          accepted: true,
          goalMet: true,
          feedback: [{ id: "F1", title: "stakeholder ask", weight: 1, acceptance: ["ok"] }],
        },
      },
    ],
  },
  {
    id: "scrum.ceremonies.retro-lessons-and-dod",
    src: SCRUM_CER + ":221-305",
    methodology: "scrum",
    config: SC_CER_CFG,
    steps: [
      ...SC_CER_BACKLOG,
      { op: "ceremony", name: "plan", input: { by: "scrum-master", now: T0, goal: "g", items: ["A"] } },
      { op: "ceremony", name: "retro", input: { by: "scrum-master", now: T1, lessons: [] }, expectCode: "invalid-input" },
      { op: "ceremony", name: "cancel", input: { by: "product-owner", now: T1, reason: "goal obsolete" } },
      {
        op: "set",
        path: "lessons",
        value: [
          { id: "L1", at: T0, text: "spec never named the DB", scope: "spec", status: "raised", from: "developer", item: "A" },
          { id: "L2", at: T0, text: "flaky network in CI", scope: "review", status: "raised", from: "developer", item: "A" },
        ],
      },
      {
        op: "ceremony",
        name: "cancel",
        input: { by: "scrum-master", now: T1, reason: "x" },
        expectCode: "missing-capability",
      },
      {
        op: "ceremony",
        name: "retro",
        input: { by: "scrum-master", now: T1, lessons: [], adopt: [{ id: "L9" }] },
        expectCode: "invalid-input",
      },
      {
        op: "ceremony",
        name: "retro",
        input: {
          by: "scrum-master",
          now: T1,
          lessons: [
            { text: "estimate smaller", scope: "memory" },
            {
              text: "reviews must cover error paths",
              scope: "review",
              suggestedChange: {
                kind: "dod",
                policy: { kind: "custom", id: "error-paths", description: "error paths reviewed" },
              },
            },
          ],
          adopt: [{ id: "L1", suggestedChange: { kind: "agreement", text: "name the DB in every acceptance criterion" } }],
          dismiss: ["L2"],
          dodChanges: [{ kind: "evidence", evidenceKind: "test-output" }, { kind: "no-open-blockers" }],
        },
      },
      { op: "ceremony", name: "retro", input: { by: "scrum-master", now: T1, lessons: [] }, expectCode: "invalid-input" },
      { op: "ceremony", name: "cancel", input: { by: "product-owner", now: T1, reason: "x" }, expectCode: "invalid-input" },
    ],
  },
  {
    id: "scrum.ceremonies.commit-and-uncommit",
    src: SCRUM_CER + ":307-321",
    methodology: "scrum",
    config: SC_CER_CFG,
    steps: [
      ...SC_CER_BACKLOG,
      { op: "ceremony", name: "plan", input: { by: "scrum-master", now: T0, goal: "g", items: ["A"] } },
      { op: "ceremony", name: "commit", input: { by: "product-owner", now: T1, items: ["B"], goalImpact: "none" } },
      { op: "ceremony", name: "uncommit", input: { by: "product-owner", now: T1, items: ["B"], reason: "too big" } },
      {
        op: "ceremony",
        name: "uncommit",
        input: { by: "developer", now: T1, items: ["A"], reason: "x" },
        expectCode: "missing-capability",
      },
    ],
  },
  {
    id: "scrum.ceremonies.commit-and-uncommit-reject",
    src: SCRUM_CER + ":323-346",
    methodology: "scrum",
    config: SC_CER_CFG,
    steps: [
      ...SC_CER_BACKLOG,
      { op: "ceremony", name: "plan", input: { by: "scrum-master", now: T0, goal: "g", items: ["A"] } },
      {
        op: "ceremony",
        name: "commit",
        input: { by: "product-owner", now: T1, items: ["A"], goalImpact: "none" },
        expectCode: "invalid-input",
      },
      {
        op: "ceremony",
        name: "commit",
        input: { by: "product-owner", now: T1, items: ["B", "B"], goalImpact: "none" },
        expectCode: "invalid-input",
      },
      { op: "set", path: "items.B.status", value: "in_progress" },
      {
        op: "ceremony",
        name: "commit",
        input: { by: "product-owner", now: T1, items: ["B"], goalImpact: "none" },
        expectCode: "invalid-input",
      },
      { op: "set", path: "items.A.status", value: "done" },
      {
        op: "ceremony",
        name: "uncommit",
        input: { by: "product-owner", now: T1, items: ["A"], reason: "x" },
        expectCode: "invalid-input",
      },
    ],
  },
  // ---- index.test.ts
  {
    id: "scrum.index.config-validation",
    src: SCRUM_IDX + ":19-62",
    methodology: "scrum",
    config: SC_IDX_CFG,
    steps: [
      { op: "validateConfig", config: SC_IDX_CFG },
      { op: "validateConfig", config: { ...SC_IDX_CFG, sprintBudget: {} }, expectCode: "config-invalid" },
      { op: "validateConfig", config: { ...SC_IDX_CFG, productGoal: "" } },
      { op: "validateConfig", config: { ...SC_IDX_CFG, allowMidSprintAdd: "yes" } },
      { op: "validateConfig", config: { ...SC_IDX_CFG, autoClose: false, estimateMode: "per-call", fallbackTokensPerWeight: 500 } },
      { op: "validateConfig", config: { ...SC_IDX_CFG, autoClose: "yes" }, expectCode: "config-invalid" },
      { op: "validateConfig", config: { ...SC_IDX_CFG, estimateMode: "per-token" }, expectCode: "config-invalid" },
      { op: "validateConfig", config: { ...SC_IDX_CFG, fallbackTokensPerWeight: 0 }, expectCode: "config-invalid" },
      { op: "validateConfig", config: { ...SC_IDX_CFG, fallbackTokensPerWeight: "20000" }, expectCode: "config-invalid" },
    ],
  },
  {
    id: "scrum.index.init-five-stages-three-roles",
    src: SCRUM_IDX + ":64-74",
    methodology: "scrum",
    config: SC_IDX_CFG,
    steps: [],
  },
  {
    id: "scrum.index.candidates-and-invariants",
    src: SCRUM_IDX + ":76-105",
    methodology: "scrum",
    config: SC_IDX_CFG,
    steps: [
      { op: "add", item: { id: "A", title: "a", weight: 1 }, by: "product-owner" },
      { op: "add", item: { id: "B", title: "b", weight: 1 }, by: "product-owner" },
      {
        op: "set",
        path: "iterations",
        value: [
          {
            id: "S1", goal: "g", budget: { tokens: 1000 }, spent: { tokens: 0, turns: 0, wallclockMs: 0 },
            startedAt: T0, committed: ["A"], carryover: [],
          },
        ],
      },
      { op: "set", path: "items.A.stage", value: "sprint" },
      { op: "set", path: "items.A.iteration", value: "S1" },
      { op: "next", options: { now: T0, fallbackTokensPerWeight: 10 } },
    ],
  },
  {
    id: "scrum.index.closes-the-sprint-when-the-budget-is-exhausted",
    src: SCRUM_IDX + ":107-164",
    methodology: "scrum",
    config: { ...SC_IDX_CFG, sprintBudget: { tokens: 100 } },
    steps: [
      { op: "add", item: { id: "A", title: "a", weight: 1, priority: 2 }, by: "product-owner" },
      { op: "add", item: { id: "B", title: "b", weight: 1 }, by: "product-owner" },
      {
        op: "set",
        path: "iterations",
        value: [
          {
            id: "S1", goal: "g", budget: { tokens: 100 }, spent: { tokens: 0, turns: 0, wallclockMs: 0 },
            startedAt: T0, committed: ["A", "B"], carryover: [],
          },
        ],
      },
      { op: "set", path: "items.A.stage", value: "sprint" },
      { op: "set", path: "items.A.iteration", value: "S1" },
      { op: "set", path: "items.B.stage", value: "sprint" },
      { op: "set", path: "items.B.iteration", value: "S1" },
      { op: "next", options: { now: T0, fallbackTokensPerWeight: 10, max: 1 } },
      {
        op: "complete",
        handoff: { item: "A", role: "developer", produced: [{ kind: "code", ref: "a.ts" }], notes: "", do_not: [], open_questions: [] },
        accounting: { item: "A", role: "developer", model: "haiku", tokensIn: 80, tokensOut: 40, durationMs: 1, startedAt: T0, endedAt: T0 },
      },
    ],
  },
  {
    id: "scrum.index.autoclose-false-keeps-the-sprint-closing",
    src: SCRUM_IDX + ":346-375",
    methodology: "scrum",
    config: { ...SC_IDX_CFG, sprintBudget: { turns: 1 }, autoClose: false },
    steps: [
      { op: "add", item: { id: "A", title: "a", weight: 1, acceptance: ["ok"] }, by: "product-owner" },
      { op: "ceremony", name: "plan", input: { by: "scrum-master", now: T0, goal: "g", items: ["A"] } },
      { op: "next", options: { now: T0 } },
      { op: "complete", handoff: scHandoff("A"), accounting: scAccounting("A", 10) },
      { op: "next", options: { now: T0 }, expect: { dispatched: [], reason: "budget-exhausted" } },
      { op: "ceremony", name: "review", input: { by: "human", now: T0, accepted: true } },
    ],
  },
];

// ---- kanban: rules.test.ts (src/methodologies/kanban/rules.test.ts at 96f2ac0)
const KANBAN_RULES = "src/methodologies/kanban/rules.test.ts";
const KP = [{ kind: "acceptance-written" }]; // :19
// :21-40 withOptions()
const KB_OPTIONS = [
  { op: "add", item: { id: "O1", title: "o1", acceptance: ["ok"] }, by: "human" },
  { op: "add", item: { id: "Q1", title: "q1", acceptance: ["ok"] }, by: "human" },
  { op: "add", item: { id: "Q2", title: "q2", acceptance: ["ok"] }, by: "human" },
  { op: "add", item: { id: "Q3", title: "q3", acceptance: ["ok"] }, by: "human" },
  { op: "add", item: { id: "F", title: "f", acceptance: ["ok"], classOfService: "fixed-date" }, by: "human" },
  { op: "add", item: { id: "E2", title: "e2", acceptance: ["ok"], classOfService: "expedite" }, by: "human" },
];
const kbBad = (id: string, lines: string, columns: unknown[], rule: string, message: string) => ({
  id: "kanban.rules." + id,
  src: KANBAN_RULES + ":" + lines,
  methodology: "kanban",
  config: {},
  columns,
  expectInit: { code: "rule-violation", rule, message },
  steps: [],
});
const kbReplenish = (items: string[], column?: string) => ({
  op: "rules",
  action: { type: "ceremony.replenishment", by: "human", payload: column ? { items, column } : { items } },
});
const KB_REPLENISH_BOARD = [
  ...KB_OPTIONS,
  { op: "add", item: { id: "E1", title: "e1", acceptance: ["ok"], classOfService: "expedite" }, by: "human" },
  { op: "move", id: "E1", to: { stage: "ready", status: "todo" }, by: "human" },
  { op: "add", item: { id: "D", title: "d", acceptance: ["ok"] }, by: "human" },
  { op: "move", id: "D", to: { stage: "dev", status: "todo" }, by: "human" },
];
export const KANBAN_SCENARIOS = [
  kbBad("init-column-without-policy", "52-61", [
    { id: "options", policies: [] },
    { id: "ready", policies: KP, commitmentPoint: true },
    { id: "done", policies: [], deliveryPoint: true },
  ], "policy-explicit", 'column "options" has no explicit policy'),
  kbBad("init-two-commitment-points", "62-71", [
    { id: "options", policies: KP },
    { id: "ready", policies: KP, commitmentPoint: true },
    { id: "dev", policies: KP, commitmentPoint: true },
    { id: "done", policies: [], deliveryPoint: true },
  ], "commitment-point-once", "2 columns are marked commitmentPoint"),
  kbBad("init-delivery-point-not-last", "72-81", [
    { id: "options", policies: KP },
    { id: "ready", policies: KP, commitmentPoint: true },
    { id: "done", policies: [], deliveryPoint: true },
    { id: "after", policies: KP },
  ], "commitment-point-once", "not the last column"),
  kbBad("init-commitment-point-first", "82-90", [
    { id: "options", policies: KP, commitmentPoint: true },
    { id: "dev", policies: KP },
    { id: "done", policies: [], deliveryPoint: true },
  ], "commitment-point-once", "is the first column"),
  kbBad("init-no-commitment-point", "91-99", [
    { id: "options", policies: KP },
    { id: "ready", policies: KP },
    { id: "done", policies: [], deliveryPoint: true },
  ], "commitment-point-once", "0 columns are marked commitmentPoint"),
  {
    id: "kanban.rules.init-rules-pass-on-the-default-board",
    src: KANBAN_RULES + ":100",
    methodology: "kanban",
    config: {},
    steps: [...KB_OPTIONS, { op: "rules", action: { type: "init", by: "system" }, expect: [] }],
  },
  {
    id: "kanban.rules.replenishment-pull-and-wip",
    src: KANBAN_RULES + ":103-127",
    methodology: "kanban",
    config: {},
    steps: [
      ...KB_REPLENISH_BOARD,
      { ...kbReplenish(["O1"]), expect: [] },
      { ...kbReplenish(["F"]), expect: ["error:fixed-date-needs-deadline"] },
      { ...kbReplenish(["E2"]), expect: ["error:one-expedite"] },
      { ...kbReplenish(["D"]), expect: ["error:pull-not-push"] },
      { ...kbReplenish(["O1"], "dev"), expect: ["error:pull-not-push"] },
      { ...kbReplenish(["O1", "Q1", "Q2"]), expect: [] },
      { ...kbReplenish(["O1", "Q1", "Q2", "Q3"]), expect: ["error:wip-respected"] },
      { ...kbReplenish(["Q1", "Q2", "Q3", "E2"]), expect: ["error:one-expedite"] },
    ],
  },
  {
    id: "kanban.rules.replenishment-wider-expedite-limit",
    src: KANBAN_RULES + ":136-140",
    methodology: "kanban",
    config: { maxExpedite: 2 }, // the test spreads validateKanbanConfig(s.config) with maxExpedite 2
    steps: [...KB_REPLENISH_BOARD, { ...kbReplenish(["E2"]), expect: [] }],
  },
  {
    id: "kanban.rules.service-delivery-review",
    src: KANBAN_RULES + ":143-152",
    methodology: "kanban",
    config: {},
    steps: [
      ...KB_OPTIONS,
      { op: "add", item: { id: "D", title: "d", acceptance: ["ok"] }, by: "human" },
      { op: "move", id: "D", to: { stage: "dev", status: "in_progress" }, by: "human" },
      { op: "rules", action: { type: "ceremony.service-delivery-review", by: "human", payload: { policies: { dev: [] } } }, expect: ["error:policy-explicit"] },
      { op: "rules", action: { type: "ceremony.service-delivery-review", by: "human", payload: { wip: { dev: 0 } } }, expect: ["warning:wip-respected"] },
      { op: "rules", action: { type: "ceremony.service-delivery-review", by: "human", payload: { wip: { dev: 1, ready: null }, policies: { done: [] } } }, expect: [] },
    ],
  },
  {
    id: "kanban.rules.blocker-has-owner",
    src: KANBAN_RULES + ":154-169",
    methodology: "kanban",
    config: {},
    steps: [
      ...KB_OPTIONS,
      { op: "raiseBlocker", item: "O1", reason: "stuck", owner: "", by: "human" },
      { op: "rules", action: { type: "ceremony.risk-review", by: "human" }, expect: ["warning:blocker-has-owner"] },
      {
        op: "rules",
        action: { type: "ceremony.operations-review", by: "human", payload: { assign: [{ item: "O1", blocker: "O1-b1", owner: " " }] } },
        expect: ["error:blocker-has-owner", "warning:blocker-has-owner"],
      },
      { op: "rules", action: { type: "item.add", by: "human" }, expect: [] },
    ],
  },
];

export const SCENARIOS = [...SCRUM_SCENARIOS, ...KANBAN_SCENARIOS];
