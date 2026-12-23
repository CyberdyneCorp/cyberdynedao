
# Sequence logos and information content

A **sequence logo** turns an alignment column into a stack of letters whose total
height shows how conserved the position is and whose letter heights show the
residue mix. The height is **information content**, measured in **bits** using
Shannon entropy. For a column with residue frequencies $p_i$:

$$R = \log_2 N - \left(-\sum_i p_i \log_2 p_i\right)$$

where $N$ is the alphabet size (4 for DNA, 20 for protein). A fully conserved DNA
column carries $\log_2 4 = 2$ bits; a uniform column carries 0.

```mermaid
flowchart LR
  COL["Alignment column"] --> FREQ["Residue frequencies p_i"]
  FREQ --> ENT["Entropy H = -sum p log p"]
  ENT --> IC["Information = log2(N) - H"]
  IC --> LOGO["Letter-stack height in logo"]
```

Information content is maximal when one residue dominates and falls to zero as
the column approaches a uniform mix — making logos an instant read of which
positions matter.

```plot
{"title": "DNA column information vs dominant-residue frequency", "xLabel": "frequency of dominant base", "yLabel": "information (bits)", "xRange": [0.25, 1], "yRange": [0, 2], "grid": true, "functions": [{"expr": "2 + log(x)/log(2)", "label": "approx information content", "color": "#2563eb"}]}
```

Logos are the standard visual language for motifs, binding sites and the match
states of profile HMMs.

**Next:** discovering motifs without a known alignment.
