
# Multiple sequence alignments and profiles

The single most informative input for modern prediction is a **multiple
sequence alignment (MSA)** of the query with its evolutionary relatives.
Aligning many homologs reveals which positions are conserved (functionally or
structurally important) and which vary. Tools like **HHblits** and **jackhmmer**
search large databases (UniRef, BFD) iteratively to gather **deep** MSAs.

From an MSA we build a **profile**: a position-specific scoring matrix (**PSSM**)
giving the probability of each amino acid at each column. Position-specific
profiles detect remote homologs far better than a single sequence, which powers
**PSI-BLAST** and profile-HMM methods (**HMMER**, **HHpred**).

```mermaid
flowchart LR
  QUERY["Query sequence"] --> SEARCH["Iterative DB search"]
  SEARCH --> MSA["Deep MSA"]
  MSA --> PROFILE["Profile / PSSM / HMM"]
  PROFILE --> SENS["Sensitive remote-homolog detection"]
```

Conservation at a column is quantified by **information content** in bits,
$IC = \log_2 20 - H$, where $H = -\sum_a p_a \log_2 p_a$ is the entropy. A fully
conserved column carries ~4.3 bits; a random column carries ~0. Detection power
grows with the number of effective sequences in the MSA, saturating:

```plot
{"title": "Detection power vs MSA depth", "xLabel": "effective sequences (x100)", "yLabel": "remote-homolog recall", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1.5)", "label": "recall", "color": "#2563eb"}]}
```

**Next:** recognising folds by threading.
