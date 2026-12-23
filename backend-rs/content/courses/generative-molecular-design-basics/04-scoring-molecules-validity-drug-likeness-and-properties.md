
# Scoring molecules: validity, drug-likeness and properties

A generator is only useful if we can judge its output. Four levels of scoring
matter.

**Validity** — does the SMILES parse into a real molecule with sensible
valences (checked by RDKit)? **Uniqueness** and **novelty** — are samples
distinct from each other and from the training set? Together these guard
against memorization and mode collapse.

**Drug-likeness** uses interpretable rules and scores. **Lipinski's Rule of
Five** flags poor oral absorption when, e.g., molecular weight $> 500$, $\log P
> 5$, H-bond donors $> 5$ or acceptors $> 10$. The **QED** (Quantitative
Estimate of Drug-likeness) collapses several descriptors into a single
$0$–$1$ score.

**Target properties** — predicted potency, solubility ($\log S$),
synthesizability (**SA score**) or binding affinity, often from a separate
**QSAR / ML predictor**.

```mermaid
flowchart LR
  GEN["Generated SMILES"] --> V["Valid? (RDKit)"]
  V --> U["Unique & novel?"]
  U --> D["Drug-like? (QED, Ro5)"]
  D --> P["Property predictors (logP, SA, activity)"]
  P --> KEEP["Keep top candidates"]
```

Lipophilicity ($\log P$) illustrates a typical sweet spot: too low and the
molecule won't cross membranes, too high and it is insoluble and promiscuous —
so good scores peak in a middle band rather than rising monotonically.

```plot
{"title": "Desirability vs lipophilicity (logP)", "xLabel": "logP", "yLabel": "desirability", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-((x-3)/2)^2)", "label": "desirability", "color": "#dc2626"}]}
```

**Next:** the idea of learning a distribution over molecules.
