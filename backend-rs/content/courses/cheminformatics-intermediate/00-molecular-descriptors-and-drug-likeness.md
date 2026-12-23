
# Molecular descriptors and drug-likeness

A **molecular descriptor** is a number computed from structure that summarises a
property. Simple ones are *constitutional* — molecular weight, atom counts,
ring count. Others are *topological*, derived from the graph, such as the
**Wiener index** (sum of shortest-path lengths between all atom pairs) or
**TPSA** (topological polar surface area), a strong proxy for membrane
permeability and oral absorption.

The most famous use is **Lipinski's Rule of Five** for oral drug-likeness: a
compound tends to be poorly absorbed if it violates two or more of — molecular
weight $\le 500$, $\log P \le 5$, hydrogen-bond donors $\le 5$, and
hydrogen-bond acceptors $\le 10$. Here $\log P$ is the octanol–water partition
coefficient, a measure of lipophilicity.

```mermaid
flowchart LR
  A[Molecule] --> B[MW]
  A --> C[logP]
  A --> D[HBD / HBA]
  A --> E[TPSA]
  B & C & D --> F{Rule of Five}
  F --> G[Drug-like?]
```

Descriptors must be **interpretable and reproducible**: the same molecule, same
toolkit version, same number. They form the feature vectors fed to QSAR models.
A useful intuition is that bioavailability falls steeply once lipophilicity
($\log P$) climbs past the optimum, motivating the Rule-of-Five cut-offs.

```plot
{"title": "Oral absorption vs lipophilicity (schematic)", "xLabel": "logP", "yLabel": "relative absorption", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "absorption drop-off", "color": "#dc2626"}]}
```

**Next:** turning structure into a bit-vector fingerprint.
