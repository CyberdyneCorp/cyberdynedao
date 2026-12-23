# A coherent quality strategy

Quality isn't a pile of test types — it's a **strategy** that puts the right
checks in the right places, balancing confidence against speed and cost. Pull
the whole track together:

- **Honour the pyramid** — many unit, fewer integration, few e2e; add
  property-based where invariants exist, contract tests at service boundaries,
  performance tests on critical paths.
- **Automate the gate** — CI runs everything on every PR; **branch protection**
  blocks merging on red or on a coverage drop. Quality you don't enforce decays.
- **Pick metrics that mean something** — coverage as a *floor* (don't regress),
  **mutation score** for test strength, flaky-rate (keep near zero), escaped-bug
  count (bugs found in production — the ultimate scoreboard), and lead time.
- **Shift left *and* right** — catch issues early (tests, types, review) *and*
  watch production (monitoring, alerting, error tracking, feature flags for safe
  rollout). You can't test everything pre-release; observe what you can't predict.
- **Quality is everyone's job** — developers own their tests; QA shapes
  strategy, exploratory testing, and tooling — not a gate at the end.

The endgame is **shipping fast *because* you're confident**: a fast,
trustworthy suite + automated gates + production observability let a team move
quickly *and* safely. Tests aren't the cost of going fast — they're what makes
going fast sustainable.
