
# Receptor pharmacology and dose–response

Drugs act mostly on physiological **targets**: receptors, ion channels, enzymes
and transporters. **Agonists** bind and activate; **antagonists** bind and
block. Two key parameters: **potency**, the concentration for half-maximal
effect (**EC₅₀**, often reported on a log scale), and **efficacy**, the maximal
effect a drug can produce. A **partial agonist** has lower efficacy than a full
agonist even when fully bound.

The classic **dose–response curve** is sigmoidal on a log-dose axis, described
by the Hill–Langmuir relation. A **competitive antagonist** shifts the curve
**rightward** (raising apparent EC₅₀) without lowering the maximum; a
**non-competitive** antagonist lowers the maximum. The **therapeutic index**,
$TI = TD_{50}/ED_{50}$, captures safety margin.

```mermaid
flowchart LR
  Drug --> Target[Receptor / channel / enzyme]
  Target -->|agonist| Act[Activation -> effect]
  Target -->|antagonist| Block[Blockade -> shift curve]
  Act --> DR[Dose-response]
  Block --> DR
```

```plot
{"title": "Sigmoidal dose-response on a log-dose axis", "xLabel": "log dose", "yLabel": "fraction of maximal effect", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "EC50 at midpoint", "color": "#dc2626"}]}
```

**Next:** pharmacokinetics and drug clearance.
