# Carcinogenic and non-carcinogenic risk

Risk characterization for human health splits along the same line as
dose-response: **non-carcinogenic** (threshold) effects use a ratio, and
**carcinogenic** (non-threshold) effects use a probability.

**Non-carcinogenic risk** uses the **Hazard Quotient (HQ)** - the
estimated dose divided by the safe dose:

```text
HQ = CDI / RfD

HQ <= 1  : exposure is at or below the reference dose - unlikely harm
HQ >  1  : exposure exceeds the safe dose - potential concern

Example:
  CDI = 0.00137 mg per kg per day
  RfD = 0.05   mg per kg per day
  HQ  = 0.00137 / 0.05 = 0.027   (well below 1 - acceptable)
```

When several substances act on the same target, their HQs are summed into
a **Hazard Index (HI)**; an HI above 1 flags concern even if no single HQ
does.

**Carcinogenic risk** estimates the *incremental lifetime probability* of
cancer from the exposure, using the slope factor:

```text
Risk = LADD x SF        (low-dose linear form)

LADD = lifetime average daily dose (mg per kg per day)
SF   = slope factor (per mg per kg per day)

Example:
  LADD = 0.0002 mg per kg per day
  SF   = 0.5   per mg per kg per day
  Risk = 0.0002 x 0.5 = 1 x 10^-4

Interpretation: 1 extra cancer case per 10000 people so exposed.
```

Regulators judge cancer risk against an **acceptable range**, commonly
**1 x 10^-6 to 1 x 10^-4** (one extra case per million to per ten
thousand). CONAMA and state agencies in Brazil use similar targets for
contaminated-land intervention values.

```mermaid
graph TD
    CDI["Estimated dose CDI or LADD"] --> TYPE{"Carcinogen"}
    TYPE -->|"no"| HQ["HQ equals CDI over RfD"]
    TYPE -->|"yes"| RISK["Risk equals LADD times SF"]
    HQ --> HI["Sum to hazard index"]
    RISK --> RANGE["Compare to 1e-6 to 1e-4"]
    HI --> DECIDE["Management decision"]
    RANGE --> DECIDE
```

A small Python snippet combining both for one contaminant:

```python
def health_risk(cdi, rfd, ladd, slope_factor):
    hazard_quotient = cdi / rfd
    cancer_risk = ladd * slope_factor
    return {
        "HQ": hazard_quotient,
        "non_cancer_concern": hazard_quotient > 1,
        "cancer_risk": cancer_risk,
        "cancer_concern": cancer_risk > 1e-4,
    }

# health_risk(0.00137, 0.05, 0.0002, 0.5)
# -> HQ 0.027 (ok), cancer_risk 1e-4 (upper edge of range)
```

Remember: HQ (dose over safe dose) for threshold effects, sum to HI;
probability (dose times slope factor) for carcinogens, judged against 1
in a million to 1 in ten thousand.
