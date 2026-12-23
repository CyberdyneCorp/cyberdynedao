# Risk characterization and uncertainty

**Risk characterization** is the fourth step: it integrates the toxicity
(dose-response) and exposure results into a statement of risk, and - just
as importantly - describes the **confidence and limitations** behind that
number. A risk estimate without its uncertainty is a false precision.

A crucial distinction:

- **Variability** - real, irreducible differences across the population
  (people drink different amounts of water, weigh different amounts). More
  data describes it better but cannot remove it.
- **Uncertainty** - our lack of knowledge (an imperfect model, a small
  toxicity study, an estimated concentration). More or better data *can*
  reduce it.

Deterministic assessments handle this with **conservative point
estimates** - RME intake, upper-bound slope factors - so the answer errs
toward protection. Because multiplying several upper bounds can
**compound conservatism**, higher-tier assessments use **probabilistic
(Monte Carlo)** methods: represent each input as a distribution, sample
repeatedly, and produce a distribution of risk rather than one number.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 100_000

# each input as a distribution (variability + uncertainty)
conc = rng.lognormal(mean=np.log(0.05), sigma=0.5, size=n)   # mg per L
intake = rng.triangular(1.0, 2.0, 3.0, size=n)               # L per day
body_wt = rng.normal(70, 12, size=n).clip(40, 120)           # kg
slope = 0.5                                                   # per mg per kg per day

ladd = (conc * intake * 350 * 30) / (body_wt * 25550)
risk = ladd * slope

p50, p95 = np.percentile(risk, [50, 95])
print(f"median risk {p50:.2e}, 95th percentile {p95:.2e}")
# e.g. median ~4e-5, 95th percentile ~1e-4: shows the spread, not one value
```

Reporting the **50th and 95th percentiles** tells a decision-maker both a
typical and a reasonably protective figure, and a **sensitivity
analysis** shows which inputs drive the result - so you know where better
data would matter most.

```mermaid
graph TD
    TOX["Dose response toxicity value"] --> RC["Risk characterization"]
    EXP["Exposure estimate"] --> RC
    RC --> POINT["Point estimate risk"]
    RC --> DIST["Probabilistic distribution"]
    DIST --> PCTL["Report percentiles"]
    RC --> UNC["State variability and uncertainty"]
    UNC --> SENS["Sensitivity analysis"]
```

Good risk characterization is **transparent, clear, consistent and
reasonable** (the EPA "TCCR" principle): state the assumptions, the
conservatism, and what would change the answer.

Remember: characterization combines toxicity and exposure into a risk
number and qualifies it - separating irreducible variability from
reducible uncertainty, and reporting a range rather than false precision.
