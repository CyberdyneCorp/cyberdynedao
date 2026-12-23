
# Case studies in CADD

CADD has shaped landmark medicines. **HIV protease inhibitors** (saquinavir,
indinavir, the later darunavir) were designed against crystal structures of the
viral protease, exploiting its C2-symmetric active site — a textbook
structure-based success. **Captopril**, an ACE inhibitor, grew from rational
design around the enzyme's zinc and a known peptide. **Imatinib** (Gleevec)
emerged from optimising a kinase-targeting series guided by structural insight
into BCR-ABL.

More recently, structure-based and AI methods accelerated the SARS-CoV-2 main
protease inhibitor in **nirmatrelvir** (Paxlovid), and AI-first companies report
candidates such as Exscientia's and Insilico Medicine's clinical molecules
reaching trials in a fraction of typical timelines. The pattern is consistent:
a validated, druggable target with structural data plus rigorous computational
prioritisation shortens the path to a lead.

```mermaid
flowchart TB
  SBDD["Structure-based design"] --> HIV["HIV protease inhibitors"]
  SBDD --> COV["SARS-CoV-2 Mpro (nirmatrelvir)"]
  AI["AI-driven design"] --> EXS["Generative/ML candidates in trials"]
  HIV --> WIN["Faster, more rational discovery"]
  COV --> WIN
  EXS --> WIN
```

A recurring claim is that CADD compresses the early discovery timeline; reported
cycle times shrink markedly as computational prioritisation replaces brute-force
screening:

```plot
{"title": "Discovery time vs computational prioritisation", "xLabel": "computational effort (relative)", "yLabel": "time to lead (relative)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "shorter timelines", "color": "#16a34a"}]}
```

**Next:** test your grasp of state-of-the-art CADD.
