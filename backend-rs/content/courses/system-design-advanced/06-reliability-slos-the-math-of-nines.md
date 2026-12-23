# Reliability, SLOs & the math of nines

You can't improve what you don't measure, and you can't promise what you don't
quantify. The vocabulary:

- **SLI (Indicator)** — a measured number: % of requests under 200 ms, error
  rate, uptime.
- **SLO (Objective)** — your *target* for an SLI: "99.9% of requests succeed each
  month."
- **SLA (Agreement)** — a *contractual* promise to customers, usually looser than
  the internal SLO, with penalties if breached.

**Availability "nines"** — what the targets actually cost in downtime:

```
99%      ("two nines")   → ~3.65 days/year   down
99.9%    ("three nines") → ~8.8  hours/year
99.99%   ("four nines")  → ~52   minutes/year
99.999%  ("five nines")  → ~5.3  minutes/year
```

Each extra nine is **~10× harder and costlier** — it demands more redundancy,
automation, and operational rigour. Don't chase nines you don't need; pick the SLO
the business actually requires.

**Composing availability:** services in a **dependency chain** *multiply* — if a
request needs three components each at 99.9%, the whole is `0.999³ ≈ 99.7%`
(worse than any part). More dependencies → lower combined availability. The cure
is **redundancy in parallel**: two independent 99% replicas give
`1 − 0.01² = 99.99%` (far better than one). So: **minimise serial dependencies,
add parallel redundancy.**

**Error budgets** make SLOs actionable: a 99.9% SLO permits ~0.1% failures — that
*budget* is spent on risk. Plenty left? Ship features faster. Budget exhausted?
Freeze risky changes and focus on stability. It turns reliability from a vague
aspiration into a number that guides decisions — and balances velocity against
stability without endless debate.
