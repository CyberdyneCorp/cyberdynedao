
# Translation mechanics and the ribosome

The **ribosome** is a ribonucleoprotein machine (a **ribozyme** — its catalytic
peptidyl-transferase centre is RNA). It has a **small subunit** that reads the
mRNA and a **large subunit** that catalyses peptide-bond formation, with three
tRNA sites: **A** (aminoacyl), **P** (peptidyl) and **E** (exit).

```mermaid
flowchart LR
  INIT["Initiation: start codon AUG, initiator tRNA"] --> ELONG["Elongation cycle"]
  ELONG --> A["A site: incoming aminoacyl-tRNA"]
  A --> P["Peptide bond, P site"]
  P --> TRANS["Translocation (EF-G / eEF2)"]
  TRANS --> ELONG
  ELONG --> TERM["Stop codon -> release factor"]
```

Each elongation cycle costs GTP (delivery by EF-Tu/eEF1, translocation by
EF-G/eEF2). Accuracy comes from **kinetic proofreading**: correct codon-anticodon
pairing slows GTP hydrolysis enough to reject most mismatches before commitment.

Translation rate rises with available **aminoacyl-tRNA / ternary complex** and
then saturates as the ribosome's catalytic cycle becomes rate-limiting — a
hyperbolic, Michaelis-Menten-shaped response:

```plot
{"title": "Translation rate vs tRNA availability", "xLabel": "[charged tRNA] (relative)", "yLabel": "elongation rate", "xRange": [0, 10], "yRange": [0, 9], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "saturating rate", "color": "#16a34a"}]}
```

**Next:** the thermodynamics behind hybridization.
