# Coverage closure & CDV at scale

**Coverage closure** is the endgame of a verification project: driving **functional
(and code) coverage** to its goal — typically **near 100%** of the planned bins —
which is the primary evidence that verification is **complete** enough to sign off.
Getting there is a managed, often months-long process.

**The closure process:**

```
1. Run the regression (many random seeds, many tests) on a compute farm
2. MERGE coverage from all runs into one database
3. Analyze: what % is covered? WHERE are the holes?
4. Classify each hole:
     - reachable & meaningful  -> write directed test / steer constraints
     - reachable but low-value  -> still cover it
     - UNREACHABLE (dead code, illegal by design) -> WAIVE with justification
5. Add stimulus, re-run, re-merge  -> repeat until goal met
```

**Key realities at scale:**

- **Coverage is a curve of diminishing returns.** Random stimulus covers the bulk
  **fast**, then progress **slows** as only rare corner cases remain — the classic
  saturating curve. The **last few percent** is the hardest and needs directed
  effort.
- **Coverage merging** — closure aggregates coverage across **thousands** of
  regression runs (different seeds/configs); no single run covers everything.
- **Waivers** — some bins are **legitimately unreachable** (illegal combinations,
  dead default branches). These are **waived** with documented justification —
  otherwise you'd chase 100% forever. Reviewing waivers is part of sign-off.
- **Coverage ≠ correctness.** A subtle but vital caveat: **coverage measures that a
  scenario was *exercised*, not that it was *checked***. High coverage with weak
  checking (no good scoreboard/assertions) gives false confidence. Coverage and
  checking are **both** required — you must hit the scenario **and** verify the
  result.

**Coverage-Driven Verification (CDV) at scale** is the organizational engine: the
**verification plan (vplan)** lists every feature/scenario to cover (traced to the
spec); coverage is tracked **against the vplan** in dashboards; the team steers
random regressions and adds directed tests to close holes; **closure metrics** drive
the schedule and the sign-off decision.

```plot
{"title": "Coverage closure: random covers fast, the tail is slow", "xLabel": "tests run (thousands)", "yLabel": "functional coverage (%)", "xRange": [0, 200], "yRange": [0, 100], "functions": [{"expr": "100 * x / (x + 25)", "label": "coverage vs effort", "color": "#16a34a"}]}
```

The takeaway: **closure is how verification ends** — drive planned coverage to goal,
analyze and fill (or justifiably waive) every hole, and never confuse "covered" with
"checked." It converts the open-ended question "have we tested enough?" into a
**tracked, defensible metric** for tape-out. You'll run a coverage-closing loop next.
