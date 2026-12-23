# Adaptive, platform and Bayesian trial designs

Classical fixed trials are powerful but rigid and slow. **Adaptive designs**
use **pre-planned interim analyses** to modify a trial as data arrive — dropping
inferior arms, re-estimating sample size, or stopping early for efficacy or
futility — all while controlling the overall **Type I error** through methods
like **alpha spending**.

**Platform** and **basket/umbrella** trials go further: a shared master protocol
and control group evaluate **many treatments** (or many subtypes) under one
infrastructure, so new arms are added and graduated continuously. This was vital
in oncology and in the COVID-19 RECOVERY and SOLIDARITY trials.

```mermaid
flowchart LR
  M[Master protocol] --> SC[Shared control]
  M --> A1[Arm A]
  M --> A2[Arm B]
  M --> A3[Arm C - added later]
  A1 --> INT{Interim}
  INT -->|futile| DROP[Drop arm]
  INT -->|promising| GRAD[Graduate]
```

Many such designs are **Bayesian**: instead of a fixed p-value, they update a
**posterior** belief about the treatment effect as data accrue, $P(\theta \mid
data) \propto P(data \mid \theta)\,P(\theta)$, and allocate patients toward
arms more likely to be winning (**response-adaptive randomization**). The payoff
is **efficiency** — fewer patients, faster answers, more patients on better
treatments — at the cost of greater statistical and operational complexity that
regulators scrutinize closely.

**Next:** watching safety once the drug is in use.
