# Lowering rules

The [supported subset](subset.md) is the normative per-construct contract. The compiler uses conservative lowering: a construct must have a proven equivalent target operation or runtime helper; otherwise it is refused.

- **Values and numbers:** preserve JavaScript undefined/null distinctions, double semantics, BigInt and negative zero. Use specialized Python operations only where proven safe.
- **Strings and collections:** preserve UTF-16 ordering and indexing, JS equality and indexing semantics; runtime helpers cover unproven cases.
- **Types:** annotations alone are not proof. Use checked facts, narrowings and conservative propagation for optimized lowering.
- **Modules and classes:** compile explicit module sets; resolve noncompiled imports only through declared adapters. Preserve the supported class, exception and member contracts.
- **Async:** default erasure only for supported synchronous-equivalent forms; explicitly configured kept functions and boundaries preserve supported async behavior.
- **Refusals:** unsupported operations are diagnostics rather than guessed translation.

Regression evidence lives in `tests/` with Node output fixtures, explicit refusals and mutation tests. Historical rule measurements are cited in [migration and provenance](../release/compiler-import.md); they are not a dependency or an active configuration.
