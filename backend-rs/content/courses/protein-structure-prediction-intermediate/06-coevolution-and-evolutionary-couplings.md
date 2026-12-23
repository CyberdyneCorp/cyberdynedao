
# Coevolution and evolutionary couplings

A pair of residues that contact each other in 3D tends to **coevolve**: a
mutation in one is compensated by a mutation in the other, so the columns are
statistically correlated across the MSA. Detecting these correlations lets us
predict spatial contacts from sequence alone — the key idea behind the
2010s revolution in prediction.

Naive correlation (mutual information) is confounded by **indirect** (transitive)
couplings: if A contacts B and B contacts C, A and C appear correlated. **Direct
coupling analysis (DCA)** solves this with a global statistical model (a Potts /
maximum-entropy model) that separates **direct** from indirect couplings. Methods
include **EVfold**, **plmDCA**, **GREMLIN** and **CCMpred**.

```mermaid
flowchart LR
  MSA["Deep MSA"] --> COV["Column covariation"]
  COV --> DCA["Direct coupling analysis (Potts model)"]
  DCA --> DIRECT["Direct couplings"]
  DIRECT --> CONTACT["Predicted contacts"]
```

The Potts model assigns a probability to each sequence
$P(\sigma) \propto \exp\!\left(\sum_i h_i(\sigma_i) + \sum_{i<j} J_{ij}(\sigma_i,\sigma_j)\right)$;
strong couplings $J_{ij}$ flag contacts. Crucially, the signal needs many
sequences — coupling accuracy rises with the number of effective sequences per
length ($N_{eff}/L$):

```plot
{"title": "Contact precision vs Neff/L", "xLabel": "Neff / L", "yLabel": "top-L contact precision", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+2)", "label": "precision", "color": "#16a34a"}]}
```

**Next:** turning contacts into accuracy and structures.
