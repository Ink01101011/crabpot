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
      { op: "validateConfig", config: { ...SC_IDX_CFG, productGoal: "" }, expectCode: "config-invalid", expectMessage: "productGoal" },
      { op: "validateConfig", config: { ...SC_IDX_CFG, allowMidSprintAdd: "yes" }, expectCode: "config-invalid", expectMessage: "allowMidSprintAdd" },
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
    // the test also asserts init's warnings are [] and scrum().vocabulary.backlog; the driver does not expose those
    steps: [
      { op: "get", path: "stages", pick: "id", expect: ["backlog", "sprint", "in_progress", "review", "done"] },
      { op: "get", path: "stages.3.exitPolicy", expect: SC_IDX_CFG.definitionOfDone },
      { op: "get", path: "roles", keys: true, expect: ["product-owner", "scrum-master", "developer"] },
    ],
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

// ---- kanban: fairness.test.ts (src/methodologies/kanban/fairness.test.ts at 96f2ac0). The test's Board class is the
// driver's `replenish` / `round` operations (exwf_methodologies.ts); its clock is T(n) = n minutes after 2026-10-22.
const KANBAN_FAIR = "src/methodologies/kanban/fairness.test.ts";
const TK = (min: number) => new Date(Date.parse("2026-10-22T00:00:00.000Z") + min * 60_000).toISOString(); // :11-12
const kbRep = (id: string, cos: string, extra: object = {}) => ({ op: "replenish", id, cos, ...extra });
const kbRound = (...expect: string[][]) => (expect.length === 0 ? { op: "round" } : { op: "round", expect: expect[0] });
// `for i in 1..n { replenish N<i>; round }` with the ids each round must dispatch (the test's flat calls list)
const kbLoop = (n: number, extra: object, ...expects: string[][]) =>
  Array.from({ length: n }, (_, k) => [kbRep("N" + (k + 1), "standard", extra), expects[k] ? kbRound(expects[k]) : kbRound()]).flat();
const kbFair = (id: string, lines: string, extra: object, steps: unknown[]) => ({
  id: "kanban.fairness." + id,
  src: KANBAN_FAIR + ":" + lines,
  methodology: "kanban",
  config: {},
  devLimit: 1,
  ...extra,
  steps,
});

export const KANBAN_FAIRNESS_SCENARIOS = [
  kbFair("expedite-before-everything", "90-100", {}, [
    kbRep("S1", "standard", { priority: 1000 }),
    kbRep("F1", "fixed-date", { priority: 1000, deadline: TK(1) }),
    kbRep("E1", "expedite", { priority: -50 }),
    ...kbLoop(3, { priority: 1000 }, ["E1"], ["F1"], ["S1"]),
  ]),
  kbFair("fixed-date-earliest-deadline-first", "102-112", {}, [
    kbRep("F-late", "fixed-date", { deadline: TK(900) }),
    kbRep("F-early", "fixed-date", { deadline: TK(500) }),
    kbRep("F-mid", "fixed-date", { deadline: TK(700), priority: -100 }),
    ...kbLoop(4, { priority: 1_000_000 }, ["F-early"], ["F-mid"], ["F-late"], ["N1"]),
  ]),
  kbFair("standard-by-priority-then-age", "114-123", {}, [
    kbRep("A", "standard", { priority: 1 }),
    kbRep("B", "standard", { priority: 5 }),
    kbRep("C", "standard", { priority: 5 }),
    ...kbLoop(3, {}, ["B"], ["C"], ["A"]),
  ]),
  kbFair("aging-promotes-an-older-card", "124-131", {}, [
    kbRep("OLD", "standard", { priority: 1 }),
    ...Array.from({ length: 6 }, (_, k) => [
      kbRep("X" + (k + 1), "standard", { priority: 9 }),
      kbRound(k < 5 ? ["X" + (k + 1)] : ["OLD"]),
    ]).flat(),
  ]),
  kbFair("aging-off-priority-and-age-only", "132-141", { fairness: { aging: false } }, [
    kbRep("A", "standard", { priority: 1 }),
    kbRep("B", "standard", { priority: 5 }),
    kbRep("C", "standard", { priority: 5 }),
    kbRep("N0", "standard", { priority: 9 }),
    kbRound(["N0"]),
    kbRep("N1", "standard", { priority: 7 }),
    kbRound(["N1"]),
    kbRep("N2", "standard", { priority: 6 }),
    kbRound(["N2"]),
  ]),
  kbFair("intangible-after-max-deferral-rounds", "144-154", {}, [
    kbRep("I", "intangible"),
    ...kbLoop(8, {}, ["N1"], ["N2"], ["N3"], ["N4"], ["N5"], ["I"]),
    // the test asserts the first five calls are N1..N5 and calls[5][0] is I (the dev limit is 1, so the call is [I])
  ]),
  kbFair("intangible-last-without-aging", "156-163", { fairness: { aging: false } }, [
    kbRep("I", "intangible"),
    ...Array.from({ length: 8 }, (_, k) => [
      kbRep("N" + (k + 1), "standard"),
      { op: "round", expectExcludes: "I" },
    ]).flat(),
    kbRound(["I"]),
  ]),
  kbFair("question-before-expedite", "166-189", {}, [
    kbRep("P", "standard"),
    kbRound(),
    kbRep("P2", "standard"),
    kbRep("E1", "expedite"),
    kbRep("F1", "fixed-date", { deadline: TK(1) }),
    // the clock is at T(9) here (two ticks per replenish, one per round), so b.tick() is T(10)
    { op: "nextDev", options: { now: TK(10) }, expect: ["E1"] },
    {
      op: "complete",
      now: TK(10),
      handoff: {
        item: "E1", role: "worker", produced: [{ kind: "test-output", ref: "ci/E1" }], notes: "ok", do_not: [],
        open_questions: ["which DB?"], verdict: "escalate",
      },
      accounting: { item: "E1", role: "worker", model: "small", tokensIn: 1, tokensOut: 1, durationMs: 1, startedAt: TK(10), endedAt: TK(10) },
    },
    { op: "get", path: "items.E1-q1.type", expect: "question" },
    kbRound(["E1-q1"]),
    kbRound(["E1"]),
  ]),
];

// ---- kanban: ceremonies.test.ts (src/methodologies/kanban/ceremonies.test.ts at 96f2ac0)
const KANBAN_CER = "src/methodologies/kanban/ceremonies.test.ts";
const SRM = "service-request-manager"; // :14 (the test passes this role name literally in `withOptions`)
const SDM = "service-delivery-manager";
// :28-50 withOptions(): A (acceptance), B (none), F (fixed-date, deadline T(500)), E (expedite), all added at T(1)
const KB_CER_BOARD = [
  { op: "add", item: { id: "A", title: "a", acceptance: ["ok"] }, by: SRM, now: TK(1) },
  { op: "add", item: { id: "B", title: "b" }, by: SRM, now: TK(1) },
  { op: "add", item: { id: "F", title: "f", acceptance: ["ok"], classOfService: "fixed-date", deadline: TK(500) }, by: SRM, now: TK(1) },
  { op: "add", item: { id: "E", title: "e", acceptance: ["ok"], classOfService: "expedite" }, by: SRM, now: TK(1) },
];
const kbCer = (name: string, by: string, minute: number, input: object = {}) => ({
  op: "ceremony", name, input: { by, now: TK(minute), ...input },
});
const kbCerBad = (name: string, by: string, minute: number, input: object, code: string, more: object = {}) => ({
  ...kbCer(name, by, minute, input), expectCode: code, ...more,
});
const KB_LEVEL = { percentile: 85, targetMs: 604_800_000 }; // :190
const KB_AGREE = { kind: "agreement", text: "name the DB in acceptance criteria" }; // :266
const kbCerScenario = (id: string, lines: string, steps: unknown[]) => ({
  id: "kanban.ceremonies." + id, src: KANBAN_CER + ":" + lines, methodology: "kanban", config: {}, steps,
});
// :269-301 withRaisedLessons(): A finishes through the pull and its handoff raises two lessons (L1, L2)
const KB_LESSONS_BOARD = [
  { op: "add", item: { id: "A", title: "a", acceptance: ["ok"] }, by: "human", now: TK(1) },
  { op: "move", id: "A", to: { stage: "ready", status: "todo" }, by: "human", now: TK(2) },
  { op: "next", options: { now: TK(3) } },
  {
    op: "complete",
    now: TK(4),
    handoff: {
      item: "A", role: "worker", produced: [{ kind: "test-output", ref: "ci/A" }], notes: "ok", do_not: [], open_questions: [],
      lessons: [{ text: "name the DB in acceptance", scope: "spec" }, { text: "flaky ci", scope: "review" }],
    },
    accounting: { item: "A", role: "worker", model: "small", tokensIn: 50, tokensOut: 50, durationMs: 1000, startedAt: TK(4), endedAt: TK(4) },
  },
];
const kbSdr = (minute: number, input: object) => kbCer("service-delivery-review", SDM, minute, input);
const kbSdrBad = (minute: number, input: object, code: string, more: object = {}) => kbCerBad("service-delivery-review", SDM, minute, input, code, more);

export const KANBAN_CEREMONY_SCENARIOS = [
  kbCerScenario("replenishment-pulls-into-the-commitment-column", "52-96", [
    ...KB_CER_BOARD,
    kbCerBad("replenishment", "worker", 2, { items: ["A"] }, "missing-capability"),
    kbCerBad("replenishment", SRM, 2, { items: [] }, "invalid-input"),
    kbCerBad("replenishment", SRM, 2, { items: ["A", "A"] }, "invalid-input"),
    kbCerBad("replenishment", SRM, 2, { items: ["B"] }, "policy-unmet"),
    { ...kbCer("replenishment", SRM, 2, { items: ["A", "F"] }), expect: [] },
    { op: "get", path: "items.A.stage", expect: "ready" },
    { op: "get", path: "items.F.stage", expect: "ready" },
    { op: "get", path: "items.A.status", expect: "todo" },
    { op: "get", path: "events.-1.type", expect: "cadence.replenishment" },
    {
      op: "get",
      path: "events.-1.payload",
      expect: {
        column: "ready",
        items: [
          { id: "A", classOfService: "standard", deadline: null },
          { id: "F", classOfService: "fixed-date", deadline: TK(500) },
        ],
      },
    },
    kbCerBad("replenishment", SRM, 3, { items: ["A"] }, "rule-violation", { expectRule: "pull-not-push" }),
    { op: "nextIds", options: { now: TK(3) }, sorted: true, expect: ["A", "F"] },
    { op: "get", path: "items.F.stage", expect: "dev" },
  ]),
  kbCerScenario("delivery-planning-records-the-selection", "98-119", [
    ...KB_CER_BOARD,
    { op: "move", id: "A", to: { stage: "review", status: "todo" }, by: "human", now: TK(2) },
    kbCerBad("delivery-planning", "worker", 3, { items: ["A"] }, "missing-capability"),
    kbCerBad("delivery-planning", SDM, 3, { items: ["B"] }, "invalid-input"),
    kbCer("delivery-planning", SDM, 3, { items: ["A"], window: "week-43" }),
    { op: "get", path: "events.-1.payload", expect: { items: ["A"], window: "week-43", delivered: [] } },
    { op: "get", path: "items.A.stage", expect: "review" },
  ]),
  kbCerScenario("service-delivery-review-changes-wip-policies-sle", "121-248", [
    ...KB_CER_BOARD,
    kbCerBad("service-delivery-review", "worker", 2, {}, "missing-capability"),
    kbSdrBad(2, { wip: { dev: 0 } }, "invalid-input"),
    kbSdrBad(2, { wip: { nowhere: 1 } }, "unknown-stage"),
    kbSdrBad(2, { sle: { gold: { percentile: 85, targetMs: 1 } } }, "invalid-input"),
    kbSdrBad(2, { policies: { dev: [] } }, "rule-violation", { expectRule: "policy-explicit" }),
    kbSdrBad(2, { policies: { dev: [{ kind: "nope" }] } }, "config-invalid"),
    kbSdr(2, {}),
    {
      op: "get",
      path: "events.-1.payload",
      expect: { wip: [], policies: [], sle: [], lessons: [], adopted: [], dismissed: [], agreements: [], retired: [] },
    },
    {
      ...kbSdr(2, {
        wip: { dev: 2, ready: null, review: 2 },
        policies: { review: [{ kind: "evidence", evidenceKind: "review-notes" }] },
        sle: { standard: KB_LEVEL },
      }),
      expect: [],
    },
    { op: "get", path: "stages.2.wipLimit", expect: 2 }, // stages: options, ready, dev, review, done; `undefined` reads as null
    { op: "get", path: "stages.1.wipLimit", expect: null },
    { op: "get", path: "stages.3.exitPolicy", expect: [{ kind: "evidence", evidenceKind: "review-notes" }] },
    { op: "get", path: "config.columns.2.wipLimit", expect: 2 },
    { op: "get", path: "config.columns.1.wipLimit", expect: null },
    { op: "get", path: "config.columns.3.policies", expect: [{ kind: "evidence", evidenceKind: "review-notes" }] },
    { op: "get", path: "config.classesOfService.standard", expect: { sle: KB_LEVEL } },
    {
      op: "get",
      path: "events.-1.payload",
      expect: {
        wip: [{ column: "dev", before: 3, after: 2 }, { column: "ready", before: 4, after: null }],
        policies: [{ column: "review", before: [{ kind: "no-open-blockers" }], after: [{ kind: "evidence", evidenceKind: "review-notes" }] }],
        sle: [{ classOfService: "standard", before: null, after: KB_LEVEL }],
        lessons: [], adopted: [], dismissed: [], agreements: [], retired: [],
      },
    },
    { op: "move", id: "A", to: { stage: "dev", status: "in_progress" }, by: "human", now: TK(3) },
    { op: "move", id: "F", to: { stage: "dev", status: "in_progress" }, by: "human", now: TK(3) },
    { ...kbSdr(4, { wip: { dev: 1 } }), expect: ["warning:wip-respected"] },
    { op: "get", path: "stages.2.wipLimit", expect: 1 },
    { op: "candidates", expect: [] },
  ]),
  kbCerScenario("service-delivery-review-gates-the-column-after-commitment", "250-263", [
    ...KB_CER_BOARD,
    kbSdr(2, { policies: { ready: [{ kind: "estimate-present" }] } }),
    { op: "get", path: "stages.1.exitPolicy", expect: [{ kind: "estimate-present" }] },
    { op: "get", path: "stages.2.entryPolicy", expect: [{ kind: "estimate-present" }] },
    // a column that is not the commitment column does not gate its successor
    kbSdr(3, { policies: { dev: [{ kind: "no-open-blockers" }] } }),
    { op: "get", path: "stages.3.entryPolicy", expect: [] },
    kbSdr(4, { policies: { ready: [{ kind: "no-open-blockers" }] } }),
    { op: "get", path: "stages.2.entryPolicy", expect: [{ kind: "no-open-blockers" }] },
  ]),
  kbCerScenario("service-delivery-review-adopts-and-dismisses-lessons", "303-341", [
    ...KB_LESSONS_BOARD,
    { op: "get", path: "lessons.0.status", expect: "raised" },
    { op: "get", path: "lessons.1.status", expect: "raised" },
    kbSdr(5, { adopt: [{ id: "L1", suggestedChange: KB_AGREE }], dismiss: ["L2"] }),
    { op: "get", path: "agreements", expect: ["name the DB in acceptance criteria"] },
    { op: "get", path: "lessons.0.status", expect: "adopted" },
    { op: "get", path: "lessons.1.status", expect: "dismissed" },
    {
      op: "get",
      path: "events.-1.payload",
      expect: {
        wip: [], policies: [], sle: [], lessons: [], adopted: ["L1"], dismissed: ["L2"],
        agreements: ["name the DB in acceptance criteria"], retired: [],
      },
    },
    { op: "add", item: { id: "B", title: "b", acceptance: ["ok"], role: "worker" }, by: "human", now: TK(6) },
    { op: "invariants", id: "B", expectIncludes: "name the DB in acceptance criteria" },
  ]),
  kbCerScenario("service-delivery-review-creates-lessons-without-cards", "343-362", [
    ...KB_LESSONS_BOARD,
    kbSdr(5, { lessons: [{ text: "split big cards", scope: "policy", suggestedChange: { kind: "backlog", item: { id: "X", title: "x" } } }] }),
    { op: "get", path: "lessons.2.status", expect: "adopted" },
    { op: "get", path: "lessons.2.from", expect: SDM },
    { op: "get", path: "items.X", expect: null }, // the test asserts `items["X"]` is undefined
    { op: "get", path: "events.-1.payload.lessons", expect: ["L3"] },
    { op: "get", path: "events.-1.payload.adopted", expect: [] },
  ]),
  kbCerScenario("service-delivery-review-rejects-bad-lesson-refs", "364-382", [
    ...KB_LESSONS_BOARD,
    // the test also matches the error's `fix` text (:370 `assert.match(unknown!.fix, /raised lessons: L1, L2/)`)
    { ...kbCer("service-delivery-review", SDM, 5, { adopt: [{ id: "L9" }] }), expectCode: "invalid-input", expectFix: "raised lessons: L1, L2" },
    { ...kbCer("service-delivery-review", SDM, 5, { adopt: [{ id: "L1" }], dismiss: ["L1"] }), expectCode: "invalid-input" },
    kbSdr(5, { adopt: [{ id: "L1" }] }),
    { ...kbCer("service-delivery-review", SDM, 5, { dismiss: ["L1"] }), expectCode: "invalid-input" },
  ]),
  kbCerScenario("service-delivery-review-retires-an-agreement", "384-405", [
    ...KB_LESSONS_BOARD,
    kbSdr(5, { adopt: [{ id: "L1", suggestedChange: KB_AGREE }] }),
    kbSdr(6, { retire: ["name the DB in acceptance criteria"] }),
    { op: "get", path: "agreements", expect: [] },
    { op: "get", path: "events.-1.payload.retired", expect: ["name the DB in acceptance criteria"] },
    { ...kbSdr(6, { retire: ["nope"] }), expectCode: "invalid-input" },
  ]),
];

// ---------------------------------------------------------------------------------------------------- waterfall
// src/methodologies/waterfall/rules.test.ts and ceremonies.test.ts at 96f2ac0. The tests' `base()` / `withRequirements()`
// (init, then R1 and R2 in "requirements") are the first two steps of each scenario. A regex the test matches is passed
// as `expectMatch` (a RegExp source, tried on the answer's `at`-th entry, or on the error message).
const WF_RULES = "src/methodologies/waterfall/rules.test.ts";
const WF_CER = "src/methodologies/waterfall/ceremonies.test.ts";
const WF_PM = "project-manager"; // ceremonies.test.ts:18
const WF_T1 = TK(60); // ceremonies.test.ts:14 (T1 is one hour after T0)
const WF_T2 = TK(120);
const wfAct = (type: string, by: string, payload: object) => ({ type: "ceremony." + type, by, payload: { by, ...payload } }); // rules.test.ts:24-28
const wfBase = [
  { op: "add", item: { id: "R1", title: "r1", phase: "requirements" }, by: "business-analyst", now: TK(0) },
  { op: "add", item: { id: "R2", title: "r2", phase: "requirements" }, by: "business-analyst", now: TK(0) },
];
const wfRule = (id: string, action: object, more: object = {}) => ({ op: "rule", id, action, ...more });
const wfStatus = (phase: string, status: string) => ({ op: "phaseStatus", phase, status });
const wfAdd = (item: object) => ({ type: "item.add", by: "human", payload: { item } });
const wfEdit = (id: string, patch: object) => ({ type: "item.edit", by: "human", payload: { id, patch } });
const wfScenario = (id: string, src: string, steps: unknown[], config: object = {}) => ({
  id: "waterfall." + id, src, methodology: "waterfall", config, steps,
});
// ceremonies.test.ts:30-34 finish(): in_progress, evidence of each kind, done
const wfFinish = (id: string, by: string, kinds: string[]) => [
  { op: "move", id, to: { status: "in_progress" }, by, now: WF_T1 },
  ...kinds.map((k) => ({ op: "evidence", id, evidence: { kind: k, ref: id + "/" + k, by }, now: WF_T1 })),
  { op: "move", id, to: { stage: "done", status: "done" }, by, now: WF_T1 },
];
const wfCeremony = (name: string, by: string, now: string, input: object = {}) => ({
  op: "ceremony", name, input: { by, now, ...input },
});
const wfCeremonyBad = (name: string, by: string, now: string, input: object, code: string, match?: string) => ({
  ...wfCeremony(name, by, now, input), expectCode: code, ...(match === undefined ? {} : { expectMatch: match }),
});
const wfCcb = (action: object = {}) => ({ type: "ceremony.changeControlBoard", ...action });
const WF_CCB = (decision: string) => wfAct("changeControlBoard", WF_PM, { change: "CR-1", decision });
const WF_CR1 = { id: "CR-1", title: "c", type: "change-request", affects: ["R1"] }; // rules.test.ts:162

export const WATERFALL_SCENARIOS = [
  wfScenario("rules.eight-in-spec-order", WF_RULES + ":43-57", [
    {
      op: "ruleIds",
      expect: [
        "phase-sequential", "gate-before-next-phase", "baseline-immutable", "change-needs-impact-analysis",
        "requirement-traced", "deliverables-present", "approver-not-author", "trace-ids-valid",
      ],
    },
  ]),
  wfScenario("rules.phase-sequential", WF_RULES + ":59-98", [
    ...wfBase,
    wfRule("phase-sequential", wfAct("kickoff", WF_PM, { phase: "requirements" }), { expect: [] }),
    wfStatus("requirements", "open"),
    wfRule("phase-sequential", wfAct("kickoff", WF_PM, { phase: "requirements" }), { expectMatch: "already open" }),
    wfRule("phase-sequential", wfAct("kickoff", WF_PM, { phase: "design" }), { expectMatch: '"requirements" is still open' }),
    wfStatus("requirements", "baselined"),
    wfRule("phase-sequential", wfAct("kickoff", WF_PM, { phase: "requirements" }), { expectMatch: "is baselined" }),
    wfRule("phase-sequential", wfAct("kickoff", WF_PM, { phase: "design" }), { expect: [] }),
    wfRule("phase-sequential", wfAct("kickoff", WF_PM, { phase: "nope" }), { expect: [] }), // the ceremony rejects unknown phases itself
    wfRule("phase-sequential", wfAdd({ id: "X", title: "x" }), { expectMatch: "belongs to no phase" }),
    wfRule("phase-sequential", wfAdd({ id: "X", title: "x", phase: "nope" }), { expectMatch: 'unknown phase "nope"' }),
    wfRule("phase-sequential", wfAdd({ id: "X", title: "x", phase: "design" }), { expect: [] }),
    wfRule("phase-sequential", wfAdd({ id: "X", title: "x", parent: "R1" }), { expect: [] }),
    wfRule("phase-sequential", wfAdd({ id: "CR-1", title: "c", type: "change-request" }), { expect: [] }),
    wfRule("phase-sequential", wfAdd({ id: "Q", title: "q", type: "question" }), { expect: [] }),
    wfRule("phase-sequential", wfEdit("R1", { phase: "design" }), { expectMatch: 'cannot move from phase "requirements" to "design"' }),
    wfRule("phase-sequential", wfEdit("R1", { phase: "requirements" }), { expect: [] }),
    wfRule("phase-sequential", wfEdit("R1", { title: "t" }), { expect: [] }),
  ]),
  wfScenario("rules.gate-before-next-phase", WF_RULES + ":100-116", [
    ...wfBase,
    wfRule("gate-before-next-phase", wfAct("kickoff", WF_PM, { phase: "implementation" }), { field: "rule", expect: ["gate-before-next-phase"] }),
    wfRule("gate-before-next-phase", wfAct("kickoff", WF_PM, { phase: "implementation" }), { expectMatch: "requirements, design" }),
    wfRule("gate-before-next-phase", wfAct("kickoff", WF_PM, { phase: "implementation" }), { field: "fix", expectMatch: 'starting with "requirements"' }),
    wfStatus("requirements", "baselined"),
    wfStatus("design", "baselined"),
    wfRule("gate-before-next-phase", wfAct("kickoff", WF_PM, { phase: "implementation" }), { expect: [] }),
    wfRule("gate-before-next-phase", wfAct("kickoff", WF_PM, { phase: "requirements" }), { expect: [] }),
  ]),
  wfScenario("rules.baseline-immutable", WF_RULES + ":118-155", [
    ...wfBase,
    wfRule("baseline-immutable", wfEdit("R1", { title: "x" }), { expect: [] }),
    wfStatus("requirements", "baselined"),
    { op: "set", path: "baselines", value: [{ phase: "requirements", version: 2, at: TK(0), approvedBy: ["human"], itemSnapshot: {} }] },
    wfRule("baseline-immutable", wfEdit("R1", { title: "x" }), { field: "item", expect: ["R1"] }),
    wfRule("baseline-immutable", wfEdit("R1", { title: "x" }), { expectMatch: 'frozen.*"requirements".*v1' }),
    wfRule("baseline-immutable", wfEdit("R1", { title: "x" }), { field: "fix", expectMatch: "change-request" }),
    wfRule("baseline-immutable", wfAdd({ id: "R9", title: "late", phase: "requirements" }), { expectMatch: 'cannot add "R9" to baselined phase "requirements"' }),
    wfRule("baseline-immutable", wfAdd({ id: "Q", title: "q", type: "question", parent: "R1" }), { expect: [] }),
    wfRule("baseline-immutable", wfAdd({ id: "D1", title: "d", phase: "design" }), { expect: [] }),
  ]),
  wfScenario("rules.change-needs-impact-analysis-at-the-board", WF_RULES + ":157-183", [
    ...wfBase,
    wfStatus("requirements", "baselined"),
    { op: "add", item: WF_CR1, by: "developer", now: TK(0) },
    wfRule("change-needs-impact-analysis", WF_CCB("approve"), { expectMatch: "no impact analysis" }),
    wfRule("change-needs-impact-analysis", WF_CCB("approve"), { field: "fix", expectMatch: "impactAnalysis" }),
    { op: "set", path: "items.CR-1.impactAnalysis", value: { summary: "", reopen: ["requirements"], weight: 1 } },
    wfRule("change-needs-impact-analysis", WF_CCB("approve"), { expectMatch: "summary" }),
    { op: "set", path: "items.CR-1.impactAnalysis", value: { summary: "s", reopen: ["nope"], weight: 1 } },
    wfRule("change-needs-impact-analysis", WF_CCB("approve"), { expectMatch: 'unknown phase "nope"' }),
    { op: "set", path: "items.CR-1.impactAnalysis", value: { summary: "s", reopen: ["design"], weight: 1 } },
    wfRule("change-needs-impact-analysis", WF_CCB("approve"), { expectMatch: '"design" was never baselined' }),
    wfRule("change-needs-impact-analysis", WF_CCB("reject"), { expect: [] }),
    { op: "set", path: "items.CR-1.impactAnalysis", value: { summary: "s", reopen: ["requirements"], weight: 1 } },
    wfRule("change-needs-impact-analysis", WF_CCB("approve"), { expect: [] }),
  ]),
  wfScenario("rules.change-needs-impact-analysis-lax-config", WF_RULES + ":184-196", [
    { op: "add", item: { id: "CR-1", title: "c", type: "change-request" }, by: "developer", now: TK(0) },
    wfRule("change-needs-impact-analysis", WF_CCB("approve"), { expect: [] }),
  ], { changeControl: { requiresImpactAnalysis: false } }),
  wfScenario("rules.requirement-traced-at-to-phase-gates", WF_RULES + ":199-222", [
    ...wfBase,
    { op: "add", item: { id: "D1", title: "d1", phase: "design", traces: ["R1"] }, by: "architect", now: TK(0) },
    wfRule("requirement-traced", wfAct("gateReview", WF_PM, { phase: "requirements" }), { expect: [] }),
    wfRule("requirement-traced", wfAct("gateReview", WF_PM, { phase: "design" }), { field: "item", expect: ["R2"] }),
    wfRule("requirement-traced", wfAct("gateReview", WF_PM, { phase: "design" }), { expectMatch: '"R2".*no trace into "design"' }),
    wfRule("requirement-traced", wfAct("gateReview", WF_PM, { phase: "design" }), { field: "fix", expectMatch: 'traces: \\["R2"\\]' }),
    { op: "add", item: { id: "D2", title: "d2", phase: "design", traces: ["R2"] }, by: "architect", now: TK(0) },
    wfRule("requirement-traced", wfAct("gateReview", WF_PM, { phase: "design" }), { expect: [] }),
    wfRule("requirement-traced", wfAct("gateReview", WF_PM, { phase: "verification" }), { field: "item", expect: ["R1", "R2"] }),
  ]),
  wfScenario("rules.deliverables-present", WF_RULES + ":224-255", [
    ...wfBase,
    wfStatus("requirements", "open"),
    wfRule("deliverables-present", wfAct("gateReview", WF_PM, { phase: "requirements" }), { field: "rule", expect: ["deliverables-present", "deliverables-present"] }),
    wfRule("deliverables-present", wfAct("gateReview", WF_PM, { phase: "requirements" }), { expectMatch: "2 item\\(s\\).*not done: R1, R2" }),
    wfRule("deliverables-present", wfAct("gateReview", WF_PM, { phase: "requirements" }), { at: 1, expectMatch: 'no deliverable "srs"' }),
    wfRule("deliverables-present", wfAct("gateReview", WF_PM, { phase: "requirements" }), { field: "fix", at: 1, expectMatch: '"kind": "srs"' }),
    { op: "move", id: "R1", to: { stage: "done", status: "done" }, by: "human", now: TK(0) },
    { op: "move", id: "R2", to: { status: "dropped" }, by: "human", now: TK(0) },
    { op: "evidence", id: "R1", evidence: { kind: "srs", ref: "docs/srs.md", by: "business-analyst" }, now: TK(0) },
    wfRule("deliverables-present", wfAct("gateReview", WF_PM, { phase: "requirements" }), { expect: [] }),
    wfStatus("requirements", "baselined"),
    wfStatus("verification", "open"),
    wfRule("deliverables-present", wfAct("gateReview", WF_PM, { phase: "verification", deliverables: [{ kind: "test-report", ref: "r" }] }), { expect: [] }),
    wfRule("deliverables-present", wfAct("gateReview", WF_PM, { phase: "verification" }), { expect: ['phase "verification" has no deliverable "test-report"'] }),
  ]),
  wfScenario("rules.approver-not-author", WF_RULES + ":257-283", [
    ...wfBase,
    wfStatus("requirements", "open"),
    { op: "move", id: "R1", to: { status: "in_progress" }, by: "business-analyst", now: TK(0) },
    { op: "move", id: "R1", to: { stage: "done", status: "done" }, by: "business-analyst", now: TK(0) },
    wfRule("approver-not-author", wfAct("gateReview", WF_PM, { phase: "requirements" }), { expect: [] }),
    wfRule("approver-not-author", wfAct("gateReview", "human", { phase: "requirements" }), { expect: [] }),
    wfRule("approver-not-author", wfAct("gateReview", "business-analyst", { phase: "requirements" }), { expectMatch: '"business-analyst" authored R1' }),
    wfRule("approver-not-author", wfAct("gateReview", "business-analyst", { phase: "requirements" }), { field: "fix", expectMatch: "human, project-manager" }),
    { op: "add", item: { id: "CR-1", title: "c", type: "change-request" }, by: WF_PM, now: TK(0) },
    wfRule("approver-not-author", WF_CCB("approve"), { expectMatch: 'raised change "CR-1"' }),
    wfRule("approver-not-author", wfAct("changeControlBoard", "human", { change: "CR-1", decision: "approve" }), { expect: [] }),
  ]),
  wfScenario("rules.trace-ids-valid-unknown-trace", WF_RULES + ":285-321", [
    ...wfBase,
    wfRule("trace-ids-valid", wfAdd({ id: "D1", title: "d", phase: "design", traces: ["NOPE", "R1"] }), { field: "rule", expect: ["trace-ids-valid"] }),
    wfRule("trace-ids-valid", wfAdd({ id: "D1", title: "d", phase: "design", traces: ["NOPE", "R1"] }), { expect: ['item "D1" traces unknown item "NOPE"'] }),
    wfRule("trace-ids-valid", wfAdd({ id: "D1", title: "d", phase: "design", traces: ["NOPE", "R1"] }), { field: "item", expect: ["D1"] }),
    wfRule("trace-ids-valid", wfAdd({ id: "D1", title: "d", phase: "design", traces: ["NOPE", "R1"] }), { field: "fix", expect: ["traceable items: R1, R2"] }),
    wfRule("trace-ids-valid", wfAdd({ id: "D1", title: "d", phase: "design", traces: ["R1"] }), { expect: [] }),
    { op: "add", item: { id: "D0", title: "d0", phase: "design" }, by: "architect", now: TK(0) },
    wfRule("trace-ids-valid", wfAdd({ id: "D1", title: "d", phase: "design", traces: ["D0"] }), { expect: [] }),
    wfRule("trace-ids-valid", wfEdit("D0", { title: "x" }), { expect: [] }),
    wfRule("trace-ids-valid", wfEdit("D0", { traces: ["ZZ"] }), { expectMatch: 'traces unknown item "ZZ"' }),
    wfRule("trace-ids-valid", wfEdit("D0", { traces: ["ZZ"] }), { field: "fix", expectMatch: "traceable items: R1, R2, D0" }),
    { op: "set", path: "items.R2.status", value: "dropped" },
    wfRule("trace-ids-valid", wfEdit("D0", { traces: ["R2"] }), { expectMatch: 'unknown item "R2"' }),
  ]),
  wfScenario("rules.trace-ids-valid-no-items-yet", WF_RULES + ":312-320", [
    wfRule("trace-ids-valid", wfAdd({ id: "D1", title: "d", phase: "design", traces: ["X"] }), { field: "fix", expect: ["traceable items: (none yet)"] }),
  ]),
  wfScenario("rules.trace-ids-valid-reopen-phases", WF_RULES + ":323-341", [
    ...wfBase,
    wfRule("trace-ids-valid", wfAdd({ id: "CR-1", title: "c", type: "change-request", impactAnalysis: { summary: "s", reopen: ["nophase", "design"], weight: 1 } }), { field: "rule", expect: ["trace-ids-valid"] }),
    wfRule("trace-ids-valid", wfAdd({ id: "CR-1", title: "c", type: "change-request", impactAnalysis: { summary: "s", reopen: ["nophase", "design"], weight: 1 } }), { expectMatch: 'unknown phase "nophase"' }),
    wfRule("trace-ids-valid", wfAdd({ id: "CR-1", title: "c", type: "change-request", impactAnalysis: { summary: "s", reopen: ["nophase", "design"], weight: 1 } }), { field: "fix", expectMatch: "^phases are: requirements, design" }),
  ]),
  wfScenario("rules.change-needs-impact-analysis-at-add-and-edit", WF_RULES + ":343-387", [
    ...wfBase,
    wfRule("change-needs-impact-analysis", wfAdd({ id: "CR-1", title: "c", type: "change-request" }), { field: "rule", expect: ["change-needs-impact-analysis"] }),
    wfRule("change-needs-impact-analysis", wfAdd({ id: "CR-1", title: "c", type: "change-request" }), { expectMatch: "no impact analysis" }),
    wfRule("change-needs-impact-analysis", wfAdd({ id: "CR-1", title: "c", type: "change-request" }), { field: "fix", expectMatch: "summary, reopen, weight|summary: .*reopen: .*weight" }),
    wfRule("change-needs-impact-analysis", wfAdd({ id: "R3", title: "r" }), { expect: [] }),
    wfRule("change-needs-impact-analysis", wfAdd({ id: "CR-1", title: "c", type: "change-request", impactAnalysis: { summary: "s", reopen: ["requirements"], weight: 1 } }), { expect: [] }),
    wfRule("change-needs-impact-analysis", wfAdd({ id: "CR-1", title: "c", type: "change-request", impactAnalysis: { summary: "", reopen: [], weight: 1 } }), { expectMatch: "summary is empty" }),
    { op: "add", item: { id: "CR-2", title: "c", type: "change-request" }, by: "developer", now: TK(0) },
    wfRule("change-needs-impact-analysis", wfEdit("CR-2", { title: "x" }), { expect: [] }),
    wfRule("change-needs-impact-analysis", wfEdit("CR-2", { impactAnalysis: { summary: " ", reopen: [], weight: 1 } }), { expectMatch: "summary" }),
    wfRule("change-needs-impact-analysis", wfEdit("CR-2", { impactAnalysis: undefined }), { expectMatch: "no impact analysis" }),
    wfRule("change-needs-impact-analysis", wfEdit("CR-2", { impactAnalysis: { summary: "s", reopen: [], weight: 0 } }), { expect: [] }),
  ]),
  wfScenario("rules.approver-not-author-counts-every-author", WF_RULES + ":389-401", [
    ...wfBase,
    wfStatus("requirements", "open"),
    { op: "move", id: "R1", to: { status: "in_progress" }, by: "business-analyst", now: TK(0) },
    { op: "move", id: "R1", to: { status: "todo" }, by: "business-analyst", now: TK(0) },
    { op: "move", id: "R1", to: { status: "in_progress" }, by: WF_PM, now: TK(0) },
    { op: "move", id: "R1", to: { stage: "done", status: "done" }, by: WF_PM, now: TK(0) },
    wfRule("approver-not-author", wfAct("gateReview", "business-analyst", { phase: "requirements" }), { expectMatch: '"business-analyst" authored R1' }),
    wfRule("approver-not-author", wfAct("gateReview", "business-analyst", { phase: "requirements" }), { field: "fix", expectNoMatch: "project-manager" }),
    wfRule("approver-not-author", wfAct("gateReview", "human", { phase: "requirements" }), { expect: [] }),
  ]),
  // ---- ceremonies.test.ts
  wfScenario("ceremonies.kickoff-opens-the-phase-and-its-iteration", WF_CER + ":36-73", [
    ...wfBase.map((s) => ({ ...s, now: TK(0) })),
    wfCeremonyBad("kickoff", "developer", TK(0), { phase: "requirements" }, "missing-capability", "facilitate"),
    wfCeremonyBad("kickoff", WF_PM, TK(0), {}, "invalid-input", "needs phase"),
    wfCeremonyBad("kickoff", WF_PM, TK(0), { phase: "nope" }, "config-invalid", "unknown phase"),
    wfCeremonyBad("kickoff", WF_PM, TK(0), { phase: "design" }, "rule-violation", "gate-before-next-phase"),
    { ...wfCeremony("kickoff", WF_PM, WF_T1, { phase: "requirements" }), expect: [] },
    { op: "get", path: "$phases.0.status", expect: "open" },
    { op: "get", path: "iterations.0.id", expect: "requirements#1" },
    { op: "get", path: "iterations.0.goal", expect: "Requirements" },
    { op: "get", path: "iterations.0.committed", expect: ["R1", "R2"] },
    { op: "get", path: "iterations.0.startedAt", expect: WF_T1 },
    { op: "get", path: "iterations", count: true, expect: 1 },
    { op: "get", path: "events.-1.payload", expect: { phase: "requirements", version: 1, items: ["R1", "R2"], budget: {} } },
    wfCeremonyBad("kickoff", WF_PM, WF_T1, { phase: "requirements" }, "rule-violation", "already open"),
    wfCeremonyBad("kickoff", WF_PM, WF_T1, { phase: "design" }, "rule-violation", "still open"),
  ]),
];

// ceremonies.test.ts:75-149 up to the pending gate decision (shared by the approve and the reject scenario)
const WF_GATE_PENDING = [
  ...wfBase.map((s) => ({ ...s, now: TK(0) })),
  wfCeremony("kickoff", WF_PM, TK(0), { phase: "requirements" }),
  wfCeremonyBad("gateReview", "developer", WF_T1, { phase: "requirements" }, "gate-unmet", 'may not review gate "requirements-gate"'),
  wfCeremonyBad("gateReview", WF_PM, WF_T1, { phase: "design" }, "invalid-transition", '"design" is pending'),
  wfCeremonyBad("gateReview", WF_PM, WF_T1, { phase: "requirements" }, "rule-violation", "not done: R1, R2"),
  ...wfFinish("R1", "business-analyst", ["srs"]),
  ...wfFinish("R2", "business-analyst", []),
  wfCeremonyBad("gateReview", "business-analyst", WF_T1, { phase: "requirements" }, "gate-unmet", "may not review"),
  wfCeremonyBad("gateReview", WF_PM, WF_T1, { phase: "requirements", deliverables: [{ kind: "" }] }, "invalid-input", "deliverables"),
  wfCeremony("gateReview", WF_PM, WF_T1, { phase: "requirements", deliverables: [{ kind: "glossary", ref: "docs/glossary.md" }] }),
  { op: "get", path: "$phases.0.status", expect: "open" },
  { op: "get", path: "$phases.0.produced", expect: [{ kind: "glossary", ref: "docs/glossary.md", by: WF_PM, at: WF_T1 }] },
  { op: "get", path: "pending", pick: "id", expect: ["p1"] },
  { op: "get", path: "pending.0.kind", expect: "gate" },
  { op: "get", path: "pending.0.gate", expect: "requirements-gate" },
  { op: "get", path: "pending.0.item", expect: null }, // the test expects undefined
  { op: "get", path: "events.-3.type", expect: "phase.deliverable" },
  { op: "get", path: "events.-2.type", expect: "pending.raised" },
  { op: "get", path: "events.-1.type", expect: "phase.gate-pending" },
  { op: "get", path: "events.-1.payload", expect: { phase: "requirements", gate: "requirements-gate", by: WF_PM, pending: "p1" } },
  wfCeremonyBad("gateReview", WF_PM, WF_T1, { phase: "requirements" }, "no-op", "already awaiting a decision \\(p1\\)"),
];
const wfAfterPrefix = (more: unknown[]) => [...WF_GATE_PENDING, ...more];

// ceremonies.test.ts:200-225 baselinedThrough(["requirements"]) with humanGates [] (R1 by developer, no traces)
const WF_BASELINED_REQ = [
  { op: "add", item: { id: "R1", title: "R1", phase: "requirements", traces: [] }, by: "developer", now: TK(0) },
  wfCeremony("kickoff", WF_PM, TK(0), { phase: "requirements" }),
  ...wfFinish("R1", "developer", ["srs"]),
  wfCeremony("gateReview", WF_PM, WF_T1, { phase: "requirements" }),
];

export const WATERFALL_CEREMONY_SCENARIOS = [
  wfScenario("ceremonies.gate-review-human-gate-approve", WF_CER + ":75-149", wfAfterPrefix([
    { op: "decide", pending: "p1", decision: "approve", by: "human", note: "ok", now: WF_T2 },
    { op: "get", path: "$phases.0.status", expect: "baselined" },
    { op: "get", path: "baseline.approvedBy", expect: [WF_PM, "human"] },
    { op: "get", path: "baseline.version", expect: 1 },
    { op: "get", path: "baseline.itemSnapshot", keys: true, expect: ["R1", "R2"] }, // the test compares the key set
    { op: "get", path: "iterations.0.outcome", expect: "completed" },
    { op: "get", path: "events.-1.type", expect: "phase.baselined" },
    wfCeremonyBad("gateReview", WF_PM, WF_T2, { phase: "requirements" }, "invalid-transition", '"requirements" is baselined, not open'),
  ])),
  wfScenario("ceremonies.gate-review-human-gate-reject", WF_CER + ":75-137", wfAfterPrefix([
    { op: "decide", pending: "p1", decision: "reject", by: "human", note: "srs is thin", now: WF_T2 },
    { op: "get", path: "$phases.0.status", expect: "open" },
    { op: "get", path: "events.-1.payload", expect: { phase: "requirements", gate: "requirements-gate", note: "srs is thin" } },
    { op: "get", path: "events.-1.type", expect: "phase.gate-failed" },
  ])),
  wfScenario("ceremonies.gate-review-untraced-requirement-refused", WF_CER + ":185-198", [
    { op: "add", item: { id: "R1", title: "r1", phase: "requirements" }, by: "business-analyst", now: TK(0) },
    wfCeremony("kickoff", WF_PM, TK(0), { phase: "requirements" }),
    ...wfFinish("R1", "business-analyst", ["srs"]),
    wfCeremony("gateReview", WF_PM, WF_T1, { phase: "requirements" }),
    { op: "add", item: { id: "D1", title: "d1", phase: "design" }, by: "architect", now: WF_T1 },
    wfCeremony("kickoff", WF_PM, WF_T1, { phase: "design" }),
    ...wfFinish("D1", "architect", ["design-doc", "interface-spec"]),
    wfCeremonyBad("gateReview", WF_PM, WF_T1, { phase: "design" }, "rule-violation", 'requirement-traced.*"R1".*no trace into "design"'),
  ], { humanGates: [] }),
  wfScenario("ceremonies.gate-review-no-human-gate-and-traceability", WF_CER + ":151-183", [
    { op: "add", item: { id: "R1", title: "r1", phase: "requirements" }, by: "business-analyst", now: TK(0) },
    wfCeremony("kickoff", WF_PM, TK(0), { phase: "requirements" }),
    ...wfFinish("R1", "business-analyst", ["srs"]),
    wfCeremony("gateReview", WF_PM, WF_T1, { phase: "requirements" }),
    { op: "get", path: "$phases.0.status", expect: "baselined" },
    { op: "get", path: "baseline.approvedBy", expect: [WF_PM] },
    { op: "get", path: "pending", expect: [] },
    { op: "add", item: { id: "D1", title: "d1", phase: "design", traces: ["R1"] }, by: "architect", now: WF_T1 },
    wfCeremony("kickoff", WF_PM, WF_T1, { phase: "design" }),
    ...wfFinish("D1", "architect", ["design-doc", "interface-spec"]),
    wfCeremony("gateReview", WF_PM, WF_T1, { phase: "design" }),
    { op: "eventsOf", type: "traceability.computed", field: "coverage", expect: [{ traced: 0, total: 1 }] }, // one event; verification is not linked yet
    { op: "get", path: "$phases.1.produced", expect: null }, // the test expects undefined: no matrix before the last to-phase
    { op: "add", item: { id: "I1", title: "i1", phase: "implementation" }, by: "developer", now: WF_T1 },
    wfCeremony("kickoff", WF_PM, WF_T1, { phase: "implementation" }),
    ...wfFinish("I1", "developer", ["code-baseline"]),
    wfCeremony("gateReview", WF_PM, WF_T1, { phase: "implementation" }),
    { op: "add", item: { id: "V1", title: "v1", phase: "verification", traces: ["R1"] }, by: "developer", now: WF_T1 },
    wfCeremony("kickoff", WF_PM, WF_T1, { phase: "verification" }),
    ...wfFinish("V1", "developer", ["test-report"]),
    wfCeremony("gateReview", WF_PM, WF_T2, { phase: "verification" }),
    { op: "get", path: "$phases.3.status", expect: "baselined" },
    { op: "get", path: "$phases.3.produced", pick: "kind", expect: ["traceability-matrix"] },
    { op: "get", path: "$phases.3.produced.0.ref", expectMatch: "^traceability\\.computed#\\d+$" },
    { op: "eventsOf", type: "traceability.computed", count: true, expect: 2 },
    { op: "get", path: "baselines", count: true, expect: 4 },
  ], { humanGates: [] }),
  wfScenario("ceremonies.change-control-board-validates", WF_CER + ":227-248", [
    ...WF_BASELINED_REQ,
    { op: "add", item: { id: "CR-1", title: "add sso", type: "change-request", affects: ["R1"] }, by: "developer", now: WF_T1 },
    { op: "add", item: { id: "D9", title: "not a change", phase: "design" }, by: "developer", now: WF_T1 },
    wfCeremonyBad("changeControlBoard", "developer", WF_T1, { change: "CR-1", decision: "approve" }, "missing-capability", "control-change"),
    wfCeremonyBad("changeControlBoard", WF_PM, WF_T1, { change: undefined, decision: "approve" }, "invalid-input", "needs change"),
    wfCeremonyBad("changeControlBoard", WF_PM, WF_T1, { change: "D9", decision: "approve" }, "invalid-input", "not a change-request"),
    wfCeremonyBad("changeControlBoard", WF_PM, WF_T1, { change: "CR-1", decision: "maybe" }, "invalid-input", "decision"),
    wfCeremonyBad("changeControlBoard", WF_PM, WF_T1, { change: "CR-1", decision: "approve" }, "rule-violation", "change-needs-impact-analysis"),
  ], { humanGates: [] }),
  wfScenario("ceremonies.change-control-board-without-a-human-approver", WF_CER + ":249-287", [
    { op: "add", item: { id: "CR-1", title: "c", type: "change-request", impactAnalysis: { summary: "s", reopen: [], weight: 1 } }, by: "developer", now: TK(0) },
    wfCeremony("changeControlBoard", WF_PM, WF_T1, { change: "CR-1", decision: "reject", note: "too costly" }),
    { op: "get", path: "items.CR-1.status", expect: "dropped" },
    {
      op: "get",
      path: "events.-1.payload",
      expect: { change: "CR-1", decision: "reject", by: WF_PM, note: "too costly", reopened: [], suspended: null, weight: 0, affects: [] },
    },
    wfCeremonyBad("changeControlBoard", WF_PM, WF_T1, { change: "CR-1", decision: "approve" }, "invalid-transition", "already rejected"),
  ], { humanGates: [], changeControl: { approvers: [{ capability: "control-change" }] } }),
  wfScenario("ceremonies.only-a-human-decides-a-phase-gate", WF_CER + ":477-489", [
    ...wfBase.map((s) => ({ ...s, now: TK(0) })),
    wfCeremony("kickoff", WF_PM, TK(0), { phase: "requirements" }),
    ...wfFinish("R1", "business-analyst", ["srs"]),
    ...wfFinish("R2", "business-analyst", []),
    wfCeremony("gateReview", WF_PM, WF_T1, { phase: "requirements" }),
    { op: "decide", pending: "p1", decision: "approve", by: "developer", note: "ok", now: WF_T2, expectCode: "gate-unmet", expectMatch: 'may not decide phase gate "requirements-gate" \\(p1\\)' },
    { op: "decide", pending: "p1", decision: "approve", by: WF_PM, note: "ok", now: WF_T2, expectCode: "gate-unmet", expectMatch: 'may not decide phase gate "requirements-gate" \\(p1\\)' },
    { op: "get", path: "$phases.0.status", expect: "open" },
    { op: "get", path: "pending", count: true, expect: 1 },
  ]),
  wfScenario("ceremonies.retrospective-lessons-carry-from-and-item", WF_CER + ":514-540", [
    ...WF_BASELINED_REQ,
    // run(lessons) = phaseRetrospective(s, ...).state.lessons, each from the same baselined state: the three accepted lessons
    wfCeremonyBad("phaseRetrospective", WF_PM, WF_T1, { lessons: [{ text: "a", scope: "spec", item: "NOPE" }] }, "unknown-item", "NOPE"),
    wfCeremonyBad("phaseRetrospective", WF_PM, WF_T1, { lessons: [{ text: "a", scope: "spec", from: "ghost" }] }, "invalid-input", "not a role"),
    wfCeremonyBad("phaseRetrospective", WF_PM, WF_T1, { lessons: [{ text: "a", scope: "spec", item: 5 }] }, "invalid-input", "item id"),
    wfCeremony("phaseRetrospective", WF_PM, WF_T1, {
      lessons: [
        { text: "a", scope: "spec", from: "qa", item: "R1" },
        { text: "b", scope: "spec" },
        { text: "c", scope: "spec", from: "human" },
      ],
    }),
    { op: "get", path: "lessons.0.from", expect: "qa" },
    { op: "get", path: "lessons.0.item", expect: "R1" },
    { op: "get", path: "lessons.1.from", expect: WF_PM },
    { op: "get", path: "lessons.1.item", expect: null }, // the test asserts the key is absent
    { op: "get", path: "lessons.2.from", expect: "human" },
  ], { humanGates: [] }),
];

// ---------------------------------------------------------------------------------------------------- investigation
// src/methodologies/investigation/index.test.ts at 96f2ac0. The test's `harness(maxRounds, turns)` (init, intake "q",
// hypotheses a and b) is the first steps of a scenario; its `call` / `run` / `finish` / `dispatch` are the driver's
// `invCall` / `invRun` / `invFinish` / `next`. The tests pass no clock, so the driver fixes one (2026-01-01).
const INV = "src/methodologies/investigation/index.test.ts";
const IV_HYPS = [
  { id: "a", claim: "A", falsifiedBy: "not A" },
  { id: "b", claim: "B", falsifiedBy: "not B" },
];
const ivCall = (name: string, input: object = {}, by?: string) => ({ op: "invCall", name, input, ...(by === undefined ? {} : { by }) });
const ivBad = (name: string, input: object = {}, by?: string, more: object = {}) => ({ ...ivCall(name, input, by), expectError: true, ...more });
const IV_REVIEWER = "conclusion-reviewer";
const ivHarness = [ivCall("intake", { item: "q" }), ivCall("hypotheses", { hypotheses: IV_HYPS })];
const ivPre = (id = "e1", replayOf?: string) => // :335-347
  ivCall("preregister", {
    experiment: {
      id, procedureRef: "proc",
      predictions: [{ hypothesis: "a", prediction: "yes" }, { hypothesis: "b", prediction: "no" }],
      ...(replayOf ? { replayOf } : {}),
    },
  });
const ivObserve = (id = "e1", provenanceRefs = ["actual"]) => // :348-353
  ivCall("observe", { experiment: id, result: { id: "r-" + id, valid: true, summary: "observed", provenanceRefs } });
const ivUpdate = (id = "e1", nextPhase = "round") => // :354-363
  ivCall("update-belief", {
    result: "r-" + id,
    assessments: [{ hypothesis: "a", assessment: "supported", reason: "yes" }, { hypothesis: "b", assessment: "refuted", reason: "no" }],
    next: nextPhase,
  });
const ivConclude = (evidenceRefs: string[] = ["log-e1"]) => // :364-371 (the refs of round 1's result)
  ivCall("conclude", { outcome: "resolved", summary: "A", supportedHypothesis: "a", evidenceRefs });
const ivRevise = () => // :372-379
  ivCall("hypotheses", {
    hypotheses: [{ id: "a", claim: "different A", falsifiedBy: "different criterion" }, { id: "b", claim: "B", falsifiedBy: "not B" }],
  });
const ivRun = (id: string, extra: object = {}) => ({ op: "invRun", id, ...extra });
const ivNext = { op: "next", options: { now: "2026-01-01T00:00:00.000Z" } };
const ivScenario = (id: string, src: string, steps: unknown[], maxRounds = 3, turns = 10) => ({
  id: "investigation." + id, src: INV + ":" + src, methodology: "investigation",
  config: { question: "why", maxRounds, budget: { turns } }, steps: [...ivHarness, ...steps],
});

export const INVESTIGATION_SCENARIOS = [
  {
    id: "investigation.config-rejects-unbounded-or-malformed", src: INV + ":6-11", methodology: "investigation",
    config: { question: "why", maxRounds: 3, budget: { turns: 10 } },
    steps: [
      { op: "validateConfig", config: { question: "why", maxRounds: 0, budget: { turns: 2 } }, expectError: true },
      { op: "validateConfig", config: { question: "why", maxRounds: 2, budget: { tokens: Infinity } }, expectError: true },
    ],
  },
  {
    id: "investigation.lifecycle-needs-competing-predictions-and-provenance", src: INV + ":12-71", methodology: "investigation",
    config: { question: "why", maxRounds: 3, budget: { turns: 10 } },
    steps: [
      ivCall("intake", { item: "q" }),
      { op: "mark", name: "before" },
      ivBad("hypotheses", { hypotheses: [{ id: "a", claim: "A", falsifiedBy: "not A" }] }),
      { op: "stateIsMark", name: "before", expect: true },
      ivCall("hypotheses", { hypotheses: IV_HYPS }),
      ivBad("preregister", { experiment: { id: "e1", procedureRef: "proc", predictions: [{ hypothesis: "a", prediction: "yes" }, { hypothesis: "b", prediction: "yes" }] } }),
      ivPre(),
      ivBad("observe", { experiment: "e1", result: { id: "r1", valid: true, summary: "yes", provenanceRefs: [] } }),
      ivBad("observe", { experiment: "e1", result: { id: "r1", valid: true, summary: "yes", provenanceRefs: ["log"] } }), // no completed execution item
      ivCall("stop", { reason: "execution unavailable" }),
      { op: "get", path: "investigation.outcome", expect: "stopped" },
      ivBad("hypotheses", { hypotheses: [] }),
      { op: "report", field: "outcome", expect: "stopped" },
    ],
  },
  ivScenario("resolved-conclusion-needs-replay-and-independent-reviewer", "187-223", [
    ivRun("e1"),
    ivCall("conclude", { outcome: "resolved", summary: "A explains observation", supportedHypothesis: "a", evidenceRefs: ["log-e1"] }),
    ivBad("review-conclusion", { approve: true, reason: "ok", replayRefs: ["r-e1"] }, "investigator"),
    ivBad("review-conclusion", { approve: true, reason: "ok", replayRefs: ["r-e1"] }, IV_REVIEWER),
    ivCall("review-conclusion", { approve: false, reason: "replicate" }, IV_REVIEWER),
    ivCall("conclude", { outcome: "inconclusive", summary: "replay unavailable", evidenceRefs: ["log-e1"] }),
    ivCall("review-conclusion", { approve: true, reason: "appropriately uncertain" }, IV_REVIEWER),
    { op: "get", path: "investigation.outcome", expect: "inconclusive" },
  ]),
  ivScenario("successful-replay-closes-resolved-and-keeps-prior-state", "224-243", [
    ivRun("e1", { next: "round" }),
    { op: "mark", name: "prior" },
    ivRun("e2", { replayOf: "e1" }),
    ivCall("conclude", { outcome: "resolved", summary: "replicated A", supportedHypothesis: "a", evidenceRefs: ["log-e1", "log-e2"] }),
    ivCall("review-conclusion", { approve: true, reason: "evidence replayed", replayRefs: ["r-e2"] }, IV_REVIEWER),
    { op: "get", path: "investigation.outcome", expect: "resolved" },
    { op: "unchanged", name: "prior", expect: true },
  ]),
  ivScenario("invalid-runs-consume-the-round-limit", "244-250", [
    ivRun("invalid", { valid: false, next: "round" }),
    { op: "get", path: "investigation.outcome", expect: "stopped" },
    { op: "candidates", expect: [] }, // the test asserts candidates(state).length === 0
    { op: "metrics", field: "invalidRuns", expect: 1 },
  ], 1, 10),
  ivScenario("spent-turns-prevent-another-run", "251-255", [
    ivRun("e1", { next: "round" }),
    { op: "get", path: "investigation.outcome", expect: "stopped" },
  ], 4, 1),
  ivScenario("replay-cannot-change-the-procedure", "256-272", [
    ivRun("e1", { next: "round" }),
    ivBad("preregister", {
      experiment: {
        id: "e2", procedureRef: "different-procedure", replayOf: "e1",
        predictions: [{ hypothesis: "a", prediction: "yes" }, { hypothesis: "b", prediction: "no" }],
      },
    }),
  ]),
  ivScenario("closing-only-touches-investigation-items", "273-278", [
    { op: "add", item: { id: "unrelated", title: "unrelated" }, by: "investigator" },
    ivCall("stop", { reason: "stop" }),
    { op: "get", path: "items.unrelated.status", expect: "todo" },
  ]),
  ivScenario("hypotheses-revised-between-rounds-keep-snapshots", "280-290", [
    ivRun("e1", { next: "round" }),
    ivCall("hypotheses", { hypotheses: [{ id: "a", claim: "revised A", falsifiedBy: "other" }, { id: "b", claim: "B", falsifiedBy: "not B" }] }),
    { op: "get", path: "investigation.rounds.0.hypotheses.0.claim", expect: "A" },
  ]),
  ivScenario("replay-execution-uses-an-independent-actor", "291-300", [
    ivRun("e1", { next: "round" }),
    ivRun("e2", { replayOf: "e1" }),
    { op: "get", path: "accounting", pick: "role", expectDistinct: true }, // the roles of the two executions differ
  ]),
  ivScenario("old-support-cannot-override-latest-uncertain-beliefs", "301-313", [
    ivRun("e1", { next: "round" }),
    ivRun("e2", { valid: false }),
    ivBad("conclude", { outcome: "resolved", summary: "old A", supportedHypothesis: "a", evidenceRefs: ["log-e1"] }),
  ]),
  ivScenario("completion-rule-refuses-a-reused-replay-runner", "314-333", [
    ivRun("e1", { next: "round" }),
    ivPre("e2", "e1"),
    { op: "violationRules", by: ["investigator"], action: { type: "item.complete", payload: { item: "q-run-2" } }, expectIncludes: "independent-replay" },
  ]),
  ivScenario("replay-rejects-changed-hypothesis-definitions", "380-385", [
    ivRun("e1", { next: "round" }),
    ivRevise(),
    { ...ivPre("e2", "e1"), expectError: true, expectMatch: "hypothes" },
  ]),
  ivScenario("replay-of-an-old-hypothesis-version-cannot-resolve", "386-402", [
    ivRun("e1", { next: "round" }),
    ivRun("e2", { replayOf: "e1", next: "round" }),
    ivRevise(),
    ivRun("e3"),
    ivConclude(["log-e1"]),
    ivBad("review-conclusion", { approve: true, reason: "ok", replayRefs: ["r-e2"] }, IV_REVIEWER, { expectMatch: "replay" }),
  ], 4),
  ivScenario("review-independence-counts-real-execution-actors", "432-460", [
    ivPre(),
    { op: "set", path: "roles.investigator.capabilities", value: ["facilitate", "define-acceptance", "verify"] },
    { op: "set", path: "roles.conclusion-reviewer.capabilities", value: ["review", "deliver", "define-acceptance"] },
    ivNext,
    { op: "invFinish", acc: { role: "fake", item: "unrelated" } },
    ivObserve(),
    ivUpdate("e1", "conclusion"),
    ivConclude(["actual"]),
    ivBad("review-conclusion", { approve: false, reason: "own work" }, IV_REVIEWER, { expectMatch: "independent" }),
  ]),
  ivScenario("observation-provenance-includes-the-experiment-output", "461-468", [
    ivPre(),
    ivNext,
    { op: "invFinish" },
    { ...ivObserve("e1", ["unproduced"]), expectError: true, expectMatch: "experiment-output" },
    ivObserve("e1", ["actual", "supplemental"]),
  ]),
  ivScenario("observation-cannot-link-superseded-output", "469-478", [
    ivPre(),
    ivNext,
    { op: "invFinish", verdict: "rework", output: "old" },
    ivNext,
    { op: "invFinish", verdict: "done", output: "fresh" },
    { ...ivObserve("e1", ["old"]), expectError: true, expectMatch: "experiment-output" },
    ivObserve("e1", ["fresh"]),
  ]),
  ivScenario("review-rejection-requests-and-retains-a-replay-round", "479-502", [
    ivRun("e1"),
    ivConclude(),
    ivCall("review-conclusion", { approve: false, reason: "run replay", next: "round" }, IV_REVIEWER),
    { op: "get", path: "investigation.phase", expect: "preregister" },
    ivRun("e2", { replayOf: "e1" }),
    ivConclude(),
    ivCall("review-conclusion", { approve: true, reason: "replayed", replayRefs: ["r-e2"] }, IV_REVIEWER),
    { op: "get", path: "investigation.outcome", expect: "resolved" },
    { op: "get", path: "investigation.reviewHistory", pick: "reason", expectIncludes: "run replay" },
  ]),
  ivScenario("review-rejection-validates-next-and-defaults-to-conclusion", "503-518", [
    ivRun("e1"),
    ivConclude(),
    ivBad("review-conclusion", { approve: false, reason: "again", next: "arbitrary" }, IV_REVIEWER, { expectMatch: "next" }),
    ivCall("review-conclusion", { approve: false, reason: "wording" }, IV_REVIEWER),
    { op: "get", path: "investigation.phase", expect: "conclusion" },
  ]),
  ivScenario("review-requesting-evidence-enforces-the-round-bound", "519-534", [
    ivRun("e1"),
    ivConclude(),
    ivCall("review-conclusion", { approve: false, reason: "replay", next: "round" }, IV_REVIEWER),
    { op: "get", path: "investigation.outcome", expect: "stopped" },
  ], 1, 10),
  ivScenario("review-requesting-evidence-enforces-the-turn-bound", "519-534", [
    ivRun("e1"),
    ivConclude(),
    ivCall("review-conclusion", { approve: false, reason: "replay", next: "round" }, IV_REVIEWER),
    { op: "get", path: "investigation.outcome", expect: "stopped" },
  ], 3, 1),
  ...["rework", "blocked"].map((verdict) =>
    ivScenario("budget-exhausted-" + verdict + "-execution-stops", "535-545", [
      ivPre(),
      ivNext,
      { op: "invFinish", verdict },
      { op: "get", path: "investigation.outcome", expect: "stopped" },
      { op: "get", path: "items.q-run-1.status", expect: "dropped" },
      { op: "get", path: "investigation.stopReason", expectMatch: "budget" },
    ], 3, 1)),
  ivScenario("successful-last-budget-execution-remains-observable", "546-555", [
    ivPre(),
    ivNext,
    { op: "invFinish" },
    { op: "get", path: "investigation.phase", expect: "observe" },
    ivObserve(),
    ivUpdate("e1", "conclusion"),
    { op: "get", path: "investigation.phase", expect: "conclusion" },
  ], 3, 1),
  ivScenario("missing-independent-deliver-role-fails-before-replay-dispatch", "556-574", [
    ivRun("e1", { next: "round" }),
    ivPre("e2", "e1"),
    { op: "delete", path: "roles.replay-worker" },
    // :566-572: code missing-capability, `e.items?.includes("q-run-2")`, `/independent/.test(e.fix)`
    { ...ivNext, expectCode: "missing-capability", expectItem: "q-run-2", expectFix: "independent" },
    { op: "get", path: "items.q-run-2.status", expect: "todo" },
  ]),
  ivScenario("ceremony-errors-identify-the-field-phase-and-item", "575-590", [
    // :578-584: `observe` before any preregistration: items include "q", message /observe/, fix /preregister/
    { ...ivObserve(), expectError: true, expectItem: "q", expectMatch: "observe", expectFix: "preregister" },
    // :585-589: `preregister` with an empty experiment: items include "q", fix /experiment/
    { ...ivCall("preregister", { experiment: {} }), expectError: true, expectItem: "q", expectFix: "experiment" },
  ]),
];

// ---------------------------------------------------------------------------------------------------- experimentation
// src/methodologies/experimentation/index.test.ts at 96f2ac0. The test's `call(state, name, input, by)` is the driver's
// `expCall` (same defaults taken from the state); `frozen()`, `running()`, `submitted()`, `ready()` and `submitA()` are the
// step lists below. `init` takes the driver's clock; the ceremonies get the test's own (2026-10-28).
const EXP = "src/methodologies/experimentation/index.test.ts";
const EX_NOW = "2026-10-28T00:00:00Z"; // :36
const exSha = (n: number) => String(n).repeat(40); // :8
const EX_CFG = { // :9-17
  objective: "latency", direction: "minimize", tieBreak: "candidate-id", concurrencyCap: 2, maxCandidates: 3,
  candidateBudget: { turns: 5 }, totalBudget: { turns: 12 },
};
const EX_ZERO = { tokens: 0, turns: 0, wallclockMs: 0 }; // :535
const exCall = (name: string, input: object = {}, by = "coordinator") => ({ op: "expCall", name, input, by });
const exBad = (name: string, input: object = {}, by = "coordinator", more: object = {}) => ({ ...exCall(name, input, by), expectError: true, ...more });
const exSpent = (turns: number, tokens = 0, wallclockMs = 0) => ({ tokens, turns, wallclockMs });
const exFrozen = [ // :38-50
  { op: "add", item: { id: "a", title: "a", acceptance: ["benchmark"] }, by: "coordinator" },
  { op: "add", item: { id: "b", title: "b", acceptance: ["benchmark"] }, by: "coordinator" },
  exCall("freeze", {
    baseSha: exSha(1), harness: "harness-v1",
    candidates: [{ id: "a", item: "a", author: "builder" }, { id: "b", item: "b", author: "builder" }],
  }),
];
const exRunning = [ // :51-58
  ...exFrozen,
  exCall("provision", { candidate: "a", workspace: "workspace-a" }), exCall("start", { candidate: "a" }, "builder"),
  exCall("provision", { candidate: "b", workspace: "workspace-b" }), exCall("start", { candidate: "b" }, "builder"),
];
const exSubmit = (candidate: string, n: number, spent: object, by = "builder") =>
  exCall("submit", { candidate, sha: exSha(n), score: n, spent }, by);
const exValidate = (candidate: string, n: number, extra: object = {}, by = "validator") =>
  exCall("validate", { candidate, sha: exSha(n), harness: "harness-v1", passed: true, reproducible: true, evidence: "test-log", ...extra }, by);
const exSubmitted = [ // :59-86
  ...exRunning,
  exSubmit("a", 2, exSpent(1)), exValidate("a", 2),
  exSubmit("b", 3, exSpent(1)), exValidate("b", 3),
];
const exReady = (patch: object = {}) => [ // :554-560
  ...exFrozen,
  { op: "set", path: "config", value: { ...EX_CFG, ...patch } },
  exCall("provision", { candidate: "a", workspace: "w-a" }), exCall("provision", { candidate: "b", workspace: "w-b" }),
];
const exSubmitA = (turns = 1) => [...exRunning, exSubmit("a", 2, exSpent(turns))]; // :561-568
const EX_HANDOFF = { // :536-543
  item: "a", role: "builder", produced: [{ kind: "candidate-sha", ref: exSha(2) }], notes: "redo", do_not: [], open_questions: [],
};
const EX_ACCOUNTING = { // :544-553
  item: "a", role: "builder", model: "test", tokensIn: 2, tokensOut: 2, durationMs: 3,
  startedAt: "2026-10-28T00:00:00Z", endedAt: "2026-10-28T00:00:01Z",
};
const exScenario = (id: string, src: string, steps: unknown[], config: object = EX_CFG) => ({
  id: "experimentation." + id, src: EXP + ":" + src, methodology: "experimentation", config, steps,
});
const exIntegrate = (selectedSha: number, targetSha: number, integrationSha: number, extra: object = {}) =>
  exCall("integrate", { selectedSha: exSha(selectedSha), targetSha: exSha(targetSha), integrationSha: exSha(integrationSha), ...extra }, "integrator");
const exValidateIntegration = (sha: number, targetSha: number, extra: object = {}) => ({
  ...exCall("validate-integration", { sha: exSha(sha), targetSha: exSha(targetSha), harness: "harness-v1", passed: true, evidence: "fresh", ...extra }, "validator"),
});

export const EXPERIMENTATION_SCENARIOS = [
  exScenario("parallel-candidates-validate-and-the-winner-integrates", "87-115", [
    ...exSubmitted,
    { op: "mark", name: "initial" },
    exCall("compare"),
    { op: "get", path: "experimentation.selected", expect: "a" },
    { op: "unchanged", name: "initial", expect: true },
    exIntegrate(2, 4, 5),
    { ...exValidateIntegration(2, 4), expectError: true }, // validates the selected SHA, not the integration SHA
    exValidateIntegration(5, 4),
    { op: "get", path: "experimentation.status", expect: "integrated" },
    { op: "report", field: "cleanup", expect: ["workspace-a", "workspace-b"] },
  ]),
  exScenario("failed-and-timed-out-candidates-produce-no-winner", "116-123", [
    ...exRunning,
    exCall("terminate", { candidate: "a", status: "failed", reason: "crash" }),
    exCall("terminate", { candidate: "b", status: "timed-out", reason: "deadline" }),
    exCall("compare"),
    { op: "get", path: "experimentation.status", expect: "stopped" },
    { op: "get", path: "experimentation.selected", expect: null }, // the test asserts undefined
  ]),
  exScenario("rejects-stale-sha-author-validation-early-compare-and-repeats", "124-170", [
    ...exRunning,
    exBad("compare"),
    exSubmit("a", 2, exSpent(1)),
    exBad("submit", { candidate: "a", sha: exSha(2), score: 1, spent: exSpent(1) }, "builder"),
    exBad("validate", { candidate: "a", sha: exSha(3), harness: "harness-v1", passed: true, reproducible: true, evidence: "log" }, "validator"),
    exBad("validate", { candidate: "a", sha: exSha(2), harness: "harness-v1", passed: true, reproducible: true, evidence: "log" }, "builder"),
  ]),
  exScenario("rejects-workspace-reuse", "171-172", [
    ...exFrozen,
    exCall("provision", { candidate: "a", workspace: "same" }),
    exBad("provision", { candidate: "b", workspace: "same" }),
  ]),
  exScenario("rejects-invalid-config-and-an-over-budget-candidate-cannot-win", "174-205", [
    { op: "validateConfig", config: { ...EX_CFG, concurrencyCap: 0 }, expectError: true },
    { op: "validateConfig", config: { ...EX_CFG, maxCandidates: Infinity }, expectError: true },
    { op: "validateConfig", config: { ...EX_CFG, candidateBudget: {} }, expectError: true },
    { op: "validateConfig", config: { ...EX_CFG, totalBudget: { turns: NaN } }, expectError: true },
    ...exFrozen,
    ...exRunning.slice(exFrozen.length),
    exSubmit("a", 2, exSpent(6)),
    { op: "get", path: "experimentation.candidates.a.status", expect: "timed-out" },
    exBad("validate", { candidate: "a", sha: exSha(2), harness: "harness-v1", passed: true, reproducible: true, evidence: "log" }, "validator"),
  ]),
  exScenario("rejects-an-integration-sha-that-is-not-the-selected-one", "206-216", [
    ...exSubmitted,
    exCall("compare"),
    exBad("integrate", { selectedSha: exSha(3), targetSha: exSha(4), integrationSha: exSha(5) }, "integrator"),
  ]),
  exScenario("rejects-validation-with-the-wrong-harness", "217-238", [
    ...exRunning,
    exSubmit("a", 2, exSpent(1)),
    exBad("validate", { candidate: "a", sha: exSha(2), harness: "wrong", passed: true, reproducible: true, evidence: "log" }, "validator"),
  ]),
  exScenario("start-enforces-dependencies", "241-245", [
    ...exFrozen,
    exCall("provision", { candidate: "a", workspace: "wa" }),
    { op: "set", path: "items.a.dependsOn", value: ["b"] },
    exBad("start", { candidate: "a" }, "builder"),
  ]),
  exScenario("terminal-outcomes-release-item-wip", "246-255", [
    ...exRunning,
    exCall("terminate", { candidate: "a", status: "failed", reason: "crash", spent: { tokens: 4, turns: 2, wallclockMs: 1 }, log: "crash-log" }),
    { op: "get", path: "items.a.status", expect: "dropped" },
    { op: "metrics", field: "spent.turns", expect: 2 },
  ]),
  exScenario("control-costs-target-drift-and-owned-cleanup", "257-313", [
    ...exSubmitted,
    exCall("compare"),
    exIntegrate(2, 4, 5, { spent: exSpent(2) }),
    exIntegrate(2, 6, 7, { spent: exSpent(1) }),
    { ...exValidateIntegration(5, 4, { evidence: "old", spent: exSpent(1) }), expectError: true }, // the earlier integration is stale
    exValidateIntegration(7, 6, { spent: exSpent(1) }),
    { op: "metrics", field: "spent.turns", expect: 6 },
    exBad("cleanup", { workspaces: ["unowned"] }),
    exCall("cleanup", { workspaces: ["workspace-a"] }),
    { op: "report", field: "cleanup", expect: ["workspace-b"] },
  ]),
  exScenario("next-dispatches-isolated-candidates-and-complete-accounts-once", "315-370", [
    ...exFrozen,
    exCall("provision", { candidate: "a", workspace: "wa" }),
    exCall("provision", { candidate: "b", workspace: "wb" }),
    { op: "nextIds", options: { now: EX_NOW }, count: true, expect: 2 },
    { op: "nextIds", options: { now: EX_NOW }, count: true, expect: 0 },
    {
      op: "complete", now: EX_NOW, expectError: true, // not submitted yet
      handoff: { item: "a", role: "builder", produced: [{ kind: "candidate-sha", ref: exSha(2) }, { kind: "benchmark-result", ref: "benchmark-log" }], notes: "done", do_not: [], open_questions: [] },
      accounting: { item: "a", role: "builder", model: "test-model", tokensIn: 2, tokensOut: 2, durationMs: 1, startedAt: "2026-10-28T00:00:00Z", endedAt: "2026-10-28T00:00:01Z" },
    },
    exSubmit("a", 2, { tokens: 4, turns: 1, wallclockMs: 1 }),
    {
      op: "complete", now: EX_NOW,
      handoff: { item: "a", role: "builder", produced: [{ kind: "candidate-sha", ref: exSha(2) }, { kind: "benchmark-result", ref: "benchmark-log" }], notes: "done", do_not: [], open_questions: [] },
      accounting: { item: "a", role: "builder", model: "test-model", tokensIn: 2, tokensOut: 2, durationMs: 1, startedAt: "2026-10-28T00:00:00Z", endedAt: "2026-10-28T00:00:01Z" },
    },
    { op: "get", path: "items.a.stage", expect: "validation" },
    { op: "metrics", field: "spent.tokens", expect: 4 },
    exValidate("a", 2, { evidence: "independent-log" }),
    { op: "get", path: "items.a.status", expect: "done" },
  ]),
  exScenario("concurrency-limit-and-budget-exhaustion-stop-new-candidates", "371-395", [
    ...exFrozen,
    { op: "set", path: "config", value: { ...EX_CFG, concurrencyCap: 1, totalBudget: { turns: 1 } } },
    exCall("provision", { candidate: "a", workspace: "w-a" }),
    exCall("provision", { candidate: "b", workspace: "w-b" }),
    exCall("start", { candidate: "a" }, "builder"),
    exBad("start", { candidate: "b" }, "builder"),
    exSubmit("a", 2, exSpent(1)),
    exBad("start", { candidate: "b" }, "builder"),
    { op: "candidates", expect: [] },
    exCall("terminate", { candidate: "a", status: "cancelled", reason: "budget reached", spent: exSpent(1), log: "final" }),
    exCall("stop", { reason: "budget reached" }),
    { op: "get", path: "items.b.status", expect: "dropped" },
    { op: "get", path: "items.a.status", expect: "dropped" },
  ]),
  exScenario("nonreproducible-candidate-cannot-win-and-failed-integration-stops", "396-437", [
    ...exRunning,
    exSubmit("a", 2, exSpent(1)),
    exValidate("a", 2, { evidence: "log", reproducible: false }),
    exSubmit("b", 3, exSpent(1)),
    exValidate("b", 3, { evidence: "log", reproducible: true }),
    exCall("compare"),
    { op: "get", path: "experimentation.selected", expect: "b" },
    exIntegrate(3, 4, 5),
    exValidateIntegration(5, 4, { passed: false, evidence: "failure" }),
    { op: "get", path: "experimentation.status", expect: "stopped" },
  ]),
  exScenario("host-provenance-matches-the-frozen-workspace-and-harness", "439-475", [
    ...exFrozen,
    { op: "ceremony", name: "provision", input: { by: "coordinator", now: EX_NOW, candidate: "a", workspace: "wa", baseSha: exSha(9), isolated: true }, expectError: true },
    exCall("provision", { candidate: "a", workspace: "wa" }),
    exCall("start", { candidate: "a" }, "builder"),
    exBad("submit", { candidate: "a", sha: exSha(2), score: 1, spent: exSpent(1), harness: "changed" }, "builder"),
    { op: "ceremony", name: "submit", input: { by: "builder", now: EX_NOW, candidate: "a", sha: exSha(2), score: 1, spent: exSpent(1) }, expectError: true },
  ]),
  exScenario("rejects-malformed-ceremony-inputs-without-changing-state", "476-482", [
    ...exFrozen,
    { op: "mark", name: "frozen" },
    { op: "ceremony", name: "provision", input: null, expectError: true },
    { op: "ceremony", name: "provision", input: [], expectError: true },
    { op: "ceremony", name: "provision", input: { by: 4 }, expectError: true },
    { op: "ceremony", name: "provision", input: { by: "coordinator", now: "yesterday" }, expectError: true },
    { op: "stateIsMark", name: "frozen", expect: true },
  ]),
  exScenario("a-submitted-candidate-can-time-out-during-validation", "512-529", [
    ...exRunning,
    exSubmit("a", 2, exSpent(1)),
    exCall("terminate", { candidate: "a", status: "timed-out", reason: "validator timeout", spent: { tokens: 2, turns: 2, wallclockMs: 100 }, log: "validator-timeout" }),
    { op: "get", path: "experimentation.candidates.a.status", expect: "timed-out" },
    { op: "get", path: "items.a.status", expect: "dropped" },
  ]),
  exScenario("E1-terminal-usage-never-decreases-and-keeps-the-submission-log", "569-581", [
    ...exSubmitA(4),
    exCall("terminate", { candidate: "a", status: "timed-out", reason: "review timeout", spent: EX_ZERO, log: "terminal-log" }),
    { op: "metrics", field: "spent.turns", expect: 4 },
    { op: "get", path: "experimentation.candidates.a.log", expect: "benchmark-log" },
    { op: "get", path: "experimentation.candidates.a.terminalLog", expect: "terminal-log" },
  ]),
  exScenario("E2-unsupported-completion-verdicts-leave-the-attempt-unchanged", "582-588", [
    ...exSubmitA(),
    { op: "mark", name: "submitted" },
    ...["rework", "blocked", "escalate"].map((verdict) => ({
      op: "complete", now: EX_NOW, handoff: { ...EX_HANDOFF, verdict }, accounting: EX_ACCOUNTING, expectError: true, expectMatch: "terminate",
    })),
    { op: "stateIsMark", name: "submitted", expect: true },
  ]),
  exScenario("E3-dispatch-reserves-turns-and-exposes-the-remaining-budget", "589-597", [
    ...exReady({ totalBudget: { turns: 1 } }),
    { op: "nextIds", options: { now: EX_NOW }, brief: "budgetRemaining", expect: { turns: 1 } },
    { op: "nextIds", options: { now: EX_NOW }, count: true, expect: 0 },
  ]),
  exScenario("E3-manual-start-respects-the-turn-budget", "589-597", [
    ...exReady({ totalBudget: { turns: 1 } }),
    exCall("start", { candidate: "a" }, "builder"),
    exBad("start", { candidate: "b" }, "builder", { expectMatch: "budget" }),
  ]),
  exScenario("E3-ceremony-costs-sync-the-iteration-budget", "598-621", [
    ...exSubmitA(),
    { op: "complete", now: EX_NOW, handoff: EX_HANDOFF, accounting: EX_ACCOUNTING },
    { op: "get", path: "iterations.-1.spent", expect: { tokens: 4, turns: 1, wallclockMs: 3 } },
    exValidate("a", 2, { evidence: "log", spent: { ...EX_ZERO, turns: 2 } }),
    { op: "get", path: "iterations.-1.spent.turns", expect: 3 },
  ]),
  exScenario("E4-dependency-graph-is-kept-until-the-planner-picks-runnable-work", "622-632", [
    ...exReady({ concurrencyCap: 1 }),
    { op: "edit", id: "a", patch: { dependsOn: ["b"] }, by: "coordinator" },
    { op: "candidates", expect: ["a", "b"] },
    { op: "nextIds", options: { now: EX_NOW }, expect: ["b"] },
  ]),
  exScenario("E5-frozen-author-must-agree-with-the-item-assignment", "633-644", [
    { op: "add", item: { id: "a", title: "a", role: "validator", acceptance: ["ok"] }, by: "coordinator" },
    exBad("freeze", { baseSha: exSha(1), harness: "h", candidates: [{ id: "a", item: "a", author: "builder" }] }, "coordinator", { expectMatch: "author" }),
  ]),
  exScenario("E5-reassigned-item-is-not-dispatched", "645-650", [
    ...exReady(),
    { op: "edit", id: "a", patch: { role: "validator" }, by: "coordinator" },
    { op: "nextIds", options: { now: EX_NOW }, expectExcludes: "a" },
  ]),
  exScenario("E5-retired-delivery-role-dispatches-nothing", "651-655", [
    ...exReady(),
    { op: "set", path: "roles.builder.capabilities", value: [] },
    { op: "nextIds", options: { now: EX_NOW }, count: true, expect: 0 },
  ]),
];

export const SCENARIOS = [...SCRUM_SCENARIOS, ...KANBAN_SCENARIOS, ...KANBAN_FAIRNESS_SCENARIOS, ...KANBAN_CEREMONY_SCENARIOS, ...WATERFALL_SCENARIOS, ...WATERFALL_CEREMONY_SCENARIOS, ...INVESTIGATION_SCENARIOS, ...EXPERIMENTATION_SCENARIOS];
