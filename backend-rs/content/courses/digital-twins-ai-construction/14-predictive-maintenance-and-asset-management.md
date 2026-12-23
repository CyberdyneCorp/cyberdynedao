# Predictive maintenance and asset management

Infrastructure is expensive to maintain and dangerous to neglect. The
question is *when* to intervene. Three strategies, in increasing
sophistication:

- **Reactive** - fix it after it fails. Cheapest to plan, most expensive
  and dangerous when the asset is a bridge or a water main.
- **Preventive** - maintain on a fixed schedule (every N years). Safer,
  but wasteful: you service healthy assets and can still miss early failures.
- **Predictive** - use condition data and models to intervene **just
  before** a problem, on the evidence of the specific asset.

Predictive maintenance leans on the digital twin, SHM data, and ML
deterioration models from earlier lessons. A widely used framing is
**remaining useful life (RUL)**: from the current condition and its trend,
estimate how much service life is left, and schedule work inside that
window.

```mermaid
graph LR
    SHM["SHM and inspection data"] --> COND["Condition assessment"]
    COND --> TREND["Deterioration trend model"]
    TREND --> RUL["Remaining useful life estimate"]
    RUL --> PLAN["Schedule intervention in window"]
    PLAN --> PRIOR["Prioritize across the portfolio"]
    PRIOR --> WORK["Maintenance work order"]
```

At **portfolio** scale (a network of bridges, a pipe grid), you cannot
fix everything at once, so you rank. A simple, transparent **risk score**
drives prioritization:

```text
Risk = Probability_of_failure  x  Consequence_of_failure

Bridge A: P = 0.30 (poor deck, rising crack trend),  C = 9 (major route)
          Risk_A = 0.30 * 9 = 2.7
Bridge B: P = 0.60 (corrosion),  C = 3 (low-traffic rural)
          Risk_B = 0.60 * 3 = 1.8

Bridge A ranks above B despite a lower failure probability, because
its consequence is far higher. Spend the maintenance budget by risk,
not by age alone.
```

Two points to remember:

- **Condition-based beats calendar-based.** Acting on the evidence of a
  specific asset avoids both premature work and dangerous surprises.
- **Risk, not just probability.** For public infrastructure, consequence
  matters as much as likelihood - a low-probability failure on a critical
  crossing can outrank a likely failure on a minor one.

Remember: predictive maintenance uses condition data and models to fix
things *just in time*, and risk-based prioritization spends limited
budget where it protects the most.
