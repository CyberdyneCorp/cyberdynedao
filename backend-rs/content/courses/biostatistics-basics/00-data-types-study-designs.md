
# Data types & study designs

Statistics begins by asking *what kind of data* you have and *how it was
collected*. The data type fixes which summaries and tests are legal.

- **Categorical (qualitative)**: nominal (blood type A/B/AB/O) or ordinal
  (tumour grade I–IV).
- **Numerical (quantitative)**: discrete counts (CFU per plate) or continuous
  measurements (serum glucose, mmHg).

Equally important is the **design**. An **observational** study merely watches
(cohort, case–control, cross-sectional) and is vulnerable to **confounding**; an
**experiment** (the randomised controlled trial, RCT) actively *intervenes* and
randomises, which is why it supports causal claims.

```mermaid
flowchart LR
  A[Research question] --> B{Intervene?}
  B -->|No| C[Observational]
  B -->|Yes| D[Experimental / RCT]
  C --> C1[Cohort]
  C --> C2[Case-control]
  C --> C3[Cross-sectional]
  D --> D1[Randomise + control]
```

A clean design beats any clever analysis: randomisation and blinding remove
biases that no statistical correction can fully repair afterwards.

**Next:** turning raw numbers into summaries.
