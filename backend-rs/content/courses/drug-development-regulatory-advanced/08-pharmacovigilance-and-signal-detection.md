# Pharmacovigilance and signal detection

No trial of a few thousand patients can detect a **1-in-50,000 adverse event**,
so safety surveillance continues for the product's life. **Pharmacovigilance**
is the science of detecting, assessing and preventing **adverse drug reactions
(ADRs)** after approval.

Spontaneous reports flow into large databases (FDA **FAERS**, WHO **VigiBase**)
as **Individual Case Safety Reports**. Because reporting is voluntary and
incomplete, analysts use **disproportionality analysis** to find drug–event
pairs reported more than expected. A core metric is the **Proportional Reporting
Ratio**, essentially $PRR = \frac{a/(a+b)}{c/(c+d)}$ from the 2×2 table of the
event with and without the drug.

```mermaid
flowchart LR
  R[Spontaneous reports] --> DB[Safety database]
  DB --> DA[Disproportionality / PRR]
  DA --> S{Signal?}
  S -->|Yes| EVAL[Causality + benefit-risk review]
  EVAL --> ACT[Label change / REMS / withdrawal]
  S -->|No| MON[Continue monitoring]
```

A statistical **signal** triggers a **causality assessment** (e.g. Bradford-Hill
considerations, the WHO-UMC scale) and a fresh **benefit-risk** evaluation that
can lead to a label warning, a **Risk Evaluation and Mitigation Strategy
(REMS)**, restricted use, or withdrawal. Sponsors also file **Periodic Safety
Update Reports** and run a formal **Risk Management Plan**. This is regulation as
a continuous feedback loop, not a one-time verdict.

**Next:** how AI is reshaping every stage.
