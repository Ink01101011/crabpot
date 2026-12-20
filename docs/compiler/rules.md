# Lowering rules

The [supported subset](subset.md) is the normative per-construct contract. The compiler uses conservative lowering: a construct must have a proven equivalent target operation or runtime helper; otherwise it is refused.

- **Values and numbers:** preserve JavaScript undefined/null distinctions, double semantics, BigInt and negative zero. Use specialized Python operations only where proven safe.
- **Strings and collections:** preserve UTF-16 ordering and indexing, JS equality and indexing semantics; runtime helpers cover unproven cases.
- **Types:** annotations alone are not proof. Use checked facts, narrowings and conservative propagation for optimized lowering.
- **Modules and classes:** compile explicit module sets (`.ts`, and `.js` / `.mjs` in package mode, resolved as Node resolves the specifier); resolve noncompiled imports only through declared adapters. ESM forms (default exports, renamed and indirect exports, namespace imports and `export * as`) bind the declaring module's Python name, so a read is the binding's value; a read Python's import order could not answer as Node (a module-level read in an import cycle, a namespace object of a module in a cycle) is refused. Preserve the supported class, exception and member contracts.
- **Scopes:** Python gives a function one binding per name, JS one per block. A name declared in two blocks is one Python local: a write is checked against the declaration it reaches in JS, and a closure over a block `const` binds its own copy; a closure one local cannot answer as Node is refused (J105-CP1). A module's function declarations are bound before its statements run, as JS hoists them: a function an earlier module statement reads has its `def` emitted before that statement (J105-MA2, #52); a function declaration nested in a function body is refused. An arrow parameter default is a nested `def` made where the default is applied, so it closes over the parameters before it (#51).
- **Async:** default erasure only for supported synchronous-equivalent forms; explicitly configured kept functions and boundaries preserve supported async behavior.
- **Refusals:** unsupported operations are diagnostics rather than guessed translation.

Regression evidence lives in `tests/` with Node output fixtures, explicit refusals and mutation tests. Historical rule measurements are cited in [migration and provenance](../release/compiler-import.md); they are not a dependency or an active configuration.
